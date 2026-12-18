#!/usr/bin/env python3
"""Builds tests/paintlab.wad: three one-room maps (MAP01..MAP03) for test recordings."""
import struct, sys

def lump8(n): return n.encode().ljust(8, b'\0')

def room_map(things, light=176, half=768, floor='FLOOR4_8', ceil='CEIL3_5', tex='STARTAN3'):
    h = half
    verts = [(-h,-h),(-h,h),(h,h),(h,-h),(0,h),(0,-h)]
    # lines clockwise so that the right (front) side is inside
    lines = [(0,1),(1,2),(2,3),(3,0)]
    L = b''.join(struct.pack('<hhhhhhh', a, b, 1, 0, 0, i, -1) for i,(a,b) in enumerate(lines))
    S = b''.join(struct.pack('<hh8s8s8sh', 0, 0, lump8('-'), lump8('-'), lump8(tex), 0) for _ in lines)
    V = b''.join(struct.pack('<hh', x, y) for x,y in verts)
    def ang(a, b):
        (x1,y1),(x2,y2) = verts[a], verts[b]
        if x2 > x1: return 0
        if y2 > y1: return 0x4000
        if x2 < x1: return 0x8000
        return 0xC000
    segs = [  # east subsector
        (4,2,1,768), (2,3,2,0), (3,5,3,0),
        # west subsector
        (5,0,3,768), (0,1,0,0), (1,4,1,0)]
    G = b''.join(struct.pack('<hhhhhh', a, b, ang(a,b) - 0x10000 if ang(a,b) >= 0x8000 else ang(a,b), ln, 0, off) for a,b,ln,off in segs)
    SS = struct.pack('<hh', 3, 0) + struct.pack('<hh', 3, 3)
    N = struct.pack('<hhhh', 0, 0, 0, 1) + struct.pack('<hhhh', h, -h, 0, h) + struct.pack('<hhhh', h, -h, -h, 0) + struct.pack('<HH', 0x8000, 0x8001)
    SE = struct.pack('<hh8s8shhh', 0, 256, lump8(floor), lump8(ceil), light, 0, 0)
    R = b'\0'
    # blockmap
    ox, oy = -h - 8, -h - 8
    cols = rows = (2*h + 16) // 128 + 1
    blocks = []
    for by in range(rows):
        for bx in range(cols):
            x0, y0 = ox + bx*128, oy + by*128
            x1, y1 = x0 + 127, y0 + 127
            lst = []
            for i,(a,b) in enumerate(lines):
                (ax,ay),(bx2,by2) = verts[a], verts[b]
                if max(ax,bx2) < x0 or min(ax,bx2) > x1 or max(ay,by2) < y0 or min(ay,by2) > y1: continue
                lst.append(i)
            blocks.append(lst)
    off = 4 + len(blocks)
    offs, data = [], []
    for lst in blocks:
        offs.append(off)
        words = [0] + lst + [-1]
        data += words
        off += len(words)
    B = struct.pack('<hhhh', ox, oy, cols, rows) + b''.join(struct.pack('<H', o) for o in offs) + b''.join(struct.pack('<h', w) for w in data)
    T = b''.join(struct.pack('<hhhhh', *t) for t in things)
    return [('THINGS',T),('LINEDEFS',L),('SIDEDEFS',S),('VERTEXES',V),('SEGS',G),('SSECTORS',SS),('NODES',N),('SECTORS',SE),('REJECT',R),('BLOCKMAP',B)]

ALL = 7
AMB = 8
maps = {
 # win by surrender: a few monsters in front, some items
 'MAP01': room_map([
    (0,-600,90,1,ALL),
    (-300,300,270,3004,ALL),(0,400,270,3004,ALL),(300,300,270,3004,ALL),
    (-200,600,270,3001,ALL),(200,600,270,3001,ALL),(0,650,270,9,ALL),
    (400,500,270,3006,ALL),(-450,450,270,3002,ALL),
    (-100,250,0,2035,ALL),(120,350,0,2035,ALL),
    (-300,-500,0,2001,ALL),(300,-500,0,2007,ALL),(0,-400,0,8,ALL),(500,-500,0,2025,ALL),(-500,-500,0,2012,ALL),
 ]),
 # storm: deaf monsters in the corners, facing the walls
 'MAP02': room_map([
    (0,0,90,1,ALL),
    (680,680,45,3001,ALL|AMB),(-680,680,135,3001,ALL|AMB),(680,-680,315,3004,ALL|AMB),(-680,-680,225,3004,ALL|AMB),
 ], light=144),
 # covered: many monsters, a BFG pickup, a dark room
 'MAP03': room_map([
    (0,-650,90,1,ALL),
    (-500,500,270,3001,ALL),(-250,550,270,3001,ALL),(0,600,270,3001,ALL),(250,550,270,3001,ALL),(500,500,270,3001,ALL),
    (-400,300,270,9,ALL),(400,300,270,9,ALL),(0,350,270,65,ALL),(-600,0,0,3005,ALL),(600,650,270,3003,ALL),
    (-150,0,0,2035,ALL),(150,100,0,2035,ALL),(0,-450,0,2006,ALL),(-600,-600,0,2025,ALL),
 ], light=96),
}

out = []
for name in ['MAP01','MAP02','MAP03']:
    out.append((name, b''))
    out += maps[name]
data = b''
dirents = []
pos = 12
for n, d in out:
    dirents.append((pos, len(d), n))
    data += d
    pos += len(d)
wad = b'PWAD' + struct.pack('<ii', len(out), pos) + data + b''.join(struct.pack('<ii', p, l) + lump8(n) for p,l,n in dirents)
open(sys.argv[1] if len(sys.argv) > 1 else 'tests/paintlab.wad', 'wb').write(wad)
print('ok', len(wad))
