#!/usr/bin/env python3
# development: draw map lines and the traced player path: drawpath.py wad MAP trace t0 t1 x0 y0 x1 y1 out.png
import sys, struct, zlib
wad, mp, tr, t0, t1, X0, Y0, X1, Y1, out = sys.argv[1:11]
t0, t1, X0, Y0, X1, Y1 = map(int, (t0, t1, X0, Y0, X1, Y1))
sys.argv = ['x', wad, mp]
exec(open('tools/wadmap.py').read().split("if __name__")[0])
W = 800; sc = W / (X1 - X0); H = int((Y1 - Y0) * sc)
img = [[(0, 0, 0)] * W for _ in range(H)]
def px(x, y, c):
    i = int((x - X0) * sc); j = int((Y1 - y) * sc)
    if 0 <= i < W and 0 <= j < H: img[j][i] = c
def line(a, b, c):
    n = int(max(abs(a[0]-b[0]), abs(a[1]-b[1])) * sc) + 1
    for k in range(n + 1):
        px(a[0] + (b[0]-a[0])*k/n, a[1] + (b[1]-a[1])*k/n, c)
for (v1, v2, fl, sp, tag, s1, s2) in lines:
    c = (255, 255, 255) if s2 < 0 else ((255, 255, 0) if sp else (110, 110, 110))
    line(verts[v1], verts[v2], c)
for (x, y, a, t, o) in things:
    for dx in (-2, -1, 0, 1, 2): px(x + dx/sc, y, (0, 200, 255))
pts = []
for l in open(tr, errors='replace'):
    f = l.split()
    if l.startswith('T ') and len(f) >= 15 and t0 <= int(f[1]) <= t1:
        pts.append((int(f[4])/65536, int(f[5])/65536, int(f[1])))
for i in range(1, len(pts)):
    k = (pts[i][2]-t0)/(t1-t0+1)
    line(pts[i-1], pts[i], (255, int(255*(1-k)), 0))
raw = b''.join(b'\0' + bytes(sum(r, ())) for r in img)
def ch(t, b): return struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t+b) & 0xffffffff)
open(out, 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', W, H, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(raw)) + ch(b'IEND', b''))
