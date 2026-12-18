import fs from 'fs';
const env = new Proxy({}, { get: (t, k) => k === 'store_read' ? () => -1 : () => {} });
const { instance } = await WebAssembly.instantiate(fs.readFileSync('../dist/game.wasm'), { env });
const ex = instance.exports; ex.init(); ex.dbg_start(1, 1);
ex.dbg_tp(14.5, 3.5, 0, 0);   // next to a gloomling, stand still until dead
let t = 0; while (ex.dbg_health() > 0 && t < 3000) { ex.tic(); t++; }
console.log('dead after', t, ex.dbg_dead());
for (let i = 0; i < 60; i++) ex.tic();
ex.key_event(1, 8); ex.tic(); console.log('after use', ex.dbg_dead(), ex.dbg_health(), ex.dbg_px());
ex.key_event(0, 8); ex.tic();
