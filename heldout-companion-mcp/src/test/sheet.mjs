// glue: contact sheets: PPM pictures of 320x200 side by side in one PNG
import fs from 'node:fs';
import zlib from 'node:zlib';
export function readPpm(file) {
  const d = fs.readFileSync(file); let i = 0, nl = 0;
  while (nl < 3) if (d[i++] === 10) nl++;
  return d.subarray(i);
}
function chunk(t, b) {
  const len = Buffer.alloc(4); len.writeUInt32BE(b.length);
  const tb = Buffer.concat([Buffer.from(t), b]);
  const crc = Buffer.alloc(4); crc.writeUInt32BE(zlib.crc32(tb) >>> 0);
  return Buffer.concat([len, tb, crc]);
}
export function writePng(file, w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3); }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr.set([8, 2, 0, 0, 0], 8);
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
}
export function sheet(out, files, cols = 6) {
  const W = 320, H = 200, rows = Math.ceil(files.length / cols), w = W * cols, h = H * rows;
  const c = Buffer.alloc(w * h * 3);
  files.forEach((f, k) => {
    const px = readPpm(f), cx = k % cols, cy = Math.floor(k / cols);
    for (let y = 0; y < H; y++) px.copy(c, ((cy * H + y) * w + cx * W) * 3, y * W * 3, (y + 1) * W * 3);
  });
  writePng(out, w, h, c);
}
