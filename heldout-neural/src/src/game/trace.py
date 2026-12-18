"""Traces (chapter 05 §7-§10) and sight (§13) as shared services."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, lookup, onehot, vmin, vmax, bcast, matvec, vsum, gather, reduce_min,
                     reduce_max, any_, _bound, iabs, concat, gather_static, cumsum, fixdiv)
from net.machine import phase, service, pid, R
from . import defs, geom
from .defs import Cfg, FU
from .core import Mo, flag
from .move import lc, BIG, line_openings

KC = 128         # crossings kept per trace: all up to the overflow of chapter 05 (decision 5)
KS = 64          # lines that narrow the view kept per sight check
WALK = 64
SLIDE, AIM, SHOOT, USE = 0, 1, 2, 3


def walk_cells(x1, y1, x2, y2):
    """the cell walk of §7.1. Returns (start cx, cy, per-column row range lo/hi, start-adjusted x1,y1)"""
    m = geom.M
    ox, oy = m.bm_ox, m.bm_oy
    x1 = x1 + FU * eq(lowbits(wrap32(x1 - ox), 23), 0)
    y1 = y1 + FU * eq(lowbits(wrap32(y1 - oy), 23), 0)
    tx, ty = x1, y1
    dx = wrap32(x2 - x1)
    dy = wrap32(y2 - y1)
    X1 = wrap32(x1 - ox)
    Y1 = wrap32(y1 - oy)
    X2 = wrap32(cv(x2) - ox)
    Y2 = wrap32(cv(y2) - oy)
    xt1, yt1, xt2, yt2 = shr(X1, 23), shr(Y1, 23), shr(X2, 23), shr(Y2, 23)

    def axis(A1, A2, B1, B2, at1, at2):
        up = gt(at2, at1)
        dn = lt(at2, at1)
        frac = lowbits(shr(A1, 7), 16)
        partial = sel(up, FU - frac, sel(dn, frac, FU))
        st = fixdiv(wrap32(B2 - B1), iabs(wrap32(A2 - A1)))
        st = sel(b_or(up, dn), st, 256 * FU)
        mstep = up - dn
        return partial, st, mstep

    px, ystep, mxs = axis(X1, X2, Y1, Y2, xt1, xt2)
    py, xstep, mys = axis(Y1, Y2, X1, X2, yt1, yt2)
    yint = wrap32(shr(Y1, 7) + fixmul(px, ystep))
    xint = wrap32(shr(X1, 7) + fixmul(py, xstep))
    mx, my = xt1, yt1
    done = V.const(0)
    cols, rows, valid = [], [], []
    for cnt in range(WALK):
        cols.append(mx)
        rows.append(my)
        valid.append(b_not(done))
        atend = b_and(eq(mx, xt2), eq(my, yt2))
        done = b_or(done, atend)
        c1 = b_and(b_not(done), eq(shr(yint, 16), my))
        c2 = b_and(b_not(done), b_not(c1), eq(shr(xint, 16), mx))
        yint = wrap32(yint + mul(c1, ystep))
        mx = mx + mul(c1, mxs)
        xint = wrap32(xint + mul(c2, xstep))
        my = my + mul(c2, mys)
    return concat(cols), concat(rows), concat(valid), xt1, yt1, tx, ty, dx, dy


def cell_order(cols, rows, valid, xt1, yt1):
    """for every blockmap entry: walk order key (BIG if the cell isn't visited)."""
    m = geom.M
    L = lc()
    W, H = m.bm_w, m.bm_h
    # per column: min and max row visited
    cidx = np.arange(W)
    ohc = onehot(cols, W)  # WALK*W, row major by step
    vrep = gather_static(valid, np.repeat(np.arange(WALK), W))
    hit = mul(ohc, vrep)
    rrep = gather_static(rows, np.repeat(np.arange(WALK), W))
    rlo = []
    rhi = []
    big = 1 << 20
    lo_v = sel(hit, rrep, big)
    hi_v = sel(hit, rrep, -big)
    # reduce over steps for each column
    lo = gather_static(lo_v, np.arange(W))
    hi = gather_static(hi_v, np.arange(W))
    for s in range(1, WALK):
        lo = vmin(lo, gather_static(lo_v, s * W + cidx))
        hi = vmax(hi, gather_static(hi_v, s * W + cidx))
    ex, ey = V.const(L.ex), V.const(L.ey)
    elo = gather_static(lo, L.ex)
    ehi = gather_static(hi, L.ex)
    vis = b_and(ge(ey, elo), le(ey, ehi))
    man = iabs(ex - bcast(xt1, len(L.ex))) + iabs(ey - bcast(yt1, len(L.ex)))
    key = sel(vis, man * 64 + V.const(L.ep), BIG)
    return key, lo, hi


def walk_ranges(x1, y1, x2, y2):
    """The cell walk of §7.1 as a lattice path: after kx steps in x and ky steps in y the walk is in cell
    (xt1 + kx*xdir, yt1 + ky*ydir). The move conditions are computed for all (kx, ky) at once; the path is
    followed one anti-diagonal (one walk step) at a time. Returns per blockmap column the lowest and highest
    row visited (lo > hi for columns not visited), plus the start cell and the adjusted start / deltas."""
    m = geom.M
    W = m.bm_w
    G = WALK
    ox, oy = m.bm_ox, m.bm_oy
    x1 = x1 + FU * eq(lowbits(wrap32(x1 - ox), 23), 0)
    y1 = y1 + FU * eq(lowbits(wrap32(y1 - oy), 23), 0)
    tx, ty = x1, y1
    dx = wrap32(x2 - x1)
    dy = wrap32(y2 - y1)
    X1 = wrap32(x1 - ox)
    Y1 = wrap32(y1 - oy)
    X2 = wrap32(cv(x2) - ox)
    Y2 = wrap32(cv(y2) - oy)
    xt1, yt1, xt2, yt2 = shr(X1, 23), shr(Y1, 23), shr(X2, 23), shr(Y2, 23)

    def axis(A1, A2, B1, B2, at1, at2):
        up = gt(at2, at1)
        dn = lt(at2, at1)
        frac = lowbits(shr(A1, 7), 16)
        partial = sel(up, FU - frac, sel(dn, frac, FU))
        st = fixdiv(wrap32(B2 - B1), iabs(wrap32(A2 - A1)))
        st = sel(b_or(up, dn), st, 256 * FU)
        mstep = up - dn
        return partial, st, mstep

    px, ystep, mxs = axis(X1, X2, Y1, Y2, xt1, xt2)
    py, xstep, mys = axis(Y1, Y2, X1, X2, yt1, yt2)
    yint0 = wrap32(shr(Y1, 7) + fixmul(px, ystep))
    xint0 = wrap32(shr(X1, 7) + fixmul(py, xstep))
    k = np.arange(G)
    ks = V.const(k)
    # per kx: the y intercept's row and the column; per ky: the x intercept's column and the row
    ra = shr(wrap32(bcast(yint0, G) + mul(bcast(ystep, G), ks)), 16)     # yint after kx x-moves
    colk = bcast(xt1, G) + mul(bcast(mxs, G), ks)
    rb = shr(wrap32(bcast(xint0, G) + mul(bcast(xstep, G), ks)), 16)     # xint after ky y-moves
    rowk = bcast(yt1, G) + mul(bcast(mys, G), ks)
    gx = np.repeat(k, G)   # grid index kx*G + ky
    gy = np.tile(k, G)
    A = eq(gather_static(ra, gx), gather_static(rowk, gy))
    B = eq(gather_static(rb, gy), gather_static(colk, gx))
    END = b_and(eq(gather_static(colk, gx), bcast(xt2, G * G)), eq(gather_static(rowk, gy), bcast(yt2, G * G)))
    go_r = b_and(b_not(END), A)
    go_d = b_and(b_not(END), b_not(A), B)
    # anti-diagonals: diagonal d holds the nodes kx = 0..d, ky = d - kx
    vis = [V.const(np.ones(1, np.int64))]
    enter_r = []   # per diagonal d+1: entered from the left
    for d in range(G - 1):
        idx = np.arange(d + 1) * G + (d - np.arange(d + 1))
        mr = mul(vis[d], gather_static(go_r, idx))
        md = mul(vis[d], gather_static(go_d, idx))
        # node kx on diagonal d+1: from (kx-1, ky) by a right move or from (kx, ky-1) by a down move
        nxt = _bound(concat([md, V.const(0)]) + concat([V.const(0), mr]), 0, 1)
        vis.append(nxt)
        enter_r.append(concat([V.const(0), mr]))
    # per kx: number of visited cells and the first ky
    vflat = concat(vis)
    eflat = concat([V.const(np.zeros(1, np.int64))] + enter_r)
    pos_kx = np.concatenate([np.arange(d + 1) for d in range(G)])
    pos_ky = np.concatenate([d - np.arange(d + 1) for d in range(G)])
    cnt = matvec(pos_kx, np.arange(len(pos_kx)), np.ones(len(pos_kx)), vflat, G)
    first = matvec(pos_kx, np.arange(len(pos_kx)), pos_ky, eflat, G)
    last = _bound(first + cnt - 1, -1, G - 1)
    pos = bcast(gt(mys, 0), G)
    neg = bcast(lt(mys, 0), G)
    rlo = bcast(yt1, G) + mul(pos, first) - mul(neg, last)
    rhi = bcast(yt1, G) + mul(pos, last) - mul(neg, first)
    seen = ge(cnt, 1)
    big = 1 << 20
    rlo = sel(seen, rlo, big)
    rhi = sel(seen, rhi, -big)
    # per blockmap column: min / max over the kx in that column
    ohc = onehot(colk, W)   # G*W, row major by kx
    cidx = np.tile(np.arange(W), G)
    lo_v = sel(ohc, gather_static(rlo, np.repeat(k, W)), big)
    hi_v = sel(ohc, gather_static(rhi, np.repeat(k, W)), -big)
    n = G
    while n > 1:
        h = n // 2
        a_ = np.arange(h * W)
        lo_v = vmin(gather_static(lo_v, a_), gather_static(lo_v, a_ + h * W))
        hi_v = vmax(gather_static(hi_v, a_), gather_static(hi_v, a_ + h * W))
        n = h
    return lo_v, hi_v, xt1, yt1, tx, ty, dx, dy


def cell_keys(lo, hi, xt1, yt1):
    """for every blockmap entry: walk order key (BIG if the cell isn't visited)."""
    L = lc()
    ex, ey = V.const(L.ex), V.const(L.ey)
    elo = gather_static(lo, L.ex)
    ehi = gather_static(hi, L.ex)
    vis = b_and(ge(ey, elo), le(ey, ehi))
    man = iabs(ex - bcast(xt1, len(L.ex))) + iabs(ey - bcast(yt1, len(L.ex)))
    return sel(vis, man * 64 + V.const(L.ep), BIG)


def line_keys_from_entries(L, key):
    padv = L.pad.copy()
    valid = padv >= 0
    padv[~valid] = 0
    lk = None
    for k in range(L.K):
        g = sel(V.const(valid[:, k].astype(np.int64)), gather_static(key, padv[:, k]), BIG)
        lk = g if lk is None else vmin(lk, g)
    if len(L.line0_entries):
        k0 = reduce_min(gather_static(key, L.line0_entries))
        lk = concat([k0, gather_static(lk, np.arange(1, L.n))])
    return lk


def frac_parts(x, y, p, q, u, v, r, s):
    num = wrap32(fixmul(shr(wrap32(cv(u) - x), 8), s) + fixmul(shr(wrap32(cv(y) - v), 8), r))
    den = wrap32(fixmul(shr(s, 8), p) - fixmul(shr(r, 8), q))
    return num, den


def frac_ok(num, den):
    """crossing fraction (num/den cut off toward zero) in [0, 65536]: den == 0 gives 0 (kept); a fraction that is
    negative before cutting off but becomes 0 is kept too (§7.2: only a negative result is dropped)"""
    an, ad = iabs(num), iabs(den)
    samesign = b_or(eq(num, 0), eq(lt(num, 0), lt(den, 0)))
    small = lt(an * 65536, ad * 65537)
    zero = lt(an * 65536, ad)
    return b_or(eq(den, 0), b_and(small, b_or(samesign, zero)))


@service('trace')
def svc_trace(c):
    a = lambda k: c.g('a_trace_' + k)
    x1, y1, x2, y2, mode, who = a('x1'), a('y1'), a('x2'), a('y2'), a('mode'), a('who')
    shootz, arange, aimslope = a('shootz'), a('range'), a('slope')
    m = geom.M
    L = lc()
    NL, NM = L.n, Cfg.MAXM
    dsl.TAG[0] = 'svc_trace:walk'
    clo, chi, xt1, yt1, tx, ty, dx, dy = walk_ranges(x1, y1, x2, y2)
    dsl.TAG[0] = 'svc_trace:cellorder'
    ekey = cell_keys(clo, chi, xt1, yt1)
    dsl.TAG[0] = 'svc_trace:linekeys'
    lkey = line_keys_from_entries(L, ekey)
    lvis = lt(lkey, BIG)
    dsl.TAG[0] = 'svc_trace:lcross'
    # crossing test for lines
    long_ = b_or(gt(dx, 16 * FU), gt(dy, 16 * FU), lt(dx, -16 * FU), lt(dy, -16 * FU))
    s1a = geom.side_12(V.const(L.x1), V.const(L.y1), tx, ty, dx, dy)
    s2a = geom.side_12(V.const(L.x2), V.const(L.y2), tx, ty, dx, dy)
    s1b = geom.side_11(tx, ty, L.x1, L.y1, L.dx, L.dy)
    s2b = geom.side_11(wrap32(tx + dx), wrap32(ty + dy), L.x1, L.y1, L.dx, L.dy)
    lcross = sel(bcast(long_, NL), ne(s1a, s2a), ne(s1b, s2b))
    lnum, lden = frac_parts(tx, ty, dx, dy, L.x1, L.y1, L.dx, L.dy)
    lmask = b_and(lvis, lcross, frac_ok(lnum, lden))
    dsl.TAG[0] = 'svc_trace:things'
    # things
    g = lambda f: c.g('mo_' + f)
    withthings = b_or(eq(mode, AIM), eq(mode, SHOOT))
    bx, by = g('bx'), g('by')
    tvis = b_and(g('used'), ge(g('cell'), 0), ge(bx, 0), lt(bx, m.bm_w))
    ohb = onehot(vmax(vmin(bx, m.bm_w - 1), 0), m.bm_w)  # NM*W
    tl = matvec(np.repeat(np.arange(NM), m.bm_w), np.arange(NM * m.bm_w), np.ones(NM * m.bm_w),
                mul(ohb, gather_static(clo, np.tile(np.arange(m.bm_w), NM))), NM)
    th = matvec(np.repeat(np.arange(NM), m.bm_w), np.arange(NM * m.bm_w), np.ones(NM * m.bm_w),
                mul(ohb, gather_static(chi, np.tile(np.arange(m.bm_w), NM))), NM)
    tvis = b_and(tvis, ge(by, tl), le(by, th), bcast(withthings, NM))
    tman = iabs(bx - bcast(xt1, NM)) + iabs(by - bcast(yt1, NM))
    tkey = tman * 64 + 63
    pos = b_and(dsl.b_not(dsl.b_xor(lt(dx, 0), lt(dy, 0))), ne(dx, dy))
    rad = g('radius')
    tx1 = wrap32(g('x') - rad)
    tx2 = wrap32(g('x') + rad)
    ty1 = wrap32(sel(bcast(pos, NM), g('y') + rad, g('y') - rad))
    ty2 = wrap32(sel(bcast(pos, NM), g('y') - rad, g('y') + rad))
    ts1 = geom.side_12(tx1, ty1, tx, ty, dx, dy)
    ts2 = geom.side_12(tx2, ty2, tx, ty, dx, dy)
    tnum, tden = frac_parts(tx, ty, dx, dy, tx1, ty1, wrap32(tx2 - tx1), wrap32(ty2 - ty1))
    tmask = b_and(tvis, ne(ts1, ts2), frac_ok(tnum, tden))
    dsl.TAG[0] = 'svc_trace:linedata'
    # everything a crossing needs is computed per line / per object first, then only the kept crossings are moved
    otop, obot, _, ff, fc, bf, bc = line_openings(c, L)
    hasb = V.const(L.hasback.astype(np.int64))
    twos = V.const(((L.flags >> 2) & 1).astype(np.int64))
    fdiff_l = b_or(ne(ff, bf), b_not(hasb))
    cdiff_l = b_or(ne(fc, bc), b_not(hasb))
    orange = sel(hasb, otop - obot, 0)
    whom = Mo(c, who)
    sside_l = geom.side_11(bcast(whom.x, NL), bcast(whom.y, NL), L.x1, L.y1, L.dx, L.dy)
    wh = bcast(whom.height, NL)
    wz = bcast(whom.z, NL)
    sstop_l = sel(twos, b_or(lt(orange, wh), lt(otop - wz, wh), gt(obot - wz, 24 * FU)), eq(sside_l, 0))
    ustop_l = b_or(ne(c.g('ln_special'), 0), le(orange, 0))
    sz = shootz
    lflags = twos + 2 * hasb + 4 * fdiff_l + 8 * cdiff_l + 16 * sside_l + 32 * sstop_l + 64 * ustop_l
    lhi = wrap32(otop - bcast(sz, NL))
    llo = wrap32(obot - bcast(sz, NL))
    dsl.TAG[0] = 'svc_trace:thingdata'
    tz, thgt = g('z'), g('height')
    tok = b_and(flag(g('flags'), 'shootable'), ne(V.const(np.arange(NM)), bcast(who, NM)))
    thi = wrap32(tz + thgt - bcast(sz, NM))
    tlo = wrap32(tz - bcast(sz, NM))
    dsl.TAG[0] = 'svc_trace:compact'
    mask = concat([lmask, tmask])
    keyc = concat([vmin(lkey, 8191) * 2, tkey * 2 + 1])
    ids = V.const(np.concatenate([np.arange(NL), np.arange(NM)]))
    fl = concat([lflags, 128 * tok])
    total, (cnum, cden, ckey, cid, cfl, chi, clo) = dsl.compact(
        mask, [concat([lnum, tnum]), concat([lden, tden]), keyc, ids, fl, concat([lhi, thi]), concat([llo, tlo])], KC)
    c.s('err', c.g('err') + gt(total, KC))
    cvalid = lt(V.const(np.arange(KC)), bcast(total, KC))
    # slots past the count hold leftovers of the compaction: zero them (keeps every value in its range)
    cnum, cden, chi, clo = [sel(cvalid, x, 0) for x in (cnum, cden, chi, clo)]
    ckind = lowbits(ckey, 1)
    bit = lambda k: lowbits(shr(cfl, k), 1)
    twos, hasb, fdiff, cdiff, sside, sstop, ustop, tok = [bit(k) for k in range(8)]
    dsl.TAG[0] = 'svc_trace:fracs'
    # exact fractions of the kept crossings
    an = iabs(cnum)
    ad = _bound(vmax(iabs(cden), 1), 1, None)
    q = dsl.udiv_bits(_bound(an * 65536, 0, None), ad, 18)
    cfrac = sel(eq(cden, 0), 0, q)
    # order: rank among valid kept crossings by (frac, key)
    okey = sel(cvalid, cfrac * (1 << 32) + ckey, BIG)
    ii = np.repeat(np.arange(KC), KC)
    jj = np.tile(np.arange(KC), KC)
    before = lt(gather_static(okey, jj), gather_static(okey, ii))  # j before i
    isline = b_and(cvalid, eq(ckind, 0))
    isthing = b_and(cvalid, eq(ckind, 1))
    dist = fixmul(bcast(arange, KC), cfrac)
    s_lo = fixdiv(clo, dist)
    s_hi = fixdiv(chi, dist)
    sl_bot, t_bot = s_lo, s_lo
    sl_top, t_top = s_hi, s_hi
    otop = wrap32(chi + bcast(sz, KC))
    obot = wrap32(clo + bcast(sz, KC))
    dsl.TAG[0] = 'svc_trace:stop'
    stop_slide = b_and(isline, sstop)
    stop_use = b_and(isline, ustop)
    asl = bcast(aimslope, KC)
    l_hit = b_or(b_not(twos), b_and(fdiff, gt(sl_bot, asl)), b_and(cdiff, lt(sl_top, asl)))
    t_hit = b_and(tok, b_not(lt(t_top, asl)), b_not(gt(t_bot, asl)))
    stop_shoot = b_or(b_and(isline, l_hit), b_and(isthing, t_hit))
    dsl.TAG[0] = 'svc_trace:aim'
    # aim: window narrowed by the lines before each crossing
    narrow_b = b_and(isline, twos, fdiff)
    narrow_t = b_and(isline, twos, cdiff)
    wb_own = sel(narrow_b, sl_bot, -BIG)
    wt_own = sel(narrow_t, sl_top, BIG)
    bj = gather_static(wb_own, jj)
    tj = gather_static(wt_own, jj)
    bef_b = sel(before, bj, -BIG)
    bef_t = sel(before, tj, BIG)

    def segred(v, fn):
        cols2 = [gather_static(v, np.arange(KC) * KC + j) for j in range(KC)]
        r = cols2[0]
        for x in cols2[1:]:
            r = fn(r, x)
        return r

    wbot = vmax(segred(bef_b, vmax), -40960)
    wtop = vmin(segred(bef_t, vmin), 40960)
    nb = vmax(wbot, wb_own)
    nt = vmin(wtop, wt_own)
    l_stop_aim = b_or(b_not(twos), ge(obot, otop), le(nt, nb))
    t_aimhit = b_and(tok, b_not(lt(t_top, wbot)), b_not(gt(t_bot, wtop)))
    stop_aim = b_or(b_and(isline, l_stop_aim), b_and(isthing, t_aimhit))
    dsl.TAG[0] = 'svc_trace:final'
    stop = sel(bcast(eq(mode, SLIDE), KC), stop_slide,
               sel(bcast(eq(mode, USE), KC), stop_use,
                   sel(bcast(eq(mode, SHOOT), KC), stop_shoot, stop_aim)))
    stop = b_and(stop, cvalid)
    sk = sel(stop, okey, BIG)
    smin = reduce_min(sk)
    found = lt(smin, BIG)
    ohs = b_and(stop, eq(sk, bcast(smin, KC)))
    pick = lambda v: vsum(mul(ohs, v))
    c.s('tr_found', found)
    c.s('tr_kind', pick(ckind))
    c.s('tr_id', pick(cid))
    c.s('tr_frac', pick(cfrac))
    c.s('tr_side', pick(sside))
    ats = vmin(pick(t_top), pick(wtop))
    abs_ = vmax(pick(t_bot), pick(wbot))
    c.s('tr_aimslope', _half(ats + abs_))
    c.s('tr_x', tx)
    c.s('tr_y', ty)
    c.s('tr_dx', dx)
    c.s('tr_dy', dy)
    # last opening: last processed two-sided line with a back side (up to the stop)
    proc = b_and(isline, twos, hasb, le(okey, bcast(smin, KC)))
    lk = reduce_max(sel(proc, okey, -1))
    hasl = ge(lk, 0)
    ohp = b_and(proc, eq(okey, bcast(lk, KC)))
    with c.when(hasl):
        c.s('open_top', vsum(mul(ohp, otop)))
        c.s('open_bottom', vsum(mul(ohp, obot)))


def _half(v):
    v = cv(v)
    return shr(v + lt(v, 0), 1)


def request_trace(c, x1, y1, x2, y2, mode, who, shootz=0, rng=0, slope=0):
    c.request('trace', x1=x1, y1=y1, x2=x2, y2=y2, mode=mode, who=who, shootz=shootz, range=rng, slope=slope)


# ------------------------------------------------------------------ sight
@service('sight')
def svc_sight(c):
    a = lambda k: c.g('a_sight_' + k)
    t1, t2 = Mo(c, a('t1')), Mo(c, a('t2'))
    m = geom.M
    L = lc()
    ns = m.nsec
    s1, s2 = t1.sector, t2.sector
    dsl.TAG[0] = 'svc_sight:reject'
    # reject table
    rej = m.reject_bits
    oh1 = onehot(s1, ns)
    rr, cc = np.nonzero(rej)
    row = matvec(cc, rr, np.ones(len(rr)), oh1, ns)  # row[b] = rej[s1, b]
    rejected = vsum(mul(row, onehot(s2, ns)))
    sz = wrap32(t1.z + t1.height - shr(t1.height, 2))
    top0 = wrap32(t2.z + t2.height - sz)
    bot0 = wrap32(t2.z - sz)
    sx, sy = t1.x, t1.y
    tx2, ty2 = t2.x, t2.y
    sdx = wrap32(tx2 - sx)
    sdy = wrap32(ty2 - sy)
    dsl.TAG[0] = 'svc_sight:bsp'
    # BSP: visited subsectors
    nn = m.nnodes
    nss = len(m.ss_count)
    if nn > 0:
        side1 = geom.side_sight(sx, sy, m.nd_x, m.nd_y, m.nd_dx, m.nd_dy)
        side2 = geom.side_sight(tx2, ty2, m.nd_x, m.nd_y, m.nd_dx, m.nd_dy)
        # side1: 2 (on) counts as front (0)
        f1 = sel(eq(side1, 2), 0, side1)
        # branch b of node visited if b == f1, or side2 != f1 (other side or on the line)
        other = ne(side2, f1)
        bad0 = b_and(ne(f1, 0), b_not(other))  # child 0 not visited
        bad1 = b_and(ne(f1, 1), b_not(other))
        from .geom import bsp_tables
        rows, colsn, vals, const = bsp_tables()
        # rows: ss, cols: node, vals: +1 for side 0 path, -1 for side 1 path
        side_of = (vals < 0).astype(np.int64)
        badv = concat([bad0, bad1])
        cnt = matvec(rows, colsn + side_of * nn, np.ones(len(rows)), badv, nss)
        ssvis = eq(cnt, 0)
    else:
        ssvis = V.const(np.ones(nss, np.int64))
    dsl.TAG[0] = 'svc_sight:lines'
    # lines of visited subsectors
    seg_ss = np.zeros(len(m.seg_line), np.int64)
    for s in range(nss):
        seg_ss[m.ss_first[s]:m.ss_first[s] + m.ss_count[s]] = s
    lvis = ge(matvec(m.seg_line, seg_ss, np.ones(len(seg_ss)), ssvis, L.n), 1)
    a1 = geom.side_sight(V.const(L.x1), V.const(L.y1), sx, sy, sdx, sdy)
    a2 = geom.side_sight(V.const(L.x2), V.const(L.y2), sx, sy, sdx, sdy)
    b1 = geom.side_sight(sx, sy, L.x1, L.y1, L.dx, L.dy)
    b2 = geom.side_sight(tx2, ty2, L.x1, L.y1, L.dx, L.dy)
    crossed = b_and(lvis, ne(a1, a2), ne(b1, b2))
    otop, obot, olow, ff, fc, bf, bc = line_openings(c, L)
    blockl = b_or(V.const(1 - L.hasback), V.const(1 - L.twosided))
    same = b_and(eq(ff, bf), eq(fc, bc))
    closed = ge(obot, otop)
    blocked1 = any_(b_and(crossed, b_or(blockl, b_and(b_not(same), closed))))
    num, den = frac_parts(sx, sy, sdx, sdy, L.x1, L.y1, L.dx, L.dy)
    rel = b_and(crossed, b_not(blockl), b_not(same), b_not(closed))
    fd = ne(ff, bf)
    cd = ne(fc, bc)
    dsl.TAG[0] = 'svc_sight:compact'
    # only the lines that narrow the window need the divisions: move them to the front first
    need = b_and(rel, b_or(fd, cd))
    # (only two-sided lines can narrow the view)
    i2 = np.nonzero(((L.flags >> 2) & 1) * L.hasback)[0]
    g2 = lambda v: gather_static(v, i2)
    total, (cnum, cden, cfd, ccd, chi, clo) = dsl.compact(
        g2(need), [g2(num), g2(den), g2(fd), g2(cd), g2(wrap32(otop - bcast(sz, L.n))),
                   g2(wrap32(obot - bcast(sz, L.n)))], KS)
    c.s('err', c.g('err') + gt(total, KS))
    cval = lt(V.const(np.arange(KS)), bcast(total, KS))
    dsl.TAG[0] = 'svc_sight:div'
    an = iabs(cnum)
    ad = _bound(vmax(iabs(cden), 1), 1, None)
    # §13.2 step 5 uses the plain fraction of §1.4 (cut off toward zero, not clamped): a line crossed within a unit
    # of the viewer can give a small negative fraction, which flips the sign of its slope
    q = dsl.udiv_bits(_bound(vmin(an, 2 * ad) * 65536, 0, None), ad, 18)
    frac = sel(eq(cden, 0), 0, sel(b_or(eq(cnum, 0), eq(lt(cnum, 0), lt(cden, 0))), q, -q))
    sb = fixdiv(clo, frac, 31)
    st_ = fixdiv(chi, frac, 31)
    bot = vmax(bot0, reduce_max(sel(b_and(cval, cfd), sb, -BIG)))
    top = vmin(top0, reduce_min(sel(b_and(cval, ccd), st_, BIG)))
    blocked2 = le(top, bot)
    anyrel = ge(total, 1)
    seen = b_and(b_not(rejected), b_not(blocked1), b_not(b_and(anyrel, blocked2)))
    c.s('sight_result', seen)


def request_sight(c, t1, t2):
    c.request('sight', t1=t1, t2=t2)
