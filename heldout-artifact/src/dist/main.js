// Cinderdeep browser glue: loads game.wasm, feeds input, shows frames, plays the PCM the wasm made.
// No game logic here.
'use strict';
(() => {
  const W = 320, H = 200, TIC_MS = 1000 / 35, MAX_CATCHUP = 10;
  const canvas = document.getElementById('screen');
  const g2d = canvas.getContext('2d');
  const img = g2d.createImageData(W, H);
  const msg = document.getElementById('msg');
  const touchUI = document.getElementById('touch');
  const query = new URLSearchParams(location.search);
  let ex = null, mem = null;

  // ---------------- layout: 320x200 shown at 4:3, centered, as large as fits ----------------
  let view = { x: 0, y: 0, w: 320, h: 240 };
  function layout() {
    const vw = window.innerWidth, vh = window.innerHeight;
    const s = Math.min(vw / 320, vh / 240);
    const w = Math.floor(320 * s), h = Math.floor(240 * s);
    // portrait phones with touch controls: picture at the top, controls below it
    const top = touchUI.classList.contains('on') && vh - h > 200 ? Math.floor(Math.min((vh - h) / 2, 0.06 * vh)) : Math.floor((vh - h) / 2);
    view = { x: Math.floor((vw - w) / 2), y: top, w, h };
    Object.assign(canvas.style, { left: view.x + 'px', top: view.y + 'px', width: w + 'px', height: h + 'px' });
    layoutTouch(vw, vh);
  }
  window.addEventListener('resize', layout);
  window.addEventListener('orientationchange', () => setTimeout(layout, 100));
  if (window.visualViewport) window.visualViewport.addEventListener('resize', layout);

  // ---------------- audio ----------------
  const AC = window.AudioContext || window.webkitAudioContext;
  let actx = null, sfxBus = null, musGain = null;
  const sfxPcm = new Map(), musPcm = new Map(), sfxBuf = new Map(), musBuf = new Map();
  const voices = [];
  let musTrack = -1, musSrc = null, musVol = 0.6;
  function pcmCopy(ptr, frames) {
    const s = new Int16Array(mem.buffer, ptr, frames), f = new Float32Array(frames);
    for (let i = 0; i < frames; i++) f[i] = s[i] / 32768;
    return f;
  }
  function toBuffer(p) {
    const b = actx.createBuffer(1, p.data.length, p.rate);
    if (b.copyToChannel) b.copyToChannel(p.data, 0); else b.getChannelData(0).set(p.data);
    return b;
  }
  function unlockAudio() {
    if (!AC) return;
    try {
      if (!actx) {
        actx = new AC();
        sfxBus = actx.createGain(); sfxBus.gain.value = 0.9; sfxBus.connect(actx.destination);
        musGain = actx.createGain(); musGain.gain.value = musVol; musGain.connect(actx.destination);
        for (const [id, p] of sfxPcm) sfxBuf.set(id, toBuffer(p));
        for (const [id, p] of musPcm) musBuf.set(id, toBuffer(p));
        if (musTrack >= 0) startMusic();
      }
      if (actx.state !== 'running') actx.resume().catch(() => {});
    } catch (e) { console.warn('audio unavailable', e); }
  }
  function sndPlay(id, vol, pan) {
    if (!actx || actx.state !== 'running' || vol <= 0) return;
    const buf = sfxBuf.get(id); if (!buf) return;
    while (voices.length >= 16) { const v = voices.shift(); try { v.stop(); } catch (e) {} }
    const src = actx.createBufferSource(); src.buffer = buf;
    const g = actx.createGain(); g.gain.value = Math.min(1, vol);
    src.connect(g);
    if (actx.createStereoPanner) { const p = actx.createStereoPanner(); p.pan.value = Math.max(-1, Math.min(1, pan)); g.connect(p); p.connect(sfxBus); }
    else g.connect(sfxBus);
    src.onended = () => { const i = voices.indexOf(src); if (i >= 0) voices.splice(i, 1); };
    voices.push(src); src.start();
  }
  function stopMusic() { if (musSrc) { try { musSrc.stop(); } catch (e) {} musSrc = null; } }
  function startMusic() {
    stopMusic();
    if (!actx || musTrack < 0) return;
    const buf = musBuf.get(musTrack); if (!buf) return;
    musSrc = actx.createBufferSource(); musSrc.buffer = buf; musSrc.loop = true;
    musSrc.connect(musGain); musSrc.start();
  }
  function musicPlay(track, vol) {
    musVol = vol; if (musGain) musGain.gain.value = vol;
    if (track === musTrack && (musSrc || !actx)) return;
    musTrack = track;
    if (track < 0) stopMusic(); else startMusic();
  }
  document.addEventListener('visibilitychange', () => {
    if (!actx) return;
    if (document.hidden) actx.suspend().catch(() => {}); else actx.resume().catch(() => {});
  });

  // ---------------- settings store ----------------
  const memStore = new Map();
  const skey = (slot) => 'cinderdeep.slot' + slot;
  function storeWrite(slot, ptr, len) {
    const b = new Uint8Array(mem.buffer, ptr, len);
    let s = ''; for (let i = 0; i < len; i++) s += String.fromCharCode(b[i]);
    memStore.set(slot, s);
    try { window.localStorage.setItem(skey(slot), s); } catch (e) {}
  }
  function storeRead(slot, ptr, max) {
    let s = null;
    try { s = window.localStorage.getItem(skey(slot)); } catch (e) {}
    if (s == null) s = memStore.has(slot) ? memStore.get(slot) : null;
    if (s == null) return -1;
    const n = Math.min(max, s.length), b = new Uint8Array(mem.buffer, ptr, n);
    for (let i = 0; i < n; i++) b[i] = s.charCodeAt(i) & 255;
    return n;
  }

  // ---------------- input ----------------
  function key(down, code) { if (ex) ex.key_event(down ? 1 : 0, code); }
  function tap(code) { key(true, code); key(false, code); }
  // browser key (KeyboardEvent.code) -> game key codes
  const KEYS = {
    KeyW: [1], ArrowUp: [1, 29], KeyS: [2], ArrowDown: [2, 30], ArrowLeft: [3], ArrowRight: [4],
    KeyA: [5], KeyD: [6], Comma: [5], Period: [6],
    ControlLeft: [7], ControlRight: [7], Space: [7], KeyE: [8], KeyF: [8],
    ShiftLeft: [9], ShiftRight: [9], Escape: [10], Enter: [11], NumpadEnter: [11], Tab: [12], KeyM: [12], KeyP: [13], Pause: [13],
    Digit1: [21], Digit2: [22], Digit3: [23], Digit4: [24], BracketRight: [25], BracketLeft: [26],
    KeyY: [27], KeyN: [28],
  };
  const held = new Map(); // browser code -> game codes sent down
  function keyCodes(e) {
    // Y/N follow the printed letter (QWERTZ etc.), movement keys follow the physical position
    const k = (e.key || '').toLowerCase();
    if (k === 'y') return [27];
    if (k === 'n') return [28];
    if (e.code === 'KeyY' || e.code === 'KeyZ') return null;
    return KEYS[e.code] || null;
  }
  window.addEventListener('keydown', (e) => {
    unlockAudio();
    const codes = keyCodes(e); if (!codes) return;
    e.preventDefault();
    if (e.repeat || held.has(e.code)) return;
    held.set(e.code, codes);
    for (const c of codes) key(true, c);
  });
  window.addEventListener('keyup', (e) => {
    const codes = held.get(e.code);
    if (!codes) { if (keyCodes(e)) e.preventDefault(); return; }
    e.preventDefault(); held.delete(e.code);
    for (const c of codes) key(false, c);
  });
  function releaseAll() {
    for (const codes of held.values()) for (const c of codes) key(false, c);
    held.clear();
    releaseTouch();
  }
  window.addEventListener('blur', releaseAll);

  // mouse: pointer lock look when allowed; left button fires, right button uses, wheel switches weapons
  let mouseDx = 0, lockWorks = true;
  const locked = () => document.pointerLockElement === canvas;
  document.addEventListener('pointerlockerror', () => { lockWorks = false; });
  document.addEventListener('mousemove', (e) => { if (locked()) mouseDx += e.movementX || 0; });
  canvas.addEventListener('mousedown', (e) => {
    unlockAudio(); canvas.focus(); try { window.focus(); } catch (er) {}
    if (lastTouch && performance.now() - lastTouch < 800) return; // synthetic mouse after touch
    if (!locked() && lockWorks && canvas.requestPointerLock) {
      try { const r = canvas.requestPointerLock(); if (r && r.catch) r.catch(() => { lockWorks = false; }); } catch (er) { lockWorks = false; }
      return; // the click that grabs the mouse does not fire
    }
    if (e.button === 0) { key(true, 7); mouseHeld.add(7); } else if (e.button === 2) { key(true, 8); mouseHeld.add(8); }
  });
  const mouseHeld = new Set();
  window.addEventListener('mouseup', (e) => {
    const c = e.button === 0 ? 7 : e.button === 2 ? 8 : 0;
    if (c && mouseHeld.has(c)) { mouseHeld.delete(c); key(false, c); }
  });
  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  let wheelAcc = 0, wheelT = 0;
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    wheelAcc += e.deltaY;
    const now = performance.now();
    if (Math.abs(wheelAcc) > 30 && now - wheelT > 120) { tap(wheelAcc > 0 ? 25 : 26); wheelAcc = 0; wheelT = now; }
  }, { passive: false });

  // ---------------- touch controls ----------------
  // left half: floating joystick (up/down = forward/back and menu up/down, left/right = strafe, full push = run)
  // right half: drag to turn, tap = OK/enter, vertical swipe = menu up/down; buttons FIRE, USE, WPN, MENU, OK, MAP
  let lastTouch = 0;
  const stick = document.getElementById('stick'), knob = document.getElementById('knob');
  const ptrs = new Map(); // pointerId -> state
  const stickOn = new Set(); // game codes held by the stick
  function showTouch() { if (!touchUI.classList.contains('on')) { touchUI.classList.add('on'); layout(); } }
  function place(id, x, y, w, h) { Object.assign(document.getElementById(id).style, { left: x + 'px', top: y + 'px', width: w + 'px', height: h + 'px' }); }
  let stickHome = { x: 90, y: 300 };
  function layoutTouch(vw, vh) {
    const u = Math.max(44, Math.min(vw, vh) * 0.15); // button unit
    const bot = vh - 16, right = vw - 16;
    place('b-fire', right - u * 1.5, bot - u * 1.5, u * 1.5, u * 1.5);
    place('b-use', right - u * 2.7, bot - u * 1.05, u, u);
    place('b-next', right - u * 1.25, bot - u * 2.75, u, u);
    const sw = u * 1.1, sh = u * 0.55;
    place('b-menu', 12, 12, sw, sh);
    place('b-ok', 24 + sw, 12, sw, sh);
    place('b-map', vw - 12 - sw, 12, sw, sh);
    stickHome = { x: 24 + u * 1.3, y: bot - u * 1.3 };
    if (![...ptrs.values()].some((p) => p.kind === 'stick')) moveStick(stickHome.x, stickHome.y, 0, 0);
  }
  function moveStick(cx, cy, dx, dy) {
    stick.style.left = cx + 'px'; stick.style.top = cy + 'px';
    knob.style.transform = `translate(${dx}px, ${dy}px)`;
  }
  function setStick(codes) {
    for (const c of stickOn) if (!codes.has(c)) { stickOn.delete(c); key(false, c); }
    for (const c of codes) if (!stickOn.has(c)) { stickOn.add(c); key(true, c); }
  }
  function stickUpdate(p, x, y) {
    let dx = x - p.x0, dy = y - p.y0;
    const r = Math.hypot(dx, dy), R = 50;
    if (r > R) { dx *= R / r; dy *= R / r; }
    moveStick(p.x0, p.y0, dx, dy);
    const nx = dx / R, ny = dy / R, codes = new Set();
    if (ny < -0.35) { codes.add(1); codes.add(29); }
    if (ny > 0.35) { codes.add(2); codes.add(30); }
    if (nx < -0.45) codes.add(5);
    if (nx > 0.45) codes.add(6);
    if (r > R * 0.95 && Math.abs(ny) > 0.7) codes.add(9);
    setStick(codes);
  }
  function releaseTouch() {
    setStick(new Set());
    for (const p of ptrs.values()) if (p.kind === 'btn') { key(false, p.code); p.el.classList.remove('down'); }
    ptrs.clear(); moveStick(stickHome.x, stickHome.y, 0, 0);
  }
  touchUI.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'mouse') return;
    e.preventDefault(); lastTouch = performance.now(); unlockAudio();
    try { touchUI.setPointerCapture(e.pointerId); } catch (er) {}
    const el = e.target.closest && e.target.closest('.tb');
    if (el) {
      const code = +el.dataset.k; el.classList.add('down'); key(true, code);
      ptrs.set(e.pointerId, { kind: 'btn', code, el });
    } else if (e.clientX < window.innerWidth / 2 && ![...ptrs.values()].some((p) => p.kind === 'stick')) {
      ptrs.set(e.pointerId, { kind: 'stick', x0: e.clientX, y0: e.clientY });
      moveStick(e.clientX, e.clientY, 0, 0);
    } else {
      ptrs.set(e.pointerId, { kind: 'look', x: e.clientX, y0: e.clientY, x0: e.clientX, t0: performance.now(), swiped: false });
    }
  });
  touchUI.addEventListener('pointermove', (e) => {
    const p = ptrs.get(e.pointerId); if (!p) return;
    e.preventDefault();
    if (p.kind === 'stick') stickUpdate(p, e.clientX, e.clientY);
    else if (p.kind === 'look') {
      const sens = 640 / Math.max(320, view.w); // about 2 game units per screen pixel on a phone
      mouseDx += (e.clientX - p.x) * sens * 2; p.x = e.clientX;
      const dy = e.clientY - p.y0;
      if (!p.swiped && Math.abs(dy) > 40 && Math.abs(dy) > 2 * Math.abs(e.clientX - p.x0)) { p.swiped = true; tap(dy < 0 ? 29 : 30); }
    }
  });
  function pointerEnd(e) {
    const p = ptrs.get(e.pointerId); if (!p) return;
    ptrs.delete(e.pointerId);
    if (p.kind === 'btn') { key(false, p.code); p.el.classList.remove('down'); }
    else if (p.kind === 'stick') { setStick(new Set()); moveStick(stickHome.x, stickHome.y, 0, 0); }
    else if (p.kind === 'look' && !p.swiped && e.type === 'pointerup' &&
             performance.now() - p.t0 < 250 && Math.abs(e.clientX - p.x0) < 12 && Math.abs(e.clientY - p.y0) < 12) tap(11);
  }
  touchUI.addEventListener('pointerup', pointerEnd);
  touchUI.addEventListener('pointercancel', pointerEnd);
  touchUI.addEventListener('contextmenu', (e) => e.preventDefault());
  // the overlay only exists on touch devices; first touch anywhere turns it on
  window.addEventListener('touchstart', () => { lastTouch = performance.now(); showTouch(); unlockAudio(); }, { passive: true });
  window.addEventListener('pointerdown', (e) => { if (e.pointerType === 'touch' || e.pointerType === 'pen') showTouch(); });
  window.addEventListener('touchend', unlockAudio, { passive: true });
  if (query.get('touch') === '1' || (window.matchMedia && matchMedia('(pointer: coarse)').matches && !matchMedia('(pointer: fine)').matches)) showTouch();

  // ---------------- wasm ----------------
  const dec = new TextDecoder();
  const env = {
    log: (p, n) => console.log(dec.decode(new Uint8Array(mem.buffer, p, n))),
    snd_register: (id, p, frames, rate) => { const d = { data: pcmCopy(p, frames), rate }; sfxPcm.set(id, d); if (actx) sfxBuf.set(id, toBuffer(d)); },
    snd_play: (id, vol, pan) => sndPlay(id, vol, pan),
    music_register: (t, p, frames, rate) => { const d = { data: pcmCopy(p, frames), rate }; musPcm.set(t, d); if (actx) musBuf.set(t, toBuffer(d)); },
    music_play: (t, vol) => musicPlay(t, vol),
    music_volume: (v) => { musVol = v; if (musGain) musGain.gain.value = v; },
    store_write: storeWrite,
    store_read: storeRead,
  };
  async function load() {
    const res = await fetch('game.wasm');
    if (!res.ok) throw new Error('game.wasm: HTTP ' + res.status);
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, { env });
    ex = instance.exports; mem = ex.memory;
    ex.init();
  }
  let t0 = -1, done = 0;
  function frame(now) {
    if (t0 < 0) t0 = now;
    const due = Math.floor((now - t0) / TIC_MS);
    if (due - done > MAX_CATCHUP) done = due - MAX_CATCHUP; // too far behind: drop the rest
    if (done < due && mouseDx) { const d = Math.round(mouseDx); mouseDx -= d; if (d) ex.mouse_move(d); }
    while (done < due) { ex.tic(); done++; }
    const p = ex.render();
    img.data.set(new Uint8ClampedArray(mem.buffer, p, W * H * 4));
    g2d.putImageData(img, 0, 0);
    requestAnimationFrame(frame);
  }
  layout();
  load().then(() => { msg.remove(); canvas.focus(); requestAnimationFrame(frame); })
    .catch((e) => { msg.textContent = 'Could not start: ' + e.message; console.error(e); });
})();
