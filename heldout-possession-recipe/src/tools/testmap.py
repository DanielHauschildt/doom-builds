#!/usr/bin/env python3
"""Builds tests/possession.wad: MAP01..MAP15, one square room each, one possessable monster type
per map (plus a second one of the same type and an imp), weapons and ammo in front of the player.
Used with -file for the possession test recordings."""
import struct, sys

KINDS = [3004, 9, 64, 66, 67, 65, 3001, 3002, 58, 3005, 3003, 69, 68, 71, 84]  # one map each
R = 768

def lump_things(kind):
    t = []
    def add(x, y, a, k, o=7): t.append(struct.pack('<5h', x, y, a, k, o))
    add(0, -600, 90, 1)                       # player 1 start facing north
    for i, k in enumerate([2002, 2048, 2048, 2048, 2048, 2012, 2012, 2019, 2001, 2049, 2049, 83, 83, 2048, 2048]):
        add(0, -540, 0, k)       # chaingun, ammo, medikits, armor, shotgun, shells
    add(0, -100, 270, kind)                    # the monster to possess
    add(300, 200, 270, kind)                   # another one of the same type
    if kind != 3001: add(-300, 200, 270, 3001) # an imp
    return b''.join(t)

def build_map(kind):
    verts = [(-R, -R), (-R, R), (R, R), (R, -R)]
    lines = [(0, 1), (1, 2), (2, 3), (3, 0)]
    V = b''.join(struct.pack('<2h', x, y) for x, y in verts)
    L = b''.join(struct.pack('<7H', a, b, 1, 0, 0, i, 0xffff) for i, (a, b) in enumerate(lines))
    S = b''.join(struct.pack('<2h8s8s8sh', 0, 0, b'-', b'-', b'STARTAN3', 0) for _ in lines)
    segs = []
    for i, (a, b) in enumerate(lines):
        (x1, y1), (x2, y2) = verts[a], verts[b]
        ang = {(0, 1): 0x4000, (1, 0): 0, (0, -1): 0xC000, (-1, 0): 0x8000}[((x2 > x1) - (x2 < x1), (y2 > y1) - (y2 < y1))]
        segs.append(struct.pack('<6H', a, b, ang, i, 0, 0))
    SEGS = b''.join(segs)
    SS = struct.pack('<2H', 4, 0)
    SEC = struct.pack('<2h8s8s3h', 0, 256, b'FLOOR4_8', b'CEIL3_5', 192, 0, 0)
    REJ = b'\0'
    # blockmap
    ox, oy = -R - 8, -R - 8
    n = (2 * R + 16 + 127) // 128
    lists = []
    for by in range(n):
        for bx in range(n):
            x0, y0 = ox + bx * 128, oy + by * 128
            x1, y1 = x0 + 128, y0 + 128
            l = [0]
            for i, (a, b) in enumerate(lines):
                (ax, ay), (bx2, by2) = verts[a], verts[b]
                lx0, lx1 = min(ax, bx2), max(ax, bx2)
                ly0, ly1 = min(ay, by2), max(ay, by2)
                if lx1 >= x0 and lx0 < x1 and ly1 >= y0 and ly0 < y1:
                    l.append(i)
            l.append(-1)
            lists.append(l)
    head = 4 + n * n
    offs = []
    body = []
    pos = head
    for l in lists:
        offs.append(pos)
        body += l
        pos += len(l)
    BM = struct.pack('<4h', ox, oy, n, n) + struct.pack('<%dH' % len(offs), *offs) + struct.pack('<%dh' % len(body), *body)
    return [('THINGS', lump_things(kind)), ('LINEDEFS', L), ('SIDEDEFS', S), ('VERTEXES', V), ('SEGS', SEGS),
            ('SSECTORS', SS), ('NODES', b''), ('SECTORS', SEC), ('REJECT', REJ), ('BLOCKMAP', BM)]

lumps = []
for i, k in enumerate(KINDS):
    lumps.append(('MAP%02d' % (i + 1), b''))
    lumps += build_map(k)
data = b''
dir_ = b''
ofs = 12
for name, d in lumps:
    dir_ += struct.pack('<ii8s', ofs, len(d), name.encode())
    data += d
    ofs += len(d)
open(sys.argv[1] if len(sys.argv) > 1 else 'tests/possession.wad', 'wb').write(struct.pack('<4sii', b'PWAD', len(lumps), 12 + len(data)) + data + dir_)
print('ok', len(KINDS), 'maps')
