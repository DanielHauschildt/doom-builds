import fs from 'fs';
const env = new Proxy({}, { get: (t, k) => k === 'store_read' ? () => -1 : () => {} });
const { instance } = await WebAssembly.instantiate(fs.readFileSync('../dist/game.wasm'), { env });
const ex = instance.exports; ex.init(); ex.dbg_start(2, 1);
const [x, y, a] = process.argv.slice(2).map(Number);
ex.dbg_tp(x, y, a, 7); ex.tic(); ex.tic(); ex.key_event(1, 8); ex.tic(); ex.key_event(0, 8);
for (let i = 0; i < 30; i++) ex.tic();
ex.key_event(1, 1); for (let i = 0; i < 40; i++) ex.tic(); ex.key_event(0, 1);
console.log('from', x, y, '->', ex.dbg_px().toFixed(2), ex.dbg_py().toFixed(2));
const dv = new DataView(ex.memory.buffer);
for (let i = 0; i < 16; i++) { const b = 0x169000 + i * 32; console.log(i, dv.getInt32(b, true), dv.getInt32(b + 4, true), 'st', dv.getInt32(b + 8, true), 'open', dv.getFloat64(b + 16, true).toFixed(2), 'kind', dv.getInt32(b + 24, true), 'axis', dv.getInt32(b + 28, true)); }
const c = 0x160000 + (15 * 64 + 16) * 8; console.log('cell16,15 kind', dv.getUint8(c + 1), 'door idx', dv.getUint8(c + 6));
