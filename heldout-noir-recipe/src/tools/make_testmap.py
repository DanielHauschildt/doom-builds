#!/usr/bin/env python3
"""Builds tests/noirtest.wad: a straight corridor of rectangular sectors with different
light levels, a sky sector, a masked middle texture, red walls, powerups and monsters.
It contains MAP01 (for freedoom2) and E1M1 (for freedoom1). Nodes, blockmap and reject
are generated here (the corridor makes the BSP trivial)."""
import struct, sys

W, H = 256, 256
# (light, ceiling flat, wall texture)
SECTORS = [
    (160, 'CEIL3_5', 'STARTAN3'),   # 0 start
    (255, 'CEIL3_5', 'REDWALL'),    # 1 bright, red walls
    (200, 'F_SKY1', 'BROWN1'),      # 2 sky
    (128, 'CEIL3_5', 'STARTAN3'),   # 3
    (96, 'CEIL3_5', 'REDWALL'),     # 4
    (64, 'CEIL3_5', 'STARTAN3'),    # 5
    (40, 'CEIL3_5', 'BROWN1'),      # 6
    (16, 'CEIL3_5', 'STARTAN3'),    # 7 very dark
    (0, 'CEIL3_5', 'STARTAN3'),     # 8 black
    (144, 'CEIL3_5', 'BROWN1'),     # 9 masked mid at its west edge, invisibility
    (176, 'CEIL3_5', 'STARTAN3'),   # 10 light visor
    (208, 'CEIL3_5', 'REDWALL'),    # 11 invulnerability
    (112, 'CEIL3_5', 'STARTAN3'),   # 12 imp
]
K = len(SECTORS)
MASKED_DIVIDER = 9  # divider at x = 9*W gets MIDGRATE

def things():
    t = []
    t.append((64, 128, 0, 1, 7))            # player 1
    t.append((2 * W + 128, 40, 90, 2012, 7))  # medikit (red cross) in sky sector
    t.append((4 * W + 128, 220, 270, 46, 7))  # tall red torch (full bright) in red sector
    t.append((6 * W + 128, 200, 0, 2035, 7))  # barrel
    t.append((9 * W + 160, 128, 0, 2024, 7))  # partial invisibility
    t.append((10 * W + 160, 128, 0, 2045, 7))  # light visor
    t.append((11 * W + 160, 128, 0, 2022, 7))  # invulnerability
    t.append((11 * W + 96, 40, 0, 2013, 7))    # soulsphere (full bright), off the path
    t.append((12 * W + 200, 128, 180, 3001, 7))  # imp facing west
    t.append((5 * W + 128, 40, 90, 3004, 7 | 8))  # zombieman, ambush, in a darker sector
    return t

def build():
    verts = []
    for i in range(K + 1):
        verts.append((i * W, 0))
        verts.append((i * W, H))
    vb = lambda i: 2 * i
    vt = lambda i: 2 * i + 1
    sides = []  # (xoff, yoff, top, bottom, mid, sector)
    lines = []  # (v1, v2, flags, special, tag, front, back)
    def side(sec, mid='-', top='-', bot='-'):
        sides.append((0, 0, top, bot, mid, sec))
        return len(sides) - 1
    segs_of = {i: [] for i in range(K)}
    def seg(sec, v1, v2, line, s):
        segs_of[sec].append((v1, v2, line, s))
    for i in range(K):
        tex = SECTORS[i][2]
        # bottom wall y=0, going west
        lines.append((vb(i + 1), vb(i), 1, 0, 0, side(i, tex), -1)); seg(i, vb(i + 1), vb(i), len(lines) - 1, 0)
        # top wall y=H, going east
        lines.append((vt(i), vt(i + 1), 1, 0, 0, side(i, tex), -1)); seg(i, vt(i), vt(i + 1), len(lines) - 1, 0)
    lines.append((vb(0), vt(0), 1, 0, 0, side(0, SECTORS[0][2]), -1)); seg(0, vb(0), vt(0), len(lines) - 1, 0)
    lines.append((vt(K), vb(K), 1, 0, 0, side(K - 1, SECTORS[K - 1][2]), -1)); seg(K - 1, vt(K), vb(K), len(lines) - 1, 0)
    for i in range(1, K):
        mid = 'MIDGRATE' if i == MASKED_DIVIDER else '-'
        top = 'STARTAN3'
        f = side(i, mid, top)
        b = side(i - 1, mid, top)
        lines.append((vb(i), vt(i), 4, 0, 0, f, b))
        seg(i, vb(i), vt(i), len(lines) - 1, 0)
        seg(i - 1, vt(i), vb(i), len(lines) - 1, 1)
    return verts, sides, lines, segs_of

def bam(v1, v2):
    import math
    dx, dy = v2[0] - v1[0], v2[1] - v1[1]
    a = math.atan2(dy, dx)
    return int(round(a / (2 * math.pi) * 65536)) & 0xffff

def lump_map(name):
    verts, sides, lines, segs_of = build()
    out = []
    def s8(x):
        return x.encode().ljust(8, b'\0')
    th = b''.join(struct.pack('<hhhhh', *t) for t in things())
    ld = b''.join(struct.pack('<hhhhhhh', l[0], l[1], l[2], l[3], l[4], l[5], l[6]) for l in lines)
    sd = b''.join(struct.pack('<hh', s[0], s[1]) + s8(s[2]) + s8(s[3]) + s8(s[4]) + struct.pack('<h', s[5]) for s in sides)
    vx = b''.join(struct.pack('<hh', *v) for v in verts)
    segs = []
    ssec = []
    for i in range(K):
        first = len(segs)
        for (v1, v2, line, s) in segs_of[i]:
            segs.append(struct.pack('<hhHhhh', v1, v2, bam(verts[v1], verts[v2]), line, s, 0))
        ssec.append(struct.pack('<hh', len(segs_of[i]), first))
    # nodes: split range [a,b) at mid with a vertical partition going north
    nodes = []
    def node(a, b):
        if b - a == 1:
            return 0x8000 | a
        m = (a + b) // 2
        right = node(m, b)   # east side = right of a northward line
        left = node(a, m)
        nodes.append(struct.pack('<hhhh', m * W, 0, 0, H) +
                     struct.pack('<hhhh', H, 0, m * W, b * W) +
                     struct.pack('<hhhh', H, 0, a * W, m * W) +
                     struct.pack('<HH', right, left))
        return len(nodes) - 1
    node(0, K)
    secs = b''.join(struct.pack('<hh', 0, 128) + s8('FLOOR4_8') + s8(s[1]) + struct.pack('<hhh', s[0], 0, 0) for s in SECTORS)
    reject = bytes((K * K + 7) // 8)
    # blockmap
    ox, oy = -8, -8
    cols = (K * W + 16) // 128 + 1
    rows = (H + 16) // 128 + 1
    lists = []
    for r in range(rows):
        for c in range(cols):
            x0, y0 = ox + c * 128, oy + r * 128
            x1, y1 = x0 + 127, y0 + 127
            l = [0]
            for n, ln in enumerate(lines):
                a, b = verts[ln[0]], verts[ln[1]]
                lx0, lx1 = min(a[0], b[0]), max(a[0], b[0])
                ly0, ly1 = min(a[1], b[1]), max(a[1], b[1])
                if lx1 >= x0 and lx0 <= x1 and ly1 >= y0 and ly0 <= y1:
                    l.append(n)
            l.append(-1)
            lists.append(l)
    header = 4 + cols * rows
    offs = []
    body = b''
    pos = header
    for l in lists:
        offs.append(pos)
        body += b''.join(struct.pack('<h', v) for v in l)
        pos += len(l)
    bm = struct.pack('<hhhh', ox, oy, cols, rows) + b''.join(struct.pack('<H', o) for o in offs) + body
    return [(name, b''), ('THINGS', th), ('LINEDEFS', ld), ('SIDEDEFS', sd), ('VERTEXES', vx), ('SEGS', b''.join(segs)),
            ('SSECTORS', b''.join(ssec)), ('NODES', b''.join(nodes)), ('SECTORS', secs), ('REJECT', reject), ('BLOCKMAP', bm)]

def write_wad(path, lumps):
    data = b''
    dirs = []
    off = 12
    for name, d in lumps:
        dirs.append(struct.pack('<ii', off, len(d)) + name.encode().ljust(8, b'\0'))
        data += d
        off += len(d)
    with open(path, 'wb') as f:
        f.write(b'PWAD' + struct.pack('<ii', len(lumps), 12 + len(data)) + data + b''.join(dirs))

if __name__ == '__main__':
    write_wad(sys.argv[1] if len(sys.argv) > 1 else 'tests/noirtest.wad', lump_map('MAP01') + lump_map('E1M1'))
