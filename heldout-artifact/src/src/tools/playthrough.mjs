// Bot playthrough: plans paths on the map grid (keys, then the exit shrine), opens doors, fights what it sees.
// node tools/playthrough.mjs [skill] [maxTicsPerLevel]
import fs from 'fs'; import path from 'path'; import { fileURLToPath } from 'url';
const here = path.dirname(fileURLToPath(import.meta.url));
const env = new Proxy({}, { get: (t, k) => k === 'store_read' ? () => -1 : () => {} });
const { instance } = await WebAssembly.instantiate(fs.readFileSync(path.join(here, '../../dist/game.wasm')), { env });
const ex = instance.exports; ex.init();
const skill = +(process.argv[2] ?? 1), MAXT = +(process.argv[3] ?? 9000);
const dv = () => new DataView(ex.memory.buffer);
const cell = (x, y) => 0x160000 + ((y & 63) * 64 + (x & 63)) * 8;
const kind = (x, y) => dv().getUint8(cell(x, y) + 1);
const held = new Set(); const set = (c, on) => { if (on && !held.has(c)) { ex.key_event(1, c); held.add(c); } else if (!on && held.has(c)) { ex.key_event(0, c); held.delete(c); } };
const keysMask = () => dv().getInt32(0, true) && 0; // placeholder
function ents() { const d = dv(), out = []; for (let i = 0; i < 256; i++) { const b = 0x16A000 + i * 128; const ty = d.getInt32(b, true); if (ty) out.push({ i, ty, st: d.getInt32(b + 4, true), x: d.getFloat64(b + 8, true), y: d.getFloat64(b + 16, true) }); } return out; }
function bfs(sx, sy, goalFn, keys) { return bfs2(sx, sy, goalFn, keys, true) || bfs2(sx, sy, goalFn, keys, false); }
function bfs2(sx, sy, goalFn, keys, noLava) {
  const prev = new Map(), q = [[sx, sy]]; prev.set(sx + ',' + sy, null);
  while (q.length) { const [x, y] = q.shift(); if (goalFn(x, y)) { const p = []; let k = x + ',' + y; while (k) { const [a, b] = k.split(',').map(Number); p.unshift([a, b]); k = prev.get(k); } return p; }
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const nx = x + dx, ny = y + dy, k = nx + ',' + ny; if (prev.has(k) || nx < 0 || ny < 0 || nx >= 32 || ny >= 22) continue;
      const kd = kind(nx, ny); if (kd === 6 && goalFn(nx, ny)) { prev.set(k, x + ',' + y); q.unshift([nx, ny]); continue; }
      if (kd === 1 || kd === 6 || kd === 7) continue; if (noLava && (dv().getUint8(cell(nx, ny) + 5) & 1)) continue; if (kd >= 3 && kd <= 5 && !(keys & (1 << (kd - 3)))) continue;
      if (ents().some(e => (e.ty >= 61 && e.ty <= 63 || e.ty === 66) && Math.floor(e.x) === nx && Math.floor(e.y) === ny)) continue;
      prev.set(k, x + ',' + y); q.push([nx, ny]); } }
  return null;
}
let total = 0;
import zlib from 'zlib';
function png(file){const W=320,H=200,p=ex.render(),rgba=new Uint8Array(ex.memory.buffer,p,W*H*4);const raw=Buffer.alloc((W*3+1)*H);
for(let y=0;y<H;y++)for(let x=0;x<W;x++){const s=(y*W+x)*4,d=y*(W*3+1)+1+x*3;raw[d]=rgba[s];raw[d+1]=rgba[s+1];raw[d+2]=rgba[s+2];}
const crc=b=>{let c,r=~0;for(const v of b){c=(r^v)&255;for(let k=0;k<8;k++)c=c&1?(c>>>1)^0xEDB88320:c>>>1;r=(r>>>8)^c;}return(~r)>>>0};
const ch=(t,d)=>{const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const td=Buffer.concat([Buffer.from(t),d]);const c=Buffer.alloc(4);c.writeUInt32BE(crc(td));return Buffer.concat([l,td,c])};
const ih=Buffer.alloc(13);ih.writeUInt32BE(W);ih.writeUInt32BE(H,4);ih[8]=8;ih[9]=2;
fs.writeFileSync(file,Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),ch('IHDR',ih),ch('IDAT',zlib.deflateSync(raw)),ch('IEND',Buffer.alloc(0))]));}
const SNAP = process.env.SNAP ? process.env.SNAP.split(':').map(Number) : null; // level:from:to:every
ex.dbg_start(1, skill);
for (let L = 1; L <= 4; L++) {
  let t = 0, keys = 0, stuck = 0, last = [0, 0], deaths = 0;
  while (t < MAXT) {
    const lv = ex.dbg_level(); if (Math.floor(lv / 100) !== L || ex.dbg_state() !== 2) break;
    const x = ex.dbg_px(), y = ex.dbg_py(), a = ex.dbg_pa();
    if (ex.dbg_health() <= 0) { deaths++; if (deaths < 6) console.log("  dead", ex.dbg_dead(), "state", ex.dbg_state(), "died at", x.toFixed(1), y.toFixed(1), "tic", t, "keys", keys); for (const c of [...held]) set(c, false); for (let i = 0; i < 60; i++) ex.tic(); set(8, true); ex.tic(); set(8, false); ex.tic(); t += 62; continue; }
    keys = ex.dbg_keys();
    const es = ents();
    // goal: nearest key item reachable, else exit shrine (kind 6)
    const keyItems = es.filter(e => (e.ty >= 45 && e.ty <= 47) || e.ty === 49 || e.ty === 50);
    let p = null;
    for (const k of keyItems) { const pp = bfs(Math.floor(x), Math.floor(y), (cx, cy) => cx === Math.floor(k.x) && cy === Math.floor(k.y), keys); if (pp && (!p || pp.length < p.length)) p = pp; }
    // supplies: health when hurt, ammo when close
    const hp = ex.dbg_health();
    for (const e of es) { const want = ((e.ty === 40 || e.ty === 41) && hp < 60) || (e.ty >= 42 && e.ty <= 44) || e.ty === 48;
      if (!want) continue; const pp = bfs(Math.floor(x), Math.floor(y), (cx, cy) => cx === Math.floor(e.x) && cy === Math.floor(e.y), keys);
      const lim = (e.ty === 40 || e.ty === 41) ? 30 : 12;
      if (pp && pp.length < lim && (!p || pp.length + 4 < p.length)) p = pp; }
    if (!p) p = bfs(Math.floor(x), Math.floor(y), (cx, cy) => kind(cx, cy) === 6, keys);
    let fwd = false, l = false, r = false, use = false, fire = false;
    if (p) {
      const tgtCell = p.length > 2 ? p[2] : p[p.length - 1], nxt = p.length > 1 ? p[1] : p[0];
      const kd = kind(nxt[0], nxt[1]);
      const aim = (kd >= 2) ? nxt : tgtCell;
      const want = Math.atan2(aim[1] + 0.5 - y, aim[0] + 0.5 - x); let d = want - a; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI;
      l = d < -0.1; r = d > 0.1; fwd = Math.abs(d) < 0.5;
      if (kd >= 2 && Math.hypot(nxt[0] + 0.5 - x, nxt[1] + 0.5 - y) < 1.4) use = (t & 15) < 2;
    }
    let best = 16, tg = null;
    for (const e of es) if (e.ty >= 10 && e.ty <= 13 && e.st >= 0 && e.st <= 3) { const d = Math.hypot(e.x - x, e.y - y); if (d < best && !(e.ty === 11 && d > 7) && ex.dbg_los(e.x, e.y)) { best = d; tg = e; } }
    if (tg) { let d = Math.atan2(tg.y - y, tg.x - x) - a; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI; l = d < -0.04; r = d > 0.04; fire = Math.abs(d) < 0.1; fwd = false; }
    if (Math.hypot(x - last[0], y - last[1]) < 0.003 && !tg) stuck++; else stuck = 0; last = [x, y];
    if (stuck > 40 || tg) { const s1 = ((t >> 5) & 1); const sa = a + (s1 ? Math.PI / 2 : -Math.PI / 2);
      const lx = Math.floor(x + Math.cos(sa) * 0.7), ly = Math.floor(y + Math.sin(sa) * 0.7), lava = dv().getUint8(cell(lx, ly) + 5) & 1;
      set(5, s1 === 0 && !lava); set(6, s1 === 1 && !lava); } else { set(5, false); set(6, false); }
    set(1, fwd); set(3, l); set(4, r); set(8, use); set(7, fire); set(9, !tg);
    // weapon: prefer cannon at close range, lance vs warden
    if (tg && t % 6 === 0) { ex.key_event(1, tg.ty === 13 ? 24 : best < 3 ? 23 : 22); }
    ex.tic(); t++;
    if (SNAP && L === SNAP[0] && t >= SNAP[1] && t <= SNAP[2] && t % SNAP[3] === 0) png(`/tmp/g/pt_${L}_${t}.png`);
  }
  const ok = ex.dbg_state() === 3; if (!ok) console.log("  end pos", ex.dbg_px().toFixed(1), ex.dbg_py().toFixed(1), "keys", ex.dbg_keys());
  console.log(`level ${L}: ${ok ? 'COMPLETED' : 'NOT completed'} in ${t} tics (${(t / 35).toFixed(0)} s), health ${ex.dbg_health()}, kills ${ex.dbg_kills()}, deaths ${deaths}`);
  if (!ok) break;
  for (const c of [...held]) set(c, false);
  for (let i = 0; i < 100; i++) ex.tic();
  ex.key_event(1, 11); ex.tic(); ex.key_event(0, 11); ex.tic(); ex.key_event(1, 11); ex.tic(); ex.key_event(0, 11); ex.tic();
}
console.log('final state', ex.dbg_state());
