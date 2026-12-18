#!/usr/bin/env python3
"""Builds a PWAD with test maps made of rectangular rooms in a row (west to east).

A map is a dict:
  name: 'E1M1' / 'MAP01'
  y0, y1: common south/north edge
  rooms: list of dicts {x0, x1, floor, ceil, light, special, tag, floorpic, ceilpic}
         (room i spans x0..x1; rooms must touch: rooms[i].x1 == rooms[i+1].x0)
  joins: optional list (one per boundary) of dicts {flags, special, tag}
  things: list of (x, y, angle, doomednum, flags)
"""
import struct, sys, json

def lumpname(n):
    return n.encode('ascii')[:8].ljust(8, b'\0')

def build_map(m):
    rooms = m['rooms']; y0 = m['y0']; y1 = m['y1']
    n = len(rooms)
    xs = [r['x0'] for r in rooms] + [rooms[-1]['x1']]
    # vertices: for each x boundary, (x, y0) and (x, y1)
    verts = []
    for x in xs:
        verts += [(x, y0), (x, y1)]
    vlo = lambda i: 2 * i      # (xs[i], y0)
    vhi = lambda i: 2 * i + 1  # (xs[i], y1)
    sectors = []
    for r in rooms:
        sectors.append(struct.pack('<hh8s8shhh', r.get('floor', 0), r.get('ceil', 128),
            lumpname(r.get('floorpic', 'FLOOR4_8')), lumpname(r.get('ceilpic', 'CEIL3_5')),
            r.get('light', 192), r.get('special', 0), r.get('tag', 0)))
    sides = []
    def side(sec, upper='-', lower='-', mid='-'):
        sides.append(struct.pack('<hh8s8s8sh', 0, 0, lumpname(upper), lumpname(lower), lumpname(mid), sec))
        return len(sides) - 1
    lines = []  # (v1, v2, flags, special, tag, front, back)
    segs_of = [[] for _ in range(n)]
    def seg(v1, v2, line, sidenum, room):
        segs_of[room].append((v1, v2, line, sidenum))
    joins = m.get('joins', [{}] * (n - 1))
    wall = m.get('wall', 'STARTAN3')
    for i in range(n + 1):
        if i == 0:
            s = side(0, mid=wall); lines.append((vlo(0), vhi(0), 1, 0, 0, s, -1)); seg(vlo(0), vhi(0), len(lines)-1, 0, 0)
        elif i == n:
            s = side(n-1, mid=wall); lines.append((vhi(n), vlo(n), 1, 0, 0, s, -1)); seg(vhi(n), vlo(n), len(lines)-1, 0, n-1)
        else:
            j = joins[i-1]
            f = side(i-1, upper=wall, lower=wall, mid=j.get('mid', '-')); b = side(i, upper=wall, lower=wall, mid=j.get('mid', '-'))
            lines.append((vhi(i), vlo(i), 4 | j.get('flags', 0), j.get('special', 0), j.get('tag', 0), f, b))
            ln = len(lines)-1
            seg(vhi(i), vlo(i), ln, 0, i-1)
            seg(vlo(i), vhi(i), ln, 1, i)
    for i in range(n):
        s = side(i, mid=wall); lines.append((vlo(i+1), vlo(i), 1, 0, 0, s, -1)); seg(vlo(i+1), vlo(i), len(lines)-1, 0, i)  # south, westward
        s = side(i, mid=wall); lines.append((vhi(i), vhi(i+1), 1, 0, 0, s, -1)); seg(vhi(i), vhi(i+1), len(lines)-1, 0, i)  # north, eastward
    import math
    segbytes = []; ssectors = []
    for i in range(n):
        first = len(segbytes)
        for (v1, v2, ln, sd) in segs_of[i]:
            (ax, ay), (bx, by) = verts[v1], verts[v2]
            ang = int(round(math.atan2(by - ay, bx - ax) / (2 * math.pi) * 65536)) & 0xffff
            segbytes.append(struct.pack('<hhHhhh', v1, v2, ang, ln, sd, 0))
        ssectors.append(struct.pack('<hh', len(segs_of[i]), first))
    # nodes: chain splitting at boundaries
    nodes = []
    def bbox(lo, hi):  # rooms lo..hi inclusive: top, bottom, left, right
        return (y1, y0, xs[lo], xs[hi+1])
    def build(lo, hi):
        if lo == hi: return 0x8000 | lo
        mid = (lo + hi) // 2
        right = build(mid+1, hi); left = build(lo, mid)
        x = xs[mid+1]
        nodes.append(struct.pack('<hhhh4h4hHH', x, y0, 0, y1 - y0, *bbox(mid+1, hi), *bbox(lo, mid), right, left))
        return len(nodes) - 1
    if n > 1: build(0, n-1)
    # blockmap
    minx = min(xs) - 8; miny = y0 - 8
    cols = (max(xs) + 8 - minx) // 128 + 1; rows = (y1 + 8 - miny) // 128 + 1
    blocks = [[] for _ in range(cols * rows)]
    for li, (v1, v2, *_ ) in enumerate(lines):
        (ax, ay), (bx, by) = verts[v1], verts[v2]
        bx0 = (min(ax, bx) - minx) // 128; bx1 = (max(ax, bx) - minx) // 128
        by0 = (min(ay, by) - miny) // 128; by1 = (max(ay, by) - miny) // 128
        for cy in range(by0, by1 + 1):
            for cx in range(bx0, bx1 + 1):
                blocks[cy * cols + cx].append(li)
    header = 4 + cols * rows
    offs = []; data = []
    pos = header
    for b in blocks:
        offs.append(pos)
        lst = [0] + b + [-1]
        data += lst; pos += len(lst)
    bmap = struct.pack('<hhhh', minx, miny, cols, rows) + b''.join(struct.pack('<H', o) for o in offs) + b''.join(struct.pack('<h', v) for v in data)
    nsec = len(sectors)
    rej = bytearray((nsec * nsec + 7) // 8)
    for a, b in m.get('reject', []):
        for (i, j) in ((a, b), (b, a)):
            bit = i * nsec + j
            rej[bit >> 3] |= 1 << (bit & 7)
    reject = bytes(rej)
    things = b''.join(struct.pack('<hhhhh', *t) for t in m['things'])
    linedefs = b''.join(struct.pack('<hhhhhhh', v1, v2, fl, sp, tg, f, b) for (v1, v2, fl, sp, tg, f, b) in lines)
    vertexes = b''.join(struct.pack('<hh', x, y) for (x, y) in verts)
    return [(m['name'], b''), ('THINGS', things), ('LINEDEFS', linedefs), ('SIDEDEFS', b''.join(sides)),
            ('VERTEXES', vertexes), ('SEGS', b''.join(segbytes)), ('SSECTORS', b''.join(ssectors)),
            ('NODES', b''.join(nodes)), ('SECTORS', b''.join(sectors)), ('REJECT', reject), ('BLOCKMAP', bmap)]

def write_wad(path, maps):
    lumps = []
    for m in maps: lumps += build_map(m)
    out = bytearray(b'PWAD' + struct.pack('<ii', len(lumps), 0))
    dirents = []
    for name, data in lumps:
        dirents.append((len(out), len(data), name)); out += data
    diroff = len(out)
    for off, size, name in dirents: out += struct.pack('<ii', off, size) + lumpname(name)
    struct.pack_into('<i', out, 8, diroff)
    open(path, 'wb').write(out)

if __name__ == '__main__':
    maps = json.load(open(sys.argv[1]))
    write_wad(sys.argv[2], maps)
