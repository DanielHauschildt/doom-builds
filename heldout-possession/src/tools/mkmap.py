#!/usr/bin/env python3
"""Builds a test PWAD: MAP01 (and E1M1) = one square room 1024x1024 with monsters for possession tests."""
import struct, sys
out = sys.argv[1]
mapname = sys.argv[2] if len(sys.argv) > 2 else 'MAP01'
S = 1024
verts = [(0, 0), (0, S), (S, S), (S, 0)]
lines = [(0, 1), (1, 2), (2, 3), (3, 0)]
# things: (x, y, angle, type, flags)
things = [(512, 100, 90, 1, 7)]
mons = [(3001, 300, 700), (3001, 700, 700), (9, 512, 800), (3002, 200, 400), (3005, 800, 450), (3003, 512, 950), (2035, 900, 150)]
if len(sys.argv) > 3:
    mons = [(int(t), 350 + 300 * (i % 2), 700 + 150 * (i // 2)) for i, t in enumerate(sys.argv[3].split(','))]
    for t, x, y in [(2001, 512, 140), (2049, 512, 160), (2049, 512, 180), (2002, 530, 140), (2048, 530, 160), (2003, 490, 140), (2046, 490, 160)]:
        things.append((x, y, 0, t, 7))
for t, x, y in mons:
    things.append((x, y, 270, t, 7))
def lump_things(): return b''.join(struct.pack('<hhhhh', *t) for t in things)
def lump_lines(): return b''.join(struct.pack('<hhhhhhh', a, b, 1, 0, 0, i, -1) for i, (a, b) in enumerate(lines))
def name8(s): return s.encode().ljust(8, b'\0')
def lump_sides(): return b''.join(struct.pack('<hh', 0, 0) + name8('-') + name8('-') + name8('STARTAN3') + struct.pack('<h', 0) for _ in lines)
def lump_verts(): return b''.join(struct.pack('<hh', x, y) for x, y in verts)
import math
def lump_segs():
    o = b''
    for i, (a, b) in enumerate(lines):
        (x1, y1), (x2, y2) = verts[a], verts[b]
        ang = int(math.atan2(y2 - y1, x2 - x1) / (2 * math.pi) * 65536) & 0xffff
        o += struct.pack('<hhHhhh', a, b, ang, i, 0, 0)
    return o
def lump_ssec(): return struct.pack('<hh', len(lines), 0)
def lump_sectors(): return struct.pack('<hh', 0, 256) + name8('FLOOR4_8') + name8('CEIL3_5') + struct.pack('<hhh', 192, 0, 0)
def lump_reject(): return b'\0'
def lump_blockmap():
    ox, oy = -8, -8
    nx = ny = (S + 16) // 128 + 1
    lists = []
    for by in range(ny):
        for bx in range(nx):
            x0, y0 = ox + bx * 128, oy + by * 128
            l = [0]
            for i, (a, b) in enumerate(lines):
                (x1, y1), (x2, y2) = verts[a], verts[b]
                if max(x1, x2) >= x0 and min(x1, x2) < x0 + 128 and max(y1, y2) >= y0 and min(y1, y2) < y0 + 128:
                    l.append(i)
            l.append(-1)
            lists.append(l)
    head = 4 + nx * ny
    offs = []; body = []
    for l in lists:
        offs.append(head + len(body)); body += l
    return struct.pack('<hhhh', ox, oy, nx, ny) + b''.join(struct.pack('<h', o) for o in offs) + b''.join(struct.pack('<h', v) for v in body)
lumps = [(mapname, b''), ('THINGS', lump_things()), ('LINEDEFS', lump_lines()), ('SIDEDEFS', lump_sides()), ('VERTEXES', lump_verts()),
         ('SEGS', lump_segs()), ('SSECTORS', lump_ssec()), ('NODES', b''), ('SECTORS', lump_sectors()), ('REJECT', lump_reject()), ('BLOCKMAP', lump_blockmap())]
data = b''; dirs = []
for n, d in lumps:
    dirs.append((12 + len(data), len(d), n)); data += d
hdr = b'PWAD' + struct.pack('<ii', len(lumps), 12 + len(data))
open(out, 'wb').write(hdr + data + b''.join(struct.pack('<ii', o, l) + name8(n) for o, l, n in dirs))
