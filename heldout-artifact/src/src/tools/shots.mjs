import fs from 'fs'; import { execSync } from 'child_process';
const env = new Proxy({}, { get: (t, k) => k === 'store_read' ? () => -1 : () => {} });
const { instance } = await WebAssembly.instantiate(fs.readFileSync('../dist/game.wasm'), { env });
const ex = instance.exports; ex.init();
const tic = (n=1) => { for (let i=0;i<n;i++) ex.tic(); };
const zlib = await import('zlib');
function png(file){const W=320,H=200,p=ex.render(),rgba=new Uint8Array(ex.memory.buffer,p,W*H*4);const raw=Buffer.alloc((W*3+1)*H);
for(let y=0;y<H;y++)for(let x=0;x<W;x++){const s=(y*W+x)*4,d=y*(W*3+1)+1+x*3;raw[d]=rgba[s];raw[d+1]=rgba[s+1];raw[d+2]=rgba[s+2];}
const crc=b=>{let c,r=~0;for(const v of b){c=(r^v)&255;for(let k=0;k<8;k++)c=c&1?(c>>>1)^0xEDB88320:c>>>1;r=(r>>>8)^c;}return(~r)>>>0};
const ch=(t,d)=>{const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const td=Buffer.concat([Buffer.from(t),d]);const c=Buffer.alloc(4);c.writeUInt32BE(crc(td));return Buffer.concat([l,td,c])};
const ih=Buffer.alloc(13);ih.writeUInt32BE(W);ih.writeUInt32BE(H,4);ih[8]=8;ih[9]=2;
fs.writeFileSync(file,Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),ch('IHDR',ih),ch('IDAT',zlib.deflateSync(raw)),ch('IEND',Buffer.alloc(0))]));}
const shots = JSON.parse(process.argv[2]);
for (const [L, x, y, a, t, keys, name] of shots) { ex.dbg_start(L, 1); ex.dbg_tp(x, y, a, 0); for (const k of keys||[]) ex.key_event(1,k); tic(t); for (const k of keys||[]) ex.key_event(0,k); png(`/tmp/g/${name}.png`); console.log(name, 'health', ex.dbg_health(), 'kills', ex.dbg_kills()); }
