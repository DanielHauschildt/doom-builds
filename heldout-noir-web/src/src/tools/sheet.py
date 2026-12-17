#!/usr/bin/env python3
"""Contact sheet from a -rawout file: sheet.py raw wad out.png cols tic... (pictures numbered from 1, original colors)"""
import sys, struct, subprocess, numpy as np
raw, wad, out, cols, *t = sys.argv[1:]; F = 64000; cols = int(cols)
W = open(wad, 'rb').read(); n, p = struct.unpack('<ii', W[4:12])
for i in range(n):
    a, s = struct.unpack('<ii', W[p + 16 * i:p + 16 * i + 8])
    if W[p + 16 * i + 8:p + 16 * i + 16] == b'PLAYPAL\0': pal = np.frombuffer(W[a:a + 768], np.uint8).reshape(256, 3)
f = open(raw, 'rb'); ims = []
for x in t: f.seek((int(x) - 1) * F); b = f.read(F); ims.append(pal[np.frombuffer(b.ljust(F, b'\0'), np.uint8)].reshape(200, 320, 3))
while len(ims) % cols: ims.append(ims[0] * 0)
im = np.vstack([np.hstack(ims[i:i + cols]) for i in range(0, len(ims), cols)]); h, w, _ = im.shape
subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{w}x{h}', '-i', '-', out], input=im.tobytes())
