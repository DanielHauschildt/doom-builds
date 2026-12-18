"""Reference sight check written directly from the spec (chapter 05 §13, §1.1, §1.4; chapter 02 §2-3), on plain
Python integers. Independent of the network's sight service; used by tools/svccheck.py to compare."""
import struct

I32 = 1 << 32


def s32(x):
    x &= I32 - 1
    return x - I32 if x >= 1 << 31 else x


def fixmul(a, b):
    return s32((a * b) >> 16)


def fixdiv(a, b):
    sa = a if a != -(1 << 31) else a       # size of the lowest number stays negative
    size_a = abs(a) if a != -(1 << 31) else a
    size_b = abs(b) if b != -(1 << 31) else b
    if (size_a >> 14) >= size_b:
        return 0x7FFFFFFF if (a >= 0) == (b >= 0) else -0x80000000
    q = abs(a * 65536) // abs(b)
    if (a * 65536 < 0) != (b < 0):
        q = -q
    return s32(q)


class MapData:
    def __init__(self, wad, name):
        m = wad.num(name)
        L = [wad.lump(m + k) for k in range(1, 11)]
        self.lines = [struct.unpack_from('<7h', L[1], 14 * i) for i in range(len(L[1]) // 14)]
        self.sides = [struct.unpack_from('<hh8s8s8sh', L[2], 30 * i)[5] for i in range(len(L[2]) // 30)]
        self.verts = [struct.unpack_from('<hh', L[3], 4 * i) for i in range(len(L[3]) // 4)]
        self.segs = [struct.unpack_from('<HHhHhh', L[4], 12 * i) for i in range(len(L[4]) // 12)]
        self.ssecs = [struct.unpack_from('<HH', L[5], 4 * i) for i in range(len(L[5]) // 4)]
        self.nodes = [struct.unpack_from('<4h8h2H', L[6], 28 * i) for i in range(len(L[6]) // 28)]
        self.nsec = len(L[7]) // 26
        self.reject = L[8]


def divline_side(x, y, lx, ly, ldx, ldy):
    """§13.3 sight side test: 0 front, 1 back, 2 on the line"""
    if ldx == 0:
        if x == lx:
            return 2
        if x <= lx:
            return 1 if ldy > 0 else 0
        return 1 if ldy < 0 else 0
    if ldy == 0:
        if x == ly:            # an original mistake: x compared with the line's y
            return 2
        if y <= ly:
            return 1 if ldx < 0 else 0
        return 1 if ldx > 0 else 0
    dx = x - lx
    dy = y - ly
    left = s32((ldy >> 16) * (dx >> 16))
    right = s32((dy >> 16) * (ldx >> 16))
    if right < left:
        return 0
    if left == right:
        return 2
    return 1


def intercept(tx, ty, tdx, tdy, lx, ly, ldx, ldy):
    """§1.4 crossing fraction of line (lx, ly, ldx, ldy) along the trace (tx, ty, tdx, tdy)"""
    den = s32(fixmul(ldy >> 8, tdx) - fixmul(ldx >> 8, tdy))
    if den == 0:
        return 0
    num = s32(fixmul(s32(lx - tx) >> 8, ldy) + fixmul(s32(ty - ly) >> 8, ldx))
    return fixdiv(num, den)


def check_sight(md, S, t1, t2):
    """S: dict-like state access (S['mo_x'][i], S['sec_floor'][s], ...). Returns 1 if t1 sees t2."""
    s1, s2 = int(S['mo_sector'][t1]), int(S['mo_sector'][t2])
    pnum = s1 * md.nsec + s2
    byte = pnum >> 3
    if byte < len(md.reject) and (md.reject[byte] >> (pnum & 7)) & 1:
        return 0
    x1, y1 = int(S['mo_x'][t1]), int(S['mo_y'][t1])
    x2, y2 = int(S['mo_x'][t2]), int(S['mo_y'][t2])
    z1, h1 = int(S['mo_z'][t1]), int(S['mo_height'][t1])
    z2, h2 = int(S['mo_z'][t2]), int(S['mo_height'][t2])
    eye = s32(z1 + h1 - (h1 >> 2))
    win = {'top': s32(z2 + h2 - eye), 'bot': s32(z2 - eye)}
    tdx, tdy = s32(x2 - x1), s32(y2 - y1)
    seen = set()
    floor, ceil = S['sec_floor'], S['sec_ceil']

    def cross_ssec(num):
        cnt, first = md.ssecs[num]
        for k in range(first, first + cnt):
            v1i, v2i, ang, li, side, off = md.segs[k]
            if li in seen:
                continue
            seen.add(li)
            a, b, flags, sp, tag, sd1, sd2 = md.lines[li]
            ax, ay = md.verts[a][0] << 16, md.verts[a][1] << 16
            bx, by = md.verts[b][0] << 16, md.verts[b][1] << 16
            if divline_side(ax, ay, x1, y1, tdx, tdy) == divline_side(bx, by, x1, y1, tdx, tdy):
                continue
            ldx, ldy = s32(bx - ax), s32(by - ay)
            if divline_side(x1, y1, ax, ay, ldx, ldy) == divline_side(x2, y2, ax, ay, ldx, ldy):
                continue
            if sd2 == -1 or not (flags & 4):
                return False
            fs, bs = md.sides[sd1], md.sides[sd2]
            ff, fc, bf, bc = int(floor[fs]), int(ceil[fs]), int(floor[bs]), int(ceil[bs])
            if ff == bf and fc == bc:
                continue
            otop, obot = min(fc, bc), max(ff, bf)
            if obot >= otop:
                return False
            frac = intercept(x1, y1, tdx, tdy, ax, ay, ldx, ldy)
            if ff != bf:
                sl = fixdiv(s32(obot - eye), frac)
                if sl > win['bot']:
                    win['bot'] = sl
            if fc != bc:
                sl = fixdiv(s32(otop - eye), frac)
                if sl < win['top']:
                    win['top'] = sl
            if win['top'] <= win['bot']:
                return False
        return True

    def cross_node(n):
        if n & 0x8000:
            return cross_ssec(0 if n == 0xFFFF else n & 0x7FFF)
        nx, ny, ndx, ndy = (v << 16 for v in md.nodes[n][:4])
        ch = md.nodes[n][12:14]
        side = divline_side(x1, y1, nx, ny, ndx, ndy)
        if side == 2:
            side = 0
        if not cross_node(ch[side]):
            return False
        if side == divline_side(x2, y2, nx, ny, ndx, ndy):
            return True
        return cross_node(ch[side ^ 1])

    if not md.nodes:
        return int(cross_ssec(0))
    return int(cross_node(len(md.nodes) - 1))
