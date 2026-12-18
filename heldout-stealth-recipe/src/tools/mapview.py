#!/usr/bin/env python3
"""Draw a map (lines, sector light, things with facing) into a PNG. usage: mapview.py wad MAP out.png [x0 y0 x1 y1]"""
import struct, sys, zlib
wad = open(sys.argv[1], 'rb').read()
n, off = struct.unpack('<ii', wad[4:12])
lumps = [struct.unpack('<ii8s', wad[off+16*i:off+16*i+16]) for i in range(n)]
idx = [i for i, l in enumerate(lumps) if l[2].rstrip(b'\0').decode() == sys.argv[2]][0]
def lump(k):
    p, s, _ = lumps[idx + k]; return wad[p:p+s]
things = [struct.unpack('<5h', lump(1)[i:i+10]) for i in range(0, len(lump(1)), 10)]
lines = [struct.unpack('<7h', lump(2)[i:i+14]) for i in range(0, len(lump(2)), 14)]
sides = [struct.unpack('<hh8s8s8sh', lump(3)[i:i+30]) for i in range(0, len(lump(3)), 30)]
verts = [struct.unpack('<2h', lump(4)[i:i+4]) for i in range(0, len(lump(4)), 4)]
secs = [struct.unpack('<hh8s8shhh', lump(8)[i:i+26]) for i in range(0, len(lump(8)), 26)]
xs = [v[0] for v in verts]; ys = [v[1] for v in verts]
x0, y0, x1, y1 = (min(xs), min(ys), max(xs), max(ys)) if len(sys.argv) < 8 else tuple(map(int, sys.argv[4:8]))
S = 1100 / max(x1 - x0, y1 - y0); W = int((x1 - x0) * S) + 20; H = int((y1 - y0) * S) + 20
img = [[(0, 0, 0)] * W for _ in range(H)]
def px(x, y, c):
    X = int((x - x0) * S) + 10; Y = H - 1 - (int((y - y0) * S) + 10)
    if 0 <= X < W and 0 <= Y < H: img[Y][X] = c
def line(a, b, c):
    steps = int(max(abs(b[0]-a[0]), abs(b[1]-a[1])) * S) + 1
    for i in range(steps + 1):
        t = i / steps; px(a[0] + (b[0]-a[0]) * t, a[1] + (b[1]-a[1]) * t, c)
for l in lines:
    v1, v2, fl, sp, tag, s0, s1 = l
    light = secs[sides[s0][5]][4]
    c = (255, 255, 255) if s1 == -1 else (min(255, light), min(255, light) // 2 + 60, 80)
    if sp: c = (80, 160, 255)
    line(verts[v1], verts[v2], c)
import math
for i, t in enumerate(things):
    x, y, a, typ, opt = t
    c = (0, 255, 0) if typ == 1 else ((255, 60, 60) if typ in (3004, 9, 3001, 3002, 58, 3005, 3003, 65, 66, 71, 64, 67, 68, 69, 84, 16, 7) else (120, 120, 120))
    for dx in range(-2, 3):
        for dy in range(-2, 3): px(x + dx / S, y + dy / S, c)
    line((x, y), (x + 24 / S * 3 * math.cos(math.radians(a)), y + 24 / S * 3 * math.sin(math.radians(a))), c)
raw = b''.join(b'\0' + bytes(sum(r, ())) for r in img)
def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
open(sys.argv[3], 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', W, H, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))
print(x0, y0, x1, y1, S)
