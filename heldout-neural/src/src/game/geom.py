"""Math of chapter 02 and the geometric tests of chapter 05, as network layers."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, relu, eq, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, iabs, lookup, onehot, vmin, vmax, udiv_bits, bcast, matvec, vsum, _bound)
from .defs import SINE, TANGENT, ATAN, RNDTABLE, FU, ANG90, ANG180, ANG270

M = None  # the map, set by build


def P_Random(c):
    r = lowbits(c.g('rnd') + 1, 8)
    c.s('rnd', r)
    return lookup(RNDTABLE, r, split=0)


def finesine(idx):
    return lookup(SINE, idx, split=64)


def finecosine(idx):
    return lookup(SINE, cv(idx) + 2048, split=64)


def fine_idx(angle):
    return shr(angle, 19)


def ang_add(a, b):
    return wrapu32(cv(a) + b)


def approx_dist(dx, dy):
    ax, ay = iabs(dx), iabs(dy)
    mn = vmin(ax, ay)
    return wrap32(ax + ay - shr(mn, 1))


def slope_div(num, den):
    """chapter 02 §5 partial angle index; num, den unsigned sizes"""
    num8 = lowbits(cv(num) * 8, 32)
    d = shr(den, 8)
    small = lt(den, 512)
    dsafe = _bound(vmax(d, 1), 1, None)
    n2 = vmin(num8, dsafe * 2049)
    q = udiv_bits(_bound(n2, 0, None), dsafe, 12)
    q = vmin(q, 2048)
    return sel(small, 2048, q)


def point_to_angle(x1, y1, x2, y2):
    dx = wrap32(cv(x2) - x1)
    dy = wrap32(cv(y2) - y1)
    return point_to_angle_d(dx, dy)


def point_to_angle_d(dx, dy):
    ax, ay = iabs(dx), iabs(dy)
    xneg = lt(dx, 0)
    yneg = lt(dy, 0)
    big = gt(ax, ay)
    longer = sel(big, ax, ay)
    shorter = sel(big, ay, ax)
    t = lookup(ATAN, slope_div(shorter, longer), split=64)
    # octant table: (xneg, yneg, big) -> base, sign
    # idx = xneg*4 + yneg*2 + big
    base = np.zeros(8, np.int64)
    sgn = np.zeros(8, np.int64)
    tab = {(0, 0, 1): (0, 1), (0, 0, 0): (ANG90 - 1, -1), (1, 0, 0): (ANG90, 1), (1, 0, 1): (ANG180 - 1, -1),
           (1, 1, 1): (ANG180, 1), (1, 1, 0): (ANG270 - 1, -1), (0, 1, 0): (ANG270, 1), (0, 1, 1): (0, -1)}
    for (a, b, cc), (bs, sg) in tab.items():
        base[a * 4 + b * 2 + cc] = bs
        sgn[a * 4 + b * 2 + cc] = sg
    k = xneg * 4 + yneg * 2 + big
    bs = lookup(base, k, split=0)
    sg = lookup(sgn, k, split=0)
    ang = wrapu32(bs + mul(sg, t))
    zero = b_and(eq(dx, 0), eq(dy, 0))
    return sel(zero, 0, ang)


def along(angle, length):
    """x, y of a length along an angle (chapter 00)"""
    i = fine_idx(angle)
    return fixmul(length, finecosine(i)), fixmul(length, finesine(i))


# ------------------------------------------------------------ sides
def side_11(px, py, lx, ly, ldx, ldy):
    """§1.1 side of a line: 1 = back. lx.. may be constant vectors; px, py dynamic (scalar or vector)."""
    lx, ly, ldx, ldy = cv(lx), cv(ly), cv(ldx), cv(ldy)
    n = max(lx.n, cv(px).n)
    vert = eq(ldx, 0)
    horiz = b_and(b_not(vert), eq(ldy, 0))
    # vertical
    xle = le(px, lx)
    sv = sel(gt(ldy, 0), xle, b_not(xle))
    yle = le(py, ly)
    sh = sel(gt(ldx, 0), b_not(yle), yle)
    dx = wrap32(cv(px) - lx)
    dy = wrap32(cv(py) - ly)
    A = fixmul(shr(ldy, 16), dx)
    B = fixmul(dy, shr(ldx, 16))
    sd = b_not(lt(B, A))
    zero = b_and(vert, eq(ldy, 0))
    r = sel(vert, sv, sel(horiz, sh, sd))
    return sel(zero, 0, r)


def side_12(px, py, lx, ly, ldx, ldy, bsp=False):
    """§1.2 side of a trace (P_PointOnDivlineSide); bsp=True gives §1.3 (R_PointOnSide)."""
    lx, ly, ldx, ldy = cv(lx), cv(ly), cv(ldx), cv(ldy)
    vert = eq(ldx, 0)
    horiz = b_and(b_not(vert), eq(ldy, 0))
    xle = le(px, lx)
    sv = sel(gt(ldy, 0), xle, b_not(xle))
    yle = le(py, ly)
    sh = sel(gt(ldx, 0), b_not(yle), yle)
    dx = wrap32(cv(px) - lx)
    dy = wrap32(cv(py) - ly)
    nneg = lt(ldx, 0) + lt(ldy, 0) + lt(dx, 0) + lt(dy, 0)
    odd = lowbits(nneg, 1)
    # odd: back if exactly one of ldy, dx negative
    s_odd = b_xor_(lt(ldy, 0), lt(dx, 0))
    if bsp:
        A = fixmul(shr(ldy, 16), dx)
        B = fixmul(dy, shr(ldx, 16))
    else:
        A = fixmul(shr(ldy, 8), shr(dx, 8))
        B = fixmul(shr(dy, 8), shr(ldx, 8))
    s_ev = b_not(lt(B, A))
    sd = sel(odd, s_odd, s_ev)
    zero = b_and(vert, eq(ldy, 0))
    r = sel(vert, sv, sel(horiz, sh, sd))
    return sel(zero, 0, r)


def b_xor_(a, b):
    return dsl.b_xor(a, b)


def side_sight(px, py, lx, ly, ldx, ldy):
    """§13.3: returns 0 front, 1 back, 2 on the line"""
    lx, ly, ldx, ldy = cv(lx), cv(ly), cv(ldx), cv(ldy)
    vert = b_or(eq(ldx, 0), b_and(eq(ldx, 0), eq(ldy, 0)))
    horiz = b_and(b_not(vert), eq(ldy, 0))
    on_v = eq(px, lx)
    xle = le(px, lx)
    sv = sel(on_v, 2, sel(gt(ldy, 0), xle, b_not(xle)))
    on_h = eq(px, ly)
    yle = le(py, ly)
    sh = sel(on_h, 2, sel(gt(ldx, 0), b_not(yle), yle))
    dx = shr(wrap32(cv(px) - lx), 16)
    dy = shr(wrap32(cv(py) - ly), 16)
    A = wrap32(mul(shr(ldy, 16), dx))
    B = wrap32(mul(dy, shr(ldx, 16)))
    sd = sel(lt(B, A), 0, sel(eq(B, A), 2, 1))
    return sel(vert, sv, sel(horiz, sh, sd))


def intercept_frac(x, y, p, q, u, v, r, s, qbits=31):
    """§1.4 crossing fraction of line (u,v,r,s) along trace (x,y,p,q)."""
    num = wrap32(fixmul(shr(wrap32(cv(u) - x), 8), s) + fixmul(shr(wrap32(cv(y) - v), 8), r))
    den = wrap32(fixmul(shr(s, 8), p) - fixmul(shr(r, 8), q))
    f = dsl.fixdiv(num, den, qbits)
    return sel(eq(den, 0), 0, f)


# ------------------------------------------------------------ BSP
_bsp = None


def bsp_tables():
    global _bsp
    if _bsp is not None:
        return _bsp
    m = M
    nn = m.nnodes
    rows, cols, vals = [], [], []
    const = np.zeros(len(m.ss_count), np.int64)
    if nn == 0:
        _bsp = None
        return None

    def walk(node, path):
        for side in (0, 1):
            ch = int(m.nd_child[node, side])
            p2 = path + [(node, side)]
            if ch & 0x8000:
                ss = ch & 0x7fff
                for nd, sd in p2:
                    # mismatch if s_nd != sd: sd==0 -> s; sd==1 -> 1 - s
                    rows.append(ss)
                    cols.append(nd)
                    vals.append(1 if sd == 0 else -1)
                    if sd == 1:
                        const[ss] += 1
            else:
                walk(ch, p2)

    import sys
    sys.setrecursionlimit(100000)
    walk(nn - 1, [])
    _bsp = (np.array(rows), np.array(cols), np.array(vals), const)
    return _bsp


def point_subsector(px, py):
    """one-hot over subsectors (scalar point)"""
    m = M
    nss = len(m.ss_count)
    if m.nnodes == 0:
        a = np.zeros(nss, np.int64)
        a[0] = 1
        return V.const(a)
    rows, cols, vals, const = bsp_tables()
    s = side_12(px, py, m.nd_x, m.nd_y, m.nd_dx, m.nd_dy, bsp=True)
    mism = matvec(rows, cols, vals, s, nss) + const
    return eq(mism, 0)


def ss_to_sector_onehot(oh_ss):
    m = M
    nss = len(m.ss_count)
    return matvec(m.ss_sector, np.arange(nss), np.ones(nss), oh_ss, m.nsec)


def point_sector(px, py):
    """(sector index, one-hot over sectors)"""
    oh = ss_to_sector_onehot(point_subsector(px, py))
    idx = matvec(np.zeros(M.nsec), np.arange(M.nsec), np.arange(M.nsec), oh, 1)
    return idx, oh


def blockcoord(x, org):
    """column/row of a position: (x - origin) >> 23 with wraparound"""
    return shr(wrap32(cv(x) - org), 23)
