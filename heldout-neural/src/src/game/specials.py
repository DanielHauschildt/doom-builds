"""Sectors and specials (chapter 08): line specials, movers, lights, switches, teleports, squeeze check."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, lookup, vmin, vmax, bcast, _bound, iabs, reduce_min, reduce_max, vsum, matvec,
                     gather_static, cumsum, gather, concat, tdiv, any_)
from net.machine import phase, pid
from . import defs, geom
from .defs import FU, T, S, Cfg, MV_DOOR, MV_FLOOR, MV_CEIL, MV_PLAT, MV_FLASH, MV_STROBE, MV_FIRE, MV_GLOW
from .core import Mo, flag, setflag, sound, rnd, pl, setpl, call_setstate, request_spawn, link_fields, \
    remove_mobj, ZGIVEN, ttab
from .combat import spread
from .move import _clampc, MAXRADIUS, bbox
from net import wad as W

BIG = 1 << 58
I32MAX = (1 << 31) - 1


class _Tabs:
    pass


_T = None


def tabs():
    """static tables of the map (computed once at build time)"""
    global _T
    if _T is not None:
        return _T
    m = geom.M
    t = _Tabs()
    ns = m.nsec
    t.ns = ns
    tw = (m.lflags & 4) != 0
    ps, pn, pl_, ppos = [], [], [], []
    for s in range(ns):
        for k, li in enumerate(m.sec_lines[s]):
            if not tw[li] or m.lback[li] < 0:
                continue
            ps.append(s)
            pn.append(m.lback[li] if m.lfront[li] == s else m.lfront[li])
            pl_.append(li)
            ppos.append(k)
    t.PS, t.PN, t.PL, t.PPOS = (np.array(a, np.int64) for a in (ps, pn, pl_, ppos))
    t.P = len(ps)
    t.sec_tag = np.array(m.sec_tag, np.int64)
    t.first_line = np.array([l[0] if l else -1 for l in m.sec_lines], np.int64)
    t.nlines_sec = np.array([len(l) for l in m.sec_lines], np.int64)
    bb = np.array(m.sec_blockbox, np.int64)
    t.bl, t.br, t.bb, t.bt = bb[:, 0], bb[:, 1], bb[:, 2], bb[:, 3]
    t.scroll_lines = np.array([i for i in range(m.nlines) if m.lspecial[i] == 48], np.int64)
    t.lfront = np.array(m.lfront, np.int64)
    t.lback = np.array(m.lback, np.int64)
    t.ltag = np.array(m.ltag, np.int64)
    t.lside0 = np.array(m.lside0, np.int64)
    t.lside1 = np.array(m.lside1, np.int64)
    t.lflags = np.array(m.lflags, np.int64)
    t.twosided = tw.astype(np.int64)
    return t


TEXH = None          # texture heights in raw units
SWL = None           # switch textures, (off, on) pairs in file order
TEX2SW = None        # texture -> first index in SWL (or BIG)


def init_tables(w):
    global TEXH, SWL, TEX2SW
    TEXH = W.texture_heights(w) * FU
    names = W.texture_numbers(w)
    sw = []
    for e in defs.SWITCHES:
        sw += [W.tex_num(names, e['off']), W.tex_num(names, e['on'])]
    SWL = np.array(sw, np.int64)
    TEX2SW = np.full(len(TEXH), 4 * len(SWL) + 7, np.int64)
    for i in reversed(range(len(SWL))):
        TEX2SW[SWL[i]] = i


# ------------------------------------------------------------------ heights from the neighbors (§0.2)
class Heights:
    def __init__(self, c, s):
        t = tabs()
        self.c = c
        ns = t.ns
        self.ohs = c.oh(s, ns)
        self.mask = gather_static(self.ohs, t.PS)
        self.s = s
        self._cache = {}

    def own(self, arr):
        return self.c.ag(arr, self.s)

    def nb(self, arr):
        key = 'nb_' + arr
        if key not in self._cache:
            self._cache[key] = gather_static(self.c.g(arr), tabs().PN)
        return self._cache[key]

    def lowest_floor(self):
        return vmin(self.own('sec_floor'), reduce_min(sel(self.mask, self.nb('sec_floor'), BIG)))

    def highest_floor(self):
        return vmax(-500 * FU, reduce_max(sel(self.mask, self.nb('sec_floor'), -BIG)))

    def next_floor(self):
        own = self.own('sec_floor')
        nf = self.nb('sec_floor')
        coll = b_and(self.mask, gt(nf, bcast(own, tabs().P)))
        rank = cumsum(coll)
        first = b_and(coll, le(rank, 22))
        r = reduce_min(sel(first, nf, BIG))
        self.c.s('err', self.c.g('err') + gt(vsum(coll), 22))
        return sel(lt(r, BIG), r, own)

    def lowest_ceiling(self):
        r = reduce_min(sel(self.mask, self.nb('sec_ceil'), BIG))
        return sel(lt(r, BIG), r, I32MAX)

    def highest_ceiling(self):
        return vmax(0, reduce_max(sel(self.mask, self.nb('sec_ceil'), -BIG)))

    def darkest_light(self):
        return vmin(self.own('sec_light'), reduce_min(sel(self.mask, self.nb('sec_light'), BIG)))

    def brightest_nb_light(self):
        return vmax(0, reduce_max(sel(self.mask, self.nb('sec_light'), -BIG)))

    def shortest_texture(self):
        t = tabs()
        h0 = gather_static(self.c.g('sd_bh'), t.lside0[t.PL])
        h1 = gather_static(self.c.g('sd_bh'), np.maximum(t.lside1[t.PL], 0))
        r = reduce_min(sel(self.mask, vmin(h0, h1), BIG))
        return sel(lt(r, BIG), r, I32MAX)


# ------------------------------------------------------------------ movers
def mv_alloc(c):
    used = c.g('mv_used')
    n = Cfg.MAXMV
    k = reduce_min(sel(used, BIG, V.const(np.arange(n))))
    full = ge(k, n)
    c.s('err', c.g('err') + full)
    return _bound(vmin(k, n - 1), 0, n - 1)


def new_mover(c, kind, sector, attach=True, **f):
    slot = mv_alloc(c)
    c.aset('mv_used', slot, 1)
    sq = c.g('seqctr')
    c.aset('mv_seq', slot, sq)
    c.s('seqctr', sq + 1)
    c.aset('mv_kind', slot, kind)
    c.aset('mv_sector', slot, sector)
    for k in defs.MV_FIELDS:
        if k in ('used', 'seq', 'kind', 'sector'):
            continue
        c.aset('mv_' + k, slot, f.get(k, 0))
    if attach:
        c.aset('sec_mover', sector, slot)
    return slot


def mv(c, slot, f):
    return c.ag('mv_' + f, slot)


def mvset(c, slot, f, v):
    c.aset('mv_' + f, slot, v)


def mv_end(c, slot):
    mvset(c, slot, 'used', 0)
    c.aset('sec_mover', mv(c, slot, 'sector'), -1)


def ssound(c, name):
    sound(c, defs.snd(name))


# ------------------------------------------------------------------ squeeze check (chapter 05 §12)
# CHSEC: r0 sector, r1 crush, r2 last key, r3 nofit, r4 object, r5 stood on floor
def chsec_select(c):
    """take the next object of the sector's cell range (in cell order) and check its position"""
    t = tabs()
    s = c.r(0)
    n = Cfg.MAXM
    xl, xh = lookup(t.bl, s), lookup(t.br, s)
    yl, yh = lookup(t.bb, s), lookup(t.bt, s)
    g = lambda f: c.g('mo_' + f)
    bx, by = g('bx'), g('by')
    inr = b_and(g('used'), ge(g('cell'), 0), ge(bx, bcast(xl, n)), le(bx, bcast(xh, n)), ge(by, bcast(yl, n)),
                le(by, bcast(yh, n)))
    H = yh - yl + 1
    rank = mul(_clampc(bx - bcast(xl, n)), bcast(_clampc(H, 1), n)) + _clampc(by - bcast(yl, n))
    key = rank * (1 << 40) + ((1 << 40) - 1 - g('link'))
    k2 = sel(b_and(inr, gt(key, bcast(c.rk(2), n))), key, BIG)
    kmin = reduce_min(k2)
    found = lt(kmin, BIG)
    with c.when(b_not(found)):
        c.ret(c.r(3))
    with c.when(found):
        oh = eq(k2, bcast(kmin, n))
        j = vsum(mul(oh, V.const(np.arange(n))))
        c.setr(2, kmin)
        c.setr(4, j)
        mo = Mo(c, j)
        c.setr(5, eq(mo.z, mo.floorz))
        c.call('TRYMOVE', [j, mo.x, mo.y, -1, 1, 0], 'CHSEC_2')


@phase('CHSEC')
def ph_chsec(c):
    chsec_select(c)


@phase('CHSEC_2')
def ph_chsec2(c):
    j = c.r(4)
    mo = Mo(c, j)
    fz, cz = c.g('tm_floorz'), c.g('tm_ceilingz')
    mo.set('floorz', fz)
    mo.set('ceilingz', cz)
    h = mo.height
    z = sel(c.rb(5), fz, sel(gt(wrap32(mo.z + h), cz), cz - h, mo.z))
    mo.set('z', z)
    fits = ge(cz - fz, h)
    with c.when(fits):
        chsec_select(c)          # the next object, in this application
    with c.when(b_not(fits)):
        dead = le(mo.health, 0)
        with c.when(dead):
            f = setflag(mo.flags, 'solid', 0)
            mo.set('flags', f)
            mo.set('height', 0)
            mo.set('radius', 0)
            call_setstate(c, j, S('crushed remains'), 'CHSEC')
        drop = b_and(b_not(dead), mo.fl('dropped'))
        with c.when(drop):
            remove_mobj(c, j)
            c.goto('CHSEC')
        other = b_and(b_not(dead), b_not(drop))
        with c.when(b_and(other, b_not(mo.fl('shootable')))):
            chsec_select(c)
        hit = b_and(other, mo.fl('shootable'))
        with c.when(hit):
            c.setr(3, 1)
            hurt = b_and(ne(c.r(1), 0), eq(lowbits(c.g('leveltime'), 2), 0))
            with c.when(hurt):
                c.call('DAMAGE', [j, -1, -1, 10], 'CHSEC_3')
            with c.when(b_not(hurt)):
                c.goto('CHSEC')


@phase('CHSEC_3')
def ph_chsec3(c):
    mo = Mo(c, c.r(4))
    request_spawn(c, T('blood'), mo.x, mo.y, wrap32(mo.z + tdiv(mo.height, 2, 32)), ZGIVEN)
    c.goto('CHSEC_4')


@phase('CHSEC_4')
def ph_chsec4(c):
    b = Mo(c, c.g('spawned'))
    b.set('momx', spread(c, 12))
    b.set('momy', spread(c, 12))
    c.goto('CHSEC')


def call_chsec(c, sector, crush, retphase):
    c.call('CHSEC', [sector, crush, -1, 0], retphase)


# ------------------------------------------------------------------ moving a plane (§5.1)
# MOVEPLANE: r0 sector, r1 speed, r2 dest, r3 crush, r4 0 floor / 1 ceiling, r5 dir, r6 last height, r7 case
OK_, CRUSHED, PASTDEST = 0, 1, 2


@phase('MOVEPLANE')
def ph_moveplane(c):
    s, speed, dest, crush, fc, d = (c.r(i) for i in range(6))
    isceil = eq(fc, 1)
    h = sel(isceil, c.ag('sec_ceil', s), c.ag('sec_floor', s))
    c.setr(6, h)
    down = eq(d, -1)
    nh = sel(down, wrap32(h - speed), wrap32(h + speed))
    past = sel(down, lt(nh, dest), gt(nh, dest))
    newh = sel(past, dest, nh)
    with c.when(isceil):
        c.aset('sec_ceil', s, newh)
    with c.when(b_not(isceil)):
        c.aset('sec_floor', s, newh)
    # case: 0 last step, 1 floor down, 2 floor up / ceiling down, 3 ceiling up
    case = sel(past, 0, sel(b_and(b_not(isceil), down), 1, sel(b_and(isceil, b_not(down)), 3, 2)))
    c.setr(7, case)
    call_chsec(c, s, crush, 'MOVEPLANE_2')


@phase('MOVEPLANE_2')
def ph_moveplane2(c):
    nofit = c.rvb(0)
    case = c.r(7)
    s = c.r(0)
    restore = b_and(nofit, b_or(eq(case, 0), eq(case, 1), b_and(eq(case, 2), ne(c.r(3), 1))))
    res = sel(eq(case, 0), PASTDEST, sel(b_and(nofit, ne(case, 3)), CRUSHED, OK_))
    c.setr(7, res)
    with c.when(restore):
        with c.when(eq(c.r(4), 1)):
            c.aset('sec_ceil', s, c.r(6))
        with c.when(eq(c.r(4), 0)):
            c.aset('sec_floor', s, c.r(6))
        call_chsec(c, s, c.r(3), 'MOVEPLANE_3')
    with c.when(b_not(restore)):
        c.ret(res)


@phase('MOVEPLANE_3')
def ph_moveplane3(c):
    c.ret(c.r(7))


def call_moveplane(c, s, speed, dest, crush, fc, d, retphase):
    c.call('MOVEPLANE', [s, speed, dest, crush, fc, d], retphase)


# ------------------------------------------------------------------ mover turns
# MV_TURN: r0 mover
@phase('MV_TURN')
def ph_mv_turn(c):
    k = c.r(0)
    kind = mv(c, k, 'kind')
    s = mv(c, k, 'sector')
    d = mv(c, k, 'dir')
    ty = mv(c, k, 'type')
    speed = mv(c, k, 'speed')
    cnt = mv(c, k, 'count')
    with c.when(eq(kind, MV_DOOR)):
        waiting = b_or(eq(d, 0), eq(d, 2))
        with c.when(waiting):
            n = cnt - 1
            mvset(c, k, 'count', n)
            z = eq(n, 0)
            with c.when(b_and(z, eq(d, 0))):
                with c.when(eq(ty, 0)):
                    mvset(c, k, 'dir', -1)
                    ssound(c, 'dorcls')
                with c.when(eq(ty, 5)):
                    mvset(c, k, 'dir', -1)
                    ssound(c, 'bdcls')
                with c.when(eq(ty, 1)):
                    mvset(c, k, 'dir', 1)
                    ssound(c, 'doropn')
            with c.when(b_and(z, eq(d, 2), eq(ty, 4))):
                mvset(c, k, 'dir', 1)
                mvset(c, k, 'type', 0)
                ssound(c, 'doropn')
            c.ret(0)
        with c.when(eq(d, -1)):
            call_moveplane(c, s, speed, c.ag('sec_floor', s), 0, 1, -1, 'DOOR_DOWN')
        with c.when(eq(d, 1)):
            call_moveplane(c, s, speed, mv(c, k, 'top'), 0, 1, 1, 'DOOR_UP')
    with c.when(eq(kind, MV_FLOOR)):
        call_moveplane(c, s, speed, mv(c, k, 'top'), mv(c, k, 'crush'), 0, d, 'FLOOR_2')
    with c.when(eq(kind, MV_CEIL)):
        with c.when(eq(d, 0)):
            c.ret(0)
        with c.when(eq(d, 1)):
            call_moveplane(c, s, speed, mv(c, k, 'top'), 0, 1, 1, 'CEIL_2')
        with c.when(eq(d, -1)):
            call_moveplane(c, s, speed, mv(c, k, 'bot'), mv(c, k, 'crush'), 1, -1, 'CEIL_2')
    with c.when(eq(kind, MV_PLAT)):
        with c.when(eq(d, 0)):
            call_moveplane(c, s, speed, mv(c, k, 'top'), mv(c, k, 'crush'), 0, 1, 'PLAT_2')
        with c.when(eq(d, 1)):
            call_moveplane(c, s, speed, mv(c, k, 'bot'), 0, 0, -1, 'PLAT_2')
        with c.when(eq(d, 2)):
            n = cnt - 1
            mvset(c, k, 'count', n)
            with c.when(eq(n, 0)):
                mvset(c, k, 'dir', sel(eq(c.ag('sec_floor', s), mv(c, k, 'bot')), 0, 1))
                ssound(c, 'pstart')
            c.ret(0)
        with c.when(eq(d, 3)):
            c.ret(0)
    light = c.ag('sec_light', s)
    with c.when(eq(kind, MV_FLASH)):
        n = cnt - 1
        mvset(c, k, 'count', n)
        with c.when(eq(n, 0)):
            r = rnd(c)
            br = eq(light, mv(c, k, 'maxl'))
            c.aset('sec_light', s, sel(br, mv(c, k, 'minl'), mv(c, k, 'maxl')))
            mvset(c, k, 'count', sel(br, lowbits(r, 3), mul(lowbits(shr(r, 6), 1), 64)) + 1)
        c.ret(0)
    with c.when(eq(kind, MV_STROBE)):
        strobe_turn(c, k, s, cnt, light)
        c.ret(0)
    with c.when(eq(kind, MV_FIRE)):
        n = cnt - 1
        mvset(c, k, 'count', n)
        with c.when(eq(n, 0)):
            amount = lowbits(rnd(c), 2) * 16
            lo = lt(light - amount, mv(c, k, 'minl'))
            c.aset('sec_light', s, sel(lo, mv(c, k, 'minl'), mv(c, k, 'maxl') - amount))
            mvset(c, k, 'count', 4)
        c.ret(0)
    with c.when(eq(kind, MV_GLOW)):
        glow_turn(c, k, s, d, light)
        c.ret(0)


def strobe_turn(c, k, s, cnt, light):
    n = cnt - 1
    mvset(c, k, 'count', n)
    with c.when(eq(n, 0)):
        dark = eq(light, mv(c, k, 'minl'))
        c.aset('sec_light', s, sel(dark, mv(c, k, 'maxl'), mv(c, k, 'minl')))
        mvset(c, k, 'count', sel(dark, mv(c, k, 'maxt'), mv(c, k, 'mint')))


def glow_turn(c, k, s, d, light):
    dn = eq(d, -1)
    l1 = sel(dn, light - 8, light + 8)
    back = sel(dn, le(l1, mv(c, k, 'minl')), ge(l1, mv(c, k, 'maxl')))
    c.aset('sec_light', s, sel(back, light, l1))
    mvset(c, k, 'dir', sel(back, -d, d))


@phase('DOOR_DOWN')
def ph_door_down(c):
    k = c.r(0)
    res = c.rv(0)
    ty = mv(c, k, 'type')
    with c.when(eq(res, PASTDEST)):
        with c.when(b_or(eq(ty, 5), eq(ty, 7))):
            mv_end(c, k)
            ssound(c, 'bdcls')
        with c.when(b_or(eq(ty, 0), eq(ty, 2))):
            mv_end(c, k)
        with c.when(eq(ty, 1)):
            mvset(c, k, 'dir', 0)
            mvset(c, k, 'count', 35 * 30)
    with c.when(eq(res, CRUSHED)):
        with c.when(b_and(ne(ty, 2), ne(ty, 7))):
            mvset(c, k, 'dir', 1)
            ssound(c, 'doropn')
    c.ret(0)


@phase('DOOR_UP')
def ph_door_up(c):
    k = c.r(0)
    res = c.rv(0)
    ty = mv(c, k, 'type')
    with c.when(eq(res, PASTDEST)):
        with c.when(b_or(eq(ty, 0), eq(ty, 5))):
            mvset(c, k, 'dir', 0)
            mvset(c, k, 'count', mv(c, k, 'wait'))
        with c.when(b_or(eq(ty, 1), eq(ty, 3), eq(ty, 6))):
            mv_end(c, k)
    c.ret(0)


@phase('FLOOR_2')
def ph_floor2(c):
    k = c.r(0)
    res = c.rv(0)
    s = mv(c, k, 'sector')
    with c.when(eq(lowbits(c.g('leveltime'), 3), 0)):
        ssound(c, 'stnmov')
    with c.when(eq(res, PASTDEST)):
        ty, d = mv(c, k, 'type'), mv(c, k, 'dir')
        chg = b_or(b_and(eq(d, 1), eq(ty, 11)), b_and(eq(d, -1), eq(ty, 6)))
        with c.when(chg):
            c.aset('sec_special', s, mv(c, k, 'newspecial'))
            c.aset('sec_floorpic', s, mv(c, k, 'tex'))
        mv_end(c, k)
        ssound(c, 'pstop')
    c.ret(0)


def ceil_remove(c, k):
    listed = mv(c, k, 'listed')
    with c.when(listed):
        mv_end(c, k)


@phase('CEIL_2')
def ph_ceil2(c):
    k = c.r(0)
    res = c.rv(0)
    ty, d = mv(c, k, 'type'), mv(c, k, 'dir')
    with c.when(b_and(eq(lowbits(c.g('leveltime'), 3), 0), ne(ty, 5))):
        ssound(c, 'stnmov')
    past = eq(res, PASTDEST)
    with c.when(b_and(eq(d, 1), past)):
        with c.when(eq(ty, 1)):
            ceil_remove(c, k)
        with c.when(eq(ty, 5)):
            ssound(c, 'pstop')
        with c.when(b_and(ge(ty, 3), le(ty, 5))):
            mvset(c, k, 'dir', -1)
    with c.when(eq(d, -1)):
        with c.when(past):
            with c.when(eq(ty, 5)):
                ssound(c, 'pstop')
            with c.when(b_or(eq(ty, 5), eq(ty, 3))):
                mvset(c, k, 'speed', FU)
            with c.when(b_and(ge(ty, 3), le(ty, 5))):
                mvset(c, k, 'dir', 1)
            with c.when(b_or(eq(ty, 0), eq(ty, 2))):
                ceil_remove(c, k)
        with c.when(eq(res, CRUSHED)):
            with c.when(b_or(eq(ty, 5), eq(ty, 3), eq(ty, 2))):
                mvset(c, k, 'speed', FU // 8)
    c.ret(0)


@phase('PLAT_2')
def ph_plat2(c):
    k = c.r(0)
    res = c.rv(0)
    ty, d = mv(c, k, 'type'), mv(c, k, 'dir')
    with c.when(eq(d, 0)):
        with c.when(b_and(b_or(eq(ty, 2), eq(ty, 3)), eq(lowbits(c.g('leveltime'), 3), 0))):
            ssound(c, 'stnmov')
        with c.when(b_and(eq(res, CRUSHED), eq(mv(c, k, 'crush'), 0))):
            mvset(c, k, 'count', mv(c, k, 'wait'))
            mvset(c, k, 'dir', 1)
            ssound(c, 'pstart')
        with c.when(eq(res, PASTDEST)):
            mvset(c, k, 'count', mv(c, k, 'wait'))
            mvset(c, k, 'dir', 2)
            ssound(c, 'pstop')
            with c.when(ne(ty, 0)):
                mv_end(c, k)
    with c.when(b_and(eq(d, 1), eq(res, PASTDEST))):
        mvset(c, k, 'count', mv(c, k, 'wait'))
        mvset(c, k, 'dir', 2)
        ssound(c, 'pstop')
    c.ret(0)


# ------------------------------------------------------------------ trivial mover turns, vectorized
def mv_trivial(c):
    """mask of movers whose turn this tic only counts down (no draw, no plane movement)"""
    g = lambda f: c.g('mv_' + f)
    kind, d, cnt = g('kind'), g('dir'), g('count')
    nz = ne(cnt, 1)
    door_wait = b_and(eq(kind, MV_DOOR), b_or(eq(d, 0), eq(d, 2)), nz)
    plat_idle = b_and(eq(kind, MV_PLAT), b_or(b_and(eq(d, 2), nz), eq(d, 3)))
    ceil_idle = b_and(eq(kind, MV_CEIL), eq(d, 0))
    light = b_and(b_or(eq(kind, MV_FLASH), eq(kind, MV_FIRE), eq(kind, MV_STROBE)), nz)
    return b_and(g('used'), b_or(door_wait, plat_idle, ceil_idle, light, eq(kind, MV_GLOW)))


def apply_trivial_movers(c, mask):
    """turns of the masked trivial movers (one tic of countdown / glow)"""
    g = lambda f: c.g('mv_' + f)
    kind, cnt = g('kind'), g('count')
    counts = b_and(mask, b_or(eq(kind, MV_DOOR), eq(kind, MV_FLASH), eq(kind, MV_FIRE), eq(kind, MV_STROBE),
                              b_and(eq(kind, MV_PLAT), eq(g('dir'), 2))))
    c.vset('mv_count', counts, cnt - 1)
    glow = b_and(mask, eq(kind, MV_GLOW))
    # glowing sectors: one glow per sector is assumed (two lights on one sector in one batch are an error)
    ns = tabs().ns
    sec = g('sector')
    n = Cfg.MAXMV
    rows, cols = [], []
    secoh = dsl.onehot(sec, ns)                       # n*ns
    light_m = matvec(np.repeat(np.arange(n), ns), np.arange(n * ns), np.ones(n * ns),
                     mul(secoh, bcast_rows(c.g('sec_light'), n, ns)), n)
    d = g('dir')
    dn = eq(d, -1)
    l1 = sel(dn, light_m - 8, light_m + 8)
    back = sel(dn, le(l1, g('minl')), ge(l1, g('maxl')))
    newl = sel(back, light_m, l1)
    c.vset('mv_dir', glow, sel(back, -d, d))
    # write back to sectors
    sel_w = mul(secoh, bcast_cols(glow, n, ns))
    hit = matvec(np.tile(np.arange(ns), n), np.arange(n * ns), np.ones(n * ns), sel_w, ns)
    val = matvec(np.tile(np.arange(ns), n), np.arange(n * ns), np.ones(n * ns),
                 mul(sel_w, bcast_cols(newl, n, ns)), ns)
    c.s('err', c.g('err') + gt(reduce_max(hit), 1))
    c.vset('sec_light', hit, val)


def bcast_rows(v, n, ns):
    """(ns,) -> (n*ns,) repeated per row"""
    return gather_static(v, np.tile(np.arange(ns), n))


def bcast_cols(v, n, ns):
    """(n,) -> (n*ns,) each value repeated ns times"""
    return gather_static(v, np.repeat(np.arange(n), ns))


# ------------------------------------------------------------------ starting movers from a line
E_DOOR, E_FLOOR, E_CEIL, E_PLAT = 100, 200, 300, 400
E_CEIL_PAUSE, E_PLAT_PAUSE = 500, 501
E_LIGHT255, E_LIGHT35, E_BRIGHTEST, E_DARKEST, E_STROBE = 600, 601, 602, 603, 604
E_STAIRS_SLOW, E_STAIRS_FAST, E_DONUT = 700, 701, 702
E_EXIT, E_SECRET, E_TELE, E_TELE_MON, E_DIRECT = 800, 801, 802, 803, 804
E_LOCKED = 900          # + door type * 0 + key (0 blue, 1 red, 2 yellow) -> door type 6
PLAT24, PLAT32 = 402, 412

# (effect, once)
CROSS = {2: (E_DOOR + 3, 1), 3: (E_DOOR + 2, 1), 4: (E_DOOR + 0, 1), 5: (E_FLOOR + 3, 1), 6: (E_CEIL + 4, 1),
         8: (E_STAIRS_SLOW, 1), 10: (E_PLAT + 1, 1), 12: (E_BRIGHTEST, 1), 13: (E_LIGHT255, 1),
         16: (E_DOOR + 1, 1), 17: (E_STROBE, 1), 19: (E_FLOOR + 0, 1), 22: (E_PLAT + 3, 1), 25: (E_CEIL + 3, 1),
         30: (E_FLOOR + 5, 1), 35: (E_LIGHT35, 1), 36: (E_FLOOR + 2, 1), 37: (E_FLOOR + 6, 1),
         38: (E_FLOOR + 1, 1), 39: (E_TELE, 1), 40: (E_CEIL + 1, 1), 44: (E_CEIL + 2, 1), 52: (E_EXIT, 0),
         53: (E_PLAT + 0, 1), 54: (E_PLAT_PAUSE, 1), 56: (E_FLOOR + 9, 1), 57: (E_CEIL_PAUSE, 1),
         58: (E_FLOOR + 7, 1), 59: (E_FLOOR + 8, 1), 72: (E_CEIL + 2, 0), 73: (E_CEIL + 3, 0),
         74: (E_CEIL_PAUSE, 0), 75: (E_DOOR + 2, 0), 76: (E_DOOR + 1, 0), 77: (E_CEIL + 4, 0),
         79: (E_LIGHT35, 0), 80: (E_BRIGHTEST, 0), 81: (E_LIGHT255, 0), 82: (E_FLOOR + 1, 0),
         83: (E_FLOOR + 0, 0), 84: (E_FLOOR + 6, 0), 86: (E_DOOR + 3, 0), 87: (E_PLAT + 0, 0),
         88: (E_PLAT + 1, 0), 89: (E_PLAT_PAUSE, 0), 90: (E_DOOR + 0, 0), 91: (E_FLOOR + 3, 0),
         92: (E_FLOOR + 7, 0), 93: (E_FLOOR + 8, 0), 94: (E_FLOOR + 9, 0), 95: (E_PLAT + 3, 0),
         96: (E_FLOOR + 5, 0), 97: (E_TELE, 0), 98: (E_FLOOR + 2, 0), 100: (E_STAIRS_FAST, 1),
         104: (E_DARKEST, 1), 105: (E_DOOR + 5, 0), 106: (E_DOOR + 6, 0), 107: (E_DOOR + 7, 0),
         108: (E_DOOR + 5, 1), 109: (E_DOOR + 6, 1), 110: (E_DOOR + 7, 1), 119: (E_FLOOR + 4, 1),
         120: (E_PLAT + 4, 0), 121: (E_PLAT + 4, 1), 124: (E_SECRET, 0), 125: (E_TELE_MON, 1),
         126: (E_TELE_MON, 0), 128: (E_FLOOR + 4, 0), 129: (E_FLOOR + 10, 0), 130: (E_FLOOR + 10, 1),
         141: (E_CEIL + 5, 1)}
USE = {7: (E_STAIRS_SLOW, 1), 9: (E_DONUT, 1), 11: (E_EXIT, 1), 14: (PLAT32, 1), 15: (PLAT24, 1),
       18: (E_FLOOR + 4, 1), 20: (E_PLAT + 3, 1), 21: (E_PLAT + 1, 1), 23: (E_FLOOR + 1, 1), 29: (E_DOOR + 0, 1),
       41: (E_CEIL + 0, 1), 42: (E_DOOR + 2, 0), 43: (E_CEIL + 0, 0), 45: (E_FLOOR + 0, 0), 49: (E_CEIL + 3, 1),
       50: (E_DOOR + 2, 1), 51: (E_SECRET, 1), 55: (E_FLOOR + 9, 1), 60: (E_FLOOR + 1, 0), 61: (E_DOOR + 3, 0),
       62: (E_PLAT + 1, 0), 63: (E_DOOR + 0, 0), 64: (E_FLOOR + 3, 0), 65: (E_FLOOR + 9, 0), 66: (PLAT24, 0),
       67: (PLAT32, 0), 68: (E_PLAT + 3, 0), 69: (E_FLOOR + 4, 0), 70: (E_FLOOR + 2, 0), 71: (E_FLOOR + 2, 1),
       99: (E_LOCKED + 0, 0), 101: (E_FLOOR + 3, 1), 102: (E_FLOOR + 0, 1), 103: (E_DOOR + 3, 1),
       111: (E_DOOR + 5, 1), 112: (E_DOOR + 6, 1), 113: (E_DOOR + 7, 1), 114: (E_DOOR + 5, 0),
       115: (E_DOOR + 6, 0), 116: (E_DOOR + 7, 0), 122: (E_PLAT + 4, 1), 123: (E_PLAT + 4, 0),
       127: (E_STAIRS_FAST, 1), 131: (E_FLOOR + 10, 1), 132: (E_FLOOR + 10, 0), 133: (E_LOCKED + 0, 1),
       134: (E_LOCKED + 1, 0), 135: (E_LOCKED + 1, 1), 136: (E_LOCKED + 2, 0), 137: (E_LOCKED + 2, 1),
       138: (E_LIGHT255, 0), 139: (E_LIGHT35, 0), 140: (E_FLOOR + 12, 1)}
for _sp in (1, 26, 27, 28, 31, 32, 33, 34, 117, 118):
    USE[_sp] = (E_DIRECT, 0)
NSPECIAL = 142


def table(d, i, default=0):
    a = np.full(NSPECIAL, default, np.int64)
    for k, v in d.items():
        a[k] = v[i]
    return a


CROSS_EFF, CROSS_ONCE = table(CROSS, 0), table(CROSS, 1)
USE_EFF, USE_ONCE = table(USE, 0), table(USE, 1)
MISSILE_NOTRIGGER = [T('rocket'), T('plasma shot'), T('BFG shot'), T('imp shot'), T('cacodemon shot'),
                     T('baron shot')]


def spec_lookup(tab, sp):
    """table lookup by special number (out of range -> 0)"""
    ok = b_and(ge(sp, 0), lt(sp, NSPECIAL))
    return sel(ok, lookup(tab, vmax(vmin(sp, NSPECIAL - 1), 0), split=0), 0)


# CROSS_SPECIAL: r0 line, r1 side, r2 thing
@phase('CROSS_SPECIAL')
def ph_cross_special(c):
    line, side, thing = c.r(0), c.r(1), c.r(2)
    mo = Mo(c, thing)
    sp = c.ag('ln_special', line)
    isp = ge(mo.player, 0)
    eff = spec_lookup(CROSS_EFF, sp)
    once = spec_lookup(CROSS_ONCE, sp)
    nomis = V.const(1)
    for t in MISSILE_NOTRIGGER:
        nomis = b_and(nomis, ne(mo.type, t))
    monok = b_or(*[eq(sp, k) for k in (4, 10, 88, 39, 97, 125, 126)])
    ok = sel(isp, b_and(ne(sp, 125), ne(sp, 126)), b_and(nomis, monok))
    ok = b_and(ok, ne(eff, 0))
    with c.when(b_not(ok)):
        c.ret(0)
    with c.when(ok):
        with c.when(once):
            c.aset('ln_special', line, 0)
        tele = b_or(eq(eff, E_TELE), eq(eff, E_TELE_MON))
        with c.when(tele):
            c.call('TELEPORT', [line, side, thing], 'CS_RET')
        with c.when(eq(eff, E_EXIT)):
            c.s('exitlevel', 1)
            c.ret(0)
        with c.when(eq(eff, E_SECRET)):
            c.s('exitlevel', 2)
            c.ret(0)
        with c.when(b_and(b_not(tele), lt(eff, E_EXIT))):
            c.call('EV', [line, eff, thing, -1, 0], 'CS_RET')


@phase('CS_RET')
def ph_cs_ret(c):
    c.ret(0)


# USE_LINE: r0 line, r1 side, r2 user  -> rv0 success
@phase('USE_LINE')
def ph_use_line(c):
    line, side, user = c.r(0), c.r(1), c.r(2)
    mo = Mo(c, user)
    sp = c.ag('ln_special', line)
    isp = ge(mo.player, 0)
    back = eq(side, 1)
    with c.when(back):
        c.ret(eq(sp, 124))
    secret = lowbits(shr(lookup(tabs().lflags, line), 5), 1)
    monok = b_and(b_not(secret), b_or(eq(sp, 1), eq(sp, 32), eq(sp, 33), eq(sp, 34)))
    go = b_and(b_not(back), b_or(isp, monok))
    with c.when(b_and(b_not(back), b_not(go))):
        c.ret(0)
    with c.when(go):
        eff = spec_lookup(USE_EFF, sp)
        once = spec_lookup(USE_ONCE, sp)
        c.setr(5, once)
        with c.when(eq(eff, 0)):
            c.ret(1)
        with c.when(eq(eff, E_DIRECT)):
            c.call('DIRECT_DOOR', [line, user], 'USE_RET')
        with c.when(b_or(eq(eff, E_EXIT), eq(eff, E_SECRET))):
            switch_texture(c, line, once)
            c.s('exitlevel', sel(eq(eff, E_EXIT), 1, 2))
            c.ret(1)
        locked = b_and(ge(eff, E_LOCKED), lt(eff, E_LOCKED + 3))
        with c.when(locked):
            key = eff - E_LOCKED
            # blue: card0 or skull3; red: card2 / skull5; yellow: card1 / skull4 (order of chapter 07)
            has = sel(eq(key, 0), b_or(pl(c, 'card0'), pl(c, 'card3')),
                      sel(eq(key, 1), b_or(pl(c, 'card2'), pl(c, 'card5')), b_or(pl(c, 'card1'), pl(c, 'card4'))))
            with c.when(b_not(has)):
                setpl(c, 'message', 1000 + key)
                ssound(c, 'oof')
                c.ret(1)
            with c.when(has):
                c.call('EV', [line, E_DOOR + 6, user, -1, 0], 'USE_SWITCH')
        normal = b_and(ne(eff, 0), ne(eff, E_DIRECT), ne(eff, E_EXIT), ne(eff, E_SECRET), b_not(locked))
        with c.when(normal):
            c.call('EV', [line, eff, user, -1, 0], 'USE_SWITCH')


@phase('USE_SWITCH')
def ph_use_switch(c):
    line = c.r(0)
    sp = c.ag('ln_special', line)
    always = b_or(eq(sp, 138), eq(sp, 139))
    with c.when(b_or(c.rvb(0), always)):
        switch_texture(c, line, c.rb(5))
    c.ret(1)


@phase('USE_RET')
def ph_use_ret(c):
    c.ret(1)


def switch_texture(c, line, once):
    """§10: change the switch texture of the front side; starts the return if the special can be repeated"""
    with c.when(once):
        c.aset('ln_special', line, 0)
    sd = lookup(tabs().lside0, line)
    top, mid, bot = c.ag('sd_top', sd), c.ag('sd_mid', sd), c.ag('sd_bot', sd)
    it, im, ib = lookup(TEX2SW, top), lookup(TEX2SW, mid), lookup(TEX2SW, bot)
    i = vmin(it, vmin(im, ib))
    found = lt(i, len(SWL))
    with c.when(found):
        ssound(c, 'swtchn')
        where = sel(eq(it, i), 0, sel(eq(im, i), 1, 2))
        other = lookup(SWL[np.arange(len(SWL)) ^ 1], vmin(i, len(SWL) - 1))
        old = lookup(SWL, vmin(i, len(SWL) - 1))
        with c.when(eq(where, 0)):
            c.aset('sd_top', sd, other)
        with c.when(eq(where, 1)):
            c.aset('sd_mid', sd, other)
        with c.when(eq(where, 2)):
            c.aset('sd_bot', sd, other)
            c.aset('sd_bh', sd, lookup(TEXH, other))
        with c.when(b_not(once)):
            bl, bt = c.g('btn_line'), c.g('btn_timer')
            nb = Cfg.NBTN
            dup = any_(b_and(gt(bt, 0), eq(bl, bcast(line, nb))))
            free = reduce_min(sel(gt(bt, 0), BIG, V.const(np.arange(nb))))
            full = ge(free, nb)
            with c.when(b_not(dup)):
                c.s('err', c.g('err') + full)
                fi = vmin(free, nb - 1)
                with c.when(b_not(full)):
                    c.aset('btn_line', fi, line)
                    c.aset('btn_where', fi, where)
                    c.aset('btn_tex', fi, old)
                    c.aset('btn_timer', fi, 35)


# DIRECT_DOOR: r0 line, r1 user
@phase('DIRECT_DOOR')
def ph_direct_door(c):
    t = tabs()
    line, user = c.r(0), c.r(1)
    sp = c.ag('ln_special', line)
    isp = ge(Mo(c, user).player, 0)
    key = sel(b_or(eq(sp, 26), eq(sp, 32)), 0, sel(b_or(eq(sp, 28), eq(sp, 33)), 1,
                                                     sel(b_or(eq(sp, 27), eq(sp, 34)), 2, -1)))
    haskey = sel(eq(key, 0), b_or(pl(c, 'card0'), pl(c, 'card3')),
                 sel(eq(key, 1), b_or(pl(c, 'card2'), pl(c, 'card5')), b_or(pl(c, 'card1'), pl(c, 'card4'))))
    stop = b_and(ge(key, 0), b_or(b_not(isp), b_not(haskey)))
    with c.when(stop):
        with c.when(isp):
            setpl(c, 'message', 1100 + key)
            ssound(c, 'oof')
        c.ret(0)
    with c.when(b_not(stop)):
        bk = lookup(t.lback, line)
        c.s('err', c.g('err') + lt(bk, 0))
        s = vmax(bk, 0)
        att = c.ag('sec_mover', s)
        reuse = b_and(ge(att, 0), b_or(eq(sp, 1), eq(sp, 26), eq(sp, 27), eq(sp, 28), eq(sp, 117)))
        with c.when(reuse):
            k = vmax(att, 0)
            kind = mv(c, k, 'kind')
            f = {MV_DOOR: 'dir', MV_PLAT: 'wait', MV_CEIL: 'speed', MV_FLOOR: 'newspecial'}
            for kd, fld in f.items():
                with c.when(eq(kind, kd)):
                    v = mv(c, k, fld)
                    with c.when(eq(v, -1)):
                        mvset(c, k, fld, 1)
                    with c.when(b_and(ne(v, -1), isp)):
                        mvset(c, k, fld, -1)
            c.ret(0)
        with c.when(b_not(reuse)):
            fast = b_or(eq(sp, 117), eq(sp, 118))
            with c.when(fast):
                ssound(c, 'bdopn')
            with c.when(b_not(fast)):
                ssound(c, 'doropn')
            stay = b_or(b_and(ge(sp, 31), le(sp, 34)), eq(sp, 118))
            with c.when(stay):
                c.aset('ln_special', line, 0)
            ty = sel(eq(sp, 117), 5, sel(eq(sp, 118), 6, sel(stay, 3, 0)))
            h = Heights(c, s)
            new_mover(c, MV_DOOR, s, type=ty, dir=1, speed=sel(fast, 8 * FU, 2 * FU), wait=150,
                      top=wrap32(h.lowest_ceiling() - 4 * FU))
            c.ret(0)


# EV: r0 line, r1 effect, r2 user, r3 last sector, r4 started, r5 value, r6 step sector, r7 stair flat
@phase('EV')
def ph_ev(c):
    t = tabs()
    eff = c.r(1)
    tag = lookup(t.ltag, c.r(0))
    n = Cfg.MAXMV
    g = lambda f: c.g('mv_' + f)
    mytag = b_and(g('used'), eq(g('tag'), bcast(tag, n)))
    # pause / resume (§7.3, §8.3)
    ceil = b_and(mytag, eq(g('kind'), MV_CEIL), g('listed'))
    plat = b_and(mytag, eq(g('kind'), MV_PLAT))
    with c.when(eq(eff, E_CEIL_PAUSE)):
        m = b_and(ceil, ne(g('dir'), 0))
        c.vset('mv_olddir', m, g('dir'))
        c.vset('mv_dir', m, 0)
        c.ret(0)
    with c.when(eq(eff, E_PLAT_PAUSE)):
        m = b_and(plat, ne(g('dir'), 3))
        c.vset('mv_olddir', m, g('dir'))
        c.vset('mv_dir', m, 3)
        c.ret(0)
    with c.when(b_and(ge(eff, E_CEIL + 3), le(eff, E_CEIL + 5))):
        m = b_and(ceil, eq(g('dir'), 0))
        c.vset('mv_dir', m, g('olddir'))
    with c.when(eq(eff, E_PLAT + 0)):
        m = b_and(plat, eq(g('dir'), 3))
        c.vset('mv_dir', m, g('olddir'))
    with c.when(b_or(eq(eff, E_LIGHT255), eq(eff, E_LIGHT35))):
        ms = eq(V.const(t.sec_tag), bcast(tag, t.ns))
        c.vset('sec_light', ms, bcast(sel(eq(eff, E_LIGHT255), 255, 35), t.ns))
        c.ret(1)
    with c.when(b_and(ne(eff, E_CEIL_PAUSE), ne(eff, E_PLAT_PAUSE), ne(eff, E_LIGHT255), ne(eff, E_LIGHT35))):
        c.goto('EV_NEXT')


def next_tagged(c, after):
    t = tabs()
    tag = lookup(t.ltag, c.r(0))
    idx = V.const(np.arange(t.ns))
    m = b_and(eq(V.const(t.sec_tag), bcast(tag, t.ns)), gt(idx, bcast(after, t.ns)))
    s = reduce_min(sel(m, idx, BIG))
    return lt(s, BIG), _bound(vmin(s, t.ns - 1), 0, t.ns - 1)


@phase('EV_NEXT')
def ph_ev_next(c):
    t = tabs()
    eff = c.r(1)
    found, s = next_tagged(c, c.r(3))
    with c.when(b_not(found)):
        c.ret(c.r(4))
    with c.when(found):
        c.setr(3, s)
        att = ge(c.ag('sec_mover', s), 0)
        h = Heights(c, s)
        own_f = c.ag('sec_floor', s)
        own_c = c.ag('sec_ceil', s)
        line = c.r(0)
        fr = lookup(t.lfront, line)
        free = b_not(att)
        # ---- doors (§5.2)
        isdoor = b_and(ge(eff, E_DOOR), le(eff, E_DOOR + 7))
        with c.when(b_and(isdoor, free)):
            ty = eff - E_DOOR
            lc4 = wrap32(h.lowest_ceiling() - 4 * FU)
            top = sel(eq(ty, 1), own_c, lc4)
            closing = b_or(eq(ty, 1), eq(ty, 2), eq(ty, 7))
            fast = b_and(ge(ty, 5), le(ty, 7))
            with c.when(b_or(eq(ty, 1), eq(ty, 2))):
                ssound(c, 'dorcls')
            with c.when(eq(ty, 7)):
                ssound(c, 'bdcls')
            differs = ne(top, own_c)
            with c.when(b_and(b_or(eq(ty, 0), eq(ty, 3)), differs)):
                ssound(c, 'doropn')
            with c.when(b_and(b_or(eq(ty, 5), eq(ty, 6)), differs)):
                ssound(c, 'bdopn')
            new_mover(c, MV_DOOR, s, type=ty, dir=sel(closing, -1, 1), speed=sel(fast, 8 * FU, 2 * FU), wait=150,
                      top=top)
        # ---- floors (§6.2)
        isfloor = b_and(ge(eff, E_FLOOR), le(eff, E_FLOOR + 12))
        with c.when(b_and(isfloor, free)):
            ty = eff - E_FLOOR
            hf = h.highest_floor()
            lf = h.lowest_floor()
            rc = vmin(h.lowest_ceiling(), own_c)
            nf = h.next_floor()
            goal = sel(eq(ty, 0), hf, sel(eq(ty, 1), lf, sel(eq(ty, 2), sel(ne(hf, own_f), wrap32(hf + 8 * FU), hf),
                       sel(eq(ty, 3), rc, sel(eq(ty, 4), nf, sel(eq(ty, 5), wrap32(own_f + h.shortest_texture()),
                       sel(eq(ty, 6), lf, sel(b_or(eq(ty, 7), eq(ty, 8)), wrap32(own_f + 24 * FU),
                       sel(eq(ty, 9), wrap32(rc - 8 * FU), sel(eq(ty, 10), nf, wrap32(own_f + 512 * FU)))))))))))
            down = b_or(eq(ty, 0), eq(ty, 1), eq(ty, 2), eq(ty, 6))
            speed = sel(b_or(eq(ty, 2), eq(ty, 10)), 4 * FU, FU)
            with c.when(eq(ty, 8)):
                c.aset('sec_floorpic', s, c.ag('sec_floorpic', fr))
                c.aset('sec_special', s, c.ag('sec_special', fr))
            with c.when(eq(ty, 6)):
                c.setr(5, lf)
            new_mover(c, MV_FLOOR, s, type=ty, dir=sel(down, -1, 1), speed=speed, top=goal,
                      crush=eq(ty, 9), tex=c.ag('sec_floorpic', s))
        # ---- ceilings (§7.1)
        isceil = b_and(ge(eff, E_CEIL), le(eff, E_CEIL + 5))
        with c.when(b_and(isceil, free)):
            ty = eff - E_CEIL
            up = eq(ty, 1)
            bot = sel(eq(ty, 0), own_f, wrap32(own_f + 8 * FU))
            top = sel(up, h.highest_ceiling(), own_c)
            nl = vsum(b_and(c.g('mv_used'), eq(c.g('mv_kind'), MV_CEIL), c.g('mv_listed')))
            new_mover(c, MV_CEIL, s, type=ty, dir=sel(up, 1, -1), speed=sel(eq(ty, 4), 2 * FU, FU), bot=bot,
                      top=top, crush=ge(ty, 3), tag=lookup(t.sec_tag, s),
                      listed=lt(nl, 30))
        # ---- lifts (§8.1)
        isplat = b_or(b_and(ge(eff, E_PLAT), le(eff, E_PLAT + 4)), eq(eff, PLAT32))
        with c.when(b_and(isplat, free)):
            ty = sel(eq(eff, PLAT32), 2, eff - E_PLAT)
            np_ = vsum(b_and(c.g('mv_used'), eq(c.g('mv_kind'), MV_PLAT)))
            c.s('err', c.g('err') + ge(np_, 30))
            lf = h.lowest_floor()
            amount = sel(eq(eff, PLAT32), 32 * FU, 24 * FU)
            high = sel(eq(ty, 0), vmax(h.highest_floor(), own_f), sel(eq(ty, 2), wrap32(own_f + amount),
                                                                      sel(eq(ty, 3), h.next_floor(), own_f)))
            low = sel(b_or(eq(ty, 2), eq(ty, 3)), 0, lf)
            speed = sel(eq(ty, 0), FU, sel(eq(ty, 1), 4 * FU, sel(eq(ty, 4), 8 * FU, FU // 2)))
            wait = sel(b_or(eq(ty, 2), eq(ty, 3)), 0, 105)
            chg = b_or(eq(ty, 2), eq(ty, 3))
            with c.when(chg):
                c.aset('sec_floorpic', s, c.ag('sec_floorpic', fr))
                ssound(c, 'stnmov')
            with c.when(eq(ty, 3)):
                c.aset('sec_special', s, 0)
            with c.when(eq(ty, 0)):
                r = rnd(c)
            status = sel(eq(ty, 0), lowbits(r, 1), sel(b_or(eq(ty, 1), eq(ty, 4)), 1, 0))
            with c.when(b_not(chg)):
                ssound(c, 'pstart')
            new_mover(c, MV_PLAT, s, type=ty, dir=status, speed=speed, top=high, bot=low, wait=wait,
                      tag=lookup(t.ltag, line))
        anymover = b_or(isdoor, isfloor, isceil, isplat)
        with c.when(b_and(anymover, free)):
            c.setr(4, 1)
        with c.when(b_and(isfloor, free, eq(eff, E_FLOOR + 6))):
            c.goto('FLOOR_CHANGE')
        with c.when(b_and(anymover, b_or(att, ne(eff, E_FLOOR + 6)))):
            c.goto('EV_NEXT')
        # ---- lights (§4.5)
        with c.when(eq(eff, E_BRIGHTEST)):
            v = c.r(5)
            v = sel(eq(v, 0), h.brightest_nb_light(), v)
            c.setr(5, v)
            c.aset('sec_light', s, v)
            c.goto('EV_NEXT')
        with c.when(eq(eff, E_DARKEST)):
            c.aset('sec_light', s, h.darkest_light())
            c.goto('EV_NEXT')
        with c.when(eq(eff, E_STROBE)):
            with c.when(free):
                spawn_strobe(c, s, h, 35, False)
            c.goto('EV_NEXT')
        # ---- stairs (§6.3) and donut (§6.4)
        stairs = b_or(eq(eff, E_STAIRS_SLOW), eq(eff, E_STAIRS_FAST))
        with c.when(b_and(stairs, att)):
            c.goto('EV_NEXT')
        with c.when(b_and(stairs, free)):
            fast = eq(eff, E_STAIRS_FAST)
            size = sel(fast, 16 * FU, 8 * FU)
            speed = sel(fast, 4 * FU, FU // 4)
            hgt = wrap32(own_f + size)
            new_mover(c, MV_FLOOR, s, type=0, dir=1, speed=speed, top=hgt, crush=10)
            c.setr(4, 1)
            c.setr(5, hgt)
            c.setr(6, s)
            c.setr(7, c.ag('sec_floorpic', s))
            c.goto('STAIRS')
        donut = eq(eff, E_DONUT)
        with c.when(b_and(donut, att)):
            c.goto('EV_NEXT')
        with c.when(b_and(donut, free)):
            c.setr(4, 1)
            c.goto('DONUT')


def spawn_strobe(c, s, h, darktime, insync):
    light = c.ag('sec_light', s)
    mn = h.darkest_light()
    mn = sel(eq(mn, light), 0, mn)
    c.aset('sec_special', s, 0)
    if insync is True:
        cnt = V.const(1)
    else:
        r = rnd(c) if insync is False else None
        cnt = lowbits(r, 3) + 1
        if insync is not False:
            cnt = sel(insync, 1, cnt)
    new_mover(c, MV_STROBE, s, attach=False, maxl=light, minl=mn, maxt=5, mint=darktime, count=cnt)


@phase('STAIRS')
def ph_stairs(c):
    t = tabs()
    step_s = c.r(6)
    fast = eq(c.r(1), E_STAIRS_FAST)
    size = sel(fast, 16 * FU, 8 * FU)
    speed = sel(fast, 4 * FU, FU // 4)
    ohs = c.oh(step_s, t.ns)
    mask = gather_static(ohs, t.PS)
    front_is = eq(V.const(t.lfront[t.PL]), bcast(step_s, t.P))
    bkf = gather_static(c.g('sec_floorpic'), t.lback[t.PL])
    cand = b_and(mask, front_is, eq(bkf, bcast(c.r(7), t.P)))
    batt = ge(gather_static(c.g('sec_mover'), t.lback[t.PL]), 0)
    cnt = cumsum(cand)
    pidx = V.const(np.arange(t.P))
    k = reduce_min(sel(b_and(cand, b_not(batt)), pidx, BIG))
    found = lt(k, BIG)
    ohk = eq(pidx, bcast(k, t.P))
    nsteps = vsum(mul(ohk, cnt))
    nxt = vsum(mul(ohk, V.const(t.lback[t.PL])))
    with c.when(found):
        hgt = wrap32(c.r(5) + mul(size, nsteps))
        c.setr(5, hgt)
        c.setr(6, nxt)
        c.setr(3, nxt)
        new_mover(c, MV_FLOOR, nxt, type=0, dir=1, speed=speed, top=hgt, crush=10)
    with c.when(b_not(found)):
        c.goto('EV_NEXT')


@phase('DONUT')
def ph_donut(c):
    t = tabs()
    s1 = c.r(3)
    l0 = lookup(t.first_line, s1)
    tw = lookup(t.twosided, l0)
    fr, bk = lookup(t.lfront, l0), lookup(t.lback, l0)
    s2 = sel(eq(fr, s1), bk, fr)
    none = b_or(b_not(tw), lt(s2, 0))
    with c.when(none):
        c.ret(c.r(4))
    with c.when(b_not(none)):
        # first line of the ring whose back sector isn't the hole
        m = geom.M
        Lall = np.array([li for s in range(t.ns) for li in m.sec_lines[s]], np.int64)
        Sall = np.array([s for s in range(t.ns) for li in m.sec_lines[s]], np.int64)
        mask = gather_static(c.oh(s2, t.ns), Sall)
        bks = V.const(t.lback[Lall])
        cand = b_and(mask, ne(bks, bcast(s1, len(Lall))))
        idx = V.const(np.arange(len(Lall)))
        k = reduce_min(sel(cand, idx, BIG))
        found = lt(k, BIG)
        ohk = eq(idx, bcast(k, len(Lall)))
        s3 = vsum(mul(ohk, bks))
        hasb = ge(s3, 0)
        s3c = vmax(s3, 0)
        goal = sel(hasb, c.ag('sec_floor', s3c), 0)
        flat = sel(hasb, c.ag('sec_floorpic', s3c), 22)
        with c.when(found):
            new_mover(c, MV_FLOOR, s2, type=11, dir=1, speed=FU // 2, top=goal, tex=flat)
            c.setr(5, goal)
            c.goto('DONUT_2')
        with c.when(b_not(found)):
            c.goto('EV_NEXT')


@phase('DONUT_2')
def ph_donut2(c):
    new_mover(c, MV_FLOOR, c.r(3), type=0, dir=-1, speed=FU // 2, top=c.r(5))
    c.goto('EV_NEXT')


# FLOOR_CHANGE: the texture search of "lower to lowest and change" (§6.2); r3 sector, r5 goal
FC_W = 32


def _fc_tables():
    t = tabs()
    if hasattr(t, 'FC_TW'):
        return t
    m = geom.M
    Lall = [li for q in range(t.ns) for li in m.sec_lines[q]]
    start, acc = [], 0
    for q in range(t.ns):
        start.append(acc)
        acc += len(m.sec_lines[q])
    W_ = FC_W
    TW = np.zeros((t.ns, W_), np.int64)
    OT = np.zeros((t.ns, W_), np.int64)
    NL = np.zeros((t.ns, W_), np.int64)
    VA = np.zeros((t.ns, W_), np.int64)
    for s in range(t.ns):
        for i in range(W_):
            q = start[s] + i
            if q >= len(Lall):
                continue
            li = Lall[q]
            VA[s, i] = 1
            o = m.lback[li] if m.lfront[li] == s else m.lfront[li]
            if (m.lflags[li] & 4) and o >= 0:
                TW[s, i] = 1
                OT[s, i] = o
                NL[s, i] = len(m.sec_lines[o])
    t.FC_TW, t.FC_OT, t.FC_NL, t.FC_VA = TW, OT, NL, VA
    return t


def _row(oh, tab):
    ns, w = tab.shape
    rows = np.tile(np.arange(w), ns)
    cols = np.repeat(np.arange(ns), w)
    return matvec(rows, cols, tab.reshape(-1), oh, w)


@phase('FLOOR_CHANGE')
def ph_floor_change(c):
    """walks the concatenated line lists; the count of lines to visit becomes that of the sector looked at"""
    t = _fc_tables()
    s = c.r(3)
    slot = c.ag('sec_mover', s)
    ohs = c.oh(s, t.ns)
    tw, ot, nl, va = (_row(ohs, a) for a in (t.FC_TW, t.FC_OT, t.FC_NL, t.FC_VA))
    oho = dsl.onehot(ot, t.ns)
    W_ = FC_W
    rr = np.repeat(np.arange(W_), t.ns)
    cc = np.arange(W_ * t.ns)
    pick = lambda arr: matvec(rr, cc, np.ones(W_ * t.ns), mul(oho, gather_static(c.g(arr), np.tile(np.arange(t.ns), W_))), W_)
    of, opic, ospec = pick('sec_floor'), pick('sec_floorpic'), pick('sec_special')
    limit = lookup(t.nlines_sec, s)
    done = V.const(0)
    newspec = V.const(0)
    tex = c.ag('sec_floorpic', s)
    goal = c.r(5)
    for i in range(W_):
        active = b_and(b_not(done), lt(i, limit), va[[i]])
        look = b_and(active, tw[[i]])
        hit = b_and(look, eq(of[[i]], goal))
        tex = sel(hit, opic[[i]], tex)
        newspec = sel(hit, ospec[[i]], newspec)
        done = b_or(done, hit, b_not(active))
        limit = sel(look, nl[[i]], limit)
    c.s('err', c.g('err') + b_not(done))
    mvset(c, slot, 'tex', tex)
    mvset(c, slot, 'newspecial', newspec)
    c.goto('EV_NEXT')


# ------------------------------------------------------------------ teleport (§9)
# TELEPORT: r0 line, r1 side, r2 thing ; r3 destination, r4..r6 old x,y,z
@phase('TELEPORT')
def ph_teleport(c):
    t = tabs()
    mo = Mo(c, c.r(2))
    skip = b_or(mo.fl('missile'), eq(c.r(1), 1))
    with c.when(skip):
        c.ret(0)
    with c.when(b_not(skip)):
        tag = lookup(t.ltag, c.r(0))
        n = Cfg.MAXM
        g = lambda f: c.g('mo_' + f)
        sec = g('sector')
        # destinations never move: the tag of their sector is the one noted when they were created
        ok = b_and(g('used'), eq(g('type'), T('teleport destination')), eq(g('stag'), bcast(tag, n)))
        key = sec * (1 << 40) + g('seq')
        kmin = reduce_min(sel(ok, key, BIG))
        found = lt(kmin, BIG)
        with c.when(b_not(found)):
            c.ret(0)
        with c.when(found):
            j = vsum(mul(eq(sel(ok, key, BIG), bcast(kmin, n)), V.const(np.arange(n))))
            d = Mo(c, j)
            c.setr(3, j)
            c.setr(4, mo.x)
            c.setr(5, mo.y)
            c.setr(6, mo.z)
            c.call('TELEMOVE', [c.r(2), d.x, d.y, -1], 'TELE_2')


@phase('TELE_2')
def ph_tele2(c):
    with c.when(b_not(c.rvb(0))):
        c.ret(0)
    with c.when(c.rvb(0)):
        mo = Mo(c, c.r(2))
        mo.set('z', mo.floorz)
        with c.when(ge(mo.player, 0)):
            setpl(c, 'viewz', wrap32(mo.floorz + pl(c, 'viewheight')))
        request_spawn(c, T('teleport fog'), c.r(4), c.r(5), c.r(6), ZGIVEN)
        c.goto('TELE_3')


@phase('TELE_3')
def ph_tele3(c):
    sound(c, defs.snd('telept'), c.g('spawned'))
    d = Mo(c, c.r(3))
    mo = Mo(c, c.r(2))
    i = geom.fine_idx(d.angle)
    x = wrap32(d.x + 20 * geom.finecosine(i))
    y = wrap32(d.y + 20 * geom.finesine(i))
    request_spawn(c, T('teleport fog'), x, y, mo.z, ZGIVEN)
    c.goto('TELE_4')


@phase('TELE_4')
def ph_tele4(c):
    sound(c, defs.snd('telept'), c.g('spawned'))
    mo = Mo(c, c.r(2))
    d = Mo(c, c.r(3))
    with c.when(ge(mo.player, 0)):
        mo.set('reaction', 18)
    mo.set('angle', d.angle)
    mo.set('momx', 0)
    mo.set('momy', 0)
    mo.set('momz', 0)
    c.ret(1)


# TELEMOVE: r0 thing, r1 x, r2 y, r3 last key -> rv0 ok   (chapter 05 §5)
@phase('TELEMOVE')
def ph_telemove(c):
    m = geom.M
    n = Cfg.MAXM
    thing, x, y = c.r(0), c.r(1), c.r(2)
    me = Mo(c, thing)
    r = me.radius
    top, bottom, right, left = bbox(x, y, r)
    xl = geom.blockcoord(wrap32(left - MAXRADIUS), m.bm_ox)
    xh = geom.blockcoord(wrap32(right + MAXRADIUS), m.bm_ox)
    yl = geom.blockcoord(wrap32(bottom - MAXRADIUS), m.bm_oy)
    yh = geom.blockcoord(wrap32(top + MAXRADIUS), m.bm_oy)
    g = lambda f: c.g('mo_' + f)
    bx, by = g('bx'), g('by')
    inr = b_and(g('used'), ge(g('cell'), 0), ge(bx, bcast(xl, n)), le(bx, bcast(xh, n)), ge(by, bcast(yl, n)),
                le(by, bcast(yh, n)))
    bd = g('radius') + bcast(r, n)
    near = b_and(lt(iabs(g('x') - bcast(x, n)), bd), lt(iabs(g('y') - bcast(y, n)), bd))
    notme = ne(V.const(np.arange(n)), bcast(thing, n))
    cand = b_and(inr, flag(g('flags'), 'shootable'), near, notme)
    H = yh - yl + 1
    rank = mul(_clampc(bx - bcast(xl, n)), bcast(_clampc(H, 1), n)) + _clampc(by - bcast(yl, n))
    key = rank * (1 << 40) + ((1 << 40) - 1 - g('link'))
    k2 = sel(b_and(cand, gt(key, bcast(c.rk(3), n))), key, BIG)
    kmin = reduce_min(k2)
    found = lt(kmin, BIG)
    with c.when(found):
        j = vsum(mul(eq(k2, bcast(kmin, n)), V.const(np.arange(n))))
        fail = b_and(lt(me.player, 0), ne(c.g('gamemap'), 30))
        with c.when(fail):
            c.ret(0)
        with c.when(b_not(fail)):
            c.setr(3, kmin)
            c.call('DAMAGE', [j, thing, thing, 10000], 'TELEMOVE')
    with c.when(b_not(found)):
        c.request('cplines', thing=thing, x=x, y=y, nolines=1)
        c.goto('TELEMOVE_2')


@phase('TELEMOVE_2')
def ph_telemove2(c):
    thing = c.r(0)
    me = Mo(c, thing)
    me.set('floorz', c.g('tm_floorz'))
    me.set('ceilingz', c.g('tm_ceilingz'))
    me.set('x', c.r(1))
    me.set('y', c.r(2))
    link_fields(c, thing, c.r(1), c.r(2), me.flags, c.g('tm_sector'))
    c.s('numspechit', 0)
    c.ret(1)


# ------------------------------------------------------------------ level start (§12): sector specials
# LEVEL_SPECIALS: r0 last sector handled
@phase('LEVEL_SPECIALS')
def ph_level_specials(c):
    t = tabs()
    idx = V.const(np.arange(t.ns))
    sp_all = c.g('sec_special')
    want = b_and(gt(idx, bcast(c.r(0), t.ns)), b_or(*[eq(sp_all, k) for k in (1, 2, 3, 4, 8, 9, 10, 12, 13, 14,
                                                                               17)]))
    s = reduce_min(sel(want, idx, BIG))
    found = lt(s, BIG)
    with c.when(b_not(found)):
        c.ret(0)
    with c.when(found):
        s = _bound(vmin(s, t.ns - 1), 0, t.ns - 1)
        c.setr(0, s)
        sp = c.ag('sec_special', s)
        h = Heights(c, s)
        light = c.ag('sec_light', s)
        with c.when(eq(sp, 1)):
            r = rnd(c)
            c.aset('sec_special', s, 0)
            new_mover(c, MV_FLASH, s, attach=False, maxl=light, minl=h.darkest_light(), maxt=64, mint=7,
                      count=mul(lowbits(shr(r, 6), 1), 64) + 1)
        strobe = b_or(eq(sp, 2), eq(sp, 3), eq(sp, 4), eq(sp, 12), eq(sp, 13))
        with c.when(strobe):
            dark = sel(b_or(eq(sp, 2), eq(sp, 4), eq(sp, 13)), 15, 35)
            insync = b_or(eq(sp, 12), eq(sp, 13))
            mn = h.darkest_light()
            mn = sel(eq(mn, light), 0, mn)
            with c.when(b_not(insync)):
                r = rnd(c)
            cnt = sel(insync, 1, lowbits(r, 3) + 1)
            c.aset('sec_special', s, sel(eq(sp, 4), 4, 0))
            new_mover(c, MV_STROBE, s, attach=False, maxl=light, minl=mn, maxt=5, mint=dark, count=cnt)
        with c.when(eq(sp, 8)):
            c.aset('sec_special', s, 0)
            new_mover(c, MV_GLOW, s, attach=False, maxl=light, minl=h.darkest_light(), dir=-1)
        with c.when(eq(sp, 9)):
            c.s('totalsecret', c.g('totalsecret') + 1)
        with c.when(eq(sp, 10)):
            c.aset('sec_special', s, 0)
            new_mover(c, MV_DOOR, s, type=0, dir=0, speed=2 * FU, count=30 * 35)
        with c.when(eq(sp, 14)):
            c.aset('sec_special', s, 0)
            new_mover(c, MV_DOOR, s, type=4, dir=2, speed=2 * FU, count=5 * 60 * 35, wait=150,
                      top=wrap32(h.lowest_ceiling() - 4 * FU))
        with c.when(eq(sp, 17)):
            c.aset('sec_special', s, 0)
            new_mover(c, MV_FIRE, s, attach=False, maxl=light, minl=h.darkest_light() + 16, count=4)
        c.goto('LEVEL_SPECIALS')


# ------------------------------------------------------------------ end of the tic (§1 step 3)
def scroll_walls(c):
    t = tabs()
    sl = t.scroll_lines
    if len(sl) == 0:
        return
    still = eq(gather_static(c.g('ln_special'), sl), 48)
    x = c.g('sd_xoff')
    inc = matvec(t.lside0[sl], np.arange(len(sl)), np.full(len(sl), FU), still, x.n)
    c.s('sd_xoff', wrap32(x + inc))


# BTN_RETURN: restore one switch whose time runs out (loop), then count down the others
@phase('BTN_RETURN')
def ph_btn_return(c):
    nb = Cfg.NBTN
    bt = c.g('btn_timer')
    idx = V.const(np.arange(nb))
    i = reduce_min(sel(eq(bt, 1), idx, BIG))
    found = lt(i, BIG)
    with c.when(found):
        i = _bound(vmin(i, nb - 1), 0, nb - 1)
        line = c.ag('btn_line', i)
        sd = lookup(tabs().lside0, vmax(line, 0))
        w = c.ag('btn_where', i)
        tex = c.ag('btn_tex', i)
        with c.when(eq(w, 0)):
            c.aset('sd_top', sd, tex)
        with c.when(eq(w, 1)):
            c.aset('sd_mid', sd, tex)
        with c.when(eq(w, 2)):
            c.aset('sd_bot', sd, tex)
            c.aset('sd_bh', sd, lookup(TEXH, tex))
        ssound(c, 'swtchn')
        c.aset('btn_timer', i, 0)
        c.aset('btn_line', i, -1)
        c.goto('BTN_RETURN')
    with c.when(b_not(found)):
        c.vset('btn_timer', gt(bt, 0), bt - 1)
        c.ret(0)
