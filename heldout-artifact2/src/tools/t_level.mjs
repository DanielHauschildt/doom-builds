// quick harness: node tools/t_level.mjs [map]
import fs from 'fs';
const wasm = fs.readFileSync(new URL('../dist/engine.wasm', import.meta.url));
const wad = fs.readFileSync(process.env.WAD || '/home/doombuild107/spec/iwads/freedoom2.wad');
let mem;
const str = (p, n) => Buffer.from(mem.buffer, p, n).toString('latin1');
const env = {
  log: (p, n) => console.log('[log]', str(p, n)),
  fatal: (p, n) => { throw new Error('FATAL: ' + str(p, n)); },
  file_read: () => -1, file_write: () => 0,
};
const { instance } = await WebAssembly.instantiate(wasm, { env });
const ex = instance.exports; mem = ex.memory;
const p = ex.wad_buffer(wad.length);
new Uint8Array(mem.buffer, p, wad.length).set(wad);
ex.test_init(wad.length);
const map = +(process.argv[2] || 1);
ex.test_level(map, 2);
console.log('sectors', ex.dbg_counts());
for (let i = 0; i < 100; i++) ex.test_tic();
console.log('ok');
