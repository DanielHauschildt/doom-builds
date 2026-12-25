# python3 -I mkmap.py <iwad> <out.wad> <MAPNAME> <special of the middle line> '<things as json: [[x,y,angle,type],..]>'
# A test map: two rooms side by side with a two-sided line at x=256. Sizes from the environment: E (east end, 1024) and N (north end, 1024).
import sys, struct, json, math, os
iw, out, name, spec, things = sys.argv[1:6]; spec = int(spec); things = json.loads(things)
E = int(os.environ.get('E', '1024')); N = int(os.environ.get('N', '1024'))
w = open(iw, 'rb').read(); n, o = struct.unpack('<ii', w[4:12])
V = [(0, 0), (256, 0), (E, 0), (E, N), (256, N), (0, N)]
L = [(1, 0, 0, -1, 0), (0, 5, 0, -1, 0), (5, 4, 0, -1, 0), (4, 3, 1, -1, 0), (3, 2, 1, -1, 0), (2, 1, 1, -1, 0), (1, 4, 0, 1, spec)]
sides = []; lines = []
for a, b, r, l, s in L:
    if l < 0: sides.append((r, 'BROWN1')); lines.append((a, b, 1, s, 0, len(sides) - 1, -1))
    else: sides.append((1, '-')); sides.append((0, '-')); lines.append((a, b, 4, s, 0, len(sides) - 2, len(sides) - 1))
def nm(s): return s.encode().ljust(8, b'\0')
def seg(a, b, l, s):
    x = V[b][0] - V[a][0]; y = V[b][1] - V[a][1]; return struct.pack('<hhhhhh', a, b, ((int(math.atan2(y, x) / (2 * math.pi) * 65536) + 32768) & 65535) - 32768, l, s, 0)
segs = [seg(1, 0, 0, 0), seg(0, 5, 1, 0), seg(5, 4, 2, 0), seg(4, 1, 6, 1), seg(4, 3, 3, 0), seg(3, 2, 4, 0), seg(2, 1, 5, 0), seg(1, 4, 6, 0)]
ss = struct.pack('<hhhh', 4, 0, 4, 4)
node = struct.pack('<hhhh8hHH', 256, 0, 0, N, N, 0, 256, E, N, 0, 0, 256, 0x8001, 0x8000)
sec = struct.pack('<hh8s8shhh', 0, 256, nm('FLOOR4_8'), nm('CEIL3_5'), 160, 0, 0) + struct.pack('<hh8s8shhh', 0, 256, nm('FLOOR4_8'), nm('CEIL3_5'), 192, 0, 0)
bw = E // 128 + 1; bh = N // 128 + 1; pos = 4 + bw * bh; body = []; off = []
for r in range(bh):
    for c in range(bw):
        x0 = -8 + c * 128; y0 = -8 + r * 128; l = []
        for i, (a, b, *_) in enumerate(lines):
            xa, ya = V[a]; xb, yb = V[b]
            if max(xa, xb) >= x0 and min(xa, xb) < x0 + 128 and max(ya, yb) >= y0 and min(ya, yb) < y0 + 128: l.append(i)
        off.append(pos + len(body)); body += [0] + l + [-1]
bm = struct.pack('<%dh' % (4 + len(off) + len(body)), -8, -8, bw, bh, *off, *body)
lumps = [(name, b''), ('THINGS', b''.join(struct.pack('<5h', *t, 7) for t in things)), ('LINEDEFS', b''.join(struct.pack('<7h', *l) for l in lines)),
         ('SIDEDEFS', b''.join(struct.pack('<hh8s8s8sh', 0, 0, nm('-'), nm('-'), nm(t), s) for s, t in sides)), ('VERTEXES', b''.join(struct.pack('<hh', *v) for v in V)),
         ('SEGS', b''.join(segs)), ('SSECTORS', ss), ('NODES', node), ('SECTORS', sec), ('REJECT', b'\0'), ('BLOCKMAP', bm)]
d = w[o:o + n * 16]; data = w[:o]
while len(data) % 4: data += b'\0'
for k, b in lumps:
    d += struct.pack('<ii8s', len(data), len(b), nm(k)); data += b
    while len(data) % 4: data += b'\0'
data = data[:4] + struct.pack('<ii', n + len(lumps), len(data)) + data[12:]
open(out, 'wb').write(data + d)
