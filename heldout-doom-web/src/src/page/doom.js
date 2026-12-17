// The page's host: loads files, passes input to the shaders, shows their picture, plays their sound, keeps saved games.
// Everything that belongs to the game happens in the WGSL shaders (ENGINE, put together by tools/page.py).
'use strict';
const C = ENGINE.const, $ = id => document.getElementById(id);
const opts = new URLSearchParams(location.search);
const canvas = $('screen');

// ---- messages over the picture
function box(title, text, buttons = []) {
  const b = $('box'); b.replaceChildren(); b.hidden = !title;
  if (!title) return;
  const h = document.createElement('h1'); h.textContent = title; b.append(h);
  for (const t of [].concat(text || [])) { const p = document.createElement('p'); p.textContent = t; b.append(p); }
  for (const [label, f] of buttons) { const x = document.createElement('button'); x.textContent = label; x.onclick = f; b.append(x, ' '); }
}
function progress(text, part) {
  const b = $('box'); let p = b.querySelector('progress');
  if (!p) { box('Loading', text); p = document.createElement('progress'); b.append(p); }
  b.querySelector('p').textContent = text;
  if (part == null) p.removeAttribute('value'); else p.value = part;
}
class Stop extends Error {}

// ---- what the browser keeps: saved games in IndexedDB, settings in localStorage
const SETTINGS = { G_SFXVOL: 8, G_MUSVOL: 8, G_MSENS: 5, G_OPTMSGS: 1, G_SETBLOCKS: 9, G_SETDETAIL: 0, G_GAMMA: 0 };
function stored(k, d) { try { return JSON.parse(localStorage.getItem('doom-wgsl:' + k)) ?? d; } catch { return d; } }
function store(k, v) { try { localStorage.setItem('doom-wgsl:' + k, JSON.stringify(v)); } catch { /* private mode */ } }
const saves = {
  mem: new Map(), db: null,
  async open() {
    try { this.db = await new Promise((ok, no) => { const r = indexedDB.open('doom-wgsl', 1); r.onupgradeneeded = () => r.result.createObjectStore('saves'); r.onsuccess = () => ok(r.result); r.onerror = r.onblocked = () => no(r.error); }); } catch { this.db = null; }
  },
  tx(mode, f) { return new Promise((ok, no) => { const r = f(this.db.transaction('saves', mode).objectStore('saves')); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); }); },
  async get(k) { if (this.db) { try { return await this.tx('readonly', s => s.get(k)); } catch { /* fall through */ } } return this.mem.get(k); },
  async put(k, v) { this.mem.set(k, v); if (this.db) { try { await this.tx('readwrite', s => s.put(v, k)); } catch (e) { console.warn('saving failed', e); } } },
};

// Can WebGPU draw to a canvas here?  With some drivers (and with software GPUs) trying it costs the device or shows
// nothing, so a spare device paints a small canvas red first.
async function canvasWorks() {
  if (opts.has('canvas')) return opts.get('canvas') !== '2d';
  try {
    const dev = await (await navigator.gpu.requestAdapter()).requestDevice(), c = document.createElement('canvas'); c.width = c.height = 16;
    let bad = false; dev.onuncapturederror = () => { bad = true; }; dev.lost.then(() => { bad = true; });
    const x = c.getContext('webgpu'); x.configure({ device: dev, format: navigator.gpu.getPreferredCanvasFormat() });
    const e = dev.createCommandEncoder(); e.beginRenderPass({ colorAttachments: [{ view: x.getCurrentTexture().createView(), loadOp: 'clear', clearValue: [1, 0, 0, 1], storeOp: 'store' }] }).end(); dev.queue.submit([e.finish()]);
    const t = document.createElement('canvas').getContext('2d'); t.drawImage(c, 0, 0); const red = t.getImageData(8, 8, 1, 1).data[0];
    const b = dev.createBuffer({ size: 4, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }); await b.mapAsync(GPUMapMode.READ);
    const ok = !bad && red > 200; dev.destroy(); return ok;
  } catch { return false; }
}

// ---- the GPU
let canvasMode = null; // 'webgpu', or '2d': the finished picture is read back and shown on an ordinary canvas
class Gpu {
  static async open(wadBytes) {
    if (!navigator.gpu) throw new Stop(isSecureContext ? 'This browser has no WebGPU. Use a current version of Chrome, Edge, Safari or Firefox on a computer with a GPU.' : 'Browsers offer WebGPU only to secure addresses: open the page with https:// or from localhost.');
    canvasMode ??= await canvasWorks() ? 'webgpu' : '2d';
    const ad = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
    if (!ad) throw new Stop('WebGPU is there, but it found no usable graphics adapter. Hardware acceleration may be off in the settings of the browser.');
    const need = Math.max(C.G_WORDS * 4, wadBytes.length), lim = {};
    for (const n of ['maxStorageBufferBindingSize', 'maxBufferSize']) {
      if (need > ad.limits[n]) throw new Stop(`This game file needs ${need} bytes in one GPU buffer, but the adapter allows ${ad.limits[n]}.`);
      if (need > (n === 'maxBufferSize' ? 268435456 : 134217728)) lim[n] = need;
    }
    const me = new Gpu();
    me.dev = await ad.requestDevice({ requiredLimits: lim });
    me.name = [ad.info?.vendor, ad.info?.architecture, ad.info?.description].filter(Boolean).join(' ');
    me.dev.lost.then(i => { if (i.reason !== 'destroyed') { me.dead = true; box('The GPU stopped', ['The browser lost the graphics device: ' + i.message, 'Reload the page to go on. Saved games are kept.'], [['Reload', () => location.reload()]]); } });
    me.dev.onuncapturederror = e => { console.error(e.error.message); me.error = e.error.message; };
    const st = GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST | GPUBufferUsage.COPY_SRC;
    me.g = me.dev.createBuffer({ size: C.G_WORDS * 4, usage: st });
    me.wad = me.dev.createBuffer({ size: wadBytes.length, usage: st });
    me.dev.queue.writeBuffer(me.g, 0, Uint8Array.from(atob(ENGINE.tables), c => c.charCodeAt(0)));
    me.dev.queue.writeBuffer(me.wad, 0, wadBytes);
    const ent = (binding, type) => ({ binding, visibility: GPUShaderStage.COMPUTE, buffer: { type } });
    const bl = me.dev.createBindGroupLayout({ entries: [ent(0, 'storage'), ent(1, 'read-only-storage')] });
    me.bg = me.dev.createBindGroup({ layout: bl, entries: [{ binding: 0, resource: { buffer: me.g } }, { binding: 1, resource: { buffer: me.wad } }] });
    const layout = me.dev.createPipelineLayout({ bindGroupLayouts: [bl] });
    let done = 0; const t0 = performance.now();
    progress('Compiling shaders. The first time this takes a while.', 0);
    me.pipes = {};
    await Promise.all(ENGINE.pipes.map(async p => {
      const module = me.dev.createShaderModule({ code: p.code, label: p.name });
      try { me.pipes[p.name] = { p: await me.dev.createComputePipelineAsync({ label: p.name, layout, compute: { module, entryPoint: 'main' } }), wg: p.wg }; }
      catch (e) { const i = await module.getCompilationInfo(); throw new Error(`shader ${p.name}: ${i.messages.filter(m => m.type === 'error').slice(0, 3).map(m => m.lineNum + ': ' + m.message).join('\n') || e.message}`); }
      progress('Compiling shaders. The first time this takes a while.', ++done / ENGINE.pipes.length);
    }));
    me.compileTime = performance.now() - t0;
    if (canvasMode === '2d') me.ctx2d = canvas.getContext('2d', { alpha: false });
    else {
      const format = navigator.gpu.getPreferredCanvasFormat(), module = me.dev.createShaderModule({ code: ENGINE.present });
      me.ctx = canvas.getContext('webgpu'); me.ctx.configure({ device: me.dev, format, alphaMode: 'opaque' });
      me.show = await me.dev.createRenderPipelineAsync({ layout: 'auto', vertex: { module, entryPoint: 'vs' }, fragment: { module, entryPoint: 'fs', targets: [{ format }] } });
      me.showBg = me.dev.createBindGroup({ layout: me.show.getBindGroupLayout(0), entries: [{ binding: 0, resource: { buffer: me.g } }] });
    }
    me.pool = new Map();
    return me;
  }
  write(word, v) { this.dev.queue.writeBuffer(this.g, word * 4, v instanceof Int32Array ? v : new Int32Array([].concat(v))); }
  // runs the chain n times, draws the picture if wanted, and reads parts of the state: [[word, count], ...]
  async run(chain, n, read, picture) {
    const e = this.dev.createCommandEncoder();
    if (n > 0) {
      const c = e.beginComputePass(); c.setBindGroup(0, this.bg);
      for (let i = 0; i < n; i++) for (const name of chain) { const q = this.pipes[name]; c.setPipeline(q.p); c.dispatchWorkgroups(q.wg[0], q.wg[1]); }
      c.end();
    }
    if (picture && this.ctx) {
      const r = e.beginRenderPass({ colorAttachments: [{ view: this.ctx.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }] });
      r.setPipeline(this.show); r.setBindGroup(0, this.showBg); r.draw(3); r.end();
    }
    if (picture && this.ctx2d) read = [...read, [C.PRES, 64000]];
    const size = read.reduce((a, r) => a + r[1] * 4, 0), list = this.pool.get(size) ?? []; this.pool.set(size, list);
    const rb = list.pop() ?? this.dev.createBuffer({ size, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    let o = 0; for (const [w, c] of read) { e.copyBufferToBuffer(this.g, w * 4, rb, o, c * 4); o += c * 4; }
    this.dev.queue.submit([e.finish()]);
    await rb.mapAsync(GPUMapMode.READ);
    const all = new Int32Array(rb.getMappedRange().slice(0)); rb.unmap(); list.push(rb);
    o = 0; const out = read.map(([, c]) => all.subarray(o, o += c));
    if (picture && this.ctx2d) { const p = out.pop(); this.ctx2d.putImageData(new ImageData(new Uint8ClampedArray(p.buffer, p.byteOffset, 256000), 320, 200), 0, 0); }
    return out;
  }
}

// ---- files
async function download(url, what) {
  let r; try { r = await fetch(url); } catch (e) { throw new Stop(`${what} can't be loaded from ${url}.`); }
  if (!r.ok) throw new Stop(`${what} isn't at ${url} (${r.status}).`);
  const total = +r.headers.get('content-length') || 0, parts = []; let n = 0;
  const rd = r.body.getReader();
  for (;;) { const { done, value } = await rd.read(); if (done) break; parts.push(value); n += value.length; progress(`Loading ${what}: ${(n / 1e6).toFixed(1)} MB`, total >= n ? n / total : null); }
  const d = new Uint8Array(n); n = 0; for (const p of parts) { d.set(p, n); n += p.length; }
  return d;
}
function padded(d, extra = new Uint8Array(0)) { const a = (d.length + 3) & ~3, r = new Uint8Array(a + ((extra.length + 3) & ~3)); r.set(d); r.set(extra, a); return r; }
const KINDS = { 'doom2.wad': 2, 'doom2f.wad': 2, 'freedoom2.wad': 2, 'freedm.wad': 2, 'plutonia.wad': 4, 'tnt.wad': 3, 'doom.wad': 1, 'doom1.wad': 1, 'freedoom1.wad': 1, 'chex.wad': 5, 'hacx.wad': 6 };
function hasLump(d, name) {
  const v = new DataView(d.buffer, d.byteOffset), n = v.getInt32(4, true), o = v.getInt32(8, true);
  for (let i = 0; i < n && o + i * 16 + 16 <= d.length; i++) { let s = ''; for (let k = 0; k < 8 && d[o + i * 16 + 8 + k]; k++) s += String.fromCharCode(d[o + i * 16 + 8 + k]); if (s.toUpperCase() === name) return true; }
  return false;
}

// the address options, as the command line has them: what to begin with
async function startValues(name, data) {
  const kind = KINDS[name.toLowerCase()] ?? 0, set = { G_GAMEKIND: kind, G_DEMOADR: -1 };
  const doom2 = kind ? [2, 3, 4, 6].includes(kind) : hasLump(data, 'MAP01');
  let skill = 2, ep = 1, map = 1, begin = 0, extra;
  const warp = opts.get('warp'), sk = opts.get('skill'), demo = opts.get('demo');
  if (sk) { skill = (parseInt(sk) || 0) - 1; begin = 3; }
  if (warp) {
    begin = 3; const n = (warp.match(/\d+/g) ?? ['0']);
    if (doom2) map = parseInt(n[n.length - 1]); else { const d = n.join(''); ep = +d[0]; map = d.length > 1 ? +d[1] : 1; }
  }
  if (demo) {
    begin = 1;
    if (/\.lmp$/i.test(demo)) { extra = await download(demo, 'the demo'); set.G_DEMOADR = (data.length + 3) & ~3; set.G_DEMOLEN = extra.length; }
    else { const b = new Uint8Array(8); for (let i = 0; i < Math.min(8, demo.length); i++) b[i] = demo.toUpperCase().charCodeAt(i); const v = new DataView(b.buffer); set.G_DEMON0 = v.getInt32(0, true); set.G_DEMON1 = v.getInt32(4, true); }
  }
  for (const [o, g] of [['fast', 'G_OPTFAST'], ['respawn', 'G_OPTRESPAWN'], ['nomonsters', 'G_OPTNOMON']]) if (opts.has(o) && opts.get(o) !== '0') set[g] = 1;
  if (opts.has('turbo')) set.G_TURBO = Math.min(400, Math.max(10, parseInt(opts.get('turbo')) || 200));
  Object.assign(set, { G_NEWSKILL: skill, G_NEWEP: ep, G_NEWMAP: map, G_BEGIN: begin });
  return { set, wad: padded(data, extra) };
}

// ---- sound: blocks of 315 sample pairs, one after the other
const sound = {
  ctx: null, next: 0, seen: 0,
  start() {
    if (!this.ctx) { try { this.ctx = new AudioContext({ sampleRate: 11025, latencyHint: 'interactive' }); } catch { try { this.ctx = new AudioContext(); } catch { return; } } }
    if (this.ctx.state === 'suspended') this.ctx.resume().catch(() => {});
  },
  play(seq, q) {
    const from = Math.max(this.seen, seq - C.AUMAX); this.seen = seq;
    const a = this.ctx; if (!a || a.state !== 'running') return;
    for (let s = from; s < seq; s++) {
      const now = a.currentTime;
      if (this.next < now + 0.005) this.next = now + 0.05; else if (this.next > now + 0.25) continue;
      const b = a.createBuffer(2, 315, 11025), l = b.getChannelData(0), r = b.getChannelData(1), o = (s % C.AUMAX) * 315;
      for (let i = 0; i < 315; i++) { const v = q[o + i]; l[i] = (v << 16 >> 16) / 32768; r[i] = (v >> 16) / 32768; }
      const n = a.createBufferSource(); n.buffer = b; n.connect(a.destination); n.start(this.next); this.next += 315 / 11025; this.blocks = (this.blocks ?? 0) + 1;
    }
  },
};

// ---- input: events go to the shader in the order they come
const input = {
  q: [], made: 0, mx: 0, my: 0, buttons: 0, mouseNew: false, held: new Map(),
  codes: { ArrowRight: 174, ArrowLeft: 172, ArrowUp: 173, ArrowDown: 175, ControlLeft: 157, ControlRight: 157, ShiftLeft: 182, ShiftRight: 182, AltLeft: 184, AltRight: 184, Enter: 13, NumpadEnter: 13, Escape: 27, Tab: 9, Backspace: 127, Space: 32, Pause: 255, F11: 215, F12: 216, Minus: 45, NumpadSubtract: 45, Equal: 61, NumpadAdd: 61, Comma: 44, Period: 46 },
  key(e) {
    const c = this.codes[e.code]; if (c) return c;
    let m = /^F(\d+)$/.exec(e.code); if (m) return 186 + +m[1];
    m = /^(?:Digit|Numpad)(\d)$/.exec(e.code); if (m) return 48 + +m[1];
    if (e.key.length === 1) { const k = e.key.toLowerCase().charCodeAt(0); if (k > 32 && k < 127) return k; }
    m = /^Key([A-Z])$/.exec(e.code); return m ? m[1].toLowerCase().charCodeAt(0) : 0;
  },
  push(t, k) { this.q.push([t, k, 0, 0]); },
  press(k) { this.push(1, k); this.push(0, k); },
  release() { for (const k of this.held.values()) this.push(0, k); this.held.clear(); if (this.buttons) { this.buttons = 0; this.mouseNew = true; } },
  flush(gpu) {
    if (this.mouseNew) { this.q.push([2, this.buttons, Math.round(this.mx), $('novert').checked ? 0 : Math.round(-this.my)]); this.mx = this.my = 0; this.mouseNew = false; }
    const ev = this.q.splice(0, 40); if (!ev.length) return;
    for (const v of ev) gpu.write(C.EVQ + (this.made++ & 63) * 4, v);
    gpu.write(C.G_EVMADE, this.made);
  },
  bind() {
    const ui = e => e.target instanceof Element && e.target.closest('#bar,#box');
    addEventListener('keydown', e => {
      if (!game || (ui(e) && e.code !== 'Escape') || e.metaKey) return;
      const k = this.key(e); if (!k) return; e.preventDefault(); sound.start();
      if (e.repeat && !(game.menu && (k === 127 || (k >= 172 && k <= 175)))) return;
      if (k === 112 && !game.typing && !game.menu && !$('wasd').checked && game.phase === 0 && e.shiftKey) { this.press(255); return; }
      this.held.set(e.code, k); this.push(1, k);
    });
    addEventListener('keyup', e => { const k = this.held.get(e.code); if (k) { this.held.delete(e.code); this.push(0, k); e.preventDefault(); } });
    addEventListener('blur', () => this.release());
    document.addEventListener('visibilitychange', () => { if (document.hidden) this.release(); });
    const locked = () => document.pointerLockElement === canvas;
    canvas.addEventListener('mousedown', e => {
      canvas.focus(); sound.start(); if (!game) return; e.preventDefault();
      if (!locked()) { try { canvas.requestPointerLock()?.catch?.(() => {}); } catch { /* not offered */ } return; }
      this.buttons = e.buttons & 7; this.mouseNew = true;
    });
    addEventListener('mouseup', e => { if (locked()) { this.buttons = e.buttons & 7; this.mouseNew = true; } });
    addEventListener('mousemove', e => { if (locked()) { this.mx += e.movementX; this.my += e.movementY; this.mouseNew = true; } });
    canvas.addEventListener('wheel', e => { if (!game) return; e.preventDefault(); const t = performance.now(); if (t - (this.wheel ?? 0) < 90) return; this.wheel = t; this.press(e.deltaY > 0 ? 1 : 2); }, { passive: false });
    canvas.addEventListener('contextmenu', e => e.preventDefault());
    // the browser keeps the Esc that releases the mouse for itself, so the menu opens here
    document.addEventListener('pointerlockchange', () => { if (!locked()) { this.release(); if (game && !game.menu && document.hasFocus()) this.press(27); } });
  },
};

// ---- the running game
let game = null;
class Game {
  constructor(gpu, name, id) { Object.assign(this, { gpu, name, id, rounds: 12, inflight: 0, frames: 0, tic: 0, menu: 0, phase: -1, idle: true, hold: false, stopped: false, lastStep: -1, settings: {} }); }
  static CHAIN = [...ENGINE.chains.ROUND, ...ENGINE.chains.DRAW];
  // runs until the shaders wait for the host
  async settle(chain, label) {
    for (let i = 0; ; i++) {
      const [s] = await this.gpu.run(chain, 4, [[C.GSCAL, 1024]]); this.check(s);
      if (s[C.G_PC - C.GSCAL] === C.P_WAIT) return s;
      if (s[C.G_LOADREQ - C.GSCAL]) await this.service(s);
      if (i > 2000) throw new Error('the shaders don\'t come to an end; state ' + s[C.G_PC - C.GSCAL]);
      if (label) progress(label);
    }
  }
  check(s) {
    if (this.gpu.error) throw new Error(this.gpu.error);
    const e = s[C.G_ERR - C.GSCAL]; if (e) throw new Error(`The game stopped with error ${e} (${s[C.G_ERRARG - C.GSCAL]}) at tic ${s[C.G_GAMETIC - C.GSCAL]}.`);
  }
  async begin(set) {
    for (let i = 0; i < 6; i++) { const d = await saves.get(`${this.id}/${i}`); if (d) this.slot(i, d); }
    const keep = stored('settings', {});
    for (const k in SETTINGS) { this.settings[k] = Number.isInteger(keep[k]) ? keep[k] : SETTINGS[k]; this.gpu.write(C[k], this.settings[k]); }
    const base = { G_VSIZENEW: 1, G_SNDCHANS: 8, G_FDTIC: -1, G_DUMPTIC: -1, G_TICLIMIT: 2147483647, G_BUDGET: 2500, G_DRAWON: 1, G_AUDIO: 1, G_FREE: 0, G_PC: C.P_INIT };
    for (const [k, v] of Object.entries({ ...base, ...set })) { if (!(k in C)) throw new Error('no constant ' + k); this.gpu.write(C[k], v); }
    await this.settle([...ENGINE.chains.INIT, ...ENGINE.chains.ROUND], 'Starting the game');
  }
  slot(i, d) { const v = new Int32Array(8); v[0] = 1; new Uint8Array(v.buffer).set(d.subarray(0, 24), 4); this.gpu.write(C.SLOTD + i * 8, v); }
  options() { this.gpu.write(C.G_OPTWASD, $('wasd').checked | 0); this.gpu.write(C.G_ALWAYSRUN, $('run').checked | 0); }
  // saved games: the shader makes and reads the bytes, the page only keeps them
  async service(s) {
    const v = n => s[C[n] - C.GSCAL];
    if (v('G_SAVED')) {
      const i = v('G_SAVED') - 1, n = v('G_SAVELEN'), [d] = await this.gpu.run([], 0, [[C.SAVEB, (n + 3) >> 2]]);
      const b = new Uint8Array(d.buffer, d.byteOffset, n).slice(); await saves.put(`${this.id}/${i}`, b); if (i < 6) this.slot(i, b); this.gpu.write(C.G_SAVED, 0);
    }
    if (v('G_LOADREQ') && !v('G_LOADED')) { const d = await saves.get(`${this.id}/${v('G_LOADREQ') - 1}`); if (d && d.length >= 50) this.gpu.write(C.SAVEB, new Int32Array(padded(d).buffer)); this.gpu.write(C.G_LOADED, d && d.length >= 50 ? 1 : 2); }
  }
  frame(now) {
    if (this.stopped || this.hold || this.gpu.dead || this.inflight >= 2) return;
    const step = Math.floor(now * 35 / 1000); if (this.idle && step === this.lastStep && !this.resized) return;
    this.lastStep = step; this.resized = false; this.inflight++;
    input.flush(this.gpu); this.gpu.write(C.G_NOW, Math.floor(now)); this.gpu.write(C.G_GO, 1);
    this.gpu.run(Game.CHAIN, this.rounds, [[C.GSCAL, 1024], [C.AUQ, C.AUMAX * 315]], true).then(async ([s, au]) => {
      this.inflight--; this.check(s); const v = n => s[C[n] - C.GSCAL];
      this.idle = v('G_PC') === C.P_WAIT; this.rounds = this.idle ? Math.max(10, this.rounds - 0.05) : Math.min(24, this.rounds + 2);
      this.frames = v('G_FRAMES'); this.tic = v('G_GAMETIC'); this.menu = v('G_MENUON'); this.phase = v('G_PHASE'); this.state = s;
      sound.play(v('G_AUSEQ'), au); this.remember(v);
      if (v('G_SAVED') || (v('G_LOADREQ') && !v('G_LOADED'))) { if (!this.hold) { this.hold = true; while (this.inflight) await new Promise(r => setTimeout(r, 1)); const [t] = await this.gpu.run([], 0, [[C.GSCAL, 1024]]); await this.service(t); this.hold = false; this.idle = false; } }
      if ((v('G_QUIT') || v('G_DONE')) && !this.stopped) { this.stopped = true; document.exitPointerLock?.(); box(v('G_QUIT') ? 'Goodbye' : 'The demo is over', 'Saved games are kept in this browser.', [['Play again', () => { const u = new URL(location.href); u.searchParams.delete('demo'); location.href = u; }]]); }
    }).catch(e => { this.stopped = true; fail(e); });
  }
  remember(v) { let ch = false; for (const k in SETTINGS) { const x = v(k); if (x !== this.settings[k]) { this.settings[k] = x; ch = true; } } if (ch) store('settings', this.settings); }
}

function fail(e) {
  console.error(e);
  if (e instanceof Stop) box(e.need ? 'Choose a game file' : 'The game can\'t start', [e.message]);
  else box('Something went wrong', [String(e.message ?? e)]);
}
function layout() {
  const r = $('stage').getBoundingClientRect(), h = Math.max(1, Math.min(r.height, r.width * 3 / 4)), w = h * 4 / 3, d = devicePixelRatio || 1;
  canvas.style.width = w + 'px'; canvas.style.height = h + 'px'; 
  if (canvasMode === '2d') { canvas.style.imageRendering = 'pixelated'; if (canvas.width !== 320) { canvas.width = 320; canvas.height = 200; } } else { canvas.width = Math.round(w * d); canvas.height = Math.round(h * d); }
  if (game) game.resized = true;
}

// ?hash=<tics>: plays as the command line does with -statehash, without pictures, and lists the lines (for comparing with the native program)
async function hashes(gpu, g, set, tics) {
  await g.begin({ ...set, G_FREE: 1, G_HASHON: 1, G_DRAWON: 0, G_AUDIO: 0, G_TICLIMIT: tics });
  const hex = (x, n = 8) => (x >>> 0).toString(16).padStart(n, '0'), out = []; gpu.write(C.G_GO, 1);
  for (;;) {
    const [s, q] = await gpu.run(ENGINE.chains.ROUND, 12, [[C.GSCAL, 1024], [C.OUTQ, C.OUTMAX * 12]]), v = n => s[C[n] - C.GSCAL];
    for (let i = 0; i < v('G_OUTN'); i++) { const l = q.subarray(i * 12, i * 12 + 12); out.push(`${l[0]} E${l[1]}M${l[2]} ${l[3]} R=${hex(l[4], 2)} P=${hex(l[5])} M=${hex(l[6])} S=${hex(l[7])} L=${hex(l[8])} T=${hex(l[9])} ALL=${hex(l[10])}`); }
    if (v('G_OUTN')) gpu.write(C.G_OUTN, 0);
    g.check(s); g.tic = v('G_GAMETIC'); progress(`Tic ${g.tic}`);
    if (v('G_PC') === C.P_WAIT) { if (v('G_DONE') || g.tic >= tics) break; gpu.write(C.G_GO, 1); }
  }
  window.hashLines = out; box('State hashes', [`${out.length} tics; the last one:`, out.at(-1) ?? '', 'All lines are in the variable hashLines.']);
}

async function play(name, data) {
  if (game) { game.stopped = true; game.gpu.dev.destroy(); game = null; }
  const magic = String.fromCharCode(...data.subarray(0, 4)); if (magic !== 'IWAD' && magic !== 'PWAD') throw new Stop(`${name} isn't a WAD file.`);
  const { set, wad } = await startValues(name, data);
  progress('Looking for the GPU');
  const gpu = await Gpu.open(wad), g = new Game(gpu, name, `${name.toLowerCase()}:${data.length}`);
  window.doom = g;
  if (opts.has('hash')) return hashes(gpu, g, set, parseInt(opts.get('hash')) || 2147483647);
  g.options(); await g.begin(set);
  game = g; box(''); layout(); canvas.focus(); $('info').textContent = `${name} · ${gpu.name || 'WebGPU'}`;
  const t0 = performance.now() - 1000, loop = () => { if (g.stopped) return; requestAnimationFrame(loop); g.frame(performance.now() - t0); };
  requestAnimationFrame(loop);
}

async function main() {
  input.bind(); layout(); new ResizeObserver(layout).observe($('stage'));
  for (const k of ['wasd', 'run', 'novert']) { const b = $(k); b.checked = opts.has(k) ? opts.get(k) !== '0' : stored(k, false); b.onchange = () => { store(k, b.checked); game?.options(); canvas.focus(); }; }
  $('full').onclick = () => { if (document.fullscreenElement) document.exitFullscreen(); else document.documentElement.requestFullscreen().then(() => { navigator.keyboard?.lock?.().catch(() => {}); canvas.focus(); }).catch(() => {}); };
  addEventListener('beforeunload', e => { if (game && !game.stopped && game.phase === 0 && document.pointerLockElement) e.preventDefault(); });
  let chosen = false;
  $('file').onchange = async e => { const f = e.target.files[0]; if (!f) return; chosen = true; e.target.value = ''; sound.start(); try { progress('Reading ' + f.name); await play(f.name, new Uint8Array(await f.arrayBuffer())); } catch (x) { fail(x); } };
  await saves.open();
  if (!navigator.gpu) { try { await Gpu.open(new Uint8Array(4)); } catch (e) { return fail(e); } }
  const url = opts.get('iwad') || 'freedoom2.wad';
  try {
    const d = await download(url, 'the game file').catch(e => { e.need = true; e.message += '\nChoose a WAD file from your computer with the button below, for example freedoom1.wad or freedoom2.wad from the Freedoom project.'; throw e; });
    if (!chosen) await play(decodeURIComponent(new URL(url, location.href).pathname.split('/').pop()), d);
  } catch (e) { if (!chosen) fail(e); }
}
main();
