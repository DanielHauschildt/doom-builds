#!/usr/bin/env python3
"""RGB24 video on stdin -> contact sheet: sheet.py out.png cols frameindex..."""
import sys, zlib, struct
F = 192000; want = [int(x) for x in sys.argv[3:]]; cols = int(sys.argv[2]); got = {}
i = 0
while True:
    b = sys.stdin.buffer.read(F)
    if len(b) < F: break
    if i in want: got[i] = b
    i += 1
fs = [got.get(w, bytes(F)) for w in want]; rows = (len(fs) + cols - 1) // cols
out = []
for r in range(rows):
    row = fs[r*cols:(r+1)*cols]; row += [bytes(F)] * (cols - len(row))
    for y in range(200): out.append(b'\0' + b''.join(f[y*960:y*960+960] for f in row))
ch = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
open(sys.argv[1], 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', 320*cols, 200*rows, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(b''.join(out))) + ch(b'IEND', b''))
