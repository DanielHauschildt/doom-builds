"""Monsters (chapter 06): waking, chasing, walking, attacks, pain and death actions."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, lookup, vmin, vmax, iabs, _bound, tdiv)
from net.machine import phase
from . import defs, geom
from .defs import FU, T, S, ANG90, ANG180, ANG270
from .core import Mo, flag, setflag, sound, rnd, pl, call_setstate, inline_action, routine_action, ttab
from .combat import spread
from .player import modn
from .trace import request_sight
from .move import call_trymove

MISSILERANGE = 2048 * FU
NODIR = 8
XSPEED = [FU, 47000, 0, -47000, -FU, -47000, 0, 47000, 0]
YSPEED = [0, 47000, FU, 47000, 0, -47000, -FU, -47000, 0]
OPPOSITE = [4, 5, 6, 7, 0, 1, 2, 3, 8]

SPIDER, CYBER, SKULL, VILE, UNDEAD = T('spider mastermind'), T('cyberdemon'), T('lost soul'), T('arch-vile'), \
    T('revenant')


def fast(c):
    return b_or(eq(c.g('skill'), 4), c.g('fastmon'))


def boss_src(mo):
    """sounds of the mastermind and the cyberdemon are heard everywhere"""
    return sel(b_or(eq(mo.type, SPIDER), eq(mo.type, CYBER)), -1, mo.slot)


def face(c, mo):
    """§6.1 (does nothing without a target)"""
    t = mo.target
    has = ge(t, 0)
    with c.when(has):
        mo.setfl('ambush', 0)
        tg = Mo(c, t)
        an = geom.point_to_angle(mo.x, mo.y, tg.x, tg.y)
        sh = tg.fl('shadowed')
        with c.when(sh):
            sp = spread(c, 21)
        mo.set('angle', sel(sh, wrapu32(an + sp), an))




# ------------------------------------------------------------------ §2.1 looking for players
# LOOKP: r0 actor, r1 all around -> rv0 found
@phase('LOOKP')
def ph_lookp(c):
    mo = Mo(c, c.r(0))
    go = lookp_start(c, mo)
    with c.when(go):
        request_sight(c, c.r(0), pl(c, 'mo'))
        c.goto('LOOKP_2')
    with c.when(b_not(go)):
        c.ret(0)


def lookp_start(c, mo):
    """§2.1 in single player (only slot 0 has a player): the search always ends on slot 0. It examines player 0
    unless the search starts at slot 1, whose last slot is 0: then it ends there without examining anybody.
    A dead player fails. Returns whether player 0 must be checked for sight."""
    first = mo.lastlook
    mo.set('lastlook', 0)
    return b_and(gt(pl(c, 'health'), 0), ne(first, 1))


def lookp_result(c, allaround):
    """second half of P_LookForPlayers (single player), after the sight check: 1 if the player was found"""
    mo = Mo(c, c.r(0))
    p = Mo(c, pl(c, 'mo'))
    an = wrapu32(geom.point_to_angle(mo.x, mo.y, p.x, p.y) - mo.angle)
    behind = b_and(gt(an, ANG90), lt(an, ANG270))
    far = gt(geom.approx_dist(p.x - mo.x, p.y - mo.y), 64 * FU)
    ok = b_and(c.g('sight_result'), b_or(allaround, b_not(b_and(behind, far))))
    with c.when(ok):
        mo.set('target', pl(c, 'mo'))
    return ok


@phase('LOOKP_2')
def ph_lookp2(c):
    c.ret(lookp_result(c, c.rb(1)))


def lookp_inline(c):
    """P_LookForPlayers without all-around view, done in the calling phase: requests the sight check and
    continues in LOOK_PS, or (player dead) ends the routine with 'not found'."""
    mo = Mo(c, c.r(0))
    go = lookp_start(c, mo)
    with c.when(go):
        request_sight(c, c.r(0), pl(c, 'mo'))
        c.goto('LOOK_PS')
    with c.when(b_not(go)):
        c.ret(0)


@phase('LOOK_PS')
def ph_look_ps(c):
    ok = lookp_result(c, 0)
    with c.when(ok):
        seeyou(c)
    with c.when(b_not(ok)):
        c.ret(0)


# ------------------------------------------------------------------ §2 waking up (LOOK: r0 actor)
def seeyou(c):
    mo = Mo(c, c.r(0))
    s = ttab(defs.TT_SEESND, mo.type)
    p1, b1 = defs.snd('posit1'), defs.snd('bgsit1')
    isp = b_and(ge(s, p1), le(s, p1 + 2))
    isb = b_and(ge(s, b1), le(s, b1 + 1))
    with c.when(isp):
        r3 = modn(rnd(c), 3)
    with c.when(isb):
        r2 = lowbits(rnd(c), 1)
    s = sel(isp, p1 + r3, sel(isb, b1 + r2, s))
    with c.when(ne(s, 0)):
        sound(c, s, boss_src(mo))
    c.tailcall('SETSTATE', [c.r(0), ttab(defs.TT_SEE, mo.type)])


@phase('LOOK')
def ph_look(c):
    mo = Mo(c, c.r(0))
    mo.set('threshold', 0)
    targ = c.ag('sec_sndtarget', mo.sector)
    tv = b_and(ge(targ, 0), Mo(c, targ).fl('shootable'))
    amb = mo.fl('ambush')
    with c.when(tv):
        mo.set('target', targ)
        with c.when(b_not(amb)):
            seeyou(c)
        with c.when(amb):
            request_sight(c, c.r(0), targ)
            c.goto('LOOK_AMB')
    with c.when(b_not(tv)):
        lookp_inline(c)


@phase('LOOK_AMB')
def ph_look_amb(c):
    s = c.g('sight_result')
    with c.when(s):
        seeyou(c)
    with c.when(b_not(s)):
        lookp_inline(c)


routine_action('look for a target', 'LOOK')


# ------------------------------------------------------------------ §4.1 P_Move (move_call / move_after)
def move_use(c):
    """use the touched special lines from the last to the first; r1 = some use succeeded"""
    n = c.g('numspechit') - 1
    c.s('numspechit', n)
    done = lt(n, 0)
    with c.when(done):
        c.ret(c.rb(1))
    with c.when(b_not(done)):
        line = c.ag('spechit', n)
        sp = c.ag('ln_special', line)
        secret = lowbits(shr(lookup(geom.M.lflags, line), 5), 1)
        usable = b_and(b_not(secret), b_or(eq(sp, 1), b_and(ge(sp, 32), le(sp, 34))))
        with c.when(usable):
            c.setr(1, 1)
        with c.when(b_and(usable, eq(sp, 1))):
            c.call('USE_LINE', [line, 0, c.r(0)], 'MOVE_USE')
        with c.when(b_not(b_and(usable, eq(sp, 1)))):
            c.goto('MOVE_USE')


@phase('MOVE_USE')
def ph_move_use(c):
    move_use(c)


def move_call(c, md, retphase):
    """P_Move for a direction md < NODIR, done in the calling frame (r0 = actor): request the position check"""
    mo = Mo(c, c.r(0))
    sp = ttab(defs.TT_SPEED, mo.type)
    x = wrap32(mo.x + mul(sp, lookup(np.array(XSPEED), md, split=0)))
    y = wrap32(mo.y + mul(sp, lookup(np.array(YSPEED), md, split=0)))
    call_trymove(c, c.r(0), x, y, retphase)


def move_after(c, use_ret):
    """the second half of P_Move (as MOVE_2) in the calling frame. Returns (moved, failed); when the move
    failed on touched special lines, the use of those lines is called with return to use_ret (result in rv0)."""
    mo = Mo(c, c.r(0))
    ok = c.rvb(0)
    fl = mo.fl('floats')
    with c.when(ok):
        f = setflag(mo.flags, 'adjusting height', 0)
        mo.set('flags', f)
        with c.when(b_not(fl)):
            mo.set('z', mo.floorz)
    fl_ok = b_and(b_not(ok), fl, c.g('floatok'))
    with c.when(fl_ok):
        mo.set('z', wrap32(mo.z + sel(lt(mo.z, c.g('tm_floorz')), 4 * FU, -4 * FU)))
        mo.setfl('adjusting height', 1)
    moved = b_or(ok, fl_ok)
    n = c.g('numspechit')
    use = b_and(b_not(moved), gt(n, 0))
    with c.when(use):
        mo.set('movedir', NODIR)
        c.call('MOVE_USE', [c.r(0), 0], use_ret)
    return moved, b_and(b_not(moved), le(n, 0))


# ------------------------------------------------------------------ §4.3 new direction: NCD r0 actor
# r1 next position to try, r2 old, r3 back, r4 x wish, r5 y wish, r6 diagonal, r7 upward, r8 y first
NPOS = 13


def ncd_next(c, start):
    mo = Mo(c, c.r(0))
    back = c.r(3)
    d1, d2, diag = c.r(4), c.r(5), c.r(6)
    found = V.const(0)
    cand = V.const(NODIR)
    npos = V.const(NPOS)
    swap, up = c.rb(8), c.rb(7)
    for p in range(NPOS):
        active = b_and(b_not(found), le(start, p))
        if p == 1:
            with c.when(active):
                r = rnd(c)
                tg = Mo(c, mo.target)
                sw = b_or(gt(r, 200), gt(iabs(wrap32(tg.y - mo.y)), iabs(wrap32(tg.x - mo.x))))
                c.setr(8, sw)
            swap = sel(active, sw, swap)
        if p == 4:
            with c.when(active):
                r = rnd(c)
            up = sel(active, lowbits(r, 1), up)
            with c.when(active):
                c.setr(7, up)
        if p == 0:
            d = diag
            valid = b_and(ne(d1, NODIR), ne(d2, NODIR), ne(diag, back))
        elif p in (1, 2):
            first = sel(swap, d2, d1)
            second = sel(swap, d1, d2)
            d = first if p == 1 else second
            valid = b_and(ne(d, NODIR), ne(d, back))
        elif p == 3:
            d = c.r(2)
            valid = ne(d, NODIR)
        elif p < 12:
            k = p - 4
            d = sel(up, k, 7 - k)
            valid = ne(d, back)
        else:
            d = back
            valid = ne(d, NODIR)
        take = b_and(active, valid)
        cand = sel(take, d, cand)
        npos = sel(take, p + 1, npos)
        found = b_or(found, take)
    with c.when(found):
        mo.set('movedir', cand)
        c.setr(1, npos)
        move_call(c, cand, 'NCD_MV2')
    with c.when(b_not(found)):
        mo.set('movedir', NODIR)
        c.ret(0)


@phase('NCD')
def ph_ncd(c):
    mo = Mo(c, c.r(0))
    t = mo.target
    c.s('err', c.g('err') + lt(t, 0))
    tg = Mo(c, t)
    old = mo.movedir
    back = lookup(np.array(OPPOSITE), old, split=0)
    dx = wrap32(tg.x - mo.x)
    dy = wrap32(tg.y - mo.y)
    d1 = sel(gt(dx, 10 * FU), 0, sel(lt(dx, -10 * FU), 4, NODIR))
    d2 = sel(lt(dy, -10 * FU), 6, sel(gt(dy, 10 * FU), 2, NODIR))
    diag = lookup(np.array([3, 1, 5, 7]), lt(dy, 0) * 2 + gt(dx, 0), split=0)
    c.setr(2, old)
    c.setr(3, back)
    c.setr(4, d1)
    c.setr(5, d2)
    c.setr(6, diag)
    c.setr(7, 0)
    c.setr(8, 0)
    ncd_next(c, V.const(0))


@phase('NCD_RES')
def ph_ncd_res(c):
    ok = c.rvb(0)
    mo = Mo(c, c.r(0))
    with c.when(ok):
        mo.set('movecount', lowbits(rnd(c), 4))
        c.ret(0)
    with c.when(b_not(ok)):
        ncd_next(c, c.r(1))


@phase('NCD_MV2')
def ph_ncd_mv2(c):
    """the result of a direction try: MOVE_2 and NCD_RES in one application"""
    moved, failed = move_after(c, 'NCD_RES')
    mo = Mo(c, c.r(0))
    with c.when(moved):
        mo.set('movecount', lowbits(rnd(c), 4))
        c.ret(0)
    with c.when(failed):
        ncd_next(c, c.r(1))


# ------------------------------------------------------------------ §5 chasing: CHASE r0 actor
@phase('CHASE')
def ph_chase(c):
    mo = Mo(c, c.r(0))
    rt = mo.reaction
    with c.when(ne(rt, 0)):
        mo.set('reaction', rt - 1)
    th = mo.threshold
    with c.when(ne(th, 0)):
        t0 = mo.target
        gone = b_or(lt(t0, 0), le(Mo(c, t0).health, 0))
        mo.set('threshold', sel(gone, 0, th - 1))
    md = mo.movedir
    with c.when(lt(md, NODIR)):
        a = mo.angle - lowbits(mo.angle, 29)
        delta = wrap32(a - md * (1 << 29))
        a = sel(gt(delta, 0), wrapu32(a - (1 << 29)), sel(lt(delta, 0), wrapu32(a + (1 << 29)), a))
        mo.set('angle', a)
    t = mo.target
    has = b_and(ge(t, 0), Mo(c, t).fl('shootable'))
    with c.when(b_not(has)):
        c.call('LOOKP', [c.r(0), 1], 'CHASE_LOOK')
    with c.when(has):
        ja = mo.fl('just attacked')
        with c.when(ja):
            mo.setfl('just attacked', 0)
            f = fast(c)
            with c.when(b_not(f)):
                c.tailcall('NCD', [c.r(0)])
            with c.when(f):
                c.ret(0)
        with c.when(b_not(ja)):
            request_sight(c, c.r(0), t)
            c.goto('CHASE_2')


@phase('CHASE_LOOK')
def ph_chase_look(c):
    with c.when(c.rvb(0)):
        c.ret(0)
    with c.when(b_not(c.rvb(0))):
        c.tailcall('SETSTATE', [c.r(0), ttab(defs.TT_SPAWN, Mo(c, c.r(0)).type)])


def missile_range_ok(c, mo, see, dist):
    """§3.2 steps 2-7 (sight already known); makes the draw only when it gets to step 7"""
    jh = mo.fl('just hurt')
    with c.when(b_and(see, jh)):
        mo.setfl('just hurt', 0)
    go7 = b_and(see, b_not(jh), eq(mo.reaction, 0))
    ty = mo.type
    d = dist - 64 * FU
    d = d - sel(eq(ttab(defs.TT_MELEE, ty), 0), 128 * FU, 0)
    d = shr(d, 16)
    vile_no = b_and(eq(ty, VILE), gt(d, 14 * 64))
    und = eq(ty, UNDEAD)
    und_no = b_and(und, lt(d, 196))
    d = sel(und, shr(d, 1), d)
    d = sel(b_or(eq(ty, CYBER), eq(ty, SPIDER), eq(ty, SKULL)), shr(d, 1), d)
    d = vmin(d, 200)
    d = sel(eq(ty, CYBER), vmin(d, 160), d)
    go7 = b_and(go7, b_not(vile_no), b_not(und_no))
    with c.when(go7):
        r = rnd(c)
    return b_or(b_and(see, jh), b_and(go7, ge(r, d)))


@phase('CHASE_2')
def ph_chase2(c):
    mo = Mo(c, c.r(0))
    tg = Mo(c, mo.target)
    see = c.g('sight_result')
    dist = geom.approx_dist(wrap32(tg.x - mo.x), wrap32(tg.y - mo.y))
    mst = ttab(defs.TT_MELEE, mo.type)
    inmelee = b_and(ne(mst, 0), lt(dist, 44 * FU + ttab(defs.TT_RADIUS, tg.type)), see)
    with c.when(inmelee):
        s = ttab(defs.TT_ATKSND, mo.type)
        with c.when(ne(s, 0)):
            sound(c, s, mo.slot)
        c.tailcall('SETSTATE', [c.r(0), mst])
    xst = ttab(defs.TT_MISSILE, mo.type)
    can = b_and(b_not(inmelee), ne(xst, 0), b_or(eq(mo.movecount, 0), fast(c)))
    with c.when(can):
        yes = missile_range_ok(c, mo, see, dist)
    shoot = b_and(can, yes)
    with c.when(shoot):
        call_setstate(c, c.r(0), xst, 'CHASE_JA')
    walk = b_and(b_not(inmelee), b_not(shoot))
    with c.when(walk):
        mc = mo.movecount - 1
        mo.set('movecount', mc)
        with c.when(lt(mc, 0)):
            c.call('NCD', [c.r(0)], 'CHASE_SND')
        with c.when(ge(mc, 0)):
            md = mo.movedir
            c.s('err', c.g('err') + gt(md, NODIR))
            with c.when(ge(md, NODIR)):
                c.call('NCD', [c.r(0)], 'CHASE_SND')
            with c.when(lt(md, NODIR)):
                move_call(c, md, 'CHASE_M2')


@phase('CHASE_JA')
def ph_chase_ja(c):
    Mo(c, c.r(0)).setfl('just attacked', 1)
    c.ret(0)


def chase_snd(c):
    mo = Mo(c, c.r(0))
    s = ttab(defs.TT_ACTSND, mo.type)
    has = ne(s, 0)
    with c.when(has):
        r = rnd(c)
        with c.when(lt(r, 3)):
            sound(c, s, mo.slot)
    c.ret(0)


@phase('CHASE_MV')
def ph_chase_mv(c):
    with c.when(b_not(c.rvb(0))):
        c.call('NCD', [c.r(0)], 'CHASE_SND')
    with c.when(c.rvb(0)):
        chase_snd(c)


@phase('CHASE_M2')
def ph_chase_m2(c):
    """the result of the chase step: MOVE_2 and CHASE_MV in one application"""
    moved, failed = move_after(c, 'CHASE_MV')
    with c.when(failed):
        c.call('NCD', [c.r(0)], 'CHASE_SND')
    with c.when(moved):
        chase_snd(c)


@phase('CHASE_SND')
def ph_chase_snd(c):
    chase_snd(c)


routine_action('chase', 'CHASE')


def _step_chase(name, sname):
    def f(c):
        sound(c, defs.snd(sname), c.r(0))
        c.goto('CHASE')
    phase(name)(f)


for _lab, _nm, _s in (('chase with hoof step', 'CHASE_HOOF', 'hoof'), ('chase with metal step', 'CHASE_METAL', 'metal'),
                      ('chase with arachnotron step', 'CHASE_BSPI', 'bspwlk')):
    _step_chase(_nm, _s)
    routine_action(_lab, _nm)


@inline_action('face target')
def a_face(c, mo):
    face(c, mo)


# ------------------------------------------------------------------ §6.2 bullets
# MON_BULLETS r0 actor, r1 kind (0 zombieman, 1 shotgun guy / mastermind, 2 chaingunner), r2 left, r3 slope
def _bullets(kind):
    def f(c):
        mo = Mo(c, c.r(0))
        has = ge(mo.target, 0)
        with c.when(b_not(has)):
            c.ret(0)
        with c.when(has):
            if kind != 0:
                sound(c, defs.snd('shotgn'), c.r(0))
            face(c, mo)
            c.setr(1, kind)
            c.call('AIM', [c.r(0), mo.angle, MISSILERANGE], 'MB_2')
    return f


for _lab, _k in (('zombieman shot', 0), ('shotgun guy shot', 1), ('chaingunner shot', 2)):
    phase('MB_K' + str(_k))(_bullets(_k))
    routine_action(_lab, 'MB_K' + str(_k))


@phase('MB_2')
def ph_mb2(c):
    kind = c.r(1)
    with c.when(eq(kind, 0)):
        sound(c, defs.snd('pistol'), c.r(0))
    c.setr(3, c.rv(0))
    c.setr(2, sel(eq(kind, 1), 3, 1))
    mb_fire(c)


def mb_fire(c):
    n = c.r(2)
    with c.when(le(n, 0)):
        c.ret(0)
    with c.when(gt(n, 0)):
        c.setr(2, n - 1)
        mo = Mo(c, c.r(0))
        ang = wrapu32(mo.angle + spread(c, 20))
        dmg = (modn(rnd(c), 5) + 1) * 3
        c.call('LINEATTACK', [c.r(0), ang, MISSILERANGE, c.r(3), dmg], 'MB_FIRE')


@phase('MB_FIRE')
def ph_mb_fire(c):
    mb_fire(c)


# REFIRE r0 actor, r1 limit
def _refire(limit):
    def f(c):
        mo = Mo(c, c.r(0))
        face(c, mo)
        r = rnd(c)
        with c.when(lt(r, limit)):
            c.ret(0)
        with c.when(ge(r, limit)):
            t = mo.target
            bad = b_or(lt(t, 0), le(Mo(c, t).health, 0))
            with c.when(bad):
                c.tailcall('SETSTATE', [c.r(0), ttab(defs.TT_SEE, mo.type)])
            with c.when(b_not(bad)):
                request_sight(c, c.r(0), t)
                c.goto('REFIRE_2')
    return f


phase('REFIRE_40')(_refire(40))
phase('REFIRE_10')(_refire(10))
routine_action('chaingunner keeps firing', 'REFIRE_40')
routine_action('mastermind keeps firing', 'REFIRE_10')


@phase('REFIRE_2')
def ph_refire2(c):
    s = c.g('sight_result')
    with c.when(b_not(s)):
        c.tailcall('SETSTATE', [c.r(0), ttab(defs.TT_SEE, Mo(c, c.r(0)).type)])
    with c.when(s):
        c.ret(0)


# ------------------------------------------------------------------ §6.3 claws, bites, simple missiles
# MM: r0 actor, r1 kind index into MM_KINDS
MM_KINDS = [
    # label, faces, sound (-1 none; 'after' marks revenant), mod, mult, missile type (0 none)
    ('imp attack', 1, 'claw', 8, 3, T('imp shot')),
    ('demon bite', 1, None, 10, 4, 0),
    ('cacodemon attack', 1, None, 6, 10, T('cacodemon shot')),
    ('baron attack', 0, 'claw', 8, 10, T('baron shot')),
    ('revenant punch', 1, 'skepch', 10, 6, 0),
    ('cyberdemon rocket', 1, None, 0, 0, T('rocket')),
    ('arachnotron shot', 1, None, 0, 0, T('arachnotron shot')),
]


def _mm(k):
    lab, faces, snd_, mod, mult, mtype = MM_KINDS[k]

    def f(c):
        mo = Mo(c, c.r(0))
        t = mo.target
        has = ge(t, 0)
        with c.when(b_not(has)):
            c.ret(0)
        with c.when(has):
            if faces:
                face(c, mo)
            tg = Mo(c, t)
            if mod:
                dist = geom.approx_dist(wrap32(tg.x - mo.x), wrap32(tg.y - mo.y))
                near = lt(dist, 44 * FU + ttab(defs.TT_RADIUS, tg.type))
            else:
                near = V.const(0)
            with c.when(near):
                c.setr(1, k)
                request_sight(c, c.r(0), t)
                c.goto('MM_2')
            with c.when(b_not(near)):
                mm_missile(c, mtype)
    return f


def mm_missile(c, mtype):
    if mtype:
        c.tailcall('SPAWNMISSILE', [c.r(0), Mo(c, c.r(0)).target, mtype])
    else:
        c.ret(0)


for _k, _row in enumerate(MM_KINDS):
    phase('MM_K%d' % _k)(_mm(_k))
    routine_action(_row[0], 'MM_K%d' % _k)


@phase('MM_2')
def ph_mm2(c):
    s = c.g('sight_result')
    kind = c.r(1)
    mo = Mo(c, c.r(0))
    for k, (lab, faces, snd_, mod, mult, mtype) in enumerate(MM_KINDS):
        if not mod:
            continue
        with c.when(eq(kind, k)):
            with c.when(s):
                if snd_ and snd_ != 'skepch':
                    sound(c, defs.snd(snd_), c.r(0))
                d = (modn(rnd(c), mod) + 1) * mult
                if snd_ == 'skepch':
                    sound(c, defs.snd(snd_), c.r(0))
                c.tailcall('DAMAGE', [mo.target, c.r(0), c.r(0), d])
            with c.when(b_not(s)):
                mm_missile(c, mtype)


@inline_action('revenant swing')
def a_skelwhoosh(c, mo):
    with c.when(ge(mo.target, 0)):
        face(c, mo)
        sound(c, defs.snd('skeswg'), mo.slot)


# ------------------------------------------------------------------ §7 pain and death
@inline_action('pain sound')
def a_pain(c, mo):
    s = ttab(defs.TT_PAINSND, mo.type)
    with c.when(ne(s, 0)):
        sound(c, s, mo.slot)


@inline_action('become passable')
def a_fall(c, mo):
    mo.setfl('solid', 0)


@inline_action('death cry')
def a_scream(c, mo):
    s = ttab(defs.TT_DEATHSND, mo.type)
    p1, b1 = defs.snd('podth1'), defs.snd('bgdth1')
    isp = b_and(ge(s, p1), le(s, p1 + 2))
    isb = b_and(ge(s, b1), le(s, b1 + 1))
    with c.when(isp):
        r3 = modn(rnd(c), 3)
    with c.when(isb):
        r2 = lowbits(rnd(c), 1)
    s = sel(isp, p1 + r3, sel(isb, b1 + r2, s))
    with c.when(ne(s, 0)):
        sound(c, s, boss_src(mo))


@inline_action('gib sound')
def a_xscream(c, mo):
    sound(c, defs.snd('slop'), mo.slot)


@inline_action('player death cry')
def a_playerscream(c, mo):
    s = sel(lt(mo.health, -50), defs.snd('pdiehi'), defs.snd('pldeth'))
    sound(c, s, mo.slot)


@phase('A_EXPLODE')
def ph_a_explode(c):
    mo = Mo(c, c.r(0))
    c.tailcall('RADIUS', [c.r(0), mo.target, 128])


routine_action('explode', 'A_EXPLODE')


@inline_action('last boss')
def a_bossdeath(c, mo):
    # Doom II: only MAP07 has a last-boss rule (not compiled; counted as an error if it would apply)
    boss = b_or(eq(mo.type, T('mancubus')), eq(mo.type, T('arachnotron')))
    c.s('err', c.g('err') + b_and(eq(c.g('gamemap'), 7), boss))


# actions that are not compiled into this network (MAP30 / MAP32 only): entering them counts as an error
NOT_COMPILED = ['last Keen', 'Icon wakes', 'Icon pain', 'Icon death explosions', 'Icon ends level',
                'Icon explosion again', 'spit cube', 'cube flies', 'cube flies with sound']


def _nc(c, mo):
    c.s('err', c.g('err') + 1)


for _lab in NOT_COMPILED:
    if _lab not in defs.ACTION_ID:
        continue
    inline_action(_lab)(_nc)
