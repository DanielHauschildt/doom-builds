#!/usr/bin/env python3
"""Reference P_CheckSight on the WAD data (spec 05 §13).
usage: sightpy.py MAP01 x1 y1 z1 h1  x2 y2 z2 h2   (map units, may be fractional)"""
import struct, sys
FRAC = 65536
w = open('/home/doombuild59/spec/iwads/freedoom2.wad', 'rb').read()
n, o = struct.unpack('<ii', w[4:12])
d = [struct.unpack('<ii8s', w[o + 16 * i:o + 16 * i + 16]) for i in range(n)]
names = [x[2].rstrip(b'\0').decode() for x in d]
m = names.index(sys.argv[1])
def L(nm):
    for i in range(m + 1, m + 12):
        if names[i] == nm:
            return w[d[i][0]:d[i][0] + d[i][1]]
V = L('VERTEXES'); vs = [(a * FRAC, b * FRAC) for a, b in struct.iter_unpack('<hh', V)]
lines = [struct.unpack('<hhhhhhh', x) for x in (L('LINEDEFS')[i:i + 14] for i in range(0, len(L('LINEDEFS')), 14))]
sides = [struct.unpack('<hh8s8s8sh', L('SIDEDEFS')[i:i + 30])[5] for i in range(0, len(L('SIDEDEFS')), 30)]
secs = [struct.unpack('<hh', L('SECTORS')[i:i + 4]) for i in range(0, len(L('SECTORS')), 26)]
segs = [struct.unpack('<hhhhhh', L('SEGS')[i:i + 12]) for i in range(0, len(L('SEGS')), 12)]
ssec = [struct.unpack('<hh', L('SSECTORS')[i:i + 4]) for i in range(0, len(L('SSECTORS')), 4)]
nodes = [struct.unpack('<hhhh8hHH', L('NODES')[i:i + 28]) for i in range(0, len(L('NODES')), 28)]
reject = L('REJECT')
def s32(v):
    v &= 0xffffffff
    return v - (1 << 32) if v & 0x80000000 else v
def fixdiv(a, b):
    if (abs(a) >> 14) >= abs(b):
        return -0x80000000 if (a ^ b) < 0 else 0x7fffffff
    q = abs(a) * FRAC // abs(b)
    return -q if (a ^ b) < 0 else q
def divline_side(x, y, nx, ny, ndx, ndy):
    if ndx == 0:
        if x == nx: return 2
        if x <= nx: return 1 if ndy > 0 else 0
        return 1 if ndy < 0 else 0
    if ndy == 0:
        if x == ny: return 2
        if y <= ny: return 1 if ndx < 0 else 0
        return 1 if ndx > 0 else 0
    dx = x - nx; dy = y - ny
    left = s32((ndy >> 16) * (dx >> 16)); right = s32((dy >> 16) * (ndx >> 16))
    if right < left: return 0
    if left == right: return 2
    return 1
def intercept(sx, sy, sdx, sdy, lx, ly, ldx, ldy):
    den = s32((ldy >> 8) * sdx // FRAC * 1) if False else None
    # FixedMul(v1->dy>>8, v2->dx) - FixedMul(v1->dx>>8, v2->dy), v2 = strace, v1 = line
    def fm(a, b): return s32((a * b) >> 16)
    den = fm(ldy >> 8, sdx) - fm(ldx >> 8, sdy)
    if den == 0: return 0
    num = fm((lx - sx) >> 8, ldy) + fm((sy - ly) >> 8, ldx)
    return fixdiv(num, den)
class S: pass
def check(x1, y1, z1, h1, sec1, x2, y2, z2, h2, sec2):
    ns = len(secs)
    pn = sec1 * ns + sec2
    if pn // 8 < len(reject) and reject[pn // 8] & (1 << (pn & 7)):
        return False, 'reject'
    zst = z1 + h1 - (h1 >> 2)
    return check_key(x1, y1, zst, z2 + h2 - zst, z2 - zst, x2, y2)
def check_key(x1, y1, zst, top, bot, x2, y2):
    st = S()
    st.z, st.top, st.bot = zst, top, bot
    st.x, st.y, st.dx, st.dy = x1, y1, x2 - x1, y2 - y1
    done = set()
    blk = []
    def sub(num):
        cnt, first = ssec[num]
        for i in range(first, first + cnt):
            v1, v2, ang, li, side, off = segs[i]
            if li in done: continue
            done.add(li)
            a, b, fl = lines[li][0], lines[li][1], lines[li][2]
            (ax, ay), (bx, by) = vs[a], vs[b]
            s1 = divline_side(ax, ay, st.x, st.y, st.dx, st.dy); s2 = divline_side(bx, by, st.x, st.y, st.dx, st.dy)
            if s1 == s2: continue
            s1 = divline_side(st.x, st.y, ax, ay, bx - ax, by - ay); s2 = divline_side(x2, y2, ax, ay, bx - ax, by - ay)
            if s1 == s2: continue
            if not fl & 4 or lines[li][6] == -1:
                blk.append(('onesided', li)); return False
            fs = secs[sides[lines[li][5 + side]]]; bs = secs[sides[lines[li][6 - side]]]
            if fs == bs: continue
            ot = min(fs[1], bs[1]) * FRAC; ob = max(fs[0], bs[0]) * FRAC
            if ob >= ot: blk.append(('closed', li)); return False
            fr = intercept(st.x, st.y, st.dx, st.dy, ax, ay, bx - ax, by - ay)
            if fs[0] != bs[0]:
                sl = fixdiv(ob - st.z, fr)
                if sl > st.bot: st.bot = sl
            if fs[1] != bs[1]:
                sl = fixdiv(ot - st.z, fr)
                if sl < st.top: st.top = sl
            if st.top <= st.bot: blk.append(('window', li)); return False
        return True
    def bsp(num):
        if num & 0x8000:
            return sub(0 if num == 0xffff else num & 0x7fff)
        nd = nodes[num]
        nx, ny, ndx, ndy = (v * FRAC for v in nd[:4])
        side = divline_side(st.x, st.y, nx, ny, ndx, ndy)
        if side == 2: side = 0
        if not bsp(nd[12 + side]): return False
        if side == divline_side(x2, y2, nx, ny, ndx, ndy): return True
        return bsp(nd[12 + (side ^ 1)])
    r = bsp(len(nodes) - 1) if nodes else sub(0)
    return r, blk
def sector_at(x, y):
    num = len(nodes) - 1
    while not num & 0x8000:
        nd = nodes[num]
        nx, ny, ndx, ndy = (v * FRAC for v in nd[:4])
        # point on node side (§1.3)
        if ndx == 0: side = (1 if ndy > 0 else 0) if x <= nx else (1 if ndy < 0 else 0)
        elif ndy == 0: side = (1 if ndx < 0 else 0) if y <= ny else (1 if ndx > 0 else 0)
        else:
            dx = x - nx; dy = y - ny
            left = s32((ndy >> 16) * dx); right = s32(dy * (ndx >> 16))
            side = 0 if right < left else 1
        num = nd[12 + side]
    cnt, first = ssec[num & 0x7fff]
    v1, v2, ang, li, side, off = segs[first]
    return sides[lines[li][5 + side]]
if __name__ == '__main__':
    a = [float(v) for v in sys.argv[2:10]]
    x1, y1, z1, h1, x2, y2, z2, h2 = [int(round(v * FRAC)) for v in a]
    s1, s2 = sector_at(x1, y1), sector_at(x2, y2)
    print('sectors', s1, s2, check(x1, y1, z1, h1, s1, x2, y2, z2, h2, s2))
