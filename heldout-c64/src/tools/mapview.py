#!/usr/bin/env python3
"""tools/mapview.py MAP OUT.png [px py angle_deg] : top-down view of a map with things"""
import struct, sys, zlib, math, json, os
W = os.path.expanduser('~/spec/iwads/freedoom2.wad')
d = open(W, 'rb').read()
n, off = struct.unpack('<II', d[4:12])
lumps = [struct.unpack('<II8s', d[off + 16 * i:off + 16 * i + 16]) for i in range(n)]
names = [l[2].rstrip(b'\0').decode() for l in lumps]
mi = names.index(sys.argv[1])
def lump(k): o, s, _ = lumps[mi + k]; return d[o:o + s]
th = [struct.unpack('<hhhhh', lump(1)[10 * i:10 * i + 10]) for i in range(len(lump(1)) // 10)]
ld = [struct.unpack('<hhhhhhh', lump(2)[14 * i:14 * i + 14]) for i in range(len(lump(2)) // 14)]
vx = [struct.unpack('<hh', lump(4)[4 * i:4 * i + 4]) for i in range(len(lump(4)) // 4)]
xs = [v[0] for v in vx]; ys = [v[1] for v in vx]
x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
S = 900 / max(x1 - x0, y1 - y0)
Wd, Ht = int((x1 - x0) * S) + 20, int((y1 - y0) * S) + 20
img = [[(0, 0, 0)] * Wd for _ in range(Ht)]
def P(x, y): return int((x - x0) * S) + 10, Ht - 10 - int((y - y0) * S)
def line(a, b, c):
    (ax, ay), (bx, by) = a, b
    n = max(abs(bx - ax), abs(by - ay), 1)
    for i in range(n + 1):
        x = ax + (bx - ax) * i // n; y = ay + (by - ay) * i // n
        if 0 <= x < Wd and 0 <= y < Ht: img[y][x] = c
for l in ld:
    c = (200, 200, 200) if l[6] == -1 else (90, 90, 90)
    if l[3]: c = (220, 200, 0)
    line(P(*vx[l[0]]), P(*vx[l[1]]), c)
info = {}
for t in th:
    x, y = P(t[0], t[1])
    typ = t[3]
    c = (0, 255, 0) if typ in (1,) else (255, 60, 60) if typ in (3004, 9, 3001, 3002, 65, 66, 64, 69, 3005, 68, 71, 84, 3003, 7, 16, 58) else (80, 140, 255)
    for dx in range(-2, 3):
        for dy in range(-2, 3):
            if 0 <= x + dx < Wd and 0 <= y + dy < Ht: img[y + dy][x + dx] = c
if len(sys.argv) > 5:
    px, py, a = float(sys.argv[3]), float(sys.argv[4]), math.radians(float(sys.argv[5]))
    line(P(px, py), P(px + 300 * math.cos(a), py + 300 * math.sin(a)), (255, 0, 255))
raw = b''.join(b'\0' + bytes(v for p in r for v in p) for r in img)
def ch(t, c): return struct.pack('>I', len(c)) + t + c + struct.pack('>I', zlib.crc32(t + c) & 0xffffffff)
open(sys.argv[2], 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', Wd, Ht, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(raw)) + ch(b'IEND', b''))
for t in th:
    if t[3] == 1: print('player start', t)
print('monsters', [(t[0], t[1], t[3], t[4]) for t in th if t[3] in (3004, 9, 3001, 3002, 65)][:30])
