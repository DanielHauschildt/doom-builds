#!/usr/bin/env python3
"""Usage: montage.py out.png cols w h files... — tile PNG screenshots (written by doom-rs) into one image."""
import zlib, struct, sys
def load(p):
    d = open(p, 'rb').read(); i = 8; idat = b''; w = h = 0
    while i < len(d):
        n = struct.unpack('>I', d[i:i+4])[0]; t = d[i+4:i+8]; c = d[i+8:i+8+n]
        if t == b'IHDR': w, h = struct.unpack('>II', c[:8])
        if t == b'IDAT': idat += c
        i += 12 + n
    raw = zlib.decompress(idat)
    return w, h, [raw[y*(w*3+1)+1:(y+1)*(w*3+1)] for y in range(h)]
out, cols, W, H = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
fs = sys.argv[5:]; R = (len(fs) + cols - 1) // cols
img = [bytearray(W*cols*3) for _ in range(H*R)]
for k, f in enumerate(fs):
    w, h, rows = load(f)
    for y in range(H):
        r = rows[y*h//H]; line = bytearray()
        for x in range(W):
            xx = x*w//W; line += r[xx*3:xx*3+3]
        img[(k//cols)*H+y][(k % cols)*W*3:(k % cols+1)*W*3] = line
raw = b''.join(b'\0' + bytes(r) for r in img)
def chunk(t, c): return struct.pack('>I', len(c)) + t + c + struct.pack('>I', zlib.crc32(t + c))
open(out, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', W*cols, H*R, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))
