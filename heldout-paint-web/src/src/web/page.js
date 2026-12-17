'use strict';
// The page: files, address options, keys and mouse, the clock of 35 tics per second, pictures, sound, saved games.
const $ = i => document.getElementById(i), panel = $('panel'); let canvas = $('view');
const opt = new URLSearchParams(location.search), num = (n, d) => { const v = parseInt(opt.get(n), 10); return Number.isNaN(v) ? d : v; };
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
let flat = opt.get('canvas') === '2d', host = null, ctx = null, wad = null, wadName = '', running = false, stuck = null;
let last = new Int32Array(1024), target = 0, asked = 0, t0 = 0, whole = 0, hashSeen = 0;
const lines = [];      // check lines, if the address has "hash"
const stat = window.paint = { lines, frames: 0, sound: 0, get audio() { return audio ? audio.state : 'none'; }, read: (a, n) => host.read(a, n).then(v => Array.from(v)), get times() { return host && host.times; }, get g() { return last; }, get target() { return target; }, get errors() { return host ? host.errors : []; }, stopped: '' };

function say(t, bad) { $('text').textContent = t; $('text').className = bad ? 'bad' : ''; panel.classList.remove('off'); }
function bar(f) { $('bar').style.display = f === null ? 'none' : ''; $('bar').firstElementChild.style.width = (f || 0) * 100 + '%'; }
function fail(e) { const t = (e && e.message) || String(e); running = false; stuck = t; stat.stopped = t; bar(null); say(t, true); console.error(e); }

// ---- files
function load(address) {   // by XMLHttpRequest, which also reads files next to a page opened from a disk
  return new Promise((ok, no) => {
    const x = new XMLHttpRequest(); x.open('GET', address); x.responseType = 'arraybuffer';
    x.onprogress = e => { if (e.lengthComputable) bar(e.loaded / e.total * 0.8); };
    x.onload = () => (x.status === 200 || (x.status === 0 && x.response && x.response.byteLength)) ? ok(new Uint8Array(x.response)) : no(new Error(address + ': ' + (x.status || 'not found')));
    x.onerror = () => no(new Error(address + ' could not be loaded')); x.send();
  });
}
const isWad = b => b.length > 12 && b[1] === 87 && b[2] === 65 && b[3] === 68;
$('pick').onclick = () => $('file').click();
$('file').onchange = async () => { const f = $('file').files[0]; if (!f) return; $('file').value = ''; try { await begin(new Uint8Array(await f.arrayBuffer()), f.name); } catch (e) { fail(e); } };

// ---- saved games: a copy of the level and the players out of the state buffer, kept in the browser
const PARTS = [[240, 700], [1024, L.UIB]];   // and from POOL to the end of the level
const KEEP = ['G_VIEW', 'G_BLOCKS', 'G_DETAIL', 'G_NODRAW', 'G_BOT', 'G_DRAWMODE', 'G_MSTEPS', 'G_AMAP0', 'G_GAMECLOCK', 'G_HASHON', 'G_RINGN', 'G_FUEL', 'G_RUN', 'G_SAVEREQ', 'G_QUIT', 'G_FATAL'];
function db(mode, f) {
  return new Promise((ok, no) => {
    const o = indexedDB.open('paint', 1); o.onupgradeneeded = () => o.result.createObjectStore('saves'); o.onerror = () => no(o.error);
    o.onsuccess = () => { const t = o.result.transaction('saves', mode), r = f(t.objectStore('saves')); t.oncomplete = () => { o.result.close(); ok(r.result); }; t.onerror = t.onabort = () => { o.result.close(); no(t.error); }; };
  });
}
// a saved game belongs to its game file and to the version of the state buffer
const stamp = () => { let h = wad.length | 0; for (let i = 0; i < wad.length; i += 4099) h = Math.imul(h, 31) + wad[i] | 0; for (const n of ['init', 'sima', 'simb', 'simc']) for (let i = 0; i < WGSL[n].length; i += 7) h = Math.imul(h, 31) + WGSL[n].charCodeAt(i) | 0; return hex(h, 8); };
let saveKey = '', busy = false;
async function packed(a, how) { const s = new Blob([a]).stream().pipeThrough(how); return new Uint8Array(await new Response(s).arrayBuffer()); }
async function names() {
  for (let s = 0; s < 6; s++) { let n = null; try { n = await db('readonly', o => o.get(saveKey + 'name' + s)); } catch (e) { return; } host.write(L.SAVD + s * 25, n ? new Int32Array(n) : new Int32Array(25)); }
}
async function save(slot) {
  const top = last[L.G_HEAPTOP], all = await host.read(0, Math.max(top, L.HEAP)), p = [...PARTS, [L.POOL, all.length]];
  const out = new Int32Array(p.reduce((n, q) => n + q[1] - q[0], 0)); let at = 0; for (const [a, b] of p) { out.set(all.subarray(a, b), at); at += b - a; }
  const z = await packed(out, new CompressionStream('gzip'));
  await db('readwrite', o => { o.put(Array.from(all.subarray(L.SAVD + slot * 25, L.SAVD + slot * 25 + 25)), saveKey + 'name' + slot); return o.put({ top: all.length, data: z }, saveKey + slot); });
  host.poke(L.U_SAVED, 1);
}
async function restore(slot) {
  const r = await db('readonly', o => o.get(saveKey + slot)); if (!r) return;
  const v = new Int32Array((await packed(r.data, new DecompressionStream('gzip'))).buffer); let at = 0;
  for (const k of KEEP) v[L[k] - 240] = last[L[k]];
  v[L.G_SAVEREQ - 240] = 0;
  for (const [a, b] of [...PARTS, [L.POOL, r.top]]) { host.write(a, v.subarray(at, at + b - a)); at += b - a; }
  host.poke(L.U_LOADED, 1);
}
async function disk() {   // the game waits for the host while one of the two requests is set
  if (busy || last[L.G_TICDONE] !== 0 || last[L.G_SP] < 2048) return; const s = last[L.G_SAVEREQ], l = last[L.U_LOADREQ]; if (!s && !l) return;
  busy = true; while (host.inflight) await new Promise(r => setTimeout(r, 1));
  try { if (s) { await save(s - 1); } else { await restore(l - 1); } } catch (e) { console.error(e); say('The browser could not ' + (s ? 'keep' : 'read') + ' the saved game: ' + e.message, true); }
  host.poke(s ? L.G_SAVEREQ : L.U_LOADREQ, 0); last[s ? L.G_SAVEREQ : L.U_LOADREQ] = 0; target = asked = last[L.G_GAMECLOCK]; busy = false;
}

// ---- keys and mouse: events go into a ring that the input shader reads
let head = 0, buttons = 0, mx = 0, my = 0;
const down = new Map();
const CODES = { ArrowRight: 0xae, ArrowLeft: 0xac, ArrowUp: 0xad, ArrowDown: 0xaf, Escape: 27, Enter: 13, NumpadEnter: 13, Tab: 9, Backspace: 0x7f, Pause: 0xff, ControlLeft: 0x9d, ControlRight: 0x9d, ShiftLeft: 0xb6, ShiftRight: 0xb6, AltLeft: 0xb8, AltRight: 0xb8, Space: 32, Minus: 45, Equal: 61, NumpadSubtract: 45, NumpadAdd: 61, F11: 0xd7, F12: 0xd8 };
for (let i = 1; i <= 10; i++) CODES['F' + i] = 0xba + i;
for (let i = 0; i < 10; i++) CODES['Digit' + i] = 48 + i;
function event(...e) { if (!host || !running) return; host.write(L.EVQ + (head & 63) * 4, new Int32Array([e[0], e[1] || 0, e[2] || 0, e[3] || 0])); host.poke(L.U_EVH, ++head); }
function code(e) { if (CODES[e.code]) return CODES[e.code]; if (e.key.length === 1) { const c = e.key.toLowerCase().charCodeAt(0); return c < 127 ? c : 0; } return 0; }
addEventListener('keydown', e => {
  if (e.metaKey || e.code === 'F12' || (!document.activeElement || document.activeElement !== canvas) && document.activeElement !== document.body) return;
  const c = code(e); if (!c || !running) return; e.preventDefault(); sound(); if (e.repeat) return;
  down.set(e.code, c); event(0, c); panel.classList.add('off');
});
addEventListener('keyup', e => { const c = down.get(e.code); if (c === undefined) return; down.delete(e.code); e.preventDefault(); if (![...down.values()].includes(c)) event(1, c); });
function letGo() { down.clear(); buttons = 0; mx = my = 0; event(4); }
addEventListener('blur', letGo); document.addEventListener('visibilitychange', () => { if (document.hidden) letGo(); });
const locked = () => document.pointerLockElement === canvas;
async function lock() { try { const p = canvas.requestPointerLock({ unadjustedMovement: true }); if (p) await p; } catch (e) { try { const p = canvas.requestPointerLock(); if (p) p.catch(() => {}); } catch (e2) { } } }
function attach(c) {
  c.addEventListener('mousedown', e => { e.preventDefault(); canvas.focus(); sound(); if (!running) return; panel.classList.add('off'); if (!locked() && !opt.has('nolock')) { lock(); return; } mouse(); buttons |= [1, 4, 2][e.button] || 0; event(2, buttons, 0, 0); });
  c.addEventListener('wheel', e => { e.preventDefault(); if (locked() || opt.has('nolock')) event(3, e.deltaY > 0 ? 1 : -1); }, { passive: false });
  c.addEventListener('contextmenu', e => e.preventDefault());
}
attach(canvas);
addEventListener('mouseup', e => { const b = [1, 4, 2][e.button] || 0; if (!(buttons & b)) return; mouse(); buttons &= ~b; event(2, buttons, 0, 0); });
addEventListener('mousemove', e => { if (!locked() && !opt.has('nolock')) return; mx += e.movementX; my -= e.movementY; });
// the browser keeps the Esc that frees the mouse for itself, so the menu opens here
let was = false; document.addEventListener('pointerlockchange', () => { if (was && !locked()) { letGo(); if (document.hasFocus() && last[L.G_MENU] === 0) { event(0, 27); event(1, 27); } } was = locked(); });
function mouse() {   // movement since the last tic, in units of the game's mouse
  if (mx === 0 && my === 0) return; const top = last[L.G_VIEW] >= 2 && last[L.G_PHASE] === 1 && !last[L.G_MENU];
  const k = top ? 640 / canvas.clientWidth : num('mouse', 2), a = Math.trunc(mx * k), b = Math.trunc(my * k * (top ? canvas.clientWidth / canvas.clientHeight * 400 / 640 : 0.5));
  mx -= a / k; my = 0; const walk = top || last[L.G_MENU] || $('walk').checked; if (a || (b && walk)) event(2, buttons, a, walk ? b : 0);
}
$('walk').checked = localStorage.getItem('paint-walk') !== 'no' && !opt.has('novert'); $('walk').onchange = () => { localStorage.setItem('paint-walk', $('walk').checked ? 'yes' : 'no'); canvas.focus(); };
$('full').onclick = async () => { try { await document.documentElement.requestFullscreen(); if (navigator.keyboard && navigator.keyboard.lock) await navigator.keyboard.lock(); } catch (e) { console.warn(e); } canvas.focus(); };

// ---- sound: each tic is mixed on the graphics card, 315 pairs of samples at 11025 Hz
let audio = null, next = 0, heard = 0;
function sound() { if (!audio) { try { audio = new AudioContext({ sampleRate: 11025, latencyHint: 'interactive' }); } catch (e) { return; } } if (audio.state === 'suspended') audio.resume(); }
function play(g, ring) {
  const n = g[L.U_PICNO]; if (n - heard > 8 || n < heard) heard = Math.max(0, n - 4);
  while (heard < n) {
    heard++; { const at = (heard & 63) * 315; for (let i = 0; i < 315; i += 5) if (ring[at + i]) { stat.sound++; break; } }
    if (!audio || audio.state !== 'running') continue; const now = audio.currentTime; if (next < now + 0.005) next = now + 0.05; if (next > now + 0.25) continue;
    const b = audio.createBuffer(2, 315, 11025), l = b.getChannelData(0), r = b.getChannelData(1), at = (heard & 63) * 315;
    for (let i = 0; i < 315; i++) { const w = ring[at + i]; l[i] = ((w << 16) >> 16) / 32768; r[i] = (w >> 16) / 32768; }
    const s = audio.createBufferSource(); s.buffer = b; s.connect(audio.destination); s.start(next); next += 315 / 11025;
  }
}

// ---- the clock
function taken(r) {   // what came back from a frame
  last = r.g; stat.frames++; if (r.pix) ctx.put(r.pix);
  if (opt.has('hash')) { for (let i = hashSeen; i < last[L.G_RINGN]; i++) { const q = r.ring.subarray((i % L.RINGN) * 16); if (q[1] !== 0) lines.push(checkLine(q)); } hashSeen = last[L.G_RINGN]; }
  play(last, r.audio);
  if (last[L.G_FATAL]) return fail(new Error('The game stopped: ' + (FATALS[last[L.G_FATAL]] || 'internal limit') + '.'));
  if (host.lost) return broken(new Error(host.lost));
  if (last[L.G_QUIT] && !stat.over) { stat.over = true; if (opt.has('hash')) { running = false; stat.stopped = 'over'; return; } toTitle(); }
  if (last[L.U_QUITLIVE]) { host.poke(L.U_QUITLIVE, 0); if (document.pointerLockElement) document.exitPointerLock(); toTitle(); say('You have left the game. Press a key or click to play again.'); }
}
function lostCanvas(e) {   // the first pictures failed: once more with a 2D canvas
  if (flat || stat.frames > 2 || !running) return fail(e); flat = true; running = false; console.warn('the WebGPU canvas failed; pictures now go by a 2D canvas');
  setTimeout(() => begin(wad, wadName).catch(fail), 100);
}
function toTitle() { host.poke(L.G_DEMOONCE, 0); host.poke(L.G_QUIT, 0); host.poke(L.U_TSTEP, 0); host.poke(L.G_TITLENEXT, 1); }
function tick(t) {
  if (!running) return; requestAnimationFrame(tick);
  if (busy || host.inflight >= 2) return;
  const now = Math.floor((t - t0) * 0.035); let due = now - whole; if (due > 8 || due < 0) due = due < 0 ? 0 : 4; const wait = last[L.G_LOADREQ] !== 0 || last[L.G_INIT] !== 4 || (target > last[L.G_GAMECLOCK] && last[L.G_PHASE] === 1 && last[L.G_CLOCK] === 0);
  if (due === 0 && !wait) return; whole = now;
  if (last[L.U_LOADREQ] || last[L.G_SAVEREQ]) { disk(); }
  const still = last[L.U_MELTING] !== 0; const done = last[L.G_GAMECLOCK]; mouse();
  // the number of tics is set anew each time, from what is known to be done and what is already on its way
  if (!still && !wait) target = Math.min(target + due, done + asked + 4); if (still) target = Math.max(target, done + asked);
  const run = clamp(target - done - asked, still ? 0 : 1, 8); if (!still && run > 0) host.poke(L.G_RUN, run); host.poke(L.G_MSTEPS, due); asked += run;
  host.frame(wait ? 40 : 3 + 3 * run, true, ctx).then(r => { asked -= run; taken(r); if (last[L.G_SAVEREQ] || last[L.U_LOADREQ]) disk(); }).catch(broken);
}
// when the WebGPU canvas doesn't work at the start (as with some software adapters), once more with a 2D canvas
function broken(e) {
  if (flat || stat.frames > 2 || !running) return fail(e);
  flat = true; running = false; console.warn('the WebGPU canvas failed; pictures now go by a 2D canvas'); host.inflight = 0; begin(wad, wadName).catch(fail);
}
// as fast as possible and without pictures, for checking recordings
async function fast() { while (running) { if (last[L.G_RUN] < 48) host.poke(L.G_RUN, 96); taken(await host.frame(48, false, null)); } }

// pictures by a 2D canvas, for browsers whose WebGPU canvas doesn't work
function canvas2d() {
  const c = document.createElement('canvas'); c.width = 640; c.height = 400; c.id = 'view'; c.tabIndex = 0; c.className = canvas.className; c.setAttribute('aria-label', 'The game');
  const x = c.getContext('2d'), img = x.createImageData(640, 400);
  canvas.replaceWith(c); canvas = c; attach(c);
  return { put(p) { img.data.set(p); x.putImageData(img, 0, 0); } };
}
async function begin(bytes, name) {
  if (!isWad(bytes)) throw new Error(name + ' is not a game file (WAD).');
  running = false; stuck = null; while (host && host.inflight && !host.lost) await new Promise(r => setTimeout(r, 5)); if (host) try { host.dev.destroy(); } catch (e) { }
  wad = bytes; wadName = name; let rec = null; const demo = opt.get('demo');
  if (demo) { rec = findLump(wad, demo); if (!rec) { const f = await load(demo); if (f.length < 13) throw new Error(demo + ' is too short for a recording.'); const at = (wad.length + 3) & ~3, w = new Uint8Array(at + f.length + 4).fill(0x80); w.set(wad); w.set(f, at); rec = [at, f.length]; wad = w; } }
  saveKey = stamp() + '-'; say('Building the shaders …'); bar(0.8);
  host = new Host(); await host.start(wad, f => bar(0.8 + f * 0.2)); if (stuck) return;
  const format = flat ? 'rgba8unorm' : navigator.gpu.getPreferredCanvasFormat();
  if (flat) { ctx = canvas2d(); } else ctx = canvas.getContext('webgpu'); if (!flat) ctx.configure({ device: host.dev, format, usage: GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT, alphaMode: 'opaque' });
  const test = opt.has('hash') && !opt.has('draw');
  const set = { G_FUEL: test ? 400000 : 20000, G_VIEW: clamp(num('view', 1), 0, 3), G_BLOCKS: clamp(num('screenblocks', 9), 3, 11), G_DETAIL: clamp(num('detail', 0), 0, 1), G_DRAWMODE: 2, G_HASHON: opt.has('hash') ? 1 : 0, U_LIVE: 1, U_BGRA: format === 'bgra8unorm' ? 1 : 0, G_NODRAW: test ? 1 : 0, G_NOMON: opt.has('nomonsters') ? 1 : 0, G_RESPOPT: opt.has('respawn') ? 1 : 0, G_FAST: opt.has('fast') ? 1 : 0, G_BOT: num('bot', 0) };
  if (rec) Object.assign(set, { G_DEMOPOS: rec[0], G_DE: rec[0] + rec[1], G_DEMOONCE: 1, G_ACTION: 5 });
  else if (opt.has('warp') || opt.has('skill')) {
    const d = (opt.get('warp') || '1').match(/\d/g) || ['1'], two = findLump(wad, 'MAP01');
    Object.assign(set, { G_NSKILL: clamp(num('skill', 3), 1, 5) - 1, G_NEPI: two ? 1 : d.length > 1 ? +d[0] : 1, G_NMAP: two ? clamp(+d.slice(0, 2).join(''), 1, 99) : +d[d.length > 1 ? 1 : 0], G_KEEPOPT: 1, G_ACTION: 2 });
  } else set.G_TITLENEXT = 1;
  for (const k in set) host.poke(L[k], set[k]); await names(); host.poke(L.G_SP, 2048);
  last = new Int32Array(1024); last[L.G_LOADREQ] = 1; target = 1; asked = 0; head = 0; heard = 0; whole = 0; hashSeen = 0; lines.length = 0; stat.over = false; stat.stopped = ''; t0 = performance.now(); bar(null);
  running = true; document.title = 'Paint – ' + name; $('pick').textContent = 'Choose another game file …';
  if (test) { say('Checking …'); fast().catch(fail); return; }
  say('Click the picture to play with the mouse. The game answers to keys as well.'); setTimeout(() => { if (running && !stuck) panel.classList.add('off'); }, 8000); canvas.focus(); requestAnimationFrame(tick);
}
(async () => {
  try { await Host.adapter(); } catch (e) { $('pick').disabled = true; return fail(e); }
  const a = opt.get('iwad') || 'freedoom2.wad'; say('Loading ' + a.split('/').pop() + ' …'); bar(0);
  let b; try { b = await load(a); } catch (e) { bar(null); say('The game file ' + a + ' was not found next to the page. Please choose an IWAD, for example freedoom1.wad or freedoom2.wad.', true); return; }
  try { await begin(b, a.split('/').pop()); } catch (e) { fail(e); }
})();
