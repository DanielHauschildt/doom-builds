"""One tic of a level (chapter 04 §1, chapter 01 §3) and the start of a level (chapter 04 §5, §7; chapter 08 §12).

Thinker order: every object and mover carries its creation number (seq). The driver keeps a cursor. Each time it
runs, it finds the next thinker after the cursor whose turn is not trivial. All trivial thinkers before it (only a
countdown or a glow step this tic, which reads and changes nothing else) take their turn at once, vectorized.
Then the non-trivial one takes its turn as a routine. New thinkers get larger numbers and so still move this tic."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32, lowbits,
                     lookup, vmin, vmax, bcast, _bound, reduce_min, vsum, udiv_bits)
from net.machine import phase, pid, D
from net.compile import Block
from . import defs, geom
from .defs import FU, T, S, Cfg, ANG45
from .core import Mo, flag, setflag, rnd, pl, setpl, request_spawn, ZFLOOR, ZCEIL, ttab, FLAGS
from .move import needs_xy, needs_z
from .specials import mv_trivial, apply_trivial_movers, scroll_walls
from . import player as _player  # noqa: F401  (phases)
from . import monsters as _monsters  # noqa: F401
from . import monsters2 as _monsters2  # noqa: F401
from . import specials as _specials  # noqa: F401

BIG = 1 << 58


# ------------------------------------------------------------------ the tic
@phase('TIC_START')
def ph_tic_start(c):
    c.s('cursor', -1)
    c.call('PLAYER', [0], 'TIC_THINK')


def obj_trivial(c):
    g = lambda f: c.g('mo_' + f)
    n = Cfg.MAXM
    fl = g('flags')
    xy = b_or(ne(g('momx'), 0), ne(g('momy'), 0), flag(fl, 'charging'))
    z = b_or(ne(g('z'), g('floorz')), ne(g('momz'), 0))
    t = g('tics')
    return b_and(g('used'), b_not(xy), b_not(z), ne(t, 1))


@phase('TIC_THINK')
def ph_tic_think(c):
    cur = c.g('cursor')
    n, nm = Cfg.MAXM, Cfg.MAXMV
    oseq, mseq = c.g('mo_seq'), c.g('mv_seq')
    oafter = b_and(c.g('mo_used'), gt(oseq, bcast(cur, n)))
    mafter = b_and(c.g('mv_used'), gt(mseq, bcast(cur, nm)))
    otriv = obj_trivial(c)
    mtriv = mv_trivial(c)
    ok = reduce_min(sel(b_and(oafter, b_not(otriv)), oseq, BIG))
    mk = reduce_min(sel(b_and(mafter, b_not(mtriv)), mseq, BIG))
    nxt = vmin(ok, mk)
    # trivial turns of everything between the cursor and the next real turn
    ob = b_and(oafter, otriv, lt(oseq, bcast(nxt, n)))
    t = c.g('mo_tics')
    c.vset('mo_tics', b_and(ob, ne(t, -1)), t - 1)
    mb = b_and(mafter, mtriv, lt(mseq, bcast(nxt, nm)))
    apply_trivial_movers(c, mb)
    c.s('stat_nontrivial', c.g('stat_nontrivial') + lt(nxt, BIG))
    isobj = lt(ok, mk)
    with c.when(lt(nxt, BIG)):
        c.s('cursor', nxt)
        with c.when(isobj):
            j = vsum(mul(b_and(eq(oseq, bcast(ok, n)), c.g('mo_used')), V.const(np.arange(n))))
            c.call('TURN', [j], 'TIC_THINK')
        with c.when(b_not(isobj)):
            k = vsum(mul(b_and(eq(mseq, bcast(mk, nm)), c.g('mv_used')), V.const(np.arange(nm))))
            c.call('MV_TURN', [k], 'TIC_THINK')
    with c.when(ge(nxt, BIG)):
        scroll_walls(c)
        c.call('BTN_RETURN', [], 'TIC_END')


@phase('TIC_END')
def ph_tic_end(c):
    c.s('leveltime', c.g('leveltime') + 1)
    c.s('gametic', c.g('gametic') + 1)
    c.goto(0)


# ------------------------------------------------------------------ level start
class ThingTab:
    pass


_TT = None


def thing_table():
    global _TT
    if _TT is not None:
        return _TT
    m = geom.M
    th = m.things
    t = ThingTab()
    t.n = len(th)
    by_num = {}
    for tt in defs.THINGS:
        if tt['thing number'] is not None:
            by_num.setdefault(tt['thing number'], tt['type'])
    x, y, a, num, opt = (th[:, i].astype(np.int64) for i in range(5))
    t.X = x * FU
    t.Y = y * FU
    t.SPX, t.SPY, t.SPA, t.NUM, t.OPT = x, y, a, num, opt
    t.ANG = np.array([(ANG45 * int(np.trunc(v / 45))) & 0xFFFFFFFF for v in a], np.int64)
    t.TYPE = np.array([by_num.get(int(v), -1) for v in num], np.int64)
    t.KIND = np.zeros(t.n, np.int64)  # 0 nothing, 1 player start, 2 thing, 3 unknown (fatal)
    for i in range(t.n):
        v = int(num[i])
        if v == 11 or v <= 0:
            t.KIND[i] = 0
        elif 1 <= v <= 4:
            t.KIND[i] = 1
        elif t.TYPE[i] < 0:
            t.KIND[i] = 3
        else:
            t.KIND[i] = 2
    ty = np.maximum(t.TYPE, 0)
    fl = defs.TT_FLAGS[ty]
    t.HANG = ((fl & FLAGS['hangs from ceiling']) != 0).astype(np.int64)
    t.KILL = ((fl & FLAGS['counts as kill']) != 0).astype(np.int64)
    t.ITEM = ((fl & FLAGS['counts as item']) != 0).astype(np.int64)
    t.NODM = ((fl & FLAGS['not in deathmatch']) != 0).astype(np.int64)
    t.SKULL = (t.TYPE == T('lost soul')).astype(np.int64)
    _TT = t
    return t


# SETUP: r0 next thing index, r1 1 if the last request was a thing to finish, r2 its index
SETUP_ONLY = ('SETUP', 'SETUP_THING', 'SETUP_POST', 'SETUP_PLAYER', 'SETUP_DONE', 'LEVEL_SPECIALS')


@phase('SETUP')
def ph_setup(c):
    """player 0's starting values, then the things"""
    reborn_values(c)
    c.setr(0, 0)
    c.goto('SETUP_THING')


def reborn_values(c):
    for f, (lo, hi) in defs.PL_FIELDS.items():
        if f.startswith('cmd_') or f in ('kills', 'items', 'secrets', 'ingame'):
            continue
        setpl(c, f, 0)
    setpl(c, 'health', 100)
    setpl(c, 'ammo0', 50)
    for i, v in enumerate((200, 50, 300, 50)):
        setpl(c, 'maxammo%d' % i, v)
    setpl(c, 'own0', 1)
    setpl(c, 'own1', 1)
    setpl(c, 'ready', 1)
    setpl(c, 'pending', 1)
    setpl(c, 'attackdown', 1)
    setpl(c, 'usedown', 1)
    setpl(c, 'state', 0)
    setpl(c, 'mo', -1)
    setpl(c, 'attacker', -1)


def thing_post(c, i):
    """steps 10-14 of chapter 04 §5.2 for the object just created from thing i"""
    t = thing_table()
    slot = c.g('spawned')
    mo = Mo(c, slot)
    L = lambda a: lookup(a, i)
    mo.set('spx', L(t.SPX))
    mo.set('spy', L(t.SPY))
    mo.set('spangle', L(t.SPA))
    mo.set('sptype', L(t.NUM))
    mo.set('spopt', L(t.OPT))
    tics = mo.tics
    with c.when(gt(tics, 0)):
        r = rnd(c)
        q = udiv_bits(r, _bound(vmax(tics, 1), 1, 1 << 20), 8)
        mo.set('tics', 1 + r - q * tics)
    c.s('totalkills', c.g('totalkills') + L(t.KILL))
    c.s('totalitems', c.g('totalitems') + L(t.ITEM))
    mo.set('angle', L(t.ANG))
    with c.when(lowbits(shr(L(t.OPT), 3), 1)):
        mo.setfl('ambush', 1)


def player_post(c, i):
    """chapter 04 §7.1 steps 3-7 for player 0"""
    t = thing_table()
    slot = c.g('spawned')
    mo = Mo(c, slot)
    mo.set('angle', lookup(t.ANG, i))
    mo.set('player', 0)
    mo.set('health', pl(c, 'health'))
    setpl(c, 'mo', slot)
    setpl(c, 'state', 0)
    for f in ('refire', 'message', 'damagecount', 'bonuscount', 'extralight', 'fixedcolormap'):
        setpl(c, f, 0)
    setpl(c, 'viewheight', 41 * FU)
    setpl(c, 'ps0_state', 0)
    setpl(c, 'ps1_state', 0)
    setpl(c, 'pending', pl(c, 'ready'))


@phase('SETUP_THING')
def ph_setup_thing(c):
    t = thing_table()
    i = c.r(0)
    done = ge(i, t.n)
    with c.when(done):
        c.call('LEVEL_SPECIALS', [-1], 'SETUP_DONE')
    with c.when(b_not(done)):
        ic = vmin(i, t.n - 1)
        L = lambda a: lookup(a, ic)
        kind = L(t.KIND)
        num = L(t.NUM)
        opt = L(t.OPT)
        skill = c.g('skill')
        bit = sel(le(skill, 1), 1, sel(eq(skill, 2), 2, 4))
        has = sel(eq(bit, 1), lowbits(opt, 1), sel(eq(bit, 2), lowbits(shr(opt, 1), 1), lowbits(shr(opt, 2), 1)))
        netonly = b_and(lowbits(shr(opt, 4), 1), c.g('nonetgame'))
        nomon = b_and(c.g('nomonsters'), b_or(L(t.SKULL), L(t.KILL)))
        place = b_and(eq(kind, 2), b_not(netonly), has, b_not(nomon))
        pstart = b_and(eq(kind, 1), eq(num, 1))
        c.s('err', c.g('err') + eq(kind, 3))
        c.setr(0, i + 1)
        c.setr(2, ic)
        with c.when(place):
            request_spawn(c, L(t.TYPE), L(t.X), L(t.Y), 0, sel(L(t.HANG), ZCEIL, ZFLOOR))
            c.goto('SETUP_POST')
        with c.when(pstart):
            request_spawn(c, T('player'), L(t.X), L(t.Y), 0, ZFLOOR)
            c.goto('SETUP_PLAYER')
        with c.when(b_and(b_not(place), b_not(pstart))):
            c.goto('SETUP_THING')


@phase('SETUP_POST')
def ph_setup_post(c):
    thing_post(c, c.r(2))
    c.goto('SETUP_THING')


@phase('SETUP_PLAYER')
def ph_setup_player(c):
    player_post(c, c.r(2))
    c.call('BRINGUP', [], 'SETUP_THING')


@phase('SETUP_DONE')
def ph_setup_done(c):
    c.goto(0)


# ------------------------------------------------------------------ the small blocks that start a program
# fields that a level restart keeps: the host's command of this tic, error and statistics counters, the tic count
RESTART_KEEP = ('err', 'gametic', 'stat_nontrivial', 'stat_maxapps', 'insetup', 'apps', 'sp', 'fr_pc', 'nsnd',
                'p0_cmd_fwd', 'p0_cmd_side', 'p0_cmd_turn', 'p0_cmd_btn')


def level_restart(blk, st, after):
    """chapter 01 §5.1, not a network game: a player who waits to be reborn makes the whole level start again at the
    start of the tic. `after[r]` is the state right after the level start when it began with random index r (the
    level start's only dependence on the state before it). The random sequence is not reset: the new random index is
    part of after[r]. Every field except RESTART_KEEP takes the restarted value."""
    reborn = eq(blk.get('p0_state'), 2)
    oh = dsl.onehot(blk.get('rnd'), 256)
    for name in st.order:
        if name in RESTART_KEEP:
            continue
        off, n, lo, hi = st.vars[name]
        T = after[:, off:off + n]                       # 256 x n
        base = T[0]
        var = np.nonzero((T != base).any(axis=0))[0]
        init = V.const(base)
        if len(var):
            rr, ii = np.meshgrid(np.arange(256), var, indexing='ij')
            vals = (T[rr, ii] - base[ii]).ravel()
            nz = vals != 0
            delta = dsl.matvec(ii.ravel()[nz], rr.ravel()[nz], vals[nz], oh, n,
                               bounds=(int(min(0, (T - base).min())), int(max(0, (T - base).max()))))
            init = dsl.lincomb([(init, 1), (delta, 1)], bounds=(int(T.min()), int(T.max())))
        cur = blk.get(name)
        blk.set(name, sel(reborn, init, cur))


def build_begin(st, name, entry, restart=None):
    blk = Block(st, name)
    dsl.use_graph(blk.g)
    if name == 'begin':
        # without a table of level starts (see build.py) a restart can't be computed: flagged
        norestart = eq(blk.get('p0_state'), 2) if restart is None else V.const(0)
        if restart is not None:
            level_restart(blk, st, restart)
        # the previous tic must have finished (frame 0 back at pc 0) within the fixed number of applications
        unfinished = dsl.b_or(dsl.ne(blk.get('sp'), 0), dsl.ne(dsl.gather_static(blk.get('fr_pc'), [0]), 0))
        blk.set('err', blk.get('err') + unfinished + norestart)
        counted = mul(b_not(blk.get('insetup')), blk.get('apps'))   # not the applications of the level start
        blk.set('stat_maxapps', dsl.vmax(blk.get('stat_maxapps'), counted))
        blk.set('insetup', V.const(0))
    else:
        blk.set('insetup', V.const(1))
    blk.set('sp', V.const(0))
    pcs = np.zeros(D, np.int64)
    pcs[0] = pid(entry)
    blk.set('fr_pc', V.const(pcs))
    blk.set('apps', V.const(0))
    blk.set('nsnd', V.const(0))
    return blk
