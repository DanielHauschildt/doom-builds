#!/usr/bin/env node
// glue: a small Node host for the engine. Plays recordings without a clock and writes pictures.
//   node play.mjs -iwad <file> -timedemo <lump> [-shots 100,200 -shotdir <dir>] [-wasm build/engine.wasm]
//   node play.mjs -iwad <file> -warp 1 1 -skill 3 -tics 700 -keys keys.json -shots ... -shotdir ...
// keys.json: [[tic, type, d1, d2, d3], ...]: reports given before the command of that tic is made.
// Other words are passed to the engine as its command line.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const argv = process.argv.slice(2);
function opt(name, n = 1) {
  const i = argv.indexOf(name);
  if (i < 0 || i + n >= argv.length) return null;
  const v = argv.slice(i + 1, i + 1 + n);
  argv.splice(i, n + 1);
  return n === 1 ? v[0] : v;
}
const wasmPath = opt('-wasm') || path.join(here, 'build', 'engine.wasm');
const shotList = (opt('-shots') || '').split(',').filter(Boolean).map(Number);
const shotDir = opt('-shotdir') || '.';
const maxTics = Number(opt('-tics') || 0);
const keysFile = opt('-keys');
const traceArg = opt('-trace');
const secAt = new Set((opt('-sectors') || '').split(',').filter(Boolean).map(Number));
const thingsAt = new Set((opt('-things') || '').split(',').filter(Boolean).map(Number));
const quiet = argv.includes('-quiet') ? (argv.splice(argv.indexOf('-quiet'), 1), true) : false;
const iwadIdx = argv.indexOf('-iwad');
if (iwadIdx < 0) { console.error('play.mjs: -iwad <file> is needed'); process.exit(2); }
const iwadPath = argv[iwadIdx + 1];

const keys = keysFile ? JSON.parse(fs.readFileSync(keysFile, 'utf8')) : [];
const shots = new Set(shotList);
let mem, ex;
const dec = new TextDecoder('latin1');
const str = (p, n) => dec.decode(new Uint8Array(mem.buffer, p, n));
let timedemo = null, fatal = null;
const t0 = performance.now();
const env = {
  log: (p, n) => { if (!quiet) console.log(str(p, n)); },
  fatal: (p, n) => { fatal = str(p, n); },
  screenshot: () => {},
  timedemo: (tics, realtics) => { timedemo = { tics, realtics }; },
  write_demo: () => {},
  save_write: () => {},
  save_read: () => -1,
  config_write: () => {},
};
const mod = await WebAssembly.instantiate(fs.readFileSync(wasmPath), { env });
ex = mod.instance.exports;
mem = ex.memory;

const wad = fs.readFileSync(iwadPath);
const p = ex.wad_alloc(wad.length);
new Uint8Array(mem.buffer, p, wad.length).set(wad);
ex.wad_add(p, wad.length, 1, 0);
const words = ['play', ...argv];
const enc = new TextEncoder();
let ab = ex.args_buf(), len = 0;
for (const w of words) { const b = enc.encode(w); new Uint8Array(mem.buffer, ab + len, b.length).set(b); len += b.length; new Uint8Array(mem.buffer)[ab + len] = 0; len++; }

function guard(f) {
  try { return f(); } catch (e) {
    if (ex.quit_flag.value) return 'quit';
    if (ex.fatal_flag.value) return 'fatal';
    throw e;
  }
}
function writeShot(tic) {
  const rgba = new Uint8Array(mem.buffer, ex.rgba_ptr(), 320 * 200 * 4);
  const out = Buffer.alloc(320 * 200 * 3);
  for (let i = 0, j = 0; i < 320 * 200; i++) { out[j++] = rgba[i * 4]; out[j++] = rgba[i * 4 + 1]; out[j++] = rgba[i * 4 + 2]; }
  fs.mkdirSync(shotDir, { recursive: true });
  fs.writeFileSync(path.join(shotDir, `shot_${tic}.ppm`), Buffer.concat([Buffer.from(`P6\n320 200\n255\n`), out]));
}

let r = guard(() => ex.start(len));
let ki = 0;
let tics = 0;
while (r !== 'quit' && r !== 'fatal') {
  const g = ex.gametic.value;
  while (ki < keys.length && keys[ki][0] <= g) { const k = keys[ki++]; ex.post_event(k[1], k[2] | 0, k[3] | 0, k[4] | 0); }
  r = guard(() => ex.single_tic(performance.now()));
  if (r === 'quit' || r === 'fatal') break;
  tics++;
  const ng = ex.gametic.value;
  if (shots.has(ng)) writeShot(ng);
  if (traceArg) {
    const [a, b] = traceArg.split(',').map(Number);
    if (ng >= a && ng <= b) {
      const dv = new DataView(mem.buffer), P = 0x10000, mo = dv.getInt32(P, true);
      const f = (o) => mo ? dv.getInt32(mo + o, true) : 0;
      console.log(`t${ng} x${(f(12) / 65536).toFixed(3)} y${(f(16) / 65536).toFixed(3)} z${(f(20) / 65536).toFixed(2)} a${(f(32) >>> 0).toString(16)} mx${f(72)} my${f(76)} hp${dv.getInt32(P + 32, true)} r${ex.prndindex.value} cmd${[0, 1, 2, 3, 7].map((o) => dv.getInt8(P + 8 + o)).join(',')} st${ex.gamestate.value}`);
    }
  }
  if (secAt.has(ng)) {
    const dv = new DataView(mem.buffer), S = ex.sectors.value, n = ex.numsectors.value;
    const heard = [], closed = [];
    for (let i = 0; i < n; i++) {
      const a = S + i * 128;
      if (dv.getInt32(a + 32, true)) { heard.push(i); if (dv.getInt32(a + 4, true) <= dv.getInt32(a, true)) closed.push(i); }
    }
    console.log(`  t${ng} sectors ${n} heard ${heard.length} closed-but-heard ${closed.join(" ")} list ${heard.join(" ")}`);
  }
  if (thingsAt.has(ng)) {
    const dv = new DataView(mem.buffer), P = 0x10000, pmo = dv.getInt32(P, true);
    let th = dv.getInt32(0x11900 + 4, true);
    const px = dv.getInt32(pmo + 12, true), py = dv.getInt32(pmo + 16, true);
    while (th && th !== 0x11900) {
      if (dv.getInt32(th + 8, true) === 1) {
        const g = (o) => dv.getInt32(th + o, true);
        if (g(104) & (0x400000|0x20000) || th === pmo) console.log(`  t${ng} mo${th} type${g(88)} x${(g(12) / 65536).toFixed(1)} y${(g(16) / 65536).toFixed(1)} z${(g(20) / 65536).toFixed(1)} d${Math.round(Math.hypot(g(12) - px, g(16) - py) / 65536)} st${g(100)} tics${g(96)} hp${g(108)} tgt${g(120) === pmo ? 'P' : g(120)} react${g(124)} mc${g(116)} dir${g(112)} fl${(g(104) >>> 0).toString(16)}`);
      }
      th = dv.getInt32(th + 4, true);
    }
  }
  if (maxTics && tics >= maxTics) break;
  if (ex.demo_ended.value) break;
}
const secs = (performance.now() - t0) / 1000;
if (fatal) { console.log(`fatal: ${fatal}`); process.exit(1); }
if (timedemo) console.log(`timed ${timedemo.tics} gametics in ${timedemo.realtics} realtics (${secs.toFixed(2)} s)`);
else console.log(`ran ${tics} tics, gametic ${ex.gametic.value} (${secs.toFixed(2)} s)`);
