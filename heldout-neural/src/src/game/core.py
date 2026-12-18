"""Objects: creation (a shared service), removal, flags, sounds, state changes (chapter 04)."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, lookup, onehot, vmin, vmax, bcast, matvec, vsum, gather, reduce_min, _bound, any_)
from net.machine import phase, service, pid, R
from . import defs
from .defs import Cfg, FLAGS, FLAGBIT, FU
from . import geom


def F(name):
    return FLAGS[name]


def flag(f, name):
    b = FLAGBIT[name]
    return lowbits(shr(f, b), 1)


def setflag(f, name, on=1):
    """f with flag set (on=1) / cleared (on=0); on may be a value"""
    b = FLAGBIT[name]
    cur = flag(f, name)
    return f + (cv(on) - cur) * (1 << b)


class Mo:
    """access to one object slot"""

    def __init__(self, c, slot):
        self.c = c
        self.slot = cv(slot)

    def __getattr__(self, f):
        if f in ('c', 'slot'):
            raise AttributeError(f)
        return self.c.ag('mo_' + f, self.slot)

    def set(self, f, v):
        self.c.aset('mo_' + f, self.slot, v)

    def fl(self, name):
        return flag(self.flags, name)

    def setfl(self, name, on=1):
        self.set('flags', setflag(self.flags, name, on))

    def exists(self):
        return b_and(ge(self.slot, 0), self.used)


def ttab(table, typ):
    return lookup(table, typ, split=0)


def sound(c, sid, src=-1, x=0, y=0):
    """record a sound start for the output (never read by the game)."""
    n = c.g('nsnd')
    ok = lt(n, Cfg.NSND)
    with c.when(ok):
        c.aset('snd_id', n, sid)
        c.aset('snd_src', n, src)
        c.aset('snd_x', n, x)
        c.aset('snd_y', n, y)
        c.s('nsnd', n + 1)


def rnd(c):
    return geom.P_Random(c)


def player_of(c, mo):
    return Mo(c, mo).player


def pl(c, name, p=0):
    return c.g('p%d_%s' % (p, name))


def setpl(c, name, v, p=0):
    c.s('p%d_%s' % (p, name), v)


# ------------------------------------------------------------- creation service
ZGIVEN, ZFLOOR, ZCEIL = 0, 1, 2


def request_spawn(c, typ, x, y, z=0, zmode=ZGIVEN):
    c.request('spawn', type=typ, x=x, y=y, z=z, zmode=zmode)


def alloc_slot(c):
    used = c.g('mo_used')
    n = Cfg.MAXM
    ptr = c.g('allocptr')
    idx = np.arange(n)
    rel = lowbits(V.const(idx) - bcast(ptr, n) + n, 30)
    rel = rel - n * ge(rel, n)
    key = rel + used * (4 * n)
    mn = reduce_min(key)
    full = ge(mn, 4 * n)
    slot = lowbits(mn + ptr, 30)
    slot = slot - n * ge(slot, n)
    return _bound(slot, 0, n - 1), full


def link_fields(c, slot, x, y, flags, sector):
    """P_SetThingPosition: sector, cell and order in the cell"""
    m = geom.M
    col = geom.blockcoord(x, m.bm_ox)
    row = geom.blockcoord(y, m.bm_oy)
    inside = b_and(ge(col, 0), lt(col, m.bm_w), ge(row, 0), lt(row, m.bm_h))
    nob = flag(flags, 'not in blockmap')
    cell = sel(b_and(inside, b_not(nob)), row * m.bm_w + col, -1)
    c.aset('mo_cell', slot, cell)
    c.aset('mo_bx', slot, col)
    c.aset('mo_by', slot, row)
    lk = c.g('linkctr')
    c.aset('mo_link', slot, lk)
    c.s('linkctr', lk + 1)
    c.aset('mo_sector', slot, sector)


@service('spawn')
def svc_spawn(c):
    a = lambda k: c.g('a_spawn_' + k)
    typ, x, y, z, zmode = a('type'), a('x'), a('y'), a('z'), a('zmode')
    slot, full = alloc_slot(c)
    c.s('err', c.g('err') + full)
    # a removed object's slot may only be used again when nothing refers to it any more (chapter 04 §1.3:
    # references to removed objects stay valid); otherwise the fixed pool would change a result: flag it
    n = Cfg.MAXM
    bs = bcast(slot, n)
    refd = any_(b_and(c.g('mo_used'), b_or(eq(c.g('mo_target'), bs), eq(c.g('mo_tracer'), bs))))
    refd = b_or(refd, eq(c.g('p0_attacker'), slot), any_(eq(c.g('sec_sndtarget'), bcast(slot, geom.M.nsec))))
    c.s('err', c.g('err') + refd)
    oht = c.oh(typ, defs.NTYPES)
    tl = lambda tab: matvec(np.zeros(defs.NTYPES), np.arange(defs.NTYPES), tab, oht, 1)
    flags = tl(defs.TT_FLAGS)
    height = tl(defs.TT_HEIGHT)
    st = tl(defs.TT_SPAWN)
    c.aset('mo_used', slot, 1)
    c.aset('mo_type', slot, typ)
    c.aset('mo_x', slot, x)
    c.aset('mo_y', slot, y)
    c.aset('mo_radius', slot, tl(defs.TT_RADIUS))
    c.aset('mo_height', slot, height)
    c.aset('mo_flags', slot, flags)
    c.aset('mo_health', slot, tl(defs.TT_HEALTH))
    c.aset('mo_reaction', slot, sel(eq(c.g('skill'), 4), 0, tl(defs.TT_REACT)))
    c.aset('mo_lastlook', slot, lowbits(rnd(c), 2))
    c.aset('mo_state', slot, st)
    c.aset('mo_tics', slot, lookup(defs.ST_TICS, st, split=64))
    sec, ohs = geom.point_sector(x, y)
    fz = gather(c.g('sec_floor'), ohs)
    cz = gather(c.g('sec_ceil'), ohs)
    c.aset('mo_floorz', slot, fz)
    c.aset('mo_ceilingz', slot, cz)
    c.aset('mo_z', slot, sel(eq(zmode, ZFLOOR), fz, sel(eq(zmode, ZCEIL), cz - height, z)))
    link_fields(c, slot, x, y, flags, sec)
    c.aset('mo_stag', slot, gather(V.const(geom.M.sec_tag), ohs))   # tag of the sector it was created in
    for f in ('angle', 'momx', 'momy', 'momz', 'movedir', 'movecount', 'threshold', 'spx', 'spy', 'spangle',
              'sptype', 'spopt'):
        c.aset('mo_' + f, slot, 0)
    for f in ('target', 'tracer', 'player'):
        c.aset('mo_' + f, slot, -1)
    sq = c.g('seqctr')
    c.aset('mo_seq', slot, sq)
    c.s('seqctr', sq + 1)
    c.s('spawned', slot)
    c.s('allocptr', lowbits(slot + 1, 20) - Cfg.MAXM * ge(slot + 1, Cfg.MAXM))


def remove_mobj(c, slot):
    c.aset('mo_used', slot, 0)
    c.aset('mo_cell', slot, -1)


# ------------------------------------------------------------- state changes (routine SETSTATE)
# registers: r0 mobj, r1 state, r2 next state of the state entered
INLINE_ACTIONS = {}
ROUTINE_ACTIONS = {}   # action label -> entry phase name (called with r0 = mobj)


def inline_action(label):
    def deco(fn):
        INLINE_ACTIONS[label] = fn
        return fn
    return deco


def routine_action(label, entry):
    ROUTINE_ACTIONS[label] = entry


def call_setstate(c, mobj, st, retphase):
    c.call('SETSTATE', [mobj, st], retphase)


@phase('SETSTATE')
def ph_setstate(c):
    mo = Mo(c, c.r(0))
    st = c.r(1)
    is0 = eq(st, 0)
    with c.when(is0):
        remove_mobj(c, c.r(0))
        c.ret(0)
    with c.when(b_not(is0)):
        mo.set('state', st)
        tics = lookup(defs.ST_TICS, st, split=64)
        mo.set('tics', tics)
        act = lookup(defs.ST_ACTION, st, split=64)
        nxt = lookup(defs.ST_NEXT, st, split=64)
        c.setr(2, nxt)
        # routine actions
        isroutine = V.const(0)
        for label, entry in ROUTINE_ACTIONS.items():
            k = defs.ACTION_ID[label]
            ia = eq(act, k)
            isroutine = isroutine + ia
            with c.when(ia):
                c.call(entry, [c.r(0)], 'SETSTATE_AFTER')
        isroutine = _bound(isroutine, 0, 1)   # the action ids are exclusive
        with c.when(b_not(isroutine)):
            for label, fn in INLINE_ACTIONS.items():
                k = defs.ACTION_ID[label]
                with c.when(eq(act, k)):
                    fn(c, Mo(c, c.r(0)))
            t2 = Mo(c, c.r(0)).tics
            z = eq(t2, 0)
            with c.when(z):
                c.setr(1, nxt)
                c.goto('SETSTATE')
            with c.when(b_not(z)):
                c.ret(1)


@phase('SETSTATE_AFTER')
def ph_setstate_after(c):
    mo = Mo(c, c.r(0))
    z = eq(mo.tics, 0)
    with c.when(z):
        c.setr(1, c.r(2))
        c.goto('SETSTATE')
    with c.when(b_not(z)):
        c.ret(1)
