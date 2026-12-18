import fs from 'fs';
const env = new Proxy({}, { get: (t, k) => k === 'store_read' ? () => -1 : () => {} });
const { instance } = await WebAssembly.instantiate(fs.readFileSync('../dist/game.wasm'), { env });
const ex = instance.exports; ex.init(); ex.dbg_start(1,1); ex.dbg_tp(11.5,3.5,0,0);
const dv = new DataView(ex.memory.buffer);
for (let t=0;t<60;t++){ ex.tic(); if(t%6==0){ let s=''; for(let i=0;i<12;i++){const b=0x16A000+i*128, ty=dv.getInt32(b,true); if(ty==10) s+=` [${i} st${dv.getInt32(b+4,true)} cd${dv.getInt32(b+68,true)} x${dv.getFloat64(b+8,true).toFixed(2)} y${dv.getFloat64(b+16,true).toFixed(2)} tm${dv.getInt32(b+60,true)}]`;} console.log(t, ex.dbg_health(), s);} }
