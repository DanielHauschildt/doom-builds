#!/usr/bin/env python3
"""Converts 24-bit BMPs (as written by -shotat) into PNG and optionally a contact sheet: bmp2png.py out.png in1.bmp in2.bmp ..."""
import struct, sys, zlib
def readbmp(p):
    d = open(p, 'rb').read()
    off = struct.unpack_from('<I', d, 10)[0]; w, h = struct.unpack_from('<ii', d, 18)
    rows = []
    for y in range(h):
        r = d[off + (h - 1 - y) * w * 3: off + (h - y) * w * 3]
        rows.append(bytes(x for i in range(0, len(r), 3) for x in (r[i + 2], r[i + 1], r[i])))
    return w, h, rows
def writepng(p, w, h, rows):
    raw = b''.join(b'\0' + r for r in rows)
    def chunk(t, c): return struct.pack('>I', len(c)) + t + c + struct.pack('>I', zlib.crc32(t + c) & 0xffffffff)
    open(p, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))
imgs = [readbmp(p) for p in sys.argv[2:]]
cols = min(3, len(imgs)); rowsn = (len(imgs) + cols - 1) // cols
W, H = 320 * cols, 200 * rowsn
canvas = [bytearray(W * 3) for _ in range(H)]
for k, (w, h, rows) in enumerate(imgs):
    ox, oy = (k % cols) * 320, (k // cols) * 200
    for y in range(h): canvas[oy + y][ox * 3: ox * 3 + w * 3] = rows[y]
writepng(sys.argv[1], W, H, [bytes(r) for r in canvas])
