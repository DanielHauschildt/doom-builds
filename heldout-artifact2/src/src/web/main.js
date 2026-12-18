// Hellforge web glue: loads files, passes input in, puts pictures on the canvas. All game logic is in engine.wasm.
(function () {
  'use strict';
  const canvas = document.getElementById('screen');
  const msg = document.getElementById('msg');
  const ctx = canvas.getContext('2d');
  const image = ctx.createImageData(320, 200);
  let ex = null, mem = null, stopped = false, unlocked = false;

  function show(text) { msg.textContent = text; msg.style.display = text ? 'block' : 'none'; }
  function cstr(p) { const u = new Uint8Array(mem.buffer); let s = ''; while (u[p]) s += String.fromCharCode(u[p++]); return s; }
  function text(p, n) { let s = ''; const u = new Uint8Array(mem.buffer, p, n); for (let i = 0; i < n; i++) s += String.fromCharCode(u[i]); return s; }

  // ---- files (settings, saved games): localStorage, falling back to memory ----
  const memFiles = new Map();
  function storeGet(name) {
    try { const v = window.localStorage.getItem('hellforge:' + name); if (v !== null) return v; } catch (e) { /* sandboxed */ }
    return memFiles.has(name) ? memFiles.get(name) : null;
  }
  function storeSet(name, value) {
    memFiles.set(name, value);
    try { window.localStorage.setItem('hellforge:' + name, value); } catch (e) { /* sandboxed */ }
  }
  function toB64(bytes) { let s = ''; for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000)); return btoa(s); }
  function fromB64(str) { const s = atob(str); const b = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) b[i] = s.charCodeAt(i); return b; }

  const env = {
    log: (p, n) => console.log('[engine]', text(p, n)),
    fatal: (p, n) => { const t = text(p, n); stopped = true; show('Error: ' + t); throw new Error(t); },
    file_read: (namep, dst, max) => {
      const v = storeGet(cstr(namep)); if (v === null) return -1;
      let b; try { b = fromB64(v); } catch (e) { return -1; }
      const n = Math.min(b.length, max); new Uint8Array(mem.buffer, dst, n).set(b.subarray(0, n)); return n;
    },
    file_write: (namep, src, len) => { storeSet(cstr(namep), toB64(new Uint8Array(mem.buffer, src, len))); return 1; },
  };

  // ---- picture ----
  function layout() {
    const W = window.innerWidth, H = window.innerHeight;
    let w = Math.min(W, H * 4 / 3), h = w * 3 / 4;   // 320x200 shown at 4:3: each row 1.2x tall
    canvas.style.width = w + 'px'; canvas.style.height = h + 'px';
    canvas.style.left = ((W - w) / 2) + 'px'; canvas.style.top = ((H - h) / 2) + 'px';
  }
  window.addEventListener('resize', layout); layout();
  function blit() {
    image.data.set(new Uint8Array(mem.buffer, ex.rgba(), 320 * 200 * 4));
    ctx.putImageData(image, 0, 0);
  }

  // ---- input ----
  const post = (t, a, b, c) => { if (ex && !stopped) ex.post_event(t, a | 0, b | 0, c | 0); };
  const named = { ArrowRight: 0xae, ArrowLeft: 0xac, ArrowUp: 0xad, ArrowDown: 0xaf, Escape: 27, Enter: 13, Tab: 9,
    Backspace: 127, Pause: 0xff, Control: 0x9d, Shift: 0xb6, Alt: 0xb8, AltGraph: 0xb8, F11: 0xd7, F12: 0xd8, ' ': 32 };
  function keyCode(e) {
    if (named[e.key] !== undefined) return named[e.key];
    const f = /^F([1-9]|10)$/.exec(e.key); if (f) return 0xbb + (+f[1]) - 1;
    if (e.key && e.key.length === 1) { const c = e.key.toLowerCase().charCodeAt(0); if (c > 32 && c < 127) return c; }
    if (/^Digit[0-9]$/.test(e.code)) return e.code.charCodeAt(5);
    if (/^Key[A-Z]$/.test(e.code)) return e.code.charCodeAt(3) + 32;
    return 0;
  }
  function unlock() { if (!unlocked) { unlocked = true; if (window.HFAudio) window.HFAudio.unlock(); } }
  const held = new Set();
  window.addEventListener('keydown', e => {
    unlock(); const k = keyCode(e); if (!k) return;
    e.preventDefault(); held.add(k); post(0, k);
  });
  window.addEventListener('keyup', e => { const k = keyCode(e); if (!k) return; e.preventDefault(); held.delete(k); post(1, k); });
  window.addEventListener('blur', () => { held.forEach(k => post(1, k)); held.clear(); });

  // mouse: optional, with pointer lock (click on the picture)
  let mdx = 0, mdy = 0, mbuttons = 0, mouseDirty = false;
  canvas.addEventListener('mousedown', e => {
    unlock();
    if (document.pointerLockElement !== canvas) { try { canvas.requestPointerLock(); } catch (err) { /* not allowed */ } return; }
    mbuttons |= [1, 4, 2][e.button] || 0; mouseDirty = true;
  });
  window.addEventListener('mouseup', e => { if (document.pointerLockElement === canvas) { mbuttons &= ~([1, 4, 2][e.button] || 0); mouseDirty = true; } });
  window.addEventListener('mousemove', e => { if (document.pointerLockElement === canvas) { mdx += e.movementX; mdy += e.movementY; mouseDirty = true; } });
  canvas.addEventListener('contextmenu', e => e.preventDefault());

  // touch controls
  const touchUI = document.getElementById('touch');
  const isTouch = ('ontouchstart' in window) || (navigator.maxTouchPoints > 0);
  if (isTouch) touchUI.classList.add('on');
  function button(id, key) {
    const el = document.getElementById(id); const ids = new Set();
    el.addEventListener('pointerdown', e => { e.preventDefault(); unlock(); try { el.setPointerCapture(e.pointerId); } catch (err) {}
      if (!ids.size) post(0, key); ids.add(e.pointerId); el.classList.add('down'); });
    const up = e => { if (!ids.delete(e.pointerId)) return; if (!ids.size) { post(1, key); el.classList.remove('down'); } };
    el.addEventListener('pointerup', up); el.addEventListener('pointercancel', up);
  }
  button('b_fire', 0x9d); button('b_use', 32); button('b_weapon', 0x5d); button('b_menu', 27); button('b_enter', 13); button('b_y', 121);
  // virtual stick: sends arrow keys (turn / walk; also moves through menus). Far push = run.
  const stick = document.getElementById('stick'), knob = document.getElementById('knob');
  let stickId = null; const stickKeys = { 0xae: false, 0xac: false, 0xad: false, 0xaf: false, 0xb6: false };
  function setKey(k, on) { if (stickKeys[k] !== on) { stickKeys[k] = on; post(on ? 0 : 1, k); } }
  function stickMove(e) {
    const r = stick.getBoundingClientRect(); const R = r.width / 2;
    let x = (e.clientX - r.left - R) / R, y = (e.clientY - r.top - R) / R; const d = Math.hypot(x, y);
    if (d > 1) { x /= d; y /= d; }
    knob.style.left = (30 + x * 30) + '%'; knob.style.top = (30 + y * 30) + '%';
    setKey(0xae, x > 0.35); setKey(0xac, x < -0.35); setKey(0xad, y < -0.35); setKey(0xaf, y > 0.35); setKey(0xb6, d > 0.9);
  }
  function stickEnd(e) { if (e.pointerId !== stickId) return; stickId = null; knob.style.left = knob.style.top = '30%';
    for (const k of Object.keys(stickKeys)) setKey(+k, false); stick.classList.remove('down'); }
  stick.addEventListener('pointerdown', e => { e.preventDefault(); unlock(); if (stickId !== null) return; stickId = e.pointerId;
    try { stick.setPointerCapture(e.pointerId); } catch (err) {} stick.classList.add('down'); stickMove(e); });
  stick.addEventListener('pointermove', e => { if (e.pointerId === stickId) stickMove(e); });
  stick.addEventListener('pointerup', stickEnd); stick.addEventListener('pointercancel', stickEnd);
  document.addEventListener('touchstart', () => { unlock(); if (!touchUI.classList.contains('on')) touchUI.classList.add('on'); }, { passive: true });
  document.addEventListener('click', unlock);

  // ---- main loop ----
  function loop() {
    if (stopped) return;
    if (mouseDirty) { post(2, mbuttons, mdx * 4, -mdy * 4); mdx = mdy = 0; mouseDirty = false; }
    let r = 0;
    try { r = ex.frame(performance.now()); } catch (e) { stopped = true; if (!msg.textContent.startsWith('Error')) show('Error: ' + e.message); return; }
    if (r === 1) blit();
    if (window.HFAudio) { try { window.HFAudio.pump(); } catch (e) { console.warn(e); } }
    if (r === 2) { stopped = true; show('Thanks for playing.\nTap or press a key to start again.');
      const again = () => location.reload(); window.addEventListener('keydown', again); window.addEventListener('pointerdown', again); return; }
    requestAnimationFrame(loop);
  }

  async function fetchBytes(url, label) {
    const res = await fetch(url);
    if (!res.ok) throw new Error('cannot load ' + url + ' (' + res.status + ')');
    const total = +res.headers.get('content-length') || 0;
    if (!res.body || !res.body.getReader) return new Uint8Array(await res.arrayBuffer());
    const rd = res.body.getReader(); const parts = []; let got = 0;
    for (;;) {
      const { done, value } = await rd.read(); if (done) break;
      parts.push(value); got += value.length;
      show('Loading ' + label + (total ? ' ' + Math.min(100, Math.floor(got * 100 / total)) + '%' : '...'));
    }
    const out = new Uint8Array(got); let o = 0;
    for (const v of parts) { out.set(v, o); o += v.length; }
    return out;
  }

  async function main() {
    try {
      show('Loading engine...');
      const [wasmBytes, wad] = await Promise.all([fetchBytes('engine.wasm', 'engine'), fetchBytes('freedoom2.wad', 'game data')]);
      const mod = await WebAssembly.compile(wasmBytes);
      const extra = (window.HFAudio && window.HFAudio.env) || {};
      for (const imp of WebAssembly.Module.imports(mod)) {
        if (imp.kind !== 'function' || env[imp.name]) continue;
        env[imp.name] = extra[imp.name] || (() => 0);
      }
      const inst = await WebAssembly.instantiate(mod, { env });
      ex = inst.exports; mem = ex.memory;
      const p = ex.wad_buffer(wad.length);
      new Uint8Array(mem.buffer, p, wad.length).set(wad);
      let args = '';
      try { args = decodeURIComponent(location.search.slice(1).replace(/[+&]/g, ' ')); } catch (e) { args = ''; }
      const ab = ex.args_buffer(), u = new Uint8Array(mem.buffer);
      const n = Math.min(args.length, 255);
      for (let i = 0; i < n; i++) u[ab + i] = args.charCodeAt(i) & 255;
      u[ab + n] = 0;
      ex.start(wad.length);
      if (window.HFAudio) window.HFAudio.attach(ex);
      show('');
      canvas.focus();
      requestAnimationFrame(loop);
    } catch (e) {
      if (!stopped) show('Error: ' + (e && e.message || e));
      stopped = true;
    }
  }
  main();
})();
