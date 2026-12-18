// Records the title-loop attract demo: steers the player through level 1 by waypoints using the real game,
// then writes the recorded per-tic commands (made by the wasm's own recorder) as a data segment: wat/06_attract.wat.
// Must be re-run whenever game logic changes (the recording replays commands, not positions).
import fs from 'fs'; import path from 'path'; import { fileURLToPath } from 'url';
const here = path.dirname(fileURLToPath(import.meta.url));
const env = new Proxy({}, { get: (t, k) => k === 'store_read' ? () => -1 : () => {} });
const { instance } = await WebAssembly.instantiate(fs.readFileSync(path.join(here, '../../dist/game.wasm')), { env });
const ex = instance.exports; ex.init(); ex.dbg_start(1, 1);
// waypoints: [x, y, use?]
const W = [[4.5,3.5],[5.5,3.5,1],[8.5,3.5],[13.5,4.5],[19.5,4.5],[25.5,3.5],[26.4,3.5,1],[28.5,3.5],[29.5,3.8],[29.5,4.6,1],[29.5,6.5],
           [29.5,9.5],[29.5,11.5],[29.5,12.5]];
const MAXT = +(process.argv[2] || 1100);
let wi = 0, held = new Set(), stuck = 0, last = [0, 0];
const set = (code, on) => { if (on && !held.has(code)) { ex.key_event(1, code); held.add(code); } else if (!on && held.has(code)) { ex.key_event(0, code); held.delete(code); } };
for (let t = 0; t < MAXT; t++) {
  const x = ex.dbg_px(), y = ex.dbg_py(), a = ex.dbg_pa();
  let fwd = false, l = false, r = false, use = false;
  if (wi < W.length) {
    const [wx, wy, u] = W[wi];
    const want = Math.atan2(wy - y, wx - x); let d = want - a; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI;
    l = d < -0.08; r = d > 0.08; fwd = Math.abs(d) < 0.7;
    const dist = Math.hypot(wx - x, wy - y);
    if (u && dist < 0.8) { use = (t & 7) < 2; }
    if (dist < 0.3 || (u && dist < 0.6 && t % 40 === 0)) { wi++; stuck = 0; }
    if (Math.hypot(x - last[0], y - last[1]) < 0.002 && !globalThis.fighting) stuck++; else stuck = 0;
    if (stuck > 45) { use = true; if (stuck > 90) { wi++; stuck = 0; } }
  }
  // aim: if a live monster is near, face it and fire
  const dv = new DataView(ex.memory.buffer); let tgt = null, best = 7;
  for (let i = 0; i < 256; i++) { const b = 0x16A000 + i * 128, ty = dv.getInt32(b, true), st = dv.getInt32(b + 4, true);
    if (ty >= 10 && ty <= 13 && st >= 1 && st <= 3) { const ex_ = dv.getFloat64(b + 8, true), ey = dv.getFloat64(b + 16, true), d = Math.hypot(ex_ - x, ey - y); if (d < best && ex.dbg_los(ex_, ey)) { best = d; tgt = [ex_, ey]; } } }
  let fire = false;
  if (tgt) { let d = Math.atan2(tgt[1] - y, tgt[0] - x) - a; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI;
    l = d < -0.05; r = d > 0.05; fwd = false; fire = Math.abs(d) < 0.12; }
  globalThis.fighting = !!tgt;
  last = [x, y];
  set(1, fwd); set(3, l); set(4, r); set(8, use); set(7, fire);
  ex.tic();
  if (ex.dbg_health() <= 0) { console.log('died at', t); break; }
}
const n = ex.demo_length(), p = ex.demo_buffer(); const b = new Uint8Array(ex.memory.buffer, p, n * 4);
let s = ''; for (const v of [n & 255, (n >> 8) & 255, 0, 0, ...b]) s += '\\' + v.toString(16).padStart(2, '0');
fs.writeFileSync(path.join(here, '../wat/06_attract.wat'), `;; ===== 06_attract: the title-loop recording (${n} tics, 4 bytes per tic: buttons u16, weapon, turn). Made by tools/autopilot.mjs =====\n(data (i32.const 0xC000) "${s}")\n`);
console.log(`recorded ${n} tics, waypoint ${wi}/${W.length}, pos ${ex.dbg_px().toFixed(2)},${ex.dbg_py().toFixed(2)}, kills ${ex.dbg_kills()}, health ${ex.dbg_health()}`);
