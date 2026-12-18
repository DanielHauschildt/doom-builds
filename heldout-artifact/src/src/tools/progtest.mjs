import fs from 'fs';
const env = new Proxy({}, { get: (t, k) => k === 'store_read' ? () => -1 : () => {} });
const { instance } = await WebAssembly.instantiate(fs.readFileSync('../dist/game.wasm'), { env });
const ex = instance.exports; ex.init(); ex.dbg_start(1, 1);
const tic = (n=1) => { for (let i=0;i<n;i++) ex.tic(); };
const press = (k) => { ex.key_event(1,k); tic(); ex.key_event(0,k); tic(); };
// level 1: red gate at (23,17); stand west of it facing east without key
ex.dbg_tp(22.5,17.5,0,0); press(8); tic(40); console.log('gate no key: pos', ex.dbg_px().toFixed(2), 'level', ex.dbg_level());
ex.key_event(1,1); tic(40); ex.key_event(0,1); console.log(' walked to', ex.dbg_px().toFixed(2));
ex.dbg_tp(22.5,17.5,0,1); press(8); tic(40); ex.key_event(1,1); tic(30); ex.key_event(0,1); console.log('gate with key: walked to', ex.dbg_px().toFixed(2));
const exits = {1:[26.5,20.5],2:[28.5,20.5],3:[27.5,20.5],4:[17.5,1.5]};
for (let L=1; L<=4; L++) {
  ex.dbg_tp(exits[L][0], exits[L][1], L==4 ? -Math.PI/2 : Math.PI/2, 7); press(8); tic(80);
  console.log('level', L, 'after exit use: state', ex.dbg_state(), 'level', ex.dbg_level());
  tic(40); press(11); press(11); tic(5); console.log('  after enter: state', ex.dbg_state(), 'level', ex.dbg_level());
}
tic(400); press(11); tic(2); console.log('after finale enter state', ex.dbg_state());
