// node tools/t_frame.mjs out.png seconds [args] [keys]  -- runs the real frame() loop and writes the RGBA picture as PNG
import fs from 'fs'; import zlib from 'zlib';
const [out = '/tmp/frame.png', secs = 5, args = '', keys = ''] = process.argv.slice(2);
const wasm = fs.readFileSync(new URL('../dist/engine.wasm', import.meta.url));
const wad = fs.readFileSync(process.env.WAD || '/home/doombuild107/spec/iwads/freedoom2.wad');
let mem; const str = (p, n) => Buffer.from(mem.buffer, p, n).toString('latin1');
const env = { log: (p, n) => console.log('[log]', str(p, n)), fatal: (p, n) => { throw new Error('FATAL: ' + str(p, n)); },
  file_read: () => -1, file_write: () => 1 };
const { instance } = await WebAssembly.instantiate(wasm, { env }); const ex = instance.exports; mem = ex.memory;
const p = ex.wad_buffer(wad.length); new Uint8Array(mem.buffer, p, wad.length).set(wad);
const ab = ex.args_buffer(); new Uint8Array(mem.buffer).set(Buffer.from(args + '\0'), ab);
ex.start(wad.length);
// keys: "t:key,t:key" -> at second t press key (keydown then keyup 0.1 s later)
const ev = keys ? keys.split(',').map(s => s.split(':').map(Number)) : [];
let t0 = performance.now(), frames = 0, newpics = 0;
for (let ms = 0; ms <= secs * 1000; ms += 1000 / 35) {
  for (const [t, k, d = 0.1] of ev) { if (Math.abs(ms - t * 1000) < 14) ex.post_event(0, k, 0, 0); if (Math.abs(ms - (t + d) * 1000) < 14) ex.post_event(1, k, 0, 0); }
  newpics += ex.frame(ms) ? 1 : 0; frames++;
}
console.log('frames', frames, 'pictures', newpics, 'ms/frame', ((performance.now() - t0) / frames).toFixed(2));
const rgba = new Uint8Array(mem.buffer, ex.rgba(), 320 * 200 * 4);
const raw = Buffer.alloc(200 * (1 + 320 * 3));
for (let y = 0; y < 200; y++) { raw[y * 961] = 0; for (let x = 0; x < 320; x++) for (let c = 0; c < 3; c++) raw[y * 961 + 1 + x * 3 + c] = rgba[(y * 320 + x) * 4 + c]; }
const crcT = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c; });
const crc = b => { let c = -1; for (const x of b) c = crcT[(c ^ x) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); };
const ih = Buffer.alloc(13); ih.writeUInt32BE(320, 0); ih.writeUInt32BE(200, 4); ih[8] = 8; ih[9] = 2;
fs.writeFileSync(out, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
