// Headless demo runner: node tools/t_demo.mjs [engine args...]   e.g.  -playdemo DEMO1   (no args: title loop)
// env: TICS (max tics, default 100000), EVERY (progress line every n tics, default 1000), WAD, DRAW=1 to keep drawers on
import fs from 'fs';
const wasm = fs.readFileSync(new URL('../dist/engine.wasm', import.meta.url));
const wad = fs.readFileSync(process.env.WAD || '/home/doombuild107/spec/iwads/freedoom2.wad');
const maxTics = +(process.env.TICS || 100000), every = +(process.env.EVERY || 1000);
let mem;
const str = (p, n) => Buffer.from(mem.buffer, p, n).toString('latin1');
const cstr = (p) => { const u = new Uint8Array(mem.buffer); let e = p; while (u[e]) e++; return str(p, e - p); };
const files = new Map();
const env = {
  log: (p, n) => console.log('[log]', str(p, n)),
  fatal: (p, n) => { throw new Error('FATAL: ' + str(p, n)); },
  file_read: (name, dst, max) => { const f = files.get(cstr(name)); if (!f) return -1;
    const n = Math.min(f.length, max); new Uint8Array(mem.buffer, dst, n).set(f.subarray(0, n)); return n; },
  file_write: (name, src, len) => { files.set(cstr(name), Uint8Array.from(new Uint8Array(mem.buffer, src, len))); return 1; },
};
// sound module imports (if any) are satisfied with no-ops
const mod = await WebAssembly.compile(wasm);
for (const imp of WebAssembly.Module.imports(mod)) if (imp.kind === 'function' && !env[imp.name]) env[imp.name] = () => 0;
const instance = await WebAssembly.instantiate(mod, { env });
const ex = instance.exports; mem = ex.memory;
const p = ex.wad_buffer(wad.length);
new Uint8Array(mem.buffer, p, wad.length).set(wad);
const args = process.argv.slice(2).join(' ');
const ab = ex.args_buffer(); const u8 = new Uint8Array(mem.buffer);
for (let i = 0; i < args.length && i < 255; i++) u8[ab + i] = args.charCodeAt(i); u8[ab + Math.min(args.length, 255)] = 0;
if (!process.env.DRAW) ex.set_nodrawers(1);
ex.start(wad.length);
const st = () => { const b = new Int32Array(mem.buffer, ex.status(), 48); return {
  gametic: b[0], gamestate: b[1], ep: b[2], map: b[3], demo: b[4], leveltime: b[5], totalkills: b[6], prnd: b[7], quit: b[8],
  skill: b[10], seq: b[11], pl: [0, 1, 2, 3].map(i => ({ in: b[16 + i * 8], x: b[17 + i * 8] / 65536, y: b[18 + i * 8] / 65536,
    z: b[19 + i * 8] / 65536, health: b[20 + i * 8], kills: b[21 + i * 8], weapon: b[22 + i * 8], state: b[23 + i * 8] })) }; };
const line = (s, tag) => {
  const pls = s.pl.filter(q => q.in).map((q, i) => `p${i}(${q.x.toFixed(2)},${q.y.toFixed(2)} h${q.health} k${q.kills} w${q.weapon})`).join(' ');
  console.log(`${tag.padEnd(10)} tic ${s.gametic} gs ${s.gamestate} map ${s.ep}/${s.map} sk ${s.skill} lt ${s.leveltime} kills/${s.totalkills} rnd ${s.prnd} ${pls}`);
};
let prev = st(); line(prev, 'start');
for (let t = 0; t < maxTics; t++) {
  let q;
  try { q = ex.tic(); } catch (e) { line(st(), 'ERROR'); console.log(e.message); process.exit(1); }
  const s = st();
  if (s.map !== prev.map || s.ep !== prev.ep || s.gamestate !== prev.gamestate) line(s, s.gamestate === 0 ? 'level' : 'phase');
  if (prev.demo && !s.demo) line(prev, 'demo-end');
  if (!prev.demo && s.demo) line(s, 'demo-start');
  if (every && s.gametic % every === 0) line(s, 'progress');
  prev = s;
  if (q) { line(s, 'quit'); break; }
}
line(st(), 'final');
