"""Damage, death, items, shots, missiles, blasts, noise and sliding (chapters 04-07)."""
import numpy as np
from net import dsl
from net.dsl import (V, cv, sel, step, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32,
                     lowbits, fixmul, lookup, onehot, vmin, vmax, bcast, matvec, vsum, gather, reduce_min,
                     reduce_max, any_, _bound, iabs, concat, gather_static, fixdiv, tdiv)
from net.machine import phase, service, pid, R
from . import defs, geom
from .defs import Cfg, FU, T, S, ANG90, ANG180
from .core import (Mo, flag, setflag, F, sound, rnd, request_spawn, remove_mobj, link_fields, call_setstate, pl,
                   setpl, ZFLOOR, ZGIVEN, ZCEIL, ttab)
from .move import _clampc, call_trymove, lc
from .trace import request_trace, SLIDE, AIM, SHOOT, USE

VILE = T('arch-vile')
SKULL = T('lost soul')
PLAYER = T('player')


def spread(c, n):
    a = rnd(c)
    b = rnd(c)
    return (a - b) * (1 << n)


# ================================================================== damage (chapter 07 §6)
# DAMAGE: r0 target, r1 inflictor, r2 source, r3 amount
@phase('DAMAGE')
def ph_damage(c):
    tg = Mo(c, c.r(0))
    inf = Mo(c, c.r(1))
    src = Mo(c, c.r(2))
    amount = _bound(c.r(3), -(1 << 31), (1 << 31) - 1)
    skip = b_or(b_not(tg.fl('shootable')), le(tg.health, 0), b_not(tg.used))
    with c.when(skip):
        c.ret(0)
    with c.when(b_not(skip)):
        with c.when(tg.fl('charging')):
            tg.set('momx', 0)
            tg.set('momy', 0)
            tg.set('momz', 0)
        isp = ge(tg.player, 0)
        amount = sel(b_and(isp, eq(c.g('skill'), 0)), shr(amount, 1), amount)
        # push
        srcp = ge(src.player, 0)
        saw = b_and(ge(c.r(2), 0), srcp, eq(pl(c, 'ready'), 7))
        push = b_and(ge(c.r(1), 0), b_not(tg.fl('no clipping')), b_not(saw))
        with c.when(push):
            ang = geom.point_to_angle(inf.x, inf.y, tg.x, tg.y)
            mass = ttab(defs.TT_MASS, tg.type)
            thrust = tdiv(wrap32(amount * (8192 * 100)), _bound(mass, 1, None), 32)
            fallf = b_and(lt(amount, 40), gt(amount, tg.health), gt(wrap32(tg.z - inf.z), 64 * FU))
            with c.when(fallf):
                r = lowbits(rnd(c), 1)
            flip = b_and(fallf, r)
            ang = sel(flip, wrapu32(ang + ANG180), ang)
            thrust = sel(flip, wrap32(thrust * 4), thrust)
            i = geom.fine_idx(ang)
            tg.set('momx', wrap32(tg.momx + fixmul(thrust, geom.finecosine(i))))
            tg.set('momy', wrap32(tg.momy + fixmul(thrust, geom.finesine(i))))
        # player's part
        # player's part. (Values computed here are selected with isp explicitly: a `when` masks only
        # the writes to the state, not the values of Python variables.)
        sp11 = eq(c.ag('sec_special', tg.sector), 11)
        pamount = sel(b_and(sp11, ge(amount, tg.health)), tg.health - 1, amount)
        god = b_or(lowbits(shr(pl(c, 'cheats'), 1), 1), ne(pl(c, 'power0'), 0))
        ended = b_and(isp, lt(pamount, 1000), god)
        with c.when(ended):
            c.ret(0)
        at = pl(c, 'armortype')
        hasarmor = ne(at, 0)
        saved = sel(eq(at, 1), tdiv(pamount, 3, 32), shr(pamount, 1))
        armor = pl(c, 'armor')
        small = le(armor, saved)
        saved = sel(small, armor, saved)
        pamount = sel(hasarmor, pamount - saved, pamount)
        with c.when(b_and(isp, b_not(ended))):
            with c.when(hasarmor):
                with c.when(small):
                    setpl(c, 'armortype', 0)
                setpl(c, 'armor', armor - saved)
            h = pl(c, 'health') - pamount
            setpl(c, 'health', vmax(h, 0))
            setpl(c, 'attacker', c.r(2))
            setpl(c, 'damagecount', vmin(pl(c, 'damagecount') + pamount, 100))
        amount = sel(isp, pamount, amount)
        with c.when(b_not(ended)):
            c.setr(3, amount)
            hl = tg.health - amount
            tg.set('health', hl)
            dead = le(hl, 0)
            with c.when(dead):
                c.call('KILL', [c.r(0), c.r(2)], 'DAMAGE_RET')
            with c.when(b_not(dead)):
                r = rnd(c)
                pain = b_and(lt(r, ttab(defs.TT_PAIN, tg.type)), b_not(tg.fl('charging')))
                with c.when(pain):
                    tg.setfl('just hurt', 1)
                    call_setstate(c, c.r(0), ttab(defs.TT_PAINST, tg.type), 'DAMAGE_2')
                with c.when(b_not(pain)):
                    damage_revenge(c)


def damage_revenge(c):
    tg = Mo(c, c.r(0))
    src = Mo(c, c.r(2))
    tg.set('reaction', 0)
    cond = b_and(b_or(eq(tg.threshold, 0), eq(tg.type, VILE)), ge(c.r(2), 0), ne(c.r(2), c.r(0)),
                 ne(src.type, VILE))
    with c.when(cond):
        tg.set('target', c.r(2))
        tg.set('threshold', 100)
        see = ttab(defs.TT_SEE, tg.type)
        go = b_and(eq(tg.state, ttab(defs.TT_SPAWN, tg.type)), ne(see, 0))
        with c.when(go):
            call_setstate(c, c.r(0), see, 'DAMAGE_RET')
        with c.when(b_not(go)):
            c.ret(0)
    with c.when(b_not(cond)):
        c.ret(0)


@phase('DAMAGE_2')
def ph_damage2(c):
    damage_revenge(c)


@phase('DAMAGE_RET')
def ph_damage_ret(c):
    c.ret(0)


# ================================================================== death (§7)
DROPS = {T('zombieman'): T('clip'), T('SS soldier'): T('clip'), T('shotgun guy'): T('shotgun pickup'),
         T('chaingunner'): T('chaingun pickup')}


@phase('KILL')
def ph_kill(c):
    tg = Mo(c, c.r(0))
    src = Mo(c, c.r(1))
    f = tg.flags
    for nm in ('shootable', 'floats', 'charging'):
        f = setflag(f, nm, 0)
    f = sel(ne(tg.type, SKULL), setflag(f, 'no gravity', 0), f)
    f = setflag(setflag(f, 'corpse', 1), 'crosses ledges', 1)
    tg.set('height', shr(tg.height, 2))
    ck = flag(f, 'counts as kill')
    srcp = b_and(ge(c.r(1), 0), ge(src.player, 0))
    with c.when(b_or(b_and(srcp, ck), b_and(b_not(srcp), ck, c.g('nonetgame')))):
        setpl(c, 'kills', pl(c, 'kills') + 1)
    isp = ge(tg.player, 0)
    f = sel(isp, setflag(f, 'solid', 0), f)
    tg.set('flags', f)
    with c.when(isp):
        setpl(c, 'state', 1)
    gib = b_and(lt(tg.health, -ttab(defs.TT_HEALTH, tg.type)), ne(ttab(defs.TT_XDEATH, tg.type), 0))
    st = sel(gib, ttab(defs.TT_XDEATH, tg.type), ttab(defs.TT_DEATH, tg.type))
    with c.when(isp):
        # the weapon goes down; its first step happens after the death state (same tic, no draws involved)
        c.s('pending_drop', 1)
    call_setstate(c, c.r(0), st, 'KILL_2')


@phase('KILL_2')
def ph_kill2(c):
    tg = Mo(c, c.r(0))
    t = tg.tics - lowbits(rnd(c), 2)
    tg.set('tics', vmax(t, 1))
    item = V.const(0)
    has = V.const(0)
    for k, v in DROPS.items():
        e = eq(tg.type, k)
        item = item + e * v
        has = has + e
    has = _bound(has, 0, 1)
    with c.when(has):
        request_spawn(c, item, tg.x, tg.y, 0, ZFLOOR)
        c.goto('KILL_3')
    with c.when(b_not(has)):
        kill_tail(c)


def kill_tail(c):
    dp = c.g('pending_drop')
    with c.when(dp):
        c.s('pending_drop', 0)
        c.call('PSP_SET', [0, lookup(WP_DOWN, pl(c, 'ready'), split=0)], 'KILL_RET')
    with c.when(b_not(dp)):
        c.ret(0)


@phase('KILL_3')
def ph_kill3(c):
    m = Mo(c, c.g('spawned'))
    m.setfl('dropped', 1)
    kill_tail(c)


@phase('KILL_RET')
def ph_kill_ret(c):
    c.ret(0)


WP_DOWN = np.array([w['lower state']['state'] for w in defs.WEAPONS], np.int64)
WP_UP = np.array([w['raise state']['state'] for w in defs.WEAPONS], np.int64)
WP_READY = np.array([w['ready state']['state'] for w in defs.WEAPONS], np.int64)
WP_FIRE = np.array([w['fire state']['state'] for w in defs.WEAPONS], np.int64)
WP_FLASH = np.array([w['flash state']['state'] for w in defs.WEAPONS], np.int64)
WP_AMMO = np.array([w['ammo number'] for w in defs.WEAPONS], np.int64)

# ================================================================== items (§4, §5)
IT = {}
for t in defs.THINGS:
    if t['flags'] & 1:
        IT[t['label']] = t['type']
AMMO_LOAD = [10, 4, 20, 1]


def give_ammo(c, ammo, num, dropped_half=None):
    """P_GiveAmmo for a constant ammo type; num loads (may be V). Returns success."""
    a = 'ammo%d' % ammo
    mx = pl(c, 'maxammo%d' % ammo)
    have = pl(c, a)
    refused = eq(have, mx)
    n = cv(num) * AMMO_LOAD[ammo] if dropped_half is None else dropped_half
    sk = c.g('skill')
    n = sel(b_or(eq(sk, 0), eq(sk, 4)), n * 2, n)
    with c.when(b_not(refused)):
        setpl(c, a, vmin(have + n, mx))
        none = eq(have, 0)
        ready = pl(c, 'ready')
        nxt = V.const(-1)
        if ammo == 0:
            nxt = sel(eq(ready, 0), sel(pl(c, 'own3'), 3, 1), -1)
        elif ammo == 1:
            nxt = sel(b_and(b_or(eq(ready, 0), eq(ready, 1)), pl(c, 'own2')), 2, -1)
        elif ammo == 2:
            nxt = sel(b_and(b_or(eq(ready, 0), eq(ready, 1)), pl(c, 'own5')), 5, -1)
        else:
            nxt = sel(b_and(eq(ready, 0), pl(c, 'own4')), 4, -1)
        with c.when(b_and(none, ge(nxt, 0))):
            setpl(c, 'pending', nxt)
    return b_not(refused)


def give_weapon(c, w, dropped):
    am = WP_AMMO[w]
    gave = V.const(0)
    if am < 4:
        gave = give_ammo(c, am, sel(dropped, 1, 2))
    new = b_not(pl(c, 'own%d' % w))
    with c.when(new):
        setpl(c, 'own%d' % w, 1)
        setpl(c, 'pending', w)
    return b_or(gave, new)


def give_health(c, n):
    h = pl(c, 'health')
    ok = lt(h, 100)
    with c.when(ok):
        h2 = vmin(h + n, 100)
        setpl(c, 'health', h2)
        Mo(c, pl(c, 'mo')).set('health', h2)
    return ok


def give_armor(c, cls):
    ok = lt(pl(c, 'armor'), cls * 100)
    with c.when(ok):
        setpl(c, 'armortype', cls)
        setpl(c, 'armor', cls * 100)
    return ok


def give_power(c, pw):
    dur = {0: 1050, 1: 2100, 3: 2100, 4: 0, 5: 4200}
    if pw == 4:
        ok = eq(pl(c, 'power4'), 0)
        with c.when(ok):
            setpl(c, 'power4', 1)
        return ok
    if pw == 2:
        give_health(c, 100)
        setpl(c, 'power2', 1)
        return V.const(1)
    setpl(c, 'power%d' % pw, dur[pw])
    if pw == 1:
        Mo(c, pl(c, 'mo')).setfl('shadowed', 1)
    return V.const(1)


@phase('TOUCH')
def ph_touch(c):
    it = Mo(c, c.r(0))
    to = Mo(c, c.r(1))
    delta = it.z - to.z
    skip = b_or(gt(delta, to.height), lt(delta, -8 * FU), le(to.health, 0))
    with c.when(skip):
        c.ret(0)
    with c.when(b_not(skip)):
        ty = it.type
        dropped = it.fl('dropped')
        ok = V.const(0)
        snd = V.const(defs.snd('itemup'))

        def case(label, fn, sound_name='itemup'):
            nonlocal ok, snd
            e = eq(ty, IT[label])
            with c.when(e):
                r = fn()
                ok = ok + mul(e, cv(r))
            if sound_name != 'itemup':
                snd = sel(e, defs.snd(sound_name), snd)

        case('green armor', lambda: give_armor(c, 1))
        case('blue armor', lambda: give_armor(c, 2))

        def hbonus():
            h = vmin(pl(c, 'health') + 1, 200)
            setpl(c, 'health', h)
            Mo(c, pl(c, 'mo')).set('health', h)
            return 1
        case('health bonus', hbonus)

        def abonus():
            setpl(c, 'armor', vmin(pl(c, 'armor') + 1, 200))
            with c.when(eq(pl(c, 'armortype'), 0)):
                setpl(c, 'armortype', 1)
            return 1
        case('armor bonus', abonus)

        def soul():
            h = vmin(pl(c, 'health') + 100, 200)
            setpl(c, 'health', h)
            Mo(c, pl(c, 'mo')).set('health', h)
            return 1
        case('soulsphere', soul, 'getpow')

        def mega():
            setpl(c, 'health', 200)
            Mo(c, pl(c, 'mo')).set('health', 200)
            give_armor(c, 2)
            return 1
        case('megasphere', mega, 'getpow')
        for i, k in enumerate(['blue keycard', 'yellow keycard', 'red keycard', 'blue skull key',
                               'yellow skull key', 'red skull key']):
            def key(i=i):
                with c.when(b_not(pl(c, 'card%d' % i))):
                    setpl(c, 'bonuscount', 6 - 6)  # set to 6 below (net +6 = set)
                    setpl(c, 'card%d' % i, 1)
                return 1
            case(k, key)
        case('stimpack', lambda: give_health(c, 10))
        case('medikit', lambda: give_health(c, 25))
        case('invulnerability', lambda: give_power(c, 0), 'getpow')

        def berserk():
            give_power(c, 2)
            with c.when(ne(pl(c, 'ready'), 0)):
                setpl(c, 'pending', 0)
            return 1
        case('berserk pack', berserk, 'getpow')
        case('partial invisibility', lambda: give_power(c, 1), 'getpow')
        case('radiation suit', lambda: give_power(c, 3), 'getpow')
        case('computer map', lambda: give_power(c, 4), 'getpow')
        case('light visor', lambda: give_power(c, 5), 'getpow')
        case('clip', lambda: give_ammo(c, 0, 1, sel(dropped, 5, 10)))
        case('box of bullets', lambda: give_ammo(c, 0, 5))
        case('rocket pickup', lambda: give_ammo(c, 3, 1))
        case('box of rockets', lambda: give_ammo(c, 3, 5))
        case('energy cell', lambda: give_ammo(c, 2, 1))
        case('cell pack', lambda: give_ammo(c, 2, 5))
        case('shells', lambda: give_ammo(c, 1, 1))
        case('box of shells', lambda: give_ammo(c, 1, 5))

        def backpack():
            with c.when(b_not(pl(c, 'backpack'))):
                for i in range(4):
                    setpl(c, 'maxammo%d' % i, pl(c, 'maxammo%d' % i) * 2)
                setpl(c, 'backpack', 1)
            for i in (0, 1, 2, 3):
                give_ammo(c, i, 1)
            return 1
        case('backpack', backpack)
        for lab, w, dr in [('BFG pickup', 6, False), ('chaingun pickup', 3, True), ('chainsaw pickup', 7, False),
                           ('rocket launcher pickup', 4, False), ('plasma rifle pickup', 5, False),
                           ('shotgun pickup', 2, True), ('super shotgun pickup', 8, True)]:
            case(lab, lambda w=w, dr=dr: give_weapon(c, w, dropped if dr else V.const(0)), 'wpnup')
        ok = ge(ok, 1)
        with c.when(ok):
            setpl(c, 'message', ty + 1)
            with c.when(it.fl('counts as item')):
                setpl(c, 'items', pl(c, 'items') + 1)
            remove_mobj(c, c.r(0))
            setpl(c, 'bonuscount', pl(c, 'bonuscount') + 6)
            sound(c, snd, -1)
        c.ret(0)


# ================================================================== aiming and shots (chapter 05 §8, §9)
# AIM: r0 shooter, r1 angle, r2 range -> rv0 slope, linetarget global
def shot_start(c, who, angle, rng):
    s = Mo(c, who)
    x2y2 = geom.along(angle, 0)  # unused
    i = geom.fine_idx(angle)
    rw = shr(rng, 16)
    x2 = wrap32(s.x + wrap32(mul(rw, geom.finecosine(i))))
    y2 = wrap32(s.y + wrap32(mul(rw, geom.finesine(i))))
    shootz = wrap32(s.z + shr(s.height, 1) + 8 * FU)
    return x2, y2, shootz


@phase('AIM')
def ph_aim(c):
    who, ang, rng = c.r(0), c.ru(1), c.r(2)
    s = Mo(c, who)
    x2, y2, sz = shot_start(c, who, ang, rng)
    c.s('attackrange', rng)
    c.s('linetarget', -1)
    request_trace(c, s.x, s.y, x2, y2, AIM, who, sz, rng, 0)
    c.goto('AIM_2')


@phase('AIM_2')
def ph_aim2(c):
    hit = b_and(c.g('tr_found'), eq(c.g('tr_kind'), 1))
    with c.when(hit):
        c.s('linetarget', c.g('tr_id'))
    c.ret(sel(hit, c.g('tr_aimslope'), 0))


# LINEATTACK: r0 shooter, r1 angle, r2 range, r3 slope, r4 damage
@phase('LINEATTACK')
def ph_lineattack(c):
    who, ang, rng = c.r(0), c.ru(1), c.r(2)
    s = Mo(c, who)
    x2, y2, sz = shot_start(c, who, ang, rng)
    c.setr(5, sz)
    c.s('attackrange', rng)
    request_trace(c, s.x, s.y, x2, y2, SHOOT, who, sz, rng, c.r(3))
    c.goto('LA_2')


@phase('LA_2')
def ph_la2(c):
    found = c.g('tr_found')
    with c.when(b_not(found)):
        c.ret(0)
    with c.when(found):
        isthing = eq(c.g('tr_kind'), 1)
        rng = c.r(2)
        back = sel(isthing, 10 * FU, 4 * FU)
        frac = wrap32(c.g('tr_frac') - fixdiv(back, rng))
        x = wrap32(c.g('tr_x') + fixmul(c.g('tr_dx'), frac))
        y = wrap32(c.g('tr_y') + fixmul(c.g('tr_dy'), frac))
        z = wrap32(c.r(5) + fixmul(c.r(3), fixmul(frac, rng)))
        c.setr(6, x)
        c.setr(7, y)
        c.setr(8, z)
        c.setr(9, c.g('tr_id'))
        with c.when(b_not(isthing)):
            line = c.g('tr_id')
            L = lc()
            fr = lookup(L.front, line)
            bk = lookup(L.back, line)
            sky = geom.M.skyflat
            fsky = eq(c.ag('sec_ceilpic', fr), sky)
            nopuff = b_and(fsky, b_or(gt(z, c.ag('sec_ceil', fr)),
                                      b_and(ge(bk, 0), eq(c.ag('sec_ceilpic', vmax(bk, 0)), sky))))
            with c.when(nopuff):
                c.ret(0)
            with c.when(b_not(nopuff)):
                spawn_puff(c, x, y, z)
                c.goto('LA_PUFF')
        with c.when(isthing):
            t = Mo(c, c.g('tr_id'))
            nb = t.fl('no blood')
            with c.when(nb):
                spawn_puff(c, x, y, z)
                c.goto('LA_THING_PUFF')
            with c.when(b_not(nb)):
                z2 = z + spread(c, 10)
                request_spawn(c, T('blood'), x, y, z2, ZGIVEN)
                c.goto('LA_BLOOD')


def spawn_puff(c, x, y, z):
    z2 = z + spread(c, 10)
    request_spawn(c, T('bullet puff'), x, y, z2, ZGIVEN)


def puff_setup(c):
    p = Mo(c, c.g('spawned'))
    p.set('momz', FU)
    p.set('tics', vmax(p.tics - lowbits(rnd(c), 2), 1))
    return p


@phase('LA_PUFF')
def ph_la_puff(c):
    p = puff_setup(c)
    sp = eq(c.g('attackrange'), 64 * FU)
    with c.when(sp):
        call_setstate(c, c.g('spawned'), S('bullet puff 3'), 'LA_RET')
    with c.when(b_not(sp)):
        c.ret(0)


@phase('LA_THING_PUFF')
def ph_la_thing_puff(c):
    p = puff_setup(c)
    sp = eq(c.g('attackrange'), 64 * FU)
    with c.when(sp):
        call_setstate(c, c.g('spawned'), S('bullet puff 3'), 'LA_DMG')
    with c.when(b_not(sp)):
        la_dmg(c)


@phase('LA_BLOOD')
def ph_la_blood(c):
    b = Mo(c, c.g('spawned'))
    b.set('momz', 2 * FU)
    b.set('tics', vmax(b.tics - lowbits(rnd(c), 2), 1))
    d = c.r(4)
    st = sel(b_and(le(d, 12), ge(d, 9)), S('blood 2'), sel(lt(d, 9), S('blood 3'), 0))
    with c.when(ne(st, 0)):
        call_setstate(c, c.g('spawned'), st, 'LA_DMG')
    with c.when(eq(st, 0)):
        la_dmg(c)


def la_dmg(c):
    d = c.r(4)
    with c.when(ne(d, 0)):
        c.call('DAMAGE', [c.r(9), c.r(0), c.r(0), d], 'LA_RET')
    with c.when(eq(d, 0)):
        c.ret(0)


@phase('LA_DMG')
def ph_la_dmg(c):
    la_dmg(c)


@phase('LA_RET')
def ph_la_ret(c):
    c.ret(0)


# ================================================================== missiles (chapter 04 §6.2)
# MISSILE_CHECK: r0 missile  (the launch check)
@phase('MISSILE_CHECK')
def ph_missile_check(c):
    mo = Mo(c, c.r(0))
    mo.set('tics', vmax(mo.tics - lowbits(rnd(c), 2), 1))
    x = wrap32(mo.x + shr(mo.momx, 1))
    y = wrap32(mo.y + shr(mo.momy, 1))
    mo.set('x', x)
    mo.set('y', y)
    mo.set('z', wrap32(mo.z + shr(mo.momz, 1)))
    call_trymove(c, c.r(0), x, y, 'MISSILE_CHECK_2')


@phase('MISSILE_CHECK_2')
def ph_missile_check2(c):
    ok = c.rvb(0)
    with c.when(ok):
        c.ret(0)
    with c.when(b_not(ok)):
        c.call('EXPLODE', [c.r(0)], 'LA_RET')


# SPAWNMISSILE (monster): r0 source, r1 dest, r2 type
@phase('SPAWNMISSILE')
def ph_spawnmissile(c):
    s = Mo(c, c.r(0))
    request_spawn(c, c.r(2), s.x, s.y, wrap32(s.z + 32 * FU), ZGIVEN)
    c.goto('SPAWNMISSILE_2')


@phase('SPAWNMISSILE_2')
def ph_spawnmissile2(c):
    s = Mo(c, c.r(0))
    d = Mo(c, c.r(1))
    th = Mo(c, c.g('spawned'))
    c.setr(3, c.g('spawned'))
    ss = ttab(defs.TT_SEESND, th.type)
    with c.when(ne(ss, 0)):
        sound(c, ss, c.g('spawned'))
    th.set('target', c.r(0))
    an = geom.point_to_angle(s.x, s.y, d.x, d.y)
    with c.when(d.fl('shadowed')):
        an2 = wrapu32(an + spread(c, 20))
    an = sel(d.fl('shadowed'), an2, an)
    th.set('angle', an)
    speed = ttab(defs.TT_SPEED, th.type)
    i = geom.fine_idx(an)
    th.set('momx', fixmul(speed, geom.finecosine(i)))
    th.set('momy', fixmul(speed, geom.finesine(i)))
    dist = geom.approx_dist(d.x - s.x, d.y - s.y)
    sp = _bound(vmax(speed, 1), 1, None)
    fl = vmax(tdiv(dist, sp, 32), 1)
    th.set('momz', tdiv(wrap32(d.z - s.z), _bound(fl, 1, None), 32))
    c.call('MISSILE_CHECK', [c.g('spawned')], 'SPAWNMISSILE_RET')


@phase('SPAWNMISSILE_RET')
def ph_spawnmissile_ret(c):
    c.ret(c.r(3))


# PLAYERMISSILE: r0 player body, r1 type ; r2.. working
@phase('PLAYERMISSILE')
def ph_playermissile(c):
    s = Mo(c, c.r(0))
    c.setr(2, s.angle)
    c.setr(3, 0)
    c.call('AIM', [c.r(0), s.angle, 1024 * FU], 'PM_A1')


@phase('PM_A1')
def ph_pm_a1(c):
    s = Mo(c, c.r(0))
    lt_ = c.g('linetarget')
    c.setr(4, c.rv(0))
    with c.when(lt(lt_, 0)):
        an = wrapu32(s.angle + (1 << 26))
        c.setr(2, an)
        c.call('AIM', [c.r(0), an, 1024 * FU], 'PM_A2')
    with c.when(ge(lt_, 0)):
        pm_spawn(c)


@phase('PM_A2')
def ph_pm_a2(c):
    s = Mo(c, c.r(0))
    lt_ = c.g('linetarget')
    c.setr(4, c.rv(0))
    with c.when(lt(lt_, 0)):
        an = wrapu32(s.angle - (1 << 26))
        c.setr(2, an)
        c.call('AIM', [c.r(0), an, 1024 * FU], 'PM_A3')
    with c.when(ge(lt_, 0)):
        pm_spawn(c)


@phase('PM_A3')
def ph_pm_a3(c):
    s = Mo(c, c.r(0))
    lt_ = c.g('linetarget')
    c.setr(4, c.rv(0))
    with c.when(lt(lt_, 0)):
        c.setr(2, s.angle)
        c.setr(4, 0)
    pm_spawn(c)


def pm_spawn(c):
    s = Mo(c, c.r(0))
    request_spawn(c, c.r(1), s.x, s.y, wrap32(s.z + 32 * FU), ZGIVEN)
    c.goto('PM_S')


@phase('PM_S')
def ph_pm_s(c):
    th = Mo(c, c.g('spawned'))
    ss = ttab(defs.TT_SEESND, th.type)
    with c.when(ne(ss, 0)):
        sound(c, ss, c.g('spawned'))
    th.set('target', c.r(0))
    an = c.r(2)
    th.set('angle', an)
    speed = ttab(defs.TT_SPEED, th.type)
    i = geom.fine_idx(an)
    th.set('momx', fixmul(speed, geom.finecosine(i)))
    th.set('momy', fixmul(speed, geom.finesine(i)))
    th.set('momz', fixmul(speed, c.r(4)))
    c.call('MISSILE_CHECK', [c.g('spawned')], 'LA_RET')


# ================================================================== blast (§11): RADIUS r0 spot, r1 source, r2 damage
# r3 last key visited, r4 current victim
@phase('RADIUS')
def ph_radius(c):
    spot = Mo(c, c.r(0))
    m = geom.M
    n = Cfg.MAXM
    dmg = c.r(2)
    dist = dmg * FU
    yh = geom.blockcoord(wrap32(spot.y + dist), m.bm_oy)
    yl = geom.blockcoord(wrap32(spot.y - dist), m.bm_oy)
    xh = geom.blockcoord(wrap32(spot.x + dist), m.bm_ox)
    xl = geom.blockcoord(wrap32(spot.x - dist), m.bm_ox)
    g = lambda f: c.g('mo_' + f)
    bx, by = g('bx'), g('by')
    inr = b_and(g('used'), ge(g('cell'), 0), ge(bx, xl), le(bx, xh), ge(by, yl), le(by, yh))
    ty = g('type')
    ok = b_and(inr, flag(g('flags'), 'shootable'), ne(ty, T('cyberdemon')), ne(ty, T('spider mastermind')))
    dx = iabs(g('x') - bcast(spot.x, n))
    dy = iabs(g('y') - bcast(spot.y, n))
    d = shr(vmax(dx, dy) - g('radius'), 16)
    d = vmax(d, 0)
    ok = b_and(ok, lt(d, bcast(dmg, n)))
    W = xh - xl + 1
    rank = mul(_clampc(by - bcast(yl, n)), bcast(_clampc(W, 1), n)) + _clampc(bx - bcast(xl, n))   # rows outer, columns inner
    key = rank * (1 << 40) + ((1 << 40) - 1 - g('link'))
    act = b_and(ok, gt(key, bcast(c.rk(3), n)))
    k2 = sel(act, key, 1 << 55)
    kmin = reduce_min(k2)
    found = lt(kmin, 1 << 55)
    oh = b_and(act, eq(k2, bcast(kmin, n)))
    j = vsum(mul(oh, V.const(np.arange(n))))
    dj = vsum(mul(oh, d))
    with c.when(b_not(found)):
        c.ret(0)
    with c.when(found):
        c.setr(3, kmin)
        c.setr(4, j)
        c.setr(5, dmg - dj)
        c.request('sight', t1=j, t2=c.r(0))
        c.goto('RADIUS_2')


@phase('RADIUS_2')
def ph_radius2(c):
    seen = c.g('sight_result')
    with c.when(seen):
        c.call('DAMAGE', [c.r(4), c.r(0), c.r(1), c.r(5)], 'RADIUS')
    with c.when(b_not(seen)):
        c.goto('RADIUS')


# ================================================================== noise (chapter 06 §1): NOISE r0 emitter
# The sector values (1: no blocking line behind, 2: one, 3: not reached) are found by relaxation, NOISE_K rounds per
# application; the phase repeats until a round changes nothing. Each round: a sector gets value v if any open
# two-sided line brings v from the sector on its other side.
NOISE_K = 8


def noise_rounds(c, s1, s2):
    m = geom.M
    L = lc()
    ns = m.nsec
    idx = np.array([i for i in range(L.n) if L.twosided[i] and L.back[i] >= 0], np.int64)
    fr, bk = L.front[idx], L.back[idx]
    otop, obot = line_openings(c, L)[:2]
    open_ = gt(gather_static(otop, idx) - gather_static(obot, idx), 0)
    blk = ((L.flags[idx] & 64) != 0).astype(np.int64)
    oa = mul(open_, V.const(1 - blk))
    ob = mul(open_, V.const(blk))
    n = len(idx)
    rows = np.concatenate([bk, fr])
    cols = np.arange(2 * n)
    prev = None
    for it in range(NOISE_K):
        f1, b1 = gather_static(s1, fr), gather_static(s1, bk)
        f2, b2 = gather_static(s2, fr), gather_static(s2, bk)
        c1 = concat([mul(oa, f1), mul(oa, b1)])                    # into back, into front
        c2 = concat([mul(oa, f2) + mul(ob, f1), mul(oa, b2) + mul(ob, b1)])
        S1 = matvec(rows, cols, np.ones(2 * n), c1, ns)
        S2 = matvec(rows, cols, np.ones(2 * n), c2, ns)
        prev = (s1, s2)
        s1 = step(S1 + s1 - 1)
        s2 = step(S2 + s2 + s1 - 1)
    changed = any_(b_or(ne(s1, prev[0]), ne(s2, prev[1])))
    return s1, s2, changed


def noise_finish(c, s1, s2, changed):
    ns = geom.M.nsec
    with c.when(changed):
        c.s('sec_noise', 3 - s1 - s2)
        c.goto('NOISE_IT')
    with c.when(b_not(changed)):
        reached = s2
        c.vset('sec_sndtarget', reached, bcast(c.r(0), ns))
        c.vset('sec_sndtrav', reached, 2 - s1)
        c.ret(0)


@phase('NOISE')
def ph_noise(c):
    ns = geom.M.nsec
    src = Mo(c, c.r(0))
    s1 = c.oh(src.sector, ns)
    # the rounds are done by NOISE_IT (stored as 3 - s1 - s2: 1 = reached with full volume)
    c.s('sec_noise', 3 - 2 * s1)
    c.goto('NOISE_IT')


@phase('NOISE_IT')
def ph_noise_it(c):
    v = c.g('sec_noise')
    noise_finish(c, *noise_rounds(c, eq(v, 1), le(v, 2)))


from .move import line_openings  # noqa: E402


# ================================================================== sliding (chapter 05 §6): SLIDE r0 mo
# r1 hitcount, r2 best frac, r3 best line, r4 trace index, r5..r8 leading/trailing coords
@phase('SLIDE')
def ph_slide(c):
    c.setr(1, 0)
    slide_try(c)


def slide_try(c):
    hc = c.r(1) + 1
    c.setr(1, hc)
    stair = eq(hc, 3)
    with c.when(stair):
        stairstep(c)
    with c.when(b_not(stair)):
        c.setr(2, FU + 1)
        c.setr(3, -1)
        slide_trace(c, 0)


def slide_corners(c):
    mo = Mo(c, c.r(0))
    r = mo.radius
    mx, my = mo.momx, mo.momy
    lx = sel(gt(mx, 0), mo.x + r, mo.x - r)
    tx = sel(gt(mx, 0), mo.x - r, mo.x + r)
    ly = sel(gt(my, 0), mo.y + r, mo.y - r)
    ty = sel(gt(my, 0), mo.y - r, mo.y + r)
    return wrap32(lx), wrap32(ly), wrap32(tx), wrap32(ty), mx, my


def slide_trace(c, k):
    lx, ly, tx, ty, mx, my = slide_corners(c)
    sx = [lx, tx, lx][k]
    sy = [ly, ly, ty][k]
    request_trace(c, sx, sy, wrap32(sx + mx), wrap32(sy + my), SLIDE, c.r(0))
    c.goto('SLIDE_T%d' % (k + 1))


def slide_collect(c):
    f = c.g('tr_found')
    fr = c.g('tr_frac')
    better = b_and(f, lt(fr, c.r(2)))
    with c.when(better):
        c.setr(2, fr)
        c.setr(3, c.g('tr_id'))


@phase('SLIDE_T1')
def ph_slide_t1(c):
    slide_collect(c)
    slide_trace(c, 1)


@phase('SLIDE_T2')
def ph_slide_t2(c):
    slide_collect(c)
    slide_trace(c, 2)


@phase('SLIDE_T3')
def ph_slide_t3(c):
    slide_collect(c)
    mo = Mo(c, c.r(0))
    best = dsl.fresh(c.r(2), 0, FU + 1)
    none = eq(best, FU + 1)
    with c.when(none):
        stairstep(c)
    with c.when(b_not(none)):
        bf = best - 0x800
        mv = gt(bf, 0)
        with c.when(mv):
            nx = wrap32(mo.x + fixmul(mo.momx, bf))
            ny = wrap32(mo.y + fixmul(mo.momy, bf))
            call_trymove(c, c.r(0), nx, ny, 'SLIDE_M1')
        with c.when(b_not(mv)):
            slide_rest(c)


@phase('SLIDE_M1')
def ph_slide_m1(c):
    ok = c.rvb(0)
    with c.when(b_not(ok)):
        stairstep(c)
    with c.when(ok):
        slide_rest(c)


def slide_rest(c):
    mo = Mo(c, c.r(0))
    bf = FU - dsl.fresh(c.r(2), 0, FU + 1)    # 65536 minus the original fraction (05 §6 step 4)
    bf = vmin(bf, FU)
    end = le(bf, 0)
    with c.when(end):
        c.ret(0)
    with c.when(b_not(end)):
        tmx = fixmul(mo.momx, bf)
        tmy = fixmul(mo.momy, bf)
        line = c.r(3)
        L = lc()
        sl = lookup(L.slope, line)
        ldx, ldy = lookup(L.dx, line), lookup(L.dy, line)
        lx1, ly1 = lookup(L.x1, line), lookup(L.y1, line)
        hor = eq(sl, 0)
        ver = eq(sl, 1)
        side = geom.side_11(mo.x, mo.y, lx1, ly1, ldx, ldy)
        lang = geom.point_to_angle_d(ldx, ldy)
        lang = sel(eq(side, 1), wrapu32(lang + ANG180), lang)
        mang = geom.point_to_angle_d(tmx, tmy)
        da = wrapu32(mang - lang)
        da = sel(gt(da, ANG180), wrapu32(da + ANG180), da)
        movelen = geom.approx_dist(tmx, tmy)
        nl = fixmul(movelen, geom.finecosine(geom.fine_idx(da)))
        li = geom.fine_idx(lang)
        dx2 = fixmul(nl, geom.finecosine(li))
        dy2 = fixmul(nl, geom.finesine(li))
        nmx = sel(hor, tmx, sel(ver, 0, dx2))
        nmy = sel(hor, 0, sel(ver, tmy, dy2))
        mo.set('momx', nmx)
        mo.set('momy', nmy)
        call_trymove(c, c.r(0), wrap32(mo.x + nmx), wrap32(mo.y + nmy), 'SLIDE_M2')


@phase('SLIDE_M2')
def ph_slide_m2(c):
    ok = c.rvb(0)
    with c.when(ok):
        c.ret(0)
    with c.when(b_not(ok)):
        slide_try(c)


def stairstep(c):
    mo = Mo(c, c.r(0))
    call_trymove(c, c.r(0), mo.x, wrap32(mo.y + mo.momy), 'SLIDE_S1')


@phase('SLIDE_S1')
def ph_slide_s1(c):
    mo = Mo(c, c.r(0))
    ok = c.rvb(0)
    with c.when(ok):
        c.ret(0)
    with c.when(b_not(ok)):
        call_trymove(c, c.r(0), wrap32(mo.x + mo.momx), mo.y, 'LA_RET')
