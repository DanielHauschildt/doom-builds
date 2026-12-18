// stress: render every map from the start, 16 directions, several view sizes. node tools/t_render_all.mjs
import fs from 'fs';
const wasm = fs.readFileSync(new URL('../dist/engine.wasm', import.meta.url));
const wad = fs.readFileSync(process.env.WAD || '/home/doombuild107/spec/iwads/freedoom2.wad');
let mem; const str = (p, n) => Buffer.from(mem.buffer, p, n).toString('latin1');
const env = { log: () => {}, fatal: (p, n) => { throw new Error('FATAL: ' + str(p, n)); }, file_read: () => -1, file_write: () => 0 };
let worst = 0;
for (let map = 1; map <= 32; map++) {
  const { instance } = await WebAssembly.instantiate(wasm, { env });
  const ex = instance.exports; mem = ex.memory;
  const wp = ex.wad_buffer(wad.length); new Uint8Array(mem.buffer, wp, wad.length).set(wad);
  ex.test_init(wad.length);
  try {
    ex.test_level(map, 2); ex.test_psp(10, 0);
    for (let t = 0; t < 30; t++) {
      ex.test_tic(); ex.test_turn(0x10000000);
      const t0 = performance.now(); ex.test_render(3 + (t % 9), t & 1); worst = Math.max(worst, performance.now() - t0);
    }
    console.log('map', map, 'ok');
  } catch (e) { console.log('map', map, e.message); }
}
console.log('worst ms', worst.toFixed(2));
