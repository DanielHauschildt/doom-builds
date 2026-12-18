#!/usr/bin/env python3
"""Builds small test maps: a row of rectangular rooms along x, with a hand-made BSP.
Usage: mkmap.py out.wad  (maps are defined in MAPS below)"""
import struct, sys, math

def name8(s): return s.encode().ljust(8, b'\0')[:8]

def build(rooms, things, H=512):
    """rooms: list of dicts {w, floor, ceil, special, tag, light, line_special (on its west boundary), line_tag, wall_special:(side, special, tag)}"""
    y0, y1 = -H // 2, H // 2
    xs = [0]
    for r in rooms: xs.append(xs[-1] + r['w'])
    verts, vidx = [], {}
    def V(x, y):
        if (x, y) not in vidx: vidx[(x, y)] = len(verts); verts.append((x, y))
        return vidx[(x, y)]
    sectors = [(r.get('floor', 0), r.get('ceil', 128), r.get('light', 192), r.get('special', 0), r.get('tag', 0)) for r in rooms]
    sides, lines = [], []
    def side(sec, mid='STARTAN3'): sides.append((0, 0, '-', '-', mid, sec)); return len(sides) - 1
    segs_of = [[] for _ in rooms]   # (v1, v2, line, side)
    for i, r in enumerate(rooms):
        xa, xb = xs[i], xs[i + 1]
        # west wall (only for first room) heading north
        if i == 0:
            lines.append([V(xa, y0), V(xa, y1), 1, 0, 0, side(i), -1]); segs_of[i].append((V(xa, y0), V(xa, y1), len(lines) - 1, 0))
        # top heading east, bottom heading west
        sp_top = r.get('top_special', (0, 0))
        lines.append([V(xa, y1), V(xb, y1), 1, sp_top[0], sp_top[1], side(i, 'SW1STRTN' if sp_top[0] else 'STARTAN3'), -1]); segs_of[i].append((V(xa, y1), V(xb, y1), len(lines) - 1, 0))
        lines.append([V(xb, y0), V(xa, y0), 1, 0, 0, side(i), -1]); segs_of[i].append((V(xb, y0), V(xa, y0), len(lines) - 1, 0))
        if i == len(rooms) - 1:
            lines.append([V(xb, y1), V(xb, y0), 1, 0, 0, side(i), -1]); segs_of[i].append((V(xb, y1), V(xb, y0), len(lines) - 1, 0))
        elif rooms[i + 1].get('wall'):
            lines.append([V(xb, y1), V(xb, y0), 1, 0, 0, side(i), -1]); segs_of[i].append((V(xb, y1), V(xb, y0), len(lines) - 1, 0))
            lines.append([V(xb, y0), V(xb, y1), 1, 0, 0, side(i + 1), -1]); segs_of[i + 1].append((V(xb, y0), V(xb, y1), len(lines) - 1, 0))
        elif rooms[i + 1].get('flip'):
            nr = rooms[i + 1]
            # shared line heading south: front (right) = this room, back = east room
            fs = side(i, '-'); bs = side(i + 1, '-')
            sides[fs] = (0, 0, 'STARTAN3', 'STARTAN3', '-', i); sides[bs] = (0, 0, 'STARTAN3', 'STARTAN3', '-', i + 1)
            lines.append([V(xb, y1), V(xb, y0), 4, nr.get('line_special', 0), nr.get('line_tag', 0), fs, bs])
            li = len(lines) - 1
            segs_of[i].append((V(xb, y1), V(xb, y0), li, 0))
            segs_of[i + 1].append((V(xb, y0), V(xb, y1), li, 1))
        else:
            nr = rooms[i + 1]
            # shared line heading north: front (right) = east room, back = this room
            fs = side(i + 1, '-'); bs = side(i, '-')
            sides[fs] = (0, 0, 'STARTAN3', 'STARTAN3', '-', i + 1); sides[bs] = (0, 0, 'STARTAN3', 'STARTAN3', '-', i)
            lines.append([V(xb, y0), V(xb, y1), 4, nr.get('line_special', 0), nr.get('line_tag', 0), fs, bs])
            li = len(lines) - 1
            segs_of[i + 1].append((V(xb, y0), V(xb, y1), li, 0))
            segs_of[i].append((V(xb, y1), V(xb, y0), li, 1))
    # segs / subsectors in room order
    segs, ssecs = [], []
    for i in range(len(rooms)):
        first = len(segs)
        for (a, b, li, sd) in segs_of[i]:
            (ax, ay), (bx, by) = verts[a], verts[b]
            ang = int(math.atan2(by - ay, bx - ax) / (2 * math.pi) * 65536) & 0xffff
            segs.append((a, b, ang if ang < 32768 else ang - 65536, li, sd, 0))
        ssecs.append((len(segs) - first, first))
    # nodes: recursive split at boundaries
    nodes = []
    def bbox(lo, hi): return (y1, y0, xs[lo], xs[hi])  # top, bottom, left, right
    def mk(lo, hi):
        if hi - lo == 1: return 0x8000 | lo
        mid = (lo + hi) // 2
        right = mk(mid, hi); left = mk(lo, mid)
        nodes.append((xs[mid], y0, 0, y1 - y0) + bbox(mid, hi) + bbox(lo, mid) + (right, left))
        return len(nodes) - 1
    mk(0, len(rooms))
    # blockmap
    minx, miny = -8, y0 - 8
    cols = (xs[-1] + 16) // 128 + 1; rows = (H + 16) // 128 + 1
    lists = []
    for by in range(rows):
        for bx in range(cols):
            cx0, cy0 = minx + bx * 128, miny + by * 128
            l = []
            for k, ln in enumerate(lines):
                (ax, ay), (bx2, by2) = verts[ln[0]], verts[ln[1]]
                if max(ax, bx2) >= cx0 and min(ax, bx2) <= cx0 + 128 and max(ay, by2) >= cy0 and min(ay, by2) <= cy0 + 128: l.append(k)
            lists.append(l)
    bm = [minx, miny, cols, rows]; off = 4 + len(lists); data = []
    for l in lists:
        bm.append(off + len(data)); data += [0] + l + [-1]
    blockmap = b''.join(struct.pack('<h' if v < 0 else '<H', v) if i >= 4 else struct.pack('<h', v) for i, v in enumerate(bm + data))
    ns = len(sectors)
    lumps = [
        ('THINGS', b''.join(struct.pack('<5h', *t) for t in things)),
        ('LINEDEFS', b''.join(struct.pack('<7h', *l) for l in lines)),
        ('SIDEDEFS', b''.join(struct.pack('<hh8s8s8sh', s[0], s[1], name8(s[2]), name8(s[3]), name8(s[4]), s[5]) for s in sides)),
        ('VERTEXES', b''.join(struct.pack('<hh', *v) for v in verts)),
        ('SEGS', b''.join(struct.pack('<6h', *s) for s in segs)),
        ('SSECTORS', b''.join(struct.pack('<hh', *s) for s in ssecs)),
        ('NODES', b''.join(struct.pack('<14h', *n[:12], *[c if c < 32768 else c - 65536 for c in n[12:]]) for n in nodes)),
        ('SECTORS', b''.join(struct.pack('<hh8s8shhh', s[0], s[1], name8('FLOOR4_8'), name8('CEIL3_5'), s[2], s[3], s[4]) for s in sectors)),
        ('REJECT', bytes((ns * ns + 7) // 8)),
        ('BLOCKMAP', blockmap),
    ]
    return lumps

def wad(path, maps):
    out, dirs = b'', []
    pos = 12
    for name, lumps in maps:
        dirs.append((pos, 0, name))
        for n, d in lumps:
            dirs.append((pos, len(d), n)); out += d; pos += len(d)
    hdr = b'PWAD' + struct.pack('<ii', len(dirs), 12 + len(out))
    dr = b''.join(struct.pack('<ii8s', o, s, name8(n)) for o, s, n in dirs)
    open(path, 'wb').write(hdr + out + dr)

E = 7  # options: all skills
def T(x, y, a, t, o=E): return (x, y, a, t, o)
ARSENAL = [T(200, 0, 0, 2006), T(250, 0, 0, 2004), T(300, 0, 0, 17), T(350, 0, 0, 17), T(400, 0, 0, 17), T(450, 0, 0, 2003), T(500, 0, 0, 2046),
           T(500, 150, 0, 83), T(500, -150, 0, 83), T(200, 200, 0, 2013), T(200, -200, 0, 2013), T(800, 0, 0, 2022), T(100, 200, 0, 2022), T(100, -200, 0, 17), T(900, 150, 0, 17), T(900, -150, 0, 17)]
ROOM = lambda **k: dict(w=1024, **k)
MAPS = {
    # 1: walk-over exit (52) into room B, 4 teleport destinations in room A (spot rule 1)
    'walk': ([ROOM(), dict(w=256, line_special=52)], [T(64, 0, 0, 1), T(300, 140, 270, 14), T(300, -140, 90, 14), T(700, 140, 180, 14), T(700, -140, 180, 14), T(150, 0, 0, 2001), T(150, 64, 0, 2048), T(150, -64, 0, 2049)] + ARSENAL),
    # 2: exit switch (11) on the top wall of room B, deathmatch starts (rule 2)
    'switch': ([ROOM(), dict(w=256, top_special=(11, 0))], [T(64, 0, 0, 1), T(300, 200, 0, 11), T(300, -200, 0, 11), T(700, 200, 0, 11), T(700, -200, 0, 11), T(150, 0, 0, 2001), T(150, 64, 0, 2048)] + ARSENAL),
    # 3: secret walk-over exit (124), monsters as spots (rule 3) incl. a lost soul, an ambush imp and a multiplayer-only imp
    'secret': ([ROOM(), dict(w=256, line_special=124)], [T(64, 0, 0, 1), T(900, 200, 180, 3001), T(900, -200, 180, 3004, 7 | 8), T(900, 0, 180, 3006), T(600, 230, 180, 3001, 7 | 16), T(150, 0, 0, 2001), T(150, 64, 0, 2048)] + ARSENAL),
    # 4: nothing but the player start (rule 4)
    'start': ([ROOM(), dict(w=256, line_special=52)], [T(64, 0, 0, 1), T(150, 0, 0, 2001), T(150, 64, 0, 2048)] + ARSENAL),
    # 5: sector special 11 completes directly (room B hurts, exit at health <= 10)
    'sector11': ([ROOM(), dict(w=256, special=11, line_special=35)], [T(64, 0, 0, 1), T(300, 200, 270, 14)]),
    # boss death (E2M8, Doom 1): teleport line into a sealed closet where a cyberdemon stands on the destination
    'boss': ([ROOM(), dict(w=256, flip=True, line_special=97, line_tag=1), dict(w=256, wall=True, tag=1)],
             [T(64, 0, 0, 1), T(1408, 0, 0, 14), T(1408, 0, 0, 16), T(300, 140, 0, 14), T(300, -140, 0, 14)]),
    # Icon of Sin (MAP30): its death completes the level directly
    'brain': ([ROOM(), dict(w=256)], [T(64, 0, 0, 1), T(1100, 0, 180, 88), T(150, 0, 0, 2003), T(200, 0, 0, 2046), T(250, 0, 0, 2046)]),
    # nightmare and saved games: like walk
}
MAPS['night'] = MAPS['walk']

if __name__ == '__main__':
    out = sys.argv[1]
    maps = []
    for spec in sys.argv[2].split(','):
        nm, k = spec.split('=')
        rooms, things = MAPS[k]
        maps.append((nm, build(rooms, things)))
    wad(out, maps)
