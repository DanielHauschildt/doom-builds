#!/usr/bin/env python3
"""Convert a -framedump file (64000 indices + 768 palette) or a -videoout frame to PNG (2x scaled)."""
import sys, zlib, struct
def png(path, w, h, rgb):
    raw = b''.join(b'\x00' + rgb[y*w*3:(y+1)*w*3] for y in range(h))
    def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw, 6)) + chunk(b'IEND', b''))
def scale2(rgb, w, h):
    out = bytearray()
    for y in range(h):
        row = bytearray()
        for x in range(w):
            p = rgb[(y*w+x)*3:(y*w+x)*3+3]; row += p + p
        out += row + row
    return bytes(out)
if sys.argv[1] == 'montage':
    f = open(sys.argv[2], 'rb'); frames = []
    for n in map(int, sys.argv[4:8]):
        f.seek(n*192000); frames.append(f.read(192000))
    out = bytearray()
    for r in range(2):
        for y in range(200):
            for c in range(2):
                fr = frames[r*2+c]; out += fr[y*960:(y+1)*960]
    png(sys.argv[3], 640, 400, bytes(out)); sys.exit(0)
if sys.argv[1] == 'dump':
    d = open(sys.argv[2], 'rb').read(); pal = d[64000:]
    rgb = b''.join(pal[i*3:i*3+3] for i in d[:64000])
    png(sys.argv[3], 640, 400, scale2(rgb, 320, 200))
else:  # video file frame index
    d = open(sys.argv[2], 'rb'); n = int(sys.argv[3]); d.seek(n*192000); rgb = d.read(192000)
    png(sys.argv[4], 640, 400, scale2(rgb, 320, 200))
# montage: raw2png.py montage video.rgb out.png f1 f2 f3 f4 (2x2 at 1x)
