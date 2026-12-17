"use strict";
// The page around the engine: files, address options, keyboard and mouse, picture, sound output, saved games.
const $ = id => document.getElementById(id), opt = new URLSearchParams(location.search), cv = $('screen'), PV = k => LAYOUT['PV_' + k];
const say = (t, show = true) => { $('msg').textContent = t; $('box').hidden = !show; };
const SOUND = 256; // bytes of the status before the sound in what is read back
// The finished picture comes back with the status and is shown on an ordinary canvas: the sharp 5 x 6 enlargement makes 4:3.
const small = new OffscreenCanvas(320, 200), sc = small.getContext('2d'), img = sc.createImageData(320, 200), big = cv.getContext('2d', { alpha: false }); big.imageSmoothingEnabled = false;
const show = rgba => { if (!rgba[0]) return; new Uint32Array(img.data.buffer).set(rgba); sc.putImageData(img, 0, 0); big.drawImage(small, 0, 0, 1600, 1200); };
let E = null, run = null; // engine, running game

// ---- files ----
function load(url) {
  return new Promise((ok, no) => {
    const x = new XMLHttpRequest(); x.open('GET', url); x.responseType = 'arraybuffer';
    x.onprogress = e => say(`Loading ${url} … ${e.lengthComputable ? Math.round(e.loaded * 100 / e.total) + ' %' : (e.loaded >> 20) + ' MB'}`);
    x.onload = () => (x.status === 200 || x.status === 0) && x.response && x.response.byteLength ? ok(new Uint8Array(x.response)) : no(new Error(`${url}: not found`)); x.onerror = () => no(new Error(`${url} can't be loaded.`)); x.send();
  });
}
function dir(w) { // names of the lumps
  const v = new DataView(w.buffer, w.byteOffset, w.byteLength), id = String.fromCharCode(...w.subarray(0, 4)), r = new Set();
  if (id !== 'IWAD' && id !== 'PWAD') throw new Error('This is not a DOOM game file (WAD).');
  const n = v.getInt32(4, true), p = v.getInt32(8, true); if (n < 0 || p < 0 || p + n * 16 > w.length) throw new Error('This game file is damaged.');
  for (let i = 0; i < n; i++) { let s = ''; for (let k = 0; k < 8; k++) { const c = w[p + i * 16 + 8 + k]; if (!c) break; s += String.fromCharCode(c); } r.add(s.toUpperCase()); }
  return r;
}
// ---- saved games: IndexedDB, or only the memory where that isn't allowed ----
const store = {
  mem: new Map(), db: null,
  async open() { try { this.db = await new Promise((a, b) => { const r = indexedDB.open('doom-wgsl', 1); r.onupgradeneeded = () => r.result.createObjectStore('saves'); r.onsuccess = () => a(r.result); r.onerror = () => b(r.error); }); } catch (e) { console.warn('Saved games last only as long as this page: ' + e); } },
  act(mode, f) { return new Promise((a, b) => { const t = this.db.transaction('saves', mode), r = f(t.objectStore('saves')); t.oncomplete = () => a(r.result); t.onabort = t.onerror = () => b(t.error); }); },
  async put(k, v) { this.mem.set(k, v); if (this.db) await this.act('readwrite', s => s.put(v, k)).catch(e => console.warn('Saving failed: ' + e)); },
  async get(k) { if (this.mem.has(k)) return this.mem.get(k); const v = this.db ? await this.act('readonly', s => s.get(k)) : null; if (v) this.mem.set(k, v); return v; },
};
// ---- keys ----
const KEYS = { Enter: 13, NumpadEnter: 13, Escape: 27, Backspace: 127, Tab: 9, Space: 32, ArrowUp: 0xad, ArrowDown: 0xaf, ArrowLeft: 0xac, ArrowRight: 0xae, ControlLeft: 0x9d, ControlRight: 0x9d, ShiftLeft: 0xb6, ShiftRight: 0xb6, AltLeft: 0xb8, AltRight: 0xb8, F11: 0xd7, F12: 0xd8, Pause: 0xff,
  Minus: 45, Equal: 61, NumpadSubtract: 45, NumpadAdd: 61, Comma: 44, Period: 46, Slash: 47, Semicolon: 59, Quote: 39, BracketLeft: 91, BracketRight: 93, Backslash: 92, Backquote: 96, Numpad8: 0xad, Numpad2: 0xaf, Numpad4: 0xac, Numpad6: 0xae };
for (let i = 0; i < 10; i++) { KEYS['Digit' + i] = 48 + i; KEYS['F' + (i + 1)] = 0xbb + i; }
const keyof = e => KEYS[e.code] ?? (/^[a-z]$/i.test(e.key) ? e.key.toLowerCase().charCodeAt(0) : /^Key[A-Z]$/.test(e.code) ? e.code.charCodeAt(3) + 32 : 0);

class Run {
  constructor(e, wad, names, name) {
    this.e = e; this.p = new Int32Array(LAYOUT.P / 4); const p = this.p, set = (k, v) => { p[PV(k)] = v; };
    this.set = set; this.ev = []; this.evdone = 0; this.seq = 0; this.inflight = 0; this.down = new Map(); this.btn = 0; this.mx = 0; this.my = 0; this.hashes = []; this.pool = []; this.status = null; this.ack = 0; this.maxtics = Infinity;
    const base = name.split(/[?#]/)[0].split(/[\\/]/).pop().toLowerCase(), num = (k, d) => opt.has(k) && opt.get(k) !== '' && !isNaN(+opt.get(k)) ? Math.trunc(+opt.get(k)) : d;
    const game = /^(doom2f?|freedoom2|freedm|plutonia|tnt)\.wad$/.test(base) ? 2 : /^(doom1?|freedoom1)\.wad$/.test(base) ? 1 : 0, commercial = game === 2 || (game === 0 && names.has('MAP01'));
    this.savekey = (base || 'game') + ':' + wad.length; set('WADNAME', game); set('WADLEN', wad.length); set('STEPS', 2000000); set('OUTCAP', 250); set('DUMPTIC', -1);
    set('BLOCKS', Math.min(11, Math.max(3, num('screenblocks', 9)))); set('DETAIL', num('detail', 0) & 1); set('SFXVOL', 8); set('TURBO', opt.has('turbo') ? Math.min(400, Math.max(10, num('turbo', 200))) : 100); set('TIMELIMIT', num('timer', 0));
    let gf = 0; ['nomonsters', 'respawn', 'fast', 'deathmatch', 'altdeath', 'solo-net', 'nocheats'].forEach((k, i) => { if (opt.has(k)) gf |= 1 << i; }); set('GAMEFLAGS', gf);
    set('SAVEOFF', e.wadlen); set('EPI', 1); set('MAP', 1); set('SKILL', Math.min(4, Math.max(0, num('skill', 3) - 1)));
    this.hash = opt.has('hash'); this.fast = this.hash && opt.get('hash') !== 'draw';
    let flags = this.hash ? 1 : 0; if (this.fast) flags |= 2;
    if (opt.get('demo')) {
      const d = opt.get('demo'); flags |= 16; set('START', 2);
      const nm = d.toUpperCase(); if (!names.has(nm)) throw new Error(`The recording ${d} isn't in this game file.`);
      const b = new Uint8Array(8); for (let i = 0; i < Math.min(8, nm.length); i++) b[i] = nm.charCodeAt(i); const v = new DataView(b.buffer); set('NAME0', v.getInt32(0, true)); set('NAME1', v.getInt32(4, true));
    } else if (opt.has('warp') || opt.has('skill')) {
      set('START', 1); const w = (opt.get('warp') || '').match(/\d+/g) || [];
      if (w.length) { if (commercial) set('MAP', +w[w.length - 1]); else { const s = w.length > 1 ? w : [...w[0]]; set('EPI', +s[0]); set('MAP', +(s[1] || 1)); } }
    }
    this.playing = !this.fast; set('FLAGS', flags); this.demoend = opt.get('demo');
  }
  async start() {
    const e = this.e, p = this.p; this.saves = []; let have = 0; const b = new Uint8Array(p.buffer, LAYOUT.Psav, 144);
    for (let i = 0; i < 6; i++) { const d = await store.get(`${this.savekey}:${i}`); if (d) { have |= 1 << i; b.set(d.subarray(0, 24), i * 24); } } this.set('SAVEHAVE', have);
    e.params(p); e.run(['init', 'init', 'init', 'texcols']);
    this.t0 = performance.now(); this.tic = 0; this.frame = this.frame.bind(this);
    this.fast ? this.dofast() : requestAnimationFrame(this.frame);
  }
  staging() { return this.pool.pop() || this.e.dev.createBuffer({ size: SOUND + 315 * 8 * 4 + 256000, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }); }
  report(k, a, b = 0, c = 0) { if (this.ev.length < 1000) this.ev.push([k, a, b, c]); }
  async frame(now) {
    if (this.over) return; requestAnimationFrame(this.frame);
    if (this.inflight >= 3) return;
    const at = Math.floor((now - this.t0) * 35 / 1000), n = at - this.tic; if (n < 1 && this.seq) return;
    this.tic = at; this.batch(Math.min(Math.max(n, 1), 8));
  }
  async batch(tics) {
    const e = this.e, p = this.p, O = LAYOUT.OFR * 4;
    if (this.mx || this.my || this.btnsent !== this.btn) { this.report(2, this.btn, Math.round(this.mx * 4), opt.has('novert') ? 0 : Math.round(-this.my * 4)); this.mx = this.my = 0; this.btnsent = this.btn; }
    const ev = this.ev.slice(0, 256); p.fill(0, 64, 64 + 1024); ev.forEach((v, i) => p.set(v, 64 + i * 4));
    this.set('NEV', ev.length); this.set('EVFIRST', this.evdone); this.set('SEQ', ++this.seq); this.set('TICS', tics); this.set('CLOCK', tics); this.set('SAVEACK', this.ack); e.params(p);
    const enc = e.dev.createCommandEncoder(), busy = !this.status || (this.status[7] >= 500 && this.status[7] < 505), s = this.staging();
    e.record(enc, TICSND, tics + (busy ? 8 : 0)); e.record(enc, PICTURE); 
    enc.copyBufferToBuffer(e.o, 0, s, 0, SOUND); enc.copyBufferToBuffer(e.o, O, s, SOUND, 315 * 8 * 4); enc.copyBufferToBuffer(e.r, LAYOUT.R_rgba, s, SOUND + 315 * 8 * 4, 256000); e.dev.queue.submit([enc.finish()]); this.inflight++;
    try { await s.mapAsync(GPUMapMode.READ); } catch (x) { this.stop('The connection to the graphics device was lost.' + (e.lost ? '\n' + e.lost : '')); return; }
    const r = new Uint32Array(s.getMappedRange().slice(0)); s.unmap(); this.pool.push(s); this.inflight--; if (this.over) return;
    show(r.subarray(64 + 2520)); this.done(r.subarray(0, 64), r.subarray(64));
  }
  done(o, sound) {
    this.status = o; const d = o[15] - this.evdone; if (d > 0) { this.ev.splice(0, d); this.evdone = o[15]; }
    if (o[2]) { this.stop(`The game stopped with error ${o[2]} (${o[3] | 0}) at tic ${o[4]}.`); return; }
    if (o[11] === o[6] && o[10] && this.played !== o[11]) { this.played = o[11]; speaker.play(sound, o[10]); }
    if (o[12] !== this.ack && !this.storing) this.keep(o); if (o[8] && !this.fetching) this.fetch(o[8] - 1); if (!o[8] && this.fetching === 2) { this.set('SAVESEQ', 0); this.fetching = 0; }
    if (this.hash && !this.fast && this.playing) this.readhash(o);
    if (o[1]) this.stop(this.demoend ? 'The recording is over.' : 'The game is over.');
  }
  async keep(o) { // a saved game is ready
    this.storing = true; const n = o[13], slot = o[14], b = new Uint8Array((await this.e.read(this.e.o, LAYOUT.SAVEAT, (n + 3) >> 2)).buffer, 0, n);
    await store.put(`${this.savekey}:${slot}`, b); this.p[PV('SAVEHAVE')] |= 1 << slot; new Uint8Array(this.p.buffer, LAYOUT.Psav + slot * 24, 24).set(b.subarray(0, 24)); this.ack = o[12]; this.storing = false;
  }
  async fetch(slot) { // the game waits for a saved game
    this.fetching = 1; const d = await store.get(`${this.savekey}:${slot}`); if (!d) { this.stop('This saved game is missing.'); return; }
    const b = new Uint8Array((d.length + 3) & ~3); b.set(d); this.e.dev.queue.writeBuffer(this.e.w, this.e.wadlen, b); this.set('SAVELEN', d.length); this.set('SAVESEQ', slot + 1); this.fetching = 1.5; const at = this.seq;
    const wait = () => { if (this.status && this.status[6] > at) this.fetching = 2; else if (!this.over) setTimeout(wait, 50); }; wait();
  }
  lines(o, r) { for (let i = 0; i < o[0]; i++) { const c = r.subarray(i * 12, i * 12 + 12), h = v => v.toString(16).padStart(8, '0'); this.hashes.push(`${c[0]} E${c[1]}M${c[2]} ${c[3]} R=${c[4].toString(16).padStart(2, '0')} P=${h(c[5])} M=${h(c[6])} S=${h(c[7])} L=${h(c[8])} T=${h(c[9])} ALL=${h(c[10])}`); } }
  async dofast() { // for checks: the state hashes of a recording without pictures
    const t0 = performance.now(), max = +(opt.get('maxtics') || 1e9), e = this.e; let n = 0;
    for (;;) {
      const t = Math.min(100, max - n); if (t <= 0) break; this.set('SEQ', ++this.seq); this.set('TICS', t); n += t; e.params(this.p); let o;
      do { e.run(TIC, t + 8); o = await e.read(e.o, 0, 64); if (o[2]) { this.stop(`Error ${o[2]} (${o[3] | 0}) at tic ${o[4]}`); return; } } while (!o[1] && (o[6] !== this.seq || (o[5] | 0) > 0));
      this.lines(o, await e.read(e.o, LAYOUT.OHDR, 12 * Math.max(1, o[0]))); say(`${this.hashes.length} tics checked`); if (o[1]) break;
    }
    const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([this.hashes.join('\n') + '\n'])); a.download = 'hashes.txt'; a.textContent = 'Save the state hashes';
    say(`${this.hashes.length} tics in ${((performance.now() - t0) / 1000).toFixed(1)} s. `); $('msg').append(a); this.finished = true;
  }
  stop(t) { if (this.over) return; this.over = true; document.exitPointerLock?.(); speaker.stop(); say(t); $('again').hidden = false; $('again').focus(); }
  key(e, down) {
    const k = keyof(e); if (!k || e.metaKey) return;
    if (down) { if (e.code === 'Escape') this.esc = performance.now(); if (!e.repeat || $('box').hidden === false || k === 127) this.report(0, k); this.down.set(e.code, k); }
    else { this.report(1, this.down.get(e.code) ?? k); this.down.delete(e.code); }
    e.preventDefault();
  }
  release() { for (const k of this.down.values()) this.report(1, k); this.down.clear(); this.btn = 0; }
}
// ---- sound: the engine mixes, this only plays one piece after the other ----
const speaker = {
  ctx: null, next: 0,
  wake() { if (!this.ctx) try { this.ctx = new AudioContext({ sampleRate: 11025, latencyHint: 'interactive' }); } catch { try { this.ctx = new AudioContext(); } catch { return; } } if (this.ctx.state === 'suspended') this.ctx.resume(); },
  play(w, n) {
    const c = this.ctx; if (!c || c.state !== 'running') return;
    const b = c.createBuffer(2, n, 11025), l = b.getChannelData(0), r = b.getChannelData(1); for (let i = 0; i < n; i++) { l[i] = (w[i] << 16 >> 16) / 32768; r[i] = (w[i] >> 16) / 32768; }
    const now = c.currentTime; if (this.next < now + 0.005 || this.next > now + 0.4) this.next = now + 0.06;
    const s = c.createBufferSource(); s.buffer = b; s.connect(c.destination); s.start(Math.round(this.next * c.sampleRate) / c.sampleRate); this.next += n / 11025; this.count = (this.count || 0) + 1;
  },
  stop() { this.ctx?.suspend(); },
};
// ---- start ----
async function begin(wad, name) {
  try {
    const names = dir(wad); if (run) run.over = true; $('again').hidden = true;
    if (E) E.dev.destroy(); E = null;
    const e = await Engine.create(wad, t => say(t + '\nThe first start can take a minute, later ones are quicker.')); E = e;
    last = [wad, name]; run = new Run(e, wad, names, name); await run.start(); if (!run.fast) { say('', false); cv.focus(); }
  } catch (x) { console.error(x); say(x.message || String(x)); }
}
let last = null;
const choose = f => f && f.arrayBuffer().then(b => begin(new Uint8Array(b), f.name));
$('file').onchange = e => { speaker.wake(); choose(e.target.files[0]); e.target.value = ''; };
$('again').onclick = () => { speaker.wake(); begin(...last); };
const full = async () => { try { await document.documentElement.requestFullscreen(); await navigator.keyboard?.lock?.(); } catch { /* not allowed here */ } };
$('full').onclick = full;
addEventListener('dragover', e => e.preventDefault()); addEventListener('drop', e => { e.preventDefault(); choose(e.dataTransfer.files[0]); });
const playing = () => run && !run.over && run.playing && $('box').hidden;
addEventListener('keydown', e => { speaker.wake(); if (playing()) run.key(e, true); }); addEventListener('keyup', e => { if (playing()) run.key(e, false); });
cv.addEventListener('mousedown', e => {
  speaker.wake(); if (!playing()) return; cv.focus(); e.preventDefault();
  if (document.pointerLockElement !== cv) { try { cv.requestPointerLock()?.catch?.(() => {}); } catch { /* too early after the last time */ } return; }
  run.btn |= [1, 4, 2][e.button] || 0;
});
addEventListener('mouseup', e => { if (run) run.btn &= ~([1, 4, 2][e.button] || 0); });
addEventListener('mousemove', e => { if (playing() && document.pointerLockElement === cv) { run.mx += e.movementX; run.my += e.movementY; } });
cv.addEventListener('contextmenu', e => e.preventDefault()); cv.addEventListener('dblclick', e => e.preventDefault());
document.addEventListener('pointerlockchange', () => { // Esc frees the mouse and the browser keeps that key for itself, so the menu is opened here
  if (document.pointerLockElement || !playing()) return; run.btn = 0;
  setTimeout(() => { if (playing() && document.hasFocus() && !(performance.now() - run.esc < 200)) { run.report(0, 27); run.report(1, 27); } }, 60);
});
addEventListener('blur', () => run?.release());
addEventListener('beforeunload', e => { if (playing() && !run.demoend && run.status && !opt.has('hash') && !opt.has('test')) e.preventDefault(); });
(async () => {
  await store.open();
  if (!navigator.gpu) { say(window.isSecureContext ? 'This browser has no WebGPU, which this game needs.\nPlease use a current version of Chrome, Edge, Safari or Firefox.' : 'WebGPU is only available on pages with a secure address.\nPlease open this page with https:// or from localhost.'); $('buttons').hidden = true; return; }
  const name = opt.get('iwad') || 'freedoom2.wad';
  try { await begin(await load(name), name); } catch (x) { say(`${x.message}\nPlease choose a game file, for example freedoom2.wad.`); }
})();
