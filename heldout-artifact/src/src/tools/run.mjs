// Headless runner for Cinderdeep.
// node tools/run.mjs [--tics N] [--png out/f_%d.png] [--every N] [--keys "tic:d|u:code,..."] [--sndlog] [--wav out.wav --snd id]
import fs from 'fs'; import zlib from 'zlib'; import path from 'path'; import { fileURLToPath } from 'url';
const here = path.dirname(fileURLToPath(import.meta.url));
const argv = process.argv.slice(2); const opt = {};
for (let i = 0; i < argv.length; i++) if (argv[i].startsWith('--')) opt[argv[i].slice(2)] = argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[++i] : true;
const wasmPath = opt.wasm || path.join(here, '../../dist/game.wasm');
const tics = +(opt.tics || 0), every = +(opt.every || 0);
let mem; const dec = new TextDecoder('latin1');
const str = (p, n) => dec.decode(new Uint8Array(mem.buffer, p, n));
const sfx = new Map(), music = new Map(), store = new Map(); let played = [];
const env = {
  log: (p, n) => console.log(str(p, n)),
  snd_register: (id, p, frames, rate) => sfx.set(id, { p, frames, rate }),
  snd_play: (id, vol, pan) => { played.push(id); if (opt.sndlog) console.log(`snd ${id} vol ${vol.toFixed(2)} pan ${pan.toFixed(2)}`); },
  music_register: (t, p, frames, rate) => music.set(t, { p, frames, rate }),
  music_play: (t, v) => { if (opt.sndlog) console.log(`music ${t}`); },
  music_volume: (v) => {},
  store_write: (slot, p, n) => store.set(slot, new Uint8Array(mem.buffer.slice(p, p + n))),
  store_read: (slot, p, max) => { const f = store.get(slot); if (!f) return -1; const n = Math.min(max, f.length); new Uint8Array(mem.buffer, p, n).set(f.subarray(0, n)); return n; },
};
const { instance } = await WebAssembly.instantiate(fs.readFileSync(wasmPath), { env });
const ex = instance.exports; mem = ex.memory;
let t0 = Date.now(); ex.init();
if (opt.start) { const [l, sk] = String(opt.start).split(':').map(Number); ex.dbg_start(l, sk ?? 1); } console.log(`init ${Date.now() - t0} ms; ${sfx.size} sounds, ${music.size} music tracks`);
function wav(file, { p, frames, rate }) {
  const h = Buffer.alloc(44); const n = frames * 2;
  h.write('RIFF', 0); h.writeUInt32LE(36 + n, 4); h.write('WAVEfmt ', 8); h.writeUInt32LE(16, 16); h.writeUInt16LE(1, 20); h.writeUInt16LE(1, 22);
  h.writeUInt32LE(rate, 24); h.writeUInt32LE(rate * 2, 28); h.writeUInt16LE(2, 32); h.writeUInt16LE(16, 34); h.write('data', 36); h.writeUInt32LE(n, 40);
  fs.writeFileSync(file, Buffer.concat([h, Buffer.from(mem.buffer.slice(p, p + n))]));
}
if (opt.wav) { const s = opt.music !== undefined ? music.get(+opt.music) : sfx.get(+opt.snd); wav(opt.wav, s); console.log('wrote', opt.wav, s.frames, 'frames'); }
const keys = (opt.keys || '').split(',').filter(Boolean).map(s => s.split(':')).map(([t, d, k]) => [+t, d === 'd' ? 1 : 0, +k]);
function crc32(buf) { let c, crc = 0xFFFFFFFF; for (let n = 0; n < buf.length; n++) { c = (crc ^ buf[n]) & 0xFF; for (let k = 0; k < 8; k++) c = c & 1 ? (c >>> 1) ^ 0xEDB88320 : c >>> 1; crc = (crc >>> 8) ^ c; } return (crc ^ 0xFFFFFFFF) >>> 0; }
function png(file, ptr) {
  const W = 320, H = 200, S = +(opt.scale || 2), rgba = new Uint8Array(mem.buffer, ptr, W * H * 4);
  const OW = W * S, OH = H * S, raw = Buffer.alloc((OW * 3 + 1) * OH);
  for (let y = 0; y < OH; y++) { raw[y * (OW * 3 + 1)] = 0; for (let x = 0; x < OW; x++) { const s = ((y / S | 0) * W + (x / S | 0)) * 4, d = y * (OW * 3 + 1) + 1 + x * 3; raw[d] = rgba[s]; raw[d + 1] = rgba[s + 1]; raw[d + 2] = rgba[s + 2]; } }
  const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc32(td)); return Buffer.concat([l, td, c]); };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(OW, 0); ihdr.writeUInt32BE(OH, 4); ihdr[8] = 8; ihdr[9] = 2;
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
}
t0 = Date.now(); let rt = 0;
for (let t = 0; t < tics; t++) {
  for (const [kt, d, k] of keys) if (kt === t) ex.key_event(d, k);
  ex.tic();
  if (every && opt.png && (t % every === 0)) { const r0 = Date.now(); const p = ex.render(); rt += Date.now() - r0; png(opt.png.replace('%d', String(t).padStart(5, '0')), p); }
}
console.log(`${tics} tics in ${Date.now() - t0} ms (render ${rt} ms); sounds played: ${played.length}`);
if (opt.png) { const r0 = Date.now(); const p = ex.render(); console.log(`final render ${Date.now() - r0} ms`); png(opt.png.replace('%d', 'final'), p); }
if (ex.dbg_px) console.log(`state ${ex.dbg_state()} level ${ex.dbg_level()} pos ${ex.dbg_px().toFixed(2)},${ex.dbg_py().toFixed(2)} a ${ex.dbg_pa().toFixed(2)} health ${ex.dbg_health()} kills ${ex.dbg_kills()}`);
