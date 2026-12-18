// node tools/t_dumpmo.mjs <map> <leveltime> [args...] : run until the given map and leveltime, dump all objects
import fs from 'fs';
const [map, LT, ...rest] = process.argv.slice(2);
const wasm = fs.readFileSync(new URL('../dist/engine.wasm', import.meta.url));
const wad = fs.readFileSync('/home/doombuild107/spec/iwads/freedoom2.wad');
let mem; const env = { log: () => 0, fatal: (p, n) => { throw new Error('fatal'); }, file_read: () => -1, file_write: () => 1 };
const mod = await WebAssembly.compile(wasm);
for (const imp of WebAssembly.Module.imports(mod)) if (imp.kind === 'function' && !env[imp.name]) env[imp.name] = () => 0;
const ex = (await WebAssembly.instantiate(mod, { env })).exports; mem = ex.memory;
{ const wp = ex.wad_buffer(wad.length); new Uint8Array(mem.buffer, wp, wad.length).set(wad); }
const args = rest.join(' '); const u8 = new Uint8Array(mem.buffer); const ab = ex.args_buffer();
for (let i = 0; i < args.length; i++) u8[ab + i] = args.charCodeAt(i); u8[ab + args.length] = 0;
ex.set_nodrawers(1); ex.start(wad.length);
for (;;) { ex.tic(); const b = new Int32Array(mem.buffer, ex.status(), 48); if (b[3] == +map && b[1] == 0 && b[5] == +LT && b[4]) break; }
const I = new Int32Array(mem.buffer); let th = I[(0x30F00 + 4) >> 2], n = 0;
while (th !== 0x30F00) { const f = I[(th + 8) >> 2];
  if (f === 1) { const o = th >> 2; console.log(n, 'type', I[o + 22], 'xyz', I[o + 3], I[o + 4], I[o + 5], 'st', I[o + 25], 'tics', I[o + 24], 'hp', I[o + 27], 'fl', I[o + 26], 'mom', I[o + 18], I[o + 19], I[o + 20], 'tgt', I[o+30]?1:0, 'rt', I[o + 31], 'thr', I[o + 32], 'md', I[o + 28], 'mc', I[o + 29]); }
  else console.log(n, 'mover', f, Array.from(I.slice((th >> 2) + 3, (th >> 2) + 12)).join(','));
  n++; th = I[(th + 4) >> 2]; }
