#!/usr/bin/env python3
# development: convert a QEMU screendump (PPM) to PNG, optionally scaled down by 2
import sys, zlib, struct
d = open(sys.argv[1], 'rb').read()
parts = d.split(b'\n', 3)
w, h = map(int, parts[1].split()); px = parts[3]
half = len(sys.argv) > 3
rows = []
for y in range(0, h, 2 if half else 1):
    row = px[y*w*3:(y+1)*w*3]
    if half: row = b''.join(row[x*3:x*3+3] for x in range(0, w, 2))
    rows.append(b'\0' + row)
ww = w//2 if half else w; hh = len(rows)
def chunk(t, b): return struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t + b) & 0xffffffff)
open(sys.argv[2], 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', ww, hh, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))
