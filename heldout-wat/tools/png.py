#!/usr/bin/env python3
"""framedump -> PNG (viewing aid): tools_png.py scale out.png frame..."""
import sys, zlib, struct
s = int(sys.argv[1]); fs = [open(f, 'rb').read() for f in sys.argv[3:]]
n = len(fs); cols = min(n, 2); rows = (n + cols - 1) // cols
W, H = 320 * s * cols, 200 * s * rows
px = [bytearray(W * 3) for _ in range(H)]
for i, f in enumerate(fs):
    pal = f[64000:]; ox = (i % cols) * 320 * s; oy = (i // cols) * 200 * s
    for y in range(200):
        r = b''.join(pal[c*3:c*3+3] * s for c in f[y*320:y*320+320])
        for k in range(s): px[oy + y*s + k][ox*3:ox*3+len(r)] = r
ch = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
open(sys.argv[2], 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', W, H, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(b''.join(b'\0' + r for r in px))) + ch(b'IEND', b''))
