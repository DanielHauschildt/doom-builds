#!/usr/bin/env python3
# Convert a -framedump file (64000 indices + 768 palette) to PNG (scaled 2x).
import sys, zlib, struct
d = open(sys.argv[1], 'rb').read()
idx, pal = d[:64000], d[64000:64000+768]
S = int(sys.argv[3]) if len(sys.argv) > 3 else 2
rows = []
for y in range(200):
    row = bytearray([0])
    for x in range(320):
        i = idx[y*320+x]*3
        row += bytes(pal[i:i+3]) * S
    rows += [bytes(row)] * S
raw = b''.join(rows)
def chunk(t, b): return struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t + b) & 0xffffffff)
png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', 320*S, 200*S, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b'')
open(sys.argv[2], 'wb').write(png)
