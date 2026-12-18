"""The player's tic (chapter 04 §9) and the weapons (chapter 07 §1-§3)."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, lookup, vmin, vmax, bcast, _bound, iabs)
from net.machine import phase, pid
from . import defs, geom
from .defs import FU, S, ANG90, ANG180
from .core import Mo, flag, setflag, sound, rnd, pl, setpl, call_setstate
from .combat import WP_DOWN, WP_UP, WP_READY, WP_FIRE, WP_FLASH, WP_AMMO, spread
from .trace import request_trace, USE

MELEE = 64 * FU
MISSILERANGE = 2048 * FU
WTOP, WBOT = 32 * FU, 128 * FU
WNONE = 10
S_PLAY, S_RUN1, S_ATK1, S_ATK2 = S('player'), S('player chase 1'), S('player attack 1'), S('player attack 2')
AMMO_PER = [0, 1, 1, 1, 1, 1, 40, 0, 2]


def body(c):
    return Mo(c, pl(c, 'mo'))


def set_state_plain(c, slot, st):
    """enter a state that has no action and a duration other than 0"""
    m = Mo(c, slot)
    m.set('state', st)
    m.set('tics', int(defs.ST_TICS[st]))


def calc_height(c, alive):
    mo = body(c)
    mx, my = mo.momx, mo.momy
    bob = shr(wrap32(fixmul(mx, mx) + fixmul(my, my)), 2)
    bob = vmin(bob, 16 * FU)
    setpl(c, 'bob', bob)
    air = b_not(c.g('onground'))
    with c.when(air):
        setpl(c, 'viewz', wrap32(mo.z + pl(c, 'viewheight')))
    with c.when(b_not(air)):
        ang = lowbits(c.g('leveltime') * 409, 13)
        b2 = fixmul(shr(bob, 1), geom.finesine(ang))
        vh, dv = pl(c, 'viewheight'), pl(c, 'deltaviewheight')
        if alive:
            vh = vh + dv
            hi = gt(vh, 41 * FU)
            vh = sel(hi, 41 * FU, vh)
            dv = sel(hi, 0, dv)
            lo = lt(vh, 1343488)
            vh = sel(lo, 1343488, vh)
            dv = sel(b_and(lo, le(dv, 0)), 1, dv)
            nz = ne(dv, 0)
            dv2 = dv + FU // 4
            dv = sel(nz, sel(eq(dv2, 0), 1, dv2), dv)
            setpl(c, 'viewheight', vh)
            setpl(c, 'deltaviewheight', dv)
        vz = wrap32(mo.z + vh + b2)
        vz = vmin(vz, mo.ceilingz - 4 * FU)
        setpl(c, 'viewz', vz)


def thrust(mo, angle, move):
    i = geom.fine_idx(angle)
    mo.set('momx', wrap32(mo.momx + fixmul(move, geom.finecosine(i))))
    mo.set('momy', wrap32(mo.momy + fixmul(move, geom.finesine(i))))


@phase('PLAYER')
def ph_player(c):
    """r0 = player number (only 0 compiled)"""
    mo = body(c)
    slot = pl(c, 'mo')
    noclip = lowbits(shr(pl(c, 'cheats'), 0), 1)
    f = setflag(mo.flags, 'no clipping', noclip)
    ja = flag(f, 'just attacked')
    with c.when(ja):
        setpl(c, 'cmd_turn', 0)
        setpl(c, 'cmd_fwd', 100)
        setpl(c, 'cmd_side', 0)
    f = setflag(f, 'just attacked', 0)
    mo.set('flags', f)
    dead = eq(pl(c, 'state'), 1)
    with c.when(dead):
        c.call('PSP_TICK', [], 'PLAYER_DEAD')
    with c.when(b_not(dead)):
        rt = mo.reaction
        with c.when(ne(rt, 0)):
            mo.set('reaction', rt - 1)
        with c.when(eq(rt, 0)):
            fwd, side = pl(c, 'cmd_fwd'), pl(c, 'cmd_side')
            ang = wrapu32(mo.angle + pl(c, 'cmd_turn') * 65536)
            mo.set('angle', ang)
            og = le(mo.z, mo.floorz)
            c.s('onground', og)
            with c.when(b_and(og, ne(fwd, 0))):
                thrust(mo, ang, fwd * 2048)
            with c.when(b_and(og, ne(side, 0))):
                thrust(mo, wrapu32(ang - ANG90), side * 2048)
            with c.when(b_and(b_or(ne(fwd, 0), ne(side, 0)), eq(mo.state, S_PLAY))):
                set_state_plain(c, slot, S_RUN1)
        calc_height(c, True)
        sec = mo.sector
        sp = c.ag('sec_special', sec)
        called = b_and(ne(sp, 0), sector_special(c, mo, sp))
        # the rest of the tic runs here, or after the sector's damage in PLAYER_SS_RET
        with c.when(b_not(called)):
            player_rest(c)


def player_rest(c):
    """§9.2 after the sector special: weapon change, use, weapon pictures"""
    mo = body(c)
    slot = pl(c, 'mo')
    if True:
        btn = pl(c, 'cmd_btn')
        special = lowbits(shr(btn, 7), 1)
        btn = sel(special, 0, btn)
        # weapon change
        chg = lowbits(shr(btn, 2), 1)
        with c.when(chg):
            nw = lowbits(shr(btn, 3), 3)
            saw = b_and(eq(nw, 0), pl(c, 'own7'), b_not(b_and(eq(pl(c, 'ready'), 7), ne(pl(c, 'power2'), 0))))
            nw = sel(saw, 7, nw)
            ssg = b_and(eq(nw, 2), pl(c, 'own8'), ne(pl(c, 'ready'), 8))
            nw = sel(ssg, 8, nw)
            own = V.const(0)
            for w in range(9):
                own = own + eq(nw, w) * pl(c, 'own%d' % w)
            with c.when(b_and(own, ne(nw, pl(c, 'ready')))):
                setpl(c, 'pending', nw)
        use = lowbits(shr(btn, 1), 1)
        with c.when(b_not(use)):
            setpl(c, 'usedown', 0)
        douse = b_and(use, b_not(pl(c, 'usedown')))
        with c.when(douse):
            setpl(c, 'usedown', 1)
            i = geom.fine_idx(mo.angle)
            x2 = wrap32(mo.x + 64 * geom.finecosine(i))
            y2 = wrap32(mo.y + 64 * geom.finesine(i))
            request_trace(c, mo.x, mo.y, x2, y2, USE, slot)
            c.goto('PLAYER_USE')
        with c.when(b_not(douse)):
            c.call('PSP_TICK', [], 'PLAYER_POWERS')


@phase('PLAYER_USE')
def ph_player_use(c):
    found = c.g('tr_found')
    line = c.g('tr_id')
    has = ne(c.ag('ln_special', line), 0)
    with c.when(b_and(found, has)):
        c.call('USE_LINE', [line, c.g('tr_side'), pl(c, 'mo')], 'PLAYER_USE2')
    with c.when(b_not(b_and(found, has))):
        with c.when(found):
            sound(c, defs.snd('noway'), pl(c, 'mo'))
        c.call('PSP_TICK', [], 'PLAYER_POWERS')


@phase('PLAYER_USE2')
def ph_player_use2(c):
    c.call('PSP_TICK', [], 'PLAYER_POWERS')


@phase('PLAYER_POWERS')
def ph_player_powers(c):
    p2 = pl(c, 'power2')
    with c.when(ne(p2, 0)):
        setpl(c, 'power2', p2 + 1)
    for i in (0, 1, 3, 5):
        v = pl(c, 'power%d' % i)
        nz = ne(v, 0)
        with c.when(nz):
            setpl(c, 'power%d' % i, v - 1)
            if i == 1:
                with c.when(eq(v, 1)):
                    body(c).setfl('shadowed', 0)
    for k in ('damagecount', 'bonuscount'):
        v = pl(c, k)
        with c.when(ne(v, 0)):
            setpl(c, k, v - 1)
    inv = pl(c, 'power0')
    vis = pl(c, 'power5')
    showing = lambda v: b_or(gt(v, 128), lowbits(shr(v, 3), 1))
    fc = sel(ne(inv, 0), sel(showing(inv), 32, 0), sel(ne(vis, 0), sel(showing(vis), 1, 0), 0))
    setpl(c, 'fixedcolormap', fc)
    c.ret(0)


@phase('PLAYER_DEAD')
def ph_player_dead(c):
    mo = body(c)
    vh = pl(c, 'viewheight')
    with c.when(gt(vh, 6 * FU)):
        setpl(c, 'viewheight', vmax(vh - FU, 6 * FU))
    setpl(c, 'deltaviewheight', 0)
    c.s('onground', le(mo.z, mo.floorz))
    calc_height(c, False)
    att = pl(c, 'attacker')
    has = b_and(ge(att, 0), ne(att, pl(c, 'mo')))
    dc = pl(c, 'damagecount')
    with c.when(has):
        a = Mo(c, att)
        ang = geom.point_to_angle(mo.x, mo.y, a.x, a.y)
        delta = wrapu32(ang - mo.angle)
        small = 0x038E38E3
        face = b_or(lt(delta, small), gt(delta, (1 << 32) - small))
        with c.when(face):
            mo.set('angle', ang)
            with c.when(ne(dc, 0)):
                setpl(c, 'damagecount', dc - 1)
        with c.when(b_not(face)):
            mo.set('angle', wrapu32(mo.angle + sel(lt(delta, ANG180), small, -small)))
    with c.when(b_and(b_not(has), ne(dc, 0))):
        setpl(c, 'damagecount', dc - 1)
    with c.when(lowbits(shr(pl(c, 'cmd_btn'), 1), 1)):
        setpl(c, 'state', 2)
    c.ret(0)


def sector_special(c, mo, sp):
    """returns whether DAMAGE was called (the caller continues in PLAYER_SS_RET)"""
    onfloor = eq(mo.z, c.ag('sec_floor', mo.sector))
    t32 = eq(lowbits(c.g('leveltime'), 5), 0)
    suit = ne(pl(c, 'power3'), 0)
    s57 = b_and(onfloor, b_or(eq(sp, 5), eq(sp, 7)))
    s416 = b_and(onfloor, b_or(eq(sp, 4), eq(sp, 16)))
    s11 = b_and(onfloor, eq(sp, 11))
    c1 = b_and(s57, b_not(suit), t32)
    with c.when(c1):
        c.call('DAMAGE', [pl(c, 'mo'), -1, -1, sel(eq(sp, 5), 10, 5)], 'PLAYER_SS_RET')
    with c.when(b_and(s416, suit)):
        r = rnd(c)
    fail = b_or(b_not(suit), lt(r, 5))
    c2 = b_and(s416, fail, t32)
    with c.when(c2):
        c.call('DAMAGE', [pl(c, 'mo'), -1, -1, 20], 'PLAYER_SS_RET')
    with c.when(b_and(onfloor, eq(sp, 9))):
        setpl(c, 'secrets', pl(c, 'secrets') + 1)
        c.aset('sec_special', mo.sector, 0)
    with c.when(s11):
        setpl(c, 'cheats', pl(c, 'cheats') - 2 * lowbits(shr(pl(c, 'cheats'), 1), 1))
    c3 = b_and(s11, t32)
    with c.when(c3):            # the exit test follows the damage (PLAYER_SS_RET)
        c.call('DAMAGE', [pl(c, 'mo'), -1, -1, 20], 'PLAYER_SS_RET')
    with c.when(b_and(s11, b_not(t32), le(pl(c, 'health'), 10))):
        c.s('exitlevel', 1)
    return b_or(c1, c2, c3)


@phase('PLAYER_SS_RET')
def ph_player_ss_ret(c):
    # after sector damage: special 11 ends the level at 10 health or less, then the rest of the tic
    mo = body(c)
    s11 = eq(c.ag('sec_special', mo.sector), 11)
    with c.when(b_and(s11, le(pl(c, 'health'), 10))):
        c.s('exitlevel', 1)
    player_rest(c)


# ------------------------------------------------------------------ weapon pictures
def psp(c, pos, f):
    return pl(c, 'ps%d_%s' % (pos, f)) if isinstance(pos, int) else \
        sel(eq(pos, 0), pl(c, 'ps0_' + f), pl(c, 'ps1_' + f))


def setpsp(c, pos, f, v):
    if isinstance(pos, int):
        setpl(c, 'ps%d_%s' % (pos, f), v)
    else:
        with c.when(eq(pos, 0)):
            setpl(c, 'ps0_' + f, v)
        with c.when(eq(pos, 1)):
            setpl(c, 'ps1_' + f, v)


# PSP_TICK: r0 position being handled (0 then 1)
@phase('PSP_TICK')
def ph_psp_tick(c):
    pos = c.r(0)
    st = psp(c, pos, 'state')
    t = psp(c, pos, 'tics')
    run = b_and(ne(st, 0), ne(t, -1))
    with c.when(run):
        t2 = t - 1
        setpsp(c, pos, 'tics', t2)
        with c.when(eq(t2, 0)):
            c.call('PSP_SET', [pos, lookup(defs.ST_NEXT, st, split=64)], 'PSP_TICK_NEXT')
        with c.when(ne(t2, 0)):
            psp_tick_next(c)
    with c.when(b_not(run)):
        psp_tick_next(c)


def psp_tick_next(c):
    last = eq(c.r(0), 1)
    with c.when(last):
        setpl(c, 'ps1_sx', pl(c, 'ps0_sx'))
        setpl(c, 'ps1_sy', pl(c, 'ps0_sy'))
        c.ret(0)
    with c.when(b_not(last)):
        c.setr(0, 1)
        c.goto('PSP_TICK')


@phase('PSP_TICK_NEXT')
def ph_psp_tick_next(c):
    psp_tick_next(c)


WEAPON_ACTIONS = {}   # label -> entry phase


def weapon_action(label):
    def deco(fn):
        name = 'W_' + label.upper().replace(' ', '_')
        phase(name)(fn)
        WEAPON_ACTIONS[label] = name
        return fn
    return deco


# PSP_SET: r0 position, r1 state
@phase('PSP_SET')
def ph_psp_set(c):
    pos, st = c.r(0), c.r(1)
    is0 = eq(st, 0)
    with c.when(is0):
        setpsp(c, pos, 'state', 0)
        c.ret(0)
    with c.when(b_not(is0)):
        setpsp(c, pos, 'state', st)
        setpsp(c, pos, 'tics', lookup(defs.ST_TICS, st, split=64))
        act = lookup(defs.ST_ACTION, st, split=64)
        any_ = V.const(0)
        for label, entry in WEAPON_ACTIONS.items():
            k = defs.ACTION_ID[label]
            e = eq(act, k)
            any_ = any_ + e
            with c.when(e):
                c.call(entry, [pos], 'PSP_AFTER')
        any_ = _bound(any_, 0, 1)
        with c.when(b_not(any_)):
            psp_after(c)


def psp_after(c):
    pos = c.r(0)
    st = psp(c, pos, 'state')
    t = psp(c, pos, 'tics')
    again = b_and(ne(st, 0), eq(t, 0))
    with c.when(again):
        c.setr(1, lookup(defs.ST_NEXT, st, split=64))
        c.goto('PSP_SET')
    with c.when(b_not(again)):
        c.ret(0)


@phase('PSP_AFTER')
def ph_psp_after(c):
    psp_after(c)


def check_ammo(c):
    """returns enough; if not, chooses the next weapon and starts lowering (caller must then call PSP_SET)"""
    w = pl(c, 'ready')
    am = lookup(np.array(list(WP_AMMO) + [5, 5]), w, split=0)
    cnt = lookup(np.array(AMMO_PER + [0, 0]), w, split=0)
    have = V.const(0)
    for i in range(4):
        have = have + eq(am, i) * pl(c, 'ammo%d' % i)
    enough = b_or(eq(am, 5), ge(have, cnt))
    a = lambda i: pl(c, 'ammo%d' % i)
    o = lambda i: pl(c, 'own%d' % i)
    order = [(5, b_and(o(5), gt(a(2), 0))), (8, b_and(o(8), gt(a(1), 2))), (3, b_and(o(3), gt(a(0), 0))),
             (2, b_and(o(2), gt(a(1), 0))), (1, gt(a(0), 0)), (7, o(7)), (4, b_and(o(4), gt(a(3), 0))),
             (6, b_and(o(6), gt(a(2), 40)))]
    nw = V.const(0)
    for wn, cond in reversed(order):
        nw = sel(cond, wn, nw)
    with c.when(b_not(enough)):
        setpl(c, 'pending', nw)
    return enough


@weapon_action('weapon ready')
def w_ready(c):
    mo = body(c)
    st = mo.state
    with c.when(b_or(eq(st, S_ATK1), eq(st, S_ATK2))):
        set_state_plain(c, pl(c, 'mo'), S_PLAY)
    with c.when(b_and(eq(pl(c, 'ready'), 7), eq(pl(c, 'ps0_state'), S('chainsaw ready')))):
        sound(c, defs.snd('sawidl'), pl(c, 'mo'))
    lower = b_or(ne(pl(c, 'pending'), WNONE), eq(pl(c, 'health'), 0))
    with c.when(lower):
        c.call('PSP_SET', [0, lookup(WP_DOWN, pl(c, 'ready'), split=0)], 'W_RET')
    with c.when(b_not(lower)):
        fire = lowbits(pl(c, 'cmd_btn'), 1)
        fire = b_and(fire, b_not(lowbits(shr(pl(c, 'cmd_btn'), 7), 1)))
        r = pl(c, 'ready')
        go = b_and(fire, b_or(b_not(pl(c, 'attackdown')), b_and(ne(r, 4), ne(r, 6))))
        with c.when(go):
            setpl(c, 'attackdown', 1)
            fire_weapon(c)
        with c.when(b_not(go)):
            with c.when(b_not(fire)):
                setpl(c, 'attackdown', 0)
            ang = lowbits(c.g('leveltime') * 128, 13)
            bob = pl(c, 'bob')
            setpl(c, 'ps0_sx', FU + fixmul(bob, geom.finecosine(ang)))
            ang2 = lowbits(ang, 12)
            setpl(c, 'ps0_sy', WTOP + fixmul(bob, geom.finesine(ang2)))
            c.ret(0)


def fire_weapon(c):
    ok = check_ammo(c)
    with c.when(b_not(ok)):
        c.call('PSP_SET', [0, lookup(WP_DOWN, pl(c, 'ready'), split=0)], 'W_RET')
    with c.when(ok):
        set_state_plain(c, pl(c, 'mo'), S_ATK1)
        c.call('PSP_SET', [0, lookup(WP_FIRE, pl(c, 'ready'), split=0)], 'W_NOISE')


@phase('W_NOISE')
def ph_w_noise(c):
    c.call('NOISE', [pl(c, 'mo')], 'W_RET')


@phase('W_RET')
def ph_w_ret(c):
    c.ret(0)


@weapon_action('refire')
def w_refire(c):
    fire = b_and(lowbits(pl(c, 'cmd_btn'), 1), b_not(lowbits(shr(pl(c, 'cmd_btn'), 7), 1)))
    go = b_and(fire, eq(pl(c, 'pending'), WNONE), ne(pl(c, 'health'), 0))
    with c.when(go):
        setpl(c, 'refire', pl(c, 'refire') + 1)
        fire_weapon(c)
    with c.when(b_not(go)):
        setpl(c, 'refire', 0)
        ok = check_ammo(c)
        with c.when(b_not(ok)):
            c.call('PSP_SET', [0, lookup(WP_DOWN, pl(c, 'ready'), split=0)], 'W_RET')
        with c.when(ok):
            c.ret(0)


@weapon_action('check reload')
def w_checkreload(c):
    ok = check_ammo(c)
    with c.when(b_not(ok)):
        c.call('PSP_SET', [0, lookup(WP_DOWN, pl(c, 'ready'), split=0)], 'W_RET')
    with c.when(ok):
        c.ret(0)


@weapon_action('lower weapon')
def w_lower(c):
    sy = pl(c, 'ps0_sy') + 6 * FU
    setpl(c, 'ps0_sy', sy)
    done = ge(sy, WBOT)
    with c.when(b_not(done)):
        c.ret(0)
    with c.when(done):
        dead = eq(pl(c, 'state'), 1)
        with c.when(dead):
            setpl(c, 'ps0_sy', WBOT)
            c.ret(0)
        with c.when(b_and(b_not(dead), eq(pl(c, 'health'), 0))):
            c.call('PSP_SET', [0, 0], 'W_RET')
        with c.when(b_and(b_not(dead), ne(pl(c, 'health'), 0))):
            setpl(c, 'ready', pl(c, 'pending'))
            bring_up(c)


def bring_up(c):
    p = pl(c, 'pending')
    p = sel(eq(p, WNONE), pl(c, 'ready'), p)
    with c.when(eq(p, 7)):
        sound(c, defs.snd('sawup'), pl(c, 'mo'))
    setpl(c, 'pending', WNONE)
    setpl(c, 'ps0_sy', WBOT)
    c.call('PSP_SET', [0, lookup(WP_UP, p, split=0)], 'W_RET')


@phase('BRINGUP')
def ph_bringup(c):
    bring_up(c)


@weapon_action('raise weapon')
def w_raise(c):
    sy = pl(c, 'ps0_sy') - 6 * FU
    setpl(c, 'ps0_sy', sy)
    done = le(sy, WTOP)
    with c.when(b_not(done)):
        c.ret(0)
    with c.when(done):
        setpl(c, 'ps0_sy', WTOP)
        c.call('PSP_SET', [0, lookup(WP_READY, pl(c, 'ready'), split=0)], 'W_RET')


@weapon_action('gun flash')
def w_gunflash(c):
    set_state_plain(c, pl(c, 'mo'), S_ATK2)
    c.call('PSP_SET', [1, lookup(WP_FLASH, pl(c, 'ready'), split=0)], 'W_RET')


for lab, v in (('light off', 0), ('light 1', 1), ('light 2', 2)):
    def _mk(v):
        def f(c):
            setpl(c, 'extralight', v)
            c.ret(0)
        return f
    weapon_action(lab)(_mk(v))


def use_ammo(c, n):
    w = pl(c, 'ready')
    am = lookup(np.array(list(WP_AMMO) + [5, 5]), w, split=0)
    for i in range(4):
        with c.when(eq(am, i)):
            setpl(c, 'ammo%d' % i, pl(c, 'ammo%d' % i) - n)


# FIRE: shared routine for bullet weapons. r0 position, r1 kind (0 pistol, 1 shotgun, 2 ssg, 3 chaingun),
# r2 bullets left, r3 slope
def start_bullets(c, kind, nb):
    c.setr(1, kind)
    c.setr(2, nb)
    c.call('BULLETSLOPE', [pl(c, 'mo')], 'FIRE_B')


@weapon_action('fire pistol')
def w_pistol(c):
    sound(c, defs.snd('pistol'), pl(c, 'mo'))
    set_state_plain(c, pl(c, 'mo'), S_ATK2)
    use_ammo(c, 1)
    c.setr(1, 0)
    c.setr(2, 1)
    c.call('PSP_SET', [1, lookup(WP_FLASH, pl(c, 'ready'), split=0)], 'FIRE_SLOPE')


@weapon_action('fire shotgun')
def w_shotgun(c):
    sound(c, defs.snd('shotgn'), pl(c, 'mo'))
    set_state_plain(c, pl(c, 'mo'), S_ATK2)
    use_ammo(c, 1)
    c.setr(1, 1)
    c.setr(2, 7)
    c.call('PSP_SET', [1, lookup(WP_FLASH, pl(c, 'ready'), split=0)], 'FIRE_SLOPE')


@weapon_action('fire super shotgun')
def w_ssg(c):
    sound(c, defs.snd('dshtgn'), pl(c, 'mo'))
    set_state_plain(c, pl(c, 'mo'), S_ATK2)
    use_ammo(c, 2)
    c.setr(1, 2)
    c.setr(2, 20)
    c.call('PSP_SET', [1, lookup(WP_FLASH, pl(c, 'ready'), split=0)], 'FIRE_SLOPE')


@weapon_action('fire chaingun')
def w_cgun(c):
    sound(c, defs.snd('pistol'), pl(c, 'mo'))
    none = eq(pl(c, 'ammo0'), 0)
    with c.when(none):
        c.ret(0)
    with c.when(b_not(none)):
        set_state_plain(c, pl(c, 'mo'), S_ATK2)
        use_ammo(c, 1)
        c.setr(1, 3)
        c.setr(2, 1)
        fl = lookup(WP_FLASH, pl(c, 'ready'), split=0) + (pl(c, 'ps0_state') - S('chaingun fire 1'))
        c.call('PSP_SET', [1, fl], 'FIRE_SLOPE')


@phase('FIRE_SLOPE')
def ph_fire_slope(c):
    c.call('BULLETSLOPE', [pl(c, 'mo')], 'FIRE_B')


@phase('FIRE_B')
def ph_fire_b(c):
    """one bullet per application"""
    c.setr(3, c.g('bulletslope'))
    fire_one(c)


def fire_one(c):
    n = c.r(2)
    done = le(n, 0)
    with c.when(done):
        c.ret(0)
    with c.when(b_not(done)):
        c.setr(2, n - 1)
        kind = c.r(1)
        mo = body(c)
        dmg = (lowbits(dsl.cv(0) + mod3(rnd(c)), 30) + 1) * 5
        ssg = eq(kind, 2)
        accurate = b_and(b_or(eq(kind, 0), eq(kind, 3)), eq(pl(c, 'refire'), 0))
        with c.when(b_and(b_not(accurate), b_not(ssg))):
            s18 = spread(c, 18)
        with c.when(ssg):
            s19 = spread(c, 19)
            s5 = spread(c, 5)
        ang = sel(accurate, mo.angle, sel(ssg, wrapu32(mo.angle + s19), wrapu32(mo.angle + s18)))
        slope = sel(ssg, c.r(3) + s5, c.r(3))
        c.call('LINEATTACK', [pl(c, 'mo'), ang, MISSILERANGE, slope, dmg], 'FIRE_NEXT')


@phase('FIRE_NEXT')
def ph_fire_next(c):
    fire_one(c)


def mod3(v):
    """v % 3 for 0 <= v < 256"""
    q = shr(cv(v) * 21846, 16)
    return cv(v) - q * 3


def modn(v, n, maxv=256):
    """v % n for small non-negative v (exact for v < maxv)"""
    v = cv(v)
    if n & (n - 1) == 0:
        return lowbits(v, int(np.log2(n)))
    q = dsl.udiv_bits(_bound(v, 0, maxv), n, int(np.ceil(np.log2(maxv + 1))))
    return v - q * n


# BULLETSLOPE: r0 body -> global bulletslope
@phase('BULLETSLOPE')
def ph_bulletslope(c):
    mo = Mo(c, c.r(0))
    c.call('AIM', [c.r(0), mo.angle, 1024 * FU], 'BS_1')


@phase('BS_1')
def ph_bs1(c):
    c.s('bulletslope', c.rv(0))
    mo = Mo(c, c.r(0))
    none = lt(c.g('linetarget'), 0)
    with c.when(none):
        c.call('AIM', [c.r(0), wrapu32(mo.angle + (1 << 26)), 1024 * FU], 'BS_2')
    with c.when(b_not(none)):
        c.ret(0)


@phase('BS_2')
def ph_bs2(c):
    c.s('bulletslope', c.rv(0))
    mo = Mo(c, c.r(0))
    none = lt(c.g('linetarget'), 0)
    with c.when(none):
        c.call('AIM', [c.r(0), wrapu32(mo.angle - (1 << 26)), 1024 * FU], 'BS_3')
    with c.when(b_not(none)):
        c.ret(0)


@phase('BS_3')
def ph_bs3(c):
    c.s('bulletslope', c.rv(0))
    c.ret(0)


# ---- fist and chainsaw: r1 damage, r2 angle, r3 saw?
@weapon_action('punch')
def w_punch(c):
    d = (modn(rnd(c), 10) + 1) * 2
    d = sel(ne(pl(c, 'power2'), 0), d * 10, d)
    mo = body(c)
    ang = wrapu32(mo.angle + spread(c, 18))
    c.setr(1, d)
    c.setr(2, ang)
    c.setr(3, 0)
    c.call('AIM', [pl(c, 'mo'), ang, MELEE], 'MELEE_2')


@weapon_action('saw')
def w_saw(c):
    d = (modn(rnd(c), 10) + 1) * 2
    mo = body(c)
    ang = wrapu32(mo.angle + spread(c, 18))
    c.setr(1, d)
    c.setr(2, ang)
    c.setr(3, 1)
    c.call('AIM', [pl(c, 'mo'), ang, MELEE + 1], 'MELEE_2')


@phase('MELEE_2')
def ph_melee2(c):
    c.setr(4, c.g('linetarget'))
    rng = MELEE + c.r(3)
    c.call('LINEATTACK', [pl(c, 'mo'), c.r(2), rng, c.rv(0), c.r(1)], 'MELEE_3')


@phase('MELEE_3')
def ph_melee3(c):
    mo = body(c)
    t = c.r(4)
    hit = ge(t, 0)
    saw = c.rb(3)
    tg = Mo(c, t)
    ang = geom.point_to_angle(mo.x, mo.y, tg.x, tg.y)
    with c.when(b_not(saw)):
        with c.when(hit):
            sound(c, defs.snd('punch'), pl(c, 'mo'))
            mo.set('angle', ang)
    with c.when(saw):
        with c.when(b_not(hit)):
            sound(c, defs.snd('sawful'), pl(c, 'mo'))
        with c.when(hit):
            sound(c, defs.snd('sawhit'), pl(c, 'mo'))
            d = wrapu32(ang - mo.angle)
            a1 = 0x030C30C3
            a2 = 0x03333333
            big = gt(d, ANG180)
            na = sel(big, sel(lt(d, 0xFCCCCCCD), wrapu32(ang + a1),
                                  wrapu32(mo.angle - a2)),
                     sel(gt(d, a2), wrapu32(ang - a1), wrapu32(mo.angle + a2)))
            mo.set('angle', na)
            mo.setfl('just attacked', 1)
    c.ret(0)


@weapon_action('fire rocket')
def w_rocket(c):
    use_ammo(c, 1)
    c.call('PLAYERMISSILE', [pl(c, 'mo'), defs.T('rocket')], 'W_RET')


@weapon_action('fire plasma')
def w_plasma(c):
    use_ammo(c, 1)
    fl = lookup(WP_FLASH, pl(c, 'ready'), split=0) + lowbits(rnd(c), 1)
    c.call('PSP_SET', [1, fl], 'W_PLASMA_2')


@phase('W_PLASMA_2')
def ph_w_plasma2(c):
    c.call('PLAYERMISSILE', [pl(c, 'mo'), defs.T('plasma shot')], 'W_RET')


@weapon_action('fire BFG')
def w_bfg(c):
    use_ammo(c, 40)
    c.call('PLAYERMISSILE', [pl(c, 'mo'), defs.T('BFG shot')], 'W_RET')


@weapon_action('BFG charge sound')
def w_bfgsound(c):
    sound(c, defs.snd('bfg'), pl(c, 'mo'))
    c.ret(0)


@weapon_action('open super shotgun')
def w_open(c):
    sound(c, defs.snd('dbopn'), pl(c, 'mo'))
    c.ret(0)


@weapon_action('load super shotgun')
def w_load(c):
    sound(c, defs.snd('dbload'), pl(c, 'mo'))
    c.ret(0)


@weapon_action('close super shotgun')
def w_close(c):
    sound(c, defs.snd('dbcls'), pl(c, 'mo'))
    w_refire(c)
