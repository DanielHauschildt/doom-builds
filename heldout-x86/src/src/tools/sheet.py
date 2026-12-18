#!/usr/bin/env python3
"""sheet.py out.png a.png b.png ... - contact sheet (3 per row, half size) of QEMU screendumps."""
import sys, zlib, struct
def readpng(fn):
    d = open(fn, 'rb').read(); p = 8; idat = b''
    while p < len(d):
        l = struct.unpack('>I', d[p:p+4])[0]; t = d[p+4:p+8]; c = d[p+8:p+8+l]
        if t == b'IHDR': w, h = struct.unpack('>II', c[:8])
        if t == b'IDAT': idat += c
        p += 12 + l
    raw = zlib.decompress(idat)
    return w, h, [raw[y*(w*3+1)+1:(y+1)*(w*3+1)] for y in range(h)]
imgs = [readpng(f) for f in sys.argv[2:]]
W, H = 320, 200
rows = (len(imgs) + 2) // 3
out = [bytearray(W*9) for _ in range(H*rows)]
for i, (w, h, rr) in enumerate(imgs):
    ox = (i % 3) * W; oy = (i // 3) * H
    sx = w // W; sy = h // H
    for y in range(H):
        r = rr[y*sy]
        for x in range(W): out[oy+y][(ox+x)*3:(ox+x)*3+3] = r[x*sx*3:x*sx*3+3]
raw = b''.join(b'\0' + bytes(r) for r in out)
def chunk(t, b): return struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t+b) & 0xffffffff)
open(sys.argv[1], 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', W*3, H*rows, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))
