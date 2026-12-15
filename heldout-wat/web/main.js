// Browser host for doom.wasm: passes bytes, key codes and time; all game logic is in the wasm module.
'use strict';
const $ = id => document.getElementById(id);
const canvas = $('screen'), ctx = canvas.getContext('2d'), image = ctx.createImageData(320, 200), px = new Uint32Array(image.data.buffer);
let X = null, audio = null, audioTime = 0, mouseX = 0, mouseY = 0, buttons = 0;
const bytes = (p, n) => new Uint8Array(X.memory.buffer, p, n);

// KeyboardEvent.code -> key codes of the engine
const KEYS = { ArrowRight: 0xae, ArrowLeft: 0xac, ArrowUp: 0xad, ArrowDown: 0xaf, Escape: 27, Enter: 13, NumpadEnter: 13, Tab: 9, Space: 32, Backspace: 127,
  ShiftLeft: 182, ShiftRight: 182, ControlLeft: 157, ControlRight: 157, AltLeft: 184, AltRight: 184, Pause: 255, Minus: 45, Equal: 61, Comma: 44, Period: 46, F11: 215 };
for (let i = 1; i <= 10; i++) KEYS['F' + i] = 186 + i;
// many keyboards have no Pause key, so Shift+P sends it too
const keyOf = e => e.code === 'KeyP' && e.shiftKey ? 255 : KEYS[e.code] || (e.key.length === 1 && e.key.charCodeAt(0) < 128 ? e.key.toLowerCase().charCodeAt(0) : 0);
const key = down => e => {
  if (!X) return;
  const k = keyOf(e); if (!k) return;
  e.preventDefault(); if (down && e.repeat) return;
  startAudio();
  guard(() => X.key(down, k));
};
addEventListener('keydown', key(1)); addEventListener('keyup', key(0));
addEventListener('mousemove', e => { if (document.pointerLockElement === canvas) { mouseX += e.movementX; mouseY -= e.movementY; } });
const mb = down => e => { if (document.pointerLockElement === canvas) { const b = [1, 4, 2][e.button] || 0; buttons = down ? buttons | b : buttons & ~b; } };
addEventListener('mousedown', mb(true)); addEventListener('mouseup', mb(false));
canvas.addEventListener('click', () => { startAudio(); if (X && document.pointerLockElement !== canvas) canvas.requestPointerLock(); });

function startAudio() { if (!audio) audio = new AudioContext(); if (audio.state === 'suspended') audio.resume(); }
function sound() {
  const n = 315, b = new Int16Array(X.memory.buffer, X.mix(n), n * 2);
  if (!audio || audio.state !== 'running') return;
  const buf = audio.createBuffer(2, n, 11025), l = buf.getChannelData(0), r = buf.getChannelData(1);
  for (let i = 0; i < n; i++) { l[i] = b[2 * i] / 32768; r[i] = b[2 * i + 1] / 32768; }
  const now = audio.currentTime; if (audioTime < now || audioTime > now + 0.3) audioTime = now + 0.06;
  const s = audio.createBufferSource(); s.buffer = buf; s.connect(audio.destination); s.start(audioTime); audioTime += n / 11025;
}
function blit() {
  const pal = bytes(X.framepal(), 768), scr = bytes(X.screen.value, 64000), p32 = new Uint32Array(256);
  for (let i = 0; i < 256; i++) p32[i] = 0xff000000 | pal[3 * i + 2] << 16 | pal[3 * i + 1] << 8 | pal[3 * i];
  for (let i = 0; i < 64000; i++) px[i] = p32[scr[i]];
  ctx.putImageData(image, 0, 0);
}
function guard(f) { try { f(); } catch (e) { X = null; $('status').textContent = 'Stopped: ' + e.message; throw e; } }

let last = 0, melting = 0;
function frame(t) {
  if (!X) return;
  requestAnimationFrame(frame);
  if (t - last > 250) last = t - 250;
  let drawn = false;
  guard(() => {
    while (t - last >= 1000 / 35) {
      last += 1000 / 35; drawn = true;
      if (melting) { melting = X.melt(); sound(); continue; }        // the game stands still during a screen melt
      X.mouse(buttons, mouseX, mouseY); mouseX = mouseY = 0;
      if (X.tic()) X.starttitle();
      X.display(); melting = X.melt(); sound();
    }
    if (drawn) blit();
  });
}

async function start(name, wad) {
  $('status').textContent = 'Loading…';
  const env = {
    error(p, n, a) { throw new Error('I_Error ' + String.fromCharCode(...bytes(p, n)).replace(/\0+$/, '') + ' ' + a); },
    log() {},
  };
  const mod = await WebAssembly.compile(await (await fetch('../doom.wasm')).arrayBuffer());
  X = (await WebAssembly.instantiate(mod, { env })).exports;
  guard(() => {
    const put = b => { const p = X.alloc(b.length); bytes(p, b.length).set(b); return p; };
    const nm = put(new TextEncoder().encode(name + '\0'.repeat(17)));
    X.add_file(put(wad), wad.length, nm);
    X.opt_livewipe.value = 1;
    X.init(nm); X.starttitle();
  });
  $('status').textContent = name; canvas.focus(); last = performance.now(); requestAnimationFrame(frame);
}
$('wad').addEventListener('change', async e => { const f = e.target.files[0]; if (f) start(f.name.toLowerCase(), new Uint8Array(await f.arrayBuffer())); });
const url = new URLSearchParams(location.search).get('iwad');
if (url) fetch(url).then(r => { if (!r.ok) throw Error(r.status); return r.arrayBuffer(); }).then(b => start(url.split('/').pop().toLowerCase(), new Uint8Array(b)))
  .catch(e => { $('status').textContent = 'Cannot load ' + url + ': ' + e.message; });
