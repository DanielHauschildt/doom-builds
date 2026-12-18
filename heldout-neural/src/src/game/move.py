"""Position check, moves, crossing lines, sliding, an object's turn (chapters 04 and 05)."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, lookup, onehot, vmin, vmax, bcast, matvec, vsum, gather, reduce_min,
                     reduce_max, any_, _bound, iabs, concat, gather_static)
from net.machine import phase, service, pid, R
from . import defs, geom
from .defs import Cfg, FU, T, S
from .core import Mo, flag, setflag, F, sound, rnd, request_spawn, remove_mobj, link_fields, call_setstate, pl
from .core import ZFLOOR, ZGIVEN

BIG = 1 << 50
BIGK = 1 << 60   # above every object order key
MAXRADIUS = 32 * FU


def _clampc(v, lo=-1):
    """cell differences: exact inside the searched box, clamped outside (those objects are masked anyway)"""
    return vmin(vmax(v, lo), 255)


def bbox(x, y, r):
    return wrap32(cv(y) + r), wrap32(cv(y) - r), wrap32(cv(x) + r), wrap32(cv(x) - r)  # top bottom right left


class LineConsts:
    pass


_LC = None


def lc():
    """static per-line data of the map, as constant vectors"""
    global _LC
    if _LC is not None:
        return _LC
    m = geom.M
    L = LineConsts()
    L.n = m.nlines
    L.x1, L.y1, L.dx, L.dy = m.lx1, m.ly1, m.ldx, m.ldy
    L.x2, L.y2 = m.lx2, m.ly2
    L.bl, L.br, L.bb, L.bt = m.lbl, m.lbr, m.lbb, m.lbt
    L.slope = m.lslope
    L.flags = m.lflags
    L.front = m.lfront
    L.back = m.lback
    L.hasback = (m.lback >= 0).astype(np.int64)
    L.twosided = ((m.lflags & 4) != 0).astype(np.int64)
    # blockmap entries
    ex, ey, ep, el = [], [], [], []
    for cidx, lst in enumerate(m.bm_lists):
        for p, li in enumerate(lst):
            if li < 0 or li >= m.nlines:
                continue
            ex.append(cidx % m.bm_w)
            ey.append(cidx // m.bm_w)
            ep.append(p)
            el.append(li)
    L.ex, L.ey, L.ep, L.el = map(lambda a: np.array(a, np.int64), (ex, ey, ep, el))
    # per line padded entry list
    per = [[] for _ in range(m.nlines)]
    for e, li in enumerate(L.el):
        per[li].append(e)
    K = max(len(p) for p in per[1:]) if m.nlines > 1 else 1
    L.K = K
    pad = np.full((m.nlines, K), -1, np.int64)
    for li in range(m.nlines):
        if li == 0:
            continue
        for k, e in enumerate(per[li]):
            pad[li, k] = e
    L.pad = pad
    L.line0_entries = np.array(per[0], np.int64)
    L.spec_lines = np.nonzero(m.lspecial != 0)[0]
    _LC = L
    return L


def entry_keys(L, xl, xh, yl, yh):
    """order key of the first visit of every line (BIG = not visited); x outer, y inner"""
    H = yh - yl + 1
    ex, ey = V.const(L.ex), V.const(L.ey)
    act = b_and(ge(ex, xl), le(ex, xh), ge(ey, yl), le(ey, yh))
    rank = mul(ex - xl, bcast(H, len(L.ex))) + (ey - yl)
    key = rank * 64 + V.const(L.ep)
    key = sel(act, key, BIG)
    # min over each line's entries
    padv = L.pad.copy()
    valid = padv >= 0
    padv[~valid] = 0
    cols = []
    for k in range(L.K):
        g = gather_static(key, padv[:, k])
        g = sel(V.const(valid[:, k].astype(np.int64)), g, BIG)
        cols.append(g)
    lk = cols[0]
    for g in cols[1:]:
        lk = vmin(lk, g)
    # line 0
    if len(L.line0_entries):
        k0 = reduce_min(gather_static(key, L.line0_entries))
        lk = concat([k0, gather_static(lk, np.arange(1, L.n))])
    return lk


def box_on_line_side(L, top, bottom, right, left):
    """P_BoxOnLineSide per line: returns (p1, p2)"""
    sl = V.const(L.slope)
    # horizontal
    hp1 = gt(top, V.const(L.y1))
    hp2 = gt(bottom, V.const(L.y1))
    neg = V.const((L.dx < 0).astype(np.int64))
    hp1 = dsl.b_xor(hp1, neg)
    hp2 = dsl.b_xor(hp2, neg)
    # vertical
    vp1 = lt(right, V.const(L.x1))
    vp2 = lt(left, V.const(L.x1))
    negy = V.const((L.dy < 0).astype(np.int64))
    vp1 = dsl.b_xor(vp1, negy)
    vp2 = dsl.b_xor(vp2, negy)
    pos = V.const((L.slope == 2).astype(np.int64))
    # positive: (left, top), (right, bottom); negative: (right, top), (left, bottom)
    ax = sel(pos, bcast(left, L.n), bcast(right, L.n))
    bx = sel(pos, bcast(right, L.n), bcast(left, L.n))
    dp1 = geom.side_11(ax, bcast(top, L.n), L.x1, L.y1, L.dx, L.dy)
    dp2 = geom.side_11(bx, bcast(bottom, L.n), L.x1, L.y1, L.dx, L.dy)
    ish = V.const((L.slope == 0).astype(np.int64))
    isv = V.const((L.slope == 1).astype(np.int64))
    p1 = sel(ish, hp1, sel(isv, vp1, dp1))
    p2 = sel(ish, hp2, sel(isv, vp2, dp2))
    return p1, p2


def line_openings(c, L):
    sf, sc = c.g('sec_floor'), c.g('sec_ceil')
    back = np.maximum(L.back, 0)
    ff = gather_static(sf, L.front)
    fc = gather_static(sc, L.front)
    bf = gather_static(sf, back)
    bc = gather_static(sc, back)
    top = vmin(fc, bc)
    bot = vmax(ff, bf)
    low = vmin(ff, bf)
    return top, bot, low, ff, fc, bf, bc


@service('cplines')
def svc_cplines(c):
    """P_CheckPosition step 1 and the lines (§3.1 steps 1, 2, 4). The objects are handled by the TRYMOVE phases."""
    a = lambda k: c.g('a_cplines_' + k)
    thing, x, y, nolines = a('thing'), a('x'), a('y'), a('nolines')
    mo = Mo(c, thing)
    flags = mo.flags
    radius = mo.radius
    m = geom.M
    L = lc()
    sec, ohs = geom.point_sector(x, y)
    sfz = gather(c.g('sec_floor'), ohs)
    scz = gather(c.g('sec_ceil'), ohs)
    c.s('tm_thing', thing)
    c.s('tm_sector', sec)
    top, bottom, right, left = bbox(x, y, radius)
    noclip = flag(flags, 'no clipping')
    dolines = b_and(b_not(noclip), b_not(nolines))
    xl = geom.blockcoord(left, m.bm_ox)
    xh = geom.blockcoord(right, m.bm_ox)
    yl = geom.blockcoord(bottom, m.bm_oy)
    yh = geom.blockcoord(top, m.bm_oy)
    key = entry_keys(L, xl, xh, yl, yh)
    visited = lt(key, BIG)
    overlap = b_and(gt(right, V.const(L.bl)), lt(left, V.const(L.br)), gt(top, V.const(L.bb)),
                    lt(bottom, V.const(L.bt)))
    p1, p2 = box_on_line_side(L, top, bottom, right, left)
    touched = b_and(visited, overlap, ne(p1, p2))
    missile = flag(flags, 'missile')
    isplayer = ge(mo.player, 0)
    lf = V.const(L.flags)
    blkall = V.const(((L.flags & 1) != 0).astype(np.int64))
    blkmon = V.const(((L.flags & 2) != 0).astype(np.int64))
    blocking = b_or(V.const(1 - L.hasback),
                    b_and(b_not(bcast(missile, L.n)), b_or(blkall, b_and(blkmon, b_not(bcast(isplayer, L.n))))))
    tb = b_and(touched, blocking)
    fb = reduce_min(sel(tb, key, BIG))
    contrib = b_and(touched, b_not(blocking), lt(key, bcast(fb, L.n)))
    otop, obot, olow = line_openings(c, L)[:3]
    mtop = reduce_min(sel(contrib, otop, BIG))
    tmc = vmin(scz, mtop)
    tmf = vmax(sfz, reduce_max(sel(contrib, obot, -BIG)))
    tmd = vmin(sfz, reduce_min(sel(contrib, olow, BIG)))
    lidx = V.const(np.arange(L.n))
    cl = b_and(contrib, eq(otop, bcast(tmc, L.n)), lt(otop, bcast(scz, L.n)))
    keyc = vmin(key, 1 << 30)   # visited lines have small keys; BIG only marks the others
    clk = reduce_min(sel(cl, keyc * 8192 + lidx, BIG))
    ceilline = sel(lt(clk, BIG), lowbits(clk, 13), -1)
    # last opening: contributing line with the largest key
    lastk = reduce_max(sel(contrib, keyc * 8192 + lidx, -1))
    has_last = ge(lastk, 0)
    lastl = lowbits(lastk, 13)
    ohl = onehot(lastl, L.n)
    lo_top = vsum(mul(ohl, otop))
    lo_bot = vsum(mul(ohl, obot))
    # touched special lines in order
    SL = L.spec_lines
    ns = len(SL)
    spk = gather_static(keyc, SL)
    spspec = gather_static(c.g('ln_special'), SL)
    sphit = b_and(gather_static(contrib, SL), ne(spspec, 0))
    spk2 = sel(sphit, spk * 8192 + V.const(SL), BIG)
    # rank = number of hits with smaller key
    ii = np.repeat(np.arange(ns), ns)
    jj = np.tile(np.arange(ns), ns)
    less = lt(gather_static(spk2, jj), gather_static(spk2, ii))
    rank = matvec(ii, np.arange(ns * ns), np.ones(ns * ns), less, ns)
    nhit = vsum(sphit)
    spech = []
    for j in range(Cfg.NSPEC):
        isj = b_and(sphit, eq(rank, j))
        spech.append(sel(any_(isj), vsum(mul(isj, V.const(SL))), -1))
    # write results
    with c.when(dolines):
        c.s('tm_floorz', tmf)
        c.s('tm_ceilingz', tmc)
        c.s('tm_dropoffz', tmd)
        c.s('tm_ceilline', ceilline)
        c.s('cp_blocked', lt(fb, BIG))
        c.s('numspechit', vmin(nhit, Cfg.NSPEC))
        c.s('spechit', concat(spech))
        # chapter 05 §14.1 (a 9th touched line changes other values) is not emulated: flag it
        c.s('err', c.g('err') + gt(nhit, 8))
        with c.when(has_last):
            c.s('open_top', lo_top)
            c.s('open_bottom', lo_bot)
    with c.when(b_not(dolines)):
        c.s('tm_floorz', sfz)
        c.s('tm_ceilingz', scz)
        c.s('tm_dropoffz', sfz)
        c.s('tm_ceilline', -1)
        c.s('cp_blocked', 0)
        c.s('numspechit', 0)


# ------------------------------------------------------------------ objects touched by a position check
BARON, KNIGHT = T('baron'), T('hell knight')


def thing_pass(c, thing, x, y, lastkey):
    """returns (found, j, key, kind) for the first object after lastkey that blocks or has an effect.
    kind: 1 block, 2 charge hit, 3 missile hit, 4 pickup"""
    n = Cfg.MAXM
    m = geom.M
    me = Mo(c, thing)
    flags = me.flags
    r = me.radius
    top, bottom, right, left = bbox(x, y, r)
    xl = geom.blockcoord(wrap32(left - MAXRADIUS), m.bm_ox)
    xh = geom.blockcoord(wrap32(right + MAXRADIUS), m.bm_ox)
    yl = geom.blockcoord(wrap32(bottom - MAXRADIUS), m.bm_oy)
    yh = geom.blockcoord(wrap32(top + MAXRADIUS), m.bm_oy)
    g = lambda f: c.g('mo_' + f)
    bx, by = g('bx'), g('by')
    inrange = b_and(g('used'), ge(g('cell'), 0), ge(bx, xl), le(bx, xh), ge(by, yl), le(by, yh))
    fl = g('flags')
    sol = flag(fl, 'solid')
    spec = flag(fl, 'pickup')
    shoot = flag(fl, 'shootable')
    relevant = b_or(sol, spec, shoot)
    blockdist = g('radius') + bcast(r, n)
    near = b_and(lt(iabs(g('x') - bcast(x, n)), blockdist), lt(iabs(g('y') - bcast(y, n)), blockdist))
    notme = ne(V.const(np.arange(n)), bcast(thing, n))
    cand = b_and(inrange, relevant, near, notme)
    skull = flag(flags, 'charging')
    missile = flag(flags, 'missile')
    # missile rules
    mz, mh = me.z, me.height
    zmiss = b_or(gt(bcast(mz, n), g('z') + g('height')), lt(bcast(mz + mh, n), g('z')))
    shooter = me.target
    sh = Mo(c, shooter)
    shtype = sh.type
    hassh = ge(shooter, 0)
    ty = g('type')
    same = b_and(bcast(hassh, n), b_or(eq(ty, bcast(shtype, n)),
                                        b_and(eq(ty, BARON), bcast(eq(shtype, KNIGHT), n)),
                                        b_and(eq(ty, KNIGHT), bcast(eq(shtype, BARON), n))))
    isshooter = eq(V.const(np.arange(n)), bcast(shooter, n))
    notplayer = ne(ty, defs.T('player'))
    # kind per object
    m_ignore = b_or(zmiss, b_and(same, isshooter))
    m_blockonly = b_or(b_and(same, b_not(isshooter), notplayer), b_and(b_not(shoot), sol))
    m_ignore2 = b_and(b_not(shoot), b_not(sol))
    m_kind = sel(m_ignore, 0, sel(b_and(same, b_not(isshooter), notplayer), 1,
                                  sel(m_ignore2, 0, sel(b_not(shoot), 1, 3))))
    pickups = flag(flags, 'picks up items')
    o_kind = sel(spec, sel(bcast(pickups, n), 4, sel(sol, 1, 0)), sel(sol, 1, 0))
    kind = sel(bcast(skull, n), 2, sel(bcast(missile, n), m_kind, o_kind))
    kind = mul(kind, cand)
    H = yh - yl + 1
    rank = mul(_clampc(bx - bcast(xl, n)), bcast(_clampc(H, 1), n)) + _clampc(by - bcast(yl, n))
    key = rank * (1 << 40) + ((1 << 40) - 1 - g('link'))
    act = b_and(gt(kind, 0), gt(key, bcast(lastkey, n)))
    k2 = sel(act, key, BIGK)
    kmin = reduce_min(k2)
    found = lt(kmin, BIGK)
    oh = b_and(act, eq(k2, bcast(kmin, n)))
    j = vsum(mul(oh, V.const(np.arange(n))))
    kd = vsum(mul(oh, kind))
    jsol = vsum(mul(oh, sol))
    return found, j, kmin, kd, jsol


# TRYMOVE registers: r0 thing, r1 x, r2 y, r3 lastkey, r4 mode (0 move, 1 check only), r5 blocked by object,
#                    r6 old x, r7 old y
def call_trymove(c, thing, x, y, retphase, mode=0):
    c.call('TRYMOVE', [thing, x, y, -1, mode, 0], retphase)


@phase('TRYMOVE')
def ph_trymove(c):
    thing, x, y = c.r(0), c.r(1), c.r(2)
    me = Mo(c, thing)
    first = lt(c.rk(3), 0)   # r3 holds an order key (up to 2^40) after the first part
    with c.when(first):
        c.s('floatok', 0)
    noclip = me.fl('no clipping')
    found, j, kmin, kind, jsol = thing_pass(c, thing, x, y, c.rk(3))
    found = b_and(found, b_not(noclip))
    nf = b_not(found)
    with c.when(nf):
        c.request('cplines', thing=thing, x=x, y=y, nolines=0)
        c.goto('TM_DONE')
    with c.when(found):
        c.setr(3, kmin)
        with c.when(eq(kind, 1)):
            c.setr(5, 1)
            c.request('cplines', thing=thing, x=x, y=y, nolines=1)
            c.goto('TM_DONE')
        with c.when(eq(kind, 4)):
            c.setr(5, jsol)
            c.call('TOUCH', [j, thing], 'TM_AFTER_TOUCH')
        with c.when(b_or(eq(kind, 2), eq(kind, 3))):
            c.setr(5, 1)
            c.request('cplines', thing=thing, x=x, y=y, nolines=1)
            dmg = (lowbits(rnd(c), 3) + 1) * lookup(defs.TT_DAMAGE, me.type, split=0)
            src = sel(eq(kind, 2), thing, me.target)
            c.call('DAMAGE', [j, thing, src, dmg], sel(eq(kind, 2), pid('TM_AFTER_CHARGE'), pid('TM_BLOCKED')))


@phase('TM_AFTER_TOUCH')
def ph_tm_after_touch(c):
    bl = c.rb(5)
    with c.when(bl):
        c.request('cplines', thing=c.r(0), x=c.r(1), y=c.r(2), nolines=1)
        c.goto('TM_DONE')
    with c.when(b_not(bl)):
        c.goto('TRYMOVE')


@phase('TM_AFTER_CHARGE')
def ph_tm_after_charge(c):
    t = Mo(c, c.g('tm_thing'))
    t.setfl('charging', 0)
    t.set('momx', 0)
    t.set('momy', 0)
    t.set('momz', 0)
    call_setstate(c, c.g('tm_thing'), lookup(defs.TT_SPAWN, t.type, split=0), 'TM_BLOCKED')


@phase('TM_BLOCKED')
def ph_tm_blocked(c):
    c.ret(0)


@phase('TM_DONE')
def ph_tm_done(c):
    thing = c.r(0)
    me = Mo(c, thing)
    blocked = b_or(c.rb(5), c.g('cp_blocked'))
    mode = c.r(4)
    with c.when(eq(mode, 1)):
        c.ret(b_not(blocked))
    with c.when(eq(mode, 0)):
        with c.when(blocked):
            c.ret(0)
        with c.when(b_not(blocked)):
            noclip = me.fl('no clipping')
            tmc, tmf, tmd = c.g('tm_ceilingz'), c.g('tm_floorz'), c.g('tm_dropoffz')
            h = me.height
            z = me.z
            tele = me.fl('teleporting')
            f1 = lt(tmc - tmf, h)
            f2 = b_and(b_not(tele), lt(tmc - z, h))
            f3 = b_and(b_not(tele), gt(tmf - z, 24 * FU))
            f4 = b_and(b_not(b_or(me.fl('crosses ledges'), me.fl('floats'))), gt(tmf - tmd, 24 * FU))
            fail = b_and(b_not(noclip), b_or(f1, f2, f3, f4))
            with c.when(b_and(b_not(noclip), b_not(f1))):
                c.s('floatok', 1)
            with c.when(fail):
                c.ret(0)
            with c.when(b_not(fail)):
                c.setr(6, me.x)
                c.setr(7, me.y)
                me.set('floorz', tmf)
                me.set('ceilingz', tmc)
                me.set('x', c.r(1))
                me.set('y', c.r(2))
                link_fields(c, thing, c.r(1), c.r(2), me.flags, c.g('tm_sector'))
                cross = b_not(b_or(noclip, tele))
                with c.when(cross):
                    c.goto('TM_CROSS')
                with c.when(b_not(cross)):
                    c.ret(1)


@phase('TM_CROSS')
def ph_tm_cross(c):
    n = c.g('numspechit')
    c.s('numspechit', n - 1)
    done = le(n, 0)
    with c.when(done):
        c.ret(1)
    with c.when(b_not(done)):
        line = c.ag('spechit', n - 1)
        me = Mo(c, c.r(0))
        L = lc()
        oh = c.oh(line, L.n)
        lx1 = vsum(mul(oh, V.const(L.x1)))
        ly1 = vsum(mul(oh, V.const(L.y1)))
        ldx = vsum(mul(oh, V.const(L.dx)))
        ldy = vsum(mul(oh, V.const(L.dy)))
        s_new = geom.side_11(me.x, me.y, lx1, ly1, ldx, ldy)
        s_old = geom.side_11(c.r(6), c.r(7), lx1, ly1, ldx, ldy)
        spec = c.ag('ln_special', line)
        doit = b_and(ne(s_new, s_old), ne(spec, 0))
        with c.when(doit):
            c.call('CROSS_SPECIAL', [line, s_old, c.r(0)], 'TM_CROSS')
        with c.when(b_not(doit)):
            c.goto('TM_CROSS')


# ------------------------------------------------------------------ sideways movement (§4.1)
# XYMOVE registers: r0 mo, r1 xmove, r2 ymove, r3 player?(slot of player or -1), r4 removed
MAXMOVE = 30 * FU
SKY = None


@phase('XYMOVE')
def ph_xymove(c):
    mo = Mo(c, c.r(0))
    mx, my = mo.momx, mo.momy
    zero = b_and(eq(mx, 0), eq(my, 0))
    c.setr(3, mo.player)
    with c.when(zero):
        # end of a charge
        mo.setfl('charging', 0)
        mo.set('momx', 0)
        mo.set('momy', 0)
        mo.set('momz', 0)
        call_setstate(c, c.r(0), lookup(defs.TT_SPAWN, mo.type, split=0), 'XY_RET')
    with c.when(b_not(zero)):
        mx = vmax(vmin(mx, MAXMOVE), -MAXMOVE)
        my = vmax(vmin(my, MAXMOVE), -MAXMOVE)
        mo.set('momx', mx)
        mo.set('momy', my)
        c.setr(1, mx)
        c.setr(2, my)
        c.setr(4, 0)
        xy_step(c, mo, mx, my)


def xy_step(c, mo, xm, ym):
    half = b_or(gt(xm, MAXMOVE // 2), gt(ym, MAXMOVE // 2))
    tx = _half_trunc(xm)
    ty = _half_trunc(ym)
    px = wrap32(mo.x + sel(half, tx, xm))
    py = wrap32(mo.y + sel(half, ty, ym))
    c.setr(1, sel(half, shr(xm, 1), 0))
    c.setr(2, sel(half, shr(ym, 1), 0))
    call_trymove(c, c.r(0), px, py, 'XY_AFTER')


def _half_trunc(v):
    """v / 2 cut toward zero"""
    v = cv(v)
    return shr(v + lt(v, 0), 1)


@phase('XY_AFTER')
def ph_xy_after(c):
    mo = Mo(c, c.r(0))
    ok = c.rvb(0)
    with c.when(ok):
        c.goto('XY_NEXT')
    with c.when(b_not(ok)):
        isp = ge(c.r(3), 0)
        with c.when(isp):
            c.call('SLIDE', [c.r(0)], 'XY_NEXT')
        with c.when(b_not(isp)):
            mis = mo.fl('missile')
            with c.when(mis):
                cl = c.g('tm_ceilline')
                L = lc()
                back = lookup(np.maximum(L.back, 0), vmax(cl, 0), split=64)
                sky = b_and(ge(cl, 0), V.const(1) - lt(lookup(L.back, vmax(cl, 0), split=64), 0),
                            eq(c.ag('sec_ceilpic', back), geom.M.skyflat))
                with c.when(sky):
                    remove_mobj(c, c.r(0))
                    c.ret(1)
                with c.when(b_not(sky)):
                    c.call('EXPLODE', [c.r(0)], 'XY_NEXT')
            with c.when(b_not(mis)):
                mo.set('momx', 0)
                mo.set('momy', 0)
                c.goto('XY_NEXT')


@phase('XY_NEXT')
def ph_xy_next(c):
    mo = Mo(c, c.r(0))
    more = b_or(ne(c.r(1), 0), ne(c.r(2), 0))
    with c.when(more):
        xy_step(c, mo, c.r(1), c.r(2))
    with c.when(b_not(more)):
        called = friction(c, mo)
        with c.when(b_not(called)):
            c.ret(0)   # (otherwise XY_FRIC_RET returns after the state change)


@phase('XY_RET')
def ph_xy_ret(c):
    c.ret(0)


def friction(c, mo):
    p = c.r(3)
    isp = ge(p, 0)
    mis = b_or(mo.fl('missile'), mo.fl('charging'))
    air = gt(mo.z, mo.floorz)
    mx, my = mo.momx, mo.momy
    corpse = b_and(mo.fl('corpse'), b_or(gt(mx, FU // 4), lt(mx, -FU // 4), gt(my, FU // 4), lt(my, -FU // 4)),
                   ne(mo.floorz, c.ag('sec_floor', mo.sector)))
    cmdstill = b_and(eq(pl(c, 'cmd_fwd'), 0), eq(pl(c, 'cmd_side'), 0))
    small = b_and(gt(mx, -4096), lt(mx, 4096), gt(my, -4096), lt(my, 4096))
    stop = b_and(small, b_or(b_not(isp), cmdstill))
    keep = b_or(mis, air, corpse)
    pm = Mo(c, pl(c, 'mo'))
    st = pm.state
    walking = b_and(ge(st, S('player chase 1')), le(st, S('player chase 1') + 3))
    called = b_and(b_not(keep), stop, isp, walking)
    with c.when(b_not(keep)):
        with c.when(stop):
            with c.when(called):
                c.call('SETSTATE', [pl(c, 'mo'), S('player')], 'XY_FRIC_RET')
            mo.set('momx', 0)
            mo.set('momy', 0)
        with c.when(b_not(stop)):
            mo.set('momx', fixmul(mx, 0xE800))
            mo.set('momy', fixmul(my, 0xE800))
    return called


@phase('XY_FRIC_RET')
def ph_xy_fric_ret(c):
    c.ret(0)


# ------------------------------------------------------------------ vertical movement (§4.2), inline
def zmove(c, mo, slot):
    """returns (explode) flag; performs everything else inline"""
    isp = ge(mo.player, 0)
    z = mo.z
    fz = mo.floorz
    with c.when(b_and(isp, lt(z, fz))):
        vh = pl(c, 'viewheight') - (fz - z)
        c.s('p0_viewheight', vh)
        c.s('p0_deltaviewheight', shr(41 * FU - vh, 3))
    z = wrap32(z + mo.momz)
    # floating toward target
    fl = b_and(mo.fl('floats'), ge(mo.target, 0), b_not(mo.fl('charging')), b_not(mo.fl('adjusting height')))
    tg = Mo(c, mo.target)
    dist = geom.approx_dist(tg.x - mo.x, tg.y - mo.y)
    delta = tg.z + shr(mo.height, 1) - z
    up = b_and(fl, gt(delta, 0), lt(dist, delta * 3))
    dn = b_and(fl, lt(delta, 0), lt(dist, -delta * 3))
    z = z + 4 * FU * up - 4 * FU * dn
    momz = mo.momz
    onfloor = le(z, fz)
    expl = V.const(0)
    charging = mo.fl('charging')
    with c.when(onfloor):
        neg = lt(momz, 0)
        with c.when(b_and(neg, isp, lt(momz, -8 * FU))):
            c.s('p0_deltaviewheight', shr(momz, 3))
            sound(c, defs.snd('oof'), slot)
        momz2 = sel(neg, 0, momz)
        # Doom II 1.9: charging flips after (version before Ultimate)
        momz2 = sel(charging, -momz2, momz2)
        mo.set('momz', momz2)
        mo.set('z', fz)
    expl = b_and(onfloor, mo.fl('missile'), b_not(mo.fl('no clipping')))
    with c.when(b_not(onfloor)):
        mo.set('z', z)
        with c.when(b_not(mo.fl('no gravity'))):
            mo.set('momz', sel(eq(momz, 0), -2 * FU, momz - FU))
    # ceiling (skipped when the missile explodes on the floor)
    with c.when(b_not(expl)):
        z2 = mo.z
        over = gt(z2 + mo.height, mo.ceilingz)
        with c.when(over):
            mz = mo.momz
            mz = sel(gt(mz, 0), 0, mz)
            mo.set('z', mo.ceilingz - mo.height)
            mo.set('momz', sel(mo.fl('charging'), -mz, mz))
        expl2 = b_and(over, mo.fl('missile'), b_not(mo.fl('no clipping')))
    return b_or(expl, expl2)


# ------------------------------------------------------------------ an object's turn (§4)
# TURN registers: r0 mo
def needs_xy(mo):
    return b_or(ne(mo.momx, 0), ne(mo.momy, 0), mo.fl('charging'))


def needs_z(mo):
    return b_or(ne(mo.z, mo.floorz), ne(mo.momz, 0))


def turn_rest(c, mo):
    """vertical movement and animation, inline"""
    nz = needs_z(mo)
    with c.when(nz):
        ex = zmove(c, mo, c.r(0))
    with c.when(b_and(nz, ex)):
        c.call('EXPLODE', [c.r(0)], 'TURN_TICS')
    with c.when(b_not(b_and(nz, ex))):
        turn_tics(c, mo)


def turn_tics(c, mo):
    t = mo.tics
    run = ne(t, -1)
    with c.when(run):
        t2 = t - 1
        mo.set('tics', t2)
        z = eq(t2, 0)
        with c.when(z):
            c.tailcall('SETSTATE', [c.r(0), lookup(defs.ST_NEXT, mo.state, split=64)])
        with c.when(b_not(z)):
            c.ret(0)
    with c.when(b_not(run)):
        # coming back to life (nightmare / -respawn) is not compiled in this build
        c.ret(0)


@phase('TURN')
def ph_turn(c):
    mo = Mo(c, c.r(0))
    xy = needs_xy(mo)
    with c.when(xy):
        c.call('XYMOVE', [c.r(0)], 'TURN_Z')
    with c.when(b_not(xy)):
        turn_rest(c, mo)


@phase('TURN_Z')
def ph_turn_z(c):
    mo = Mo(c, c.r(0))
    gone = b_not(mo.used)
    with c.when(gone):
        c.ret(0)
    with c.when(b_not(gone)):
        turn_rest(c, mo)


@phase('TURN_TICS')
def ph_turn_tics(c):
    turn_tics(c, Mo(c, c.r(0)))


# ------------------------------------------------------------------ missile explodes (§6.1)
@phase('EXPLODE')
def ph_explode(c):
    mo = Mo(c, c.r(0))
    mo.set('momx', 0)
    mo.set('momy', 0)
    mo.set('momz', 0)
    call_setstate(c, c.r(0), lookup(defs.TT_DEATH, mo.type, split=0), 'EXPLODE_2')


@phase('EXPLODE_2')
def ph_explode2(c):
    mo = Mo(c, c.r(0))
    t = mo.tics - lowbits(rnd(c), 2)
    mo.set('tics', vmax(t, 1))
    mo.setfl('missile', 0)
    ds = lookup(defs.TT_DEATHSND, mo.type, split=0)
    with c.when(ne(ds, 0)):
        sound(c, ds, c.r(0))
    c.ret(0)
