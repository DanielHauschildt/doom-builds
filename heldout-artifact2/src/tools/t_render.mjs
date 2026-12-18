// headless render check: node tools/t_render.mjs [map] [blocks] [detail] [out.png] [turn(deg)] [tics]
import fs from 'fs';
import zlib from 'zlib';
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
const [map = 1, blocks = 10, detail = 0, out = '/tmp/render.png', turn = 0, tics = 10] = process.argv.slice(2);
ex.test_level(+map, 2);
for (let i = 0; i < +tics; i++) ex.test_tic();
if (process.env.PSP) ex.test_psp(...process.env.PSP.split(",").map(Number));
if (process.env.SPAWN) for (const s of process.env.SPAWN.split(";")) ex.test_spawn(...s.split(",").map(Number));
if (+turn) ex.test_turn(Math.round(+turn / 360 * 4294967296) | 0);
const t0 = performance.now();
ex.test_render(+blocks, +detail);
const N = 50; const t1 = performance.now();
for (let i = 0; i < N; i++) ex.test_render(+blocks, +detail);
console.log('ms/frame', ((performance.now() - t1) / N).toFixed(2), 'first', (t1 - t0).toFixed(1));
const pal = new Uint8Array(mem.buffer, ex.test_playpal(), 768);
const scr = new Uint8Array(mem.buffer, 0x400000, 64000);
const W = 320, H = 200, raw = Buffer.alloc((W * 3 + 1) * H);
for (let y = 0; y < H; y++) { raw[y * (W * 3 + 1)] = 0;
  for (let x = 0; x < W; x++) { const c = scr[y * W + x], o = y * (W * 3 + 1) + 1 + x * 3;
    raw[o] = pal[c * 3]; raw[o + 1] = pal[c * 3 + 1]; raw[o + 2] = pal[c * 3 + 2]; } }
const crcT = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c; });
const crc = b => { let c = -1; for (const x of b) c = crcT[(c ^ x) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t), d]);
  const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); };
const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(W, 0); ihdr.writeUInt32BE(H, 4); ihdr[8] = 8; ihdr[9] = 2;
fs.writeFileSync(out, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr),
  chunk('IDAT', zlib.deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
console.log('wrote', out);
