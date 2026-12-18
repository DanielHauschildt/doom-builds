"""Monsters of chapter 06 that MAP03 doesn't have: revenant (§6.4), mancubus (§6.5), arch-vile (§6.6),
lost soul (§6.7), pain elemental (§6.8), and the BFG rays of chapter 07 §3.7.
Registers: r0 is always the object whose state runs the action."""
import numpy as np
from net import dsl
from net.dsl import (V, sel, shr, eq, ne, ge, gt, lt, le, b_and, b_or, b_not, mul, wrap32, wrapu32, lowbits,
                     fixmul, lookup, bcast, vsum, reduce_min, iabs, tdiv, _bound, vmax)
from net.machine import phase
from . import defs, geom
from .defs import FU, T, S, Cfg, ANG90, ANG180, ANG270
from .core import (Mo, flag, sound, rnd, call_setstate, inline_action, routine_action, ttab, request_spawn,
                   ZGIVEN, link_fields)
from .combat import spawn_puff, puff_setup
from .trace import request_sight
from .move import call_trymove, _clampc, MAXRADIUS
from .monsters import face, XSPEED, YSPEED, a_fall

ANG = lambda a: a & 0xFFFFFFFF


def face_to(c, mo, other):
    """§6.1 facing, toward `other` instead of the target"""
    mo.setfl('ambush', 0)
    tg = Mo(c, other)
    an = geom.point_to_angle(mo.x, mo.y, tg.x, tg.y)
    sh = tg.fl('shadowed')
    with c.when(sh):
        from .combat import spread
        sp = spread(c, 21)
    mo.set('angle', sel(sh, wrapu32(an + sp), an))


def set_momentum(mo, angle, speed):
    i = geom.fine_idx(angle)
    mo.set('momx', fixmul(speed, geom.finecosine(i)))
    mo.set('momy', fixmul(speed, geom.finesine(i)))


def set_position(c, slot, x, y):
    """move an object and update its map links (sector, cell); floor and ceiling stay"""
    mo = Mo(c, slot)
    mo.set('x', x)
    mo.set('y', y)
    sec, _ = geom.point_sector(x, y)
    link_fields(c, slot, x, y, mo.flags, sec)


# ------------------------------------------------------------------ §6.4 revenant
@phase('REV_LAUNCH')
def ph_rev_launch(c):
    mo = Mo(c, c.r(0))
    has = ge(mo.target, 0)
    with c.when(b_not(has)):
        c.ret(0)
    with c.when(has):
        face(c, mo)
        mo.set('z', wrap32(mo.z + 16 * FU))       # launched as if standing 16 units higher
        c.call('SPAWNMISSILE', [c.r(0), mo.target, T('revenant missile')], 'REV_LAUNCH_2')


@phase('REV_LAUNCH_2')
def ph_rev_launch2(c):
    mo = Mo(c, c.r(0))
    mo.set('z', wrap32(mo.z - 16 * FU))
    m = Mo(c, c.rv(0))
    m.set('x', wrap32(m.x + m.momx))               # without updating its map links
    m.set('y', wrap32(m.y + m.momy))
    m.set('tracer', mo.target)
    c.ret(0)


routine_action('revenant launch', 'REV_LAUNCH')


@phase('TRACER')
def ph_tracer(c):
    mo = Mo(c, c.r(0))
    go = eq(lowbits(c.g('gametic'), 2), 0)
    with c.when(b_not(go)):
        c.ret(0)
    with c.when(go):
        spawn_puff(c, mo.x, mo.y, mo.z)
        c.goto('TRACER_2')


@phase('TRACER_2')
def ph_tracer2(c):
    puff_setup(c)
    sp = eq(c.g('attackrange'), 64 * FU)
    with c.when(sp):
        call_setstate(c, c.g('spawned'), S('bullet puff 3'), 'TRACER_3')
    with c.when(b_not(sp)):
        c.goto('TRACER_3')


@phase('TRACER_3')
def ph_tracer3(c):
    mo = Mo(c, c.r(0))
    request_spawn(c, T('smoke'), wrap32(mo.x - mo.momx), wrap32(mo.y - mo.momy), mo.z, ZGIVEN)
    c.goto('TRACER_4')


@phase('TRACER_4')
def ph_tracer4(c):
    sm = Mo(c, c.g('spawned'))
    sm.set('momz', FU)
    sm.set('tics', vmax(sm.tics - lowbits(rnd(c), 2), 1))
    mo = Mo(c, c.r(0))
    d = mo.tracer
    dm = Mo(c, d)
    go = b_and(ge(d, 0), gt(dm.health, 0))
    with c.when(go):
        exact = geom.point_to_angle(mo.x, mo.y, dm.x, dm.y)
        diff = wrapu32(exact - mo.angle)
        cw = gt(diff, 0x80000000)
        a_cw = wrapu32(mo.angle - 0x0C000000)
        a_ccw = wrapu32(mo.angle + 0x0C000000)
        past_cw = lt(wrapu32(exact - a_cw), 0x80000000)
        past_ccw = gt(wrapu32(exact - a_ccw), 0x80000000)
        na = sel(cw, sel(past_cw, exact, a_cw), sel(past_ccw, exact, a_ccw))
        na = sel(eq(diff, 0), mo.angle, na)
        mo.set('angle', na)
        speed = ttab(defs.TT_SPEED, mo.type)
        set_momentum(mo, na, speed)
        dist = geom.approx_dist(wrap32(dm.x - mo.x), wrap32(dm.y - mo.y))
        fl = vmax(tdiv(dist, _bound(vmax(speed, 1), 1, None), 32), 1)
        slope = tdiv(wrap32(dm.z + 40 * FU - mo.z), _bound(fl, 1, None), 32)
        mo.set('momz', sel(lt(slope, mo.momz), mo.momz - FU // 8, mo.momz + FU // 8))
    c.ret(0)


routine_action('homing', 'TRACER')


# ------------------------------------------------------------------ §6.5 mancubus
@inline_action('mancubus ready')
def a_fatraise(c, mo):
    face(c, mo)
    sound(c, defs.snd('manatk'), mo.slot)


SWING = 0x08000000
VOLLEYS = [(SWING, None, SWING), (-SWING, None, -2 * SWING), (0, -SWING // 2, SWING // 2)]


def turn_shot(c, slot, turn):
    m = Mo(c, slot)
    na = wrapu32(m.angle + turn)
    m.set('angle', na)
    set_momentum(m, na, ttab(defs.TT_SPEED, m.type))


def _volley(k):
    own, t1, t2 = VOLLEYS[k]

    def f(c):
        mo = Mo(c, c.r(0))
        face(c, mo)
        if own:
            mo.set('angle', wrapu32(mo.angle + own))
        c.setr(1, k)
        c.call('SPAWNMISSILE', [c.r(0), mo.target, T('mancubus shot')], 'FAT_2')
    return f


for _k in range(3):
    phase('FAT_K%d' % _k)(_volley(_k))
    routine_action('mancubus volley %d' % (_k + 1), 'FAT_K%d' % _k)


@phase('FAT_2')
def ph_fat2(c):
    k = c.r(1)
    with c.when(eq(k, 2)):
        turn_shot(c, c.rv(0), VOLLEYS[2][1])
    mo = Mo(c, c.r(0))
    c.call('SPAWNMISSILE', [c.r(0), mo.target, T('mancubus shot')], 'FAT_3')


@phase('FAT_3')
def ph_fat3(c):
    k = c.r(1)
    turn = sel(eq(k, 0), VOLLEYS[0][2], sel(eq(k, 1), VOLLEYS[1][2], VOLLEYS[2][2]))
    turn_shot(c, c.rv(0), turn)
    c.ret(0)


# ------------------------------------------------------------------ §6.7 lost soul
SKULLSPEED = 20 * FU


def skull_attack(c, mo):
    """§6.7 (nothing without a target)"""
    t = mo.target
    with c.when(ge(t, 0)):
        tg = Mo(c, t)
        mo.setfl('charging', 1)
        s = ttab(defs.TT_ATKSND, mo.type)
        with c.when(ne(s, 0)):
            sound(c, s, mo.slot)
        face(c, mo)
        set_momentum(mo, mo.angle, SKULLSPEED)
        dist = geom.approx_dist(wrap32(tg.x - mo.x), wrap32(tg.y - mo.y))
        fl = _bound(vmax(tdiv(dist, SKULLSPEED, 32), 1), 1, None)
        mo.set('momz', tdiv(wrap32(tg.z + shr(tg.height, 1) - mo.z), fl, 32))


@inline_action('lost soul charge')
def a_skullattack(c, mo):
    skull_attack(c, mo)


# ------------------------------------------------------------------ §6.8 pain elemental
# PE_SHOOT: r0 pain elemental, r1 angle ; r2 the new lost soul
@phase('PE_SHOOT')
def ph_pe_shoot(c):
    mo = Mo(c, c.r(0))
    souls = vsum(b_and(c.g('mo_used'), eq(c.g('mo_type'), T('lost soul'))))
    many = gt(souls, 20)
    with c.when(many):
        c.ret(0)
    with c.when(b_not(many)):
        prestep = 4 * FU + shr(3 * (ttab(defs.TT_RADIUS, mo.type) + defs.TT_RADIUS[T('lost soul')]), 1)
        i = geom.fine_idx(c.r(1))
        x = wrap32(mo.x + fixmul(prestep, geom.finecosine(i)))
        y = wrap32(mo.y + fixmul(prestep, geom.finesine(i)))
        request_spawn(c, T('lost soul'), x, y, wrap32(mo.z + 8 * FU), ZGIVEN)
        c.goto('PE_SHOOT_2')


@phase('PE_SHOOT_2')
def ph_pe_shoot2(c):
    s = c.g('spawned')
    c.setr(2, s)
    sm = Mo(c, s)
    call_trymove(c, s, sm.x, sm.y, 'PE_SHOOT_3')


@phase('PE_SHOOT_3')
def ph_pe_shoot3(c):
    ok = c.rvb(0)
    s = Mo(c, c.r(2))
    with c.when(b_not(ok)):
        c.tailcall('DAMAGE', [c.r(2), c.r(0), c.r(0), 10000])
    with c.when(ok):
        s.set('target', Mo(c, c.r(0)).target)
        skull_attack(c, s)
        c.ret(0)


@phase('PE_ATTACK')
def ph_pe_attack(c):
    mo = Mo(c, c.r(0))
    has = ge(mo.target, 0)
    with c.when(b_not(has)):
        c.ret(0)
    with c.when(has):
        face(c, mo)
        c.tailcall('PE_SHOOT', [c.r(0), mo.angle])


routine_action('pain elemental attack', 'PE_ATTACK')


@phase('PE_DIE')
def ph_pe_die(c):
    mo = Mo(c, c.r(0))
    a_fall(c, mo)
    c.call('PE_SHOOT', [c.r(0), wrapu32(mo.angle + ANG90)], 'PE_DIE_2')


@phase('PE_DIE_2')
def ph_pe_die2(c):
    mo = Mo(c, c.r(0))
    c.call('PE_SHOOT', [c.r(0), wrapu32(mo.angle + ANG180)], 'PE_DIE_3')


@phase('PE_DIE_3')
def ph_pe_die3(c):
    mo = Mo(c, c.r(0))
    c.tailcall('PE_SHOOT', [c.r(0), wrapu32(mo.angle + ANG270)])


routine_action('pain elemental death', 'PE_DIE')


# ------------------------------------------------------------------ §6.6 arch-vile
VILE_RADIUS = 20 * FU


@inline_action('arch-vile start')
def a_vilestart(c, mo):
    sound(c, defs.snd('vilatk'), mo.slot)


# VCHASE: r1, r2 the place one step ahead, r3 key of the last corpse looked at, r4 that corpse
@phase('VCHASE')
def ph_vchase(c):
    mo = Mo(c, c.r(0))
    md = mo.movedir
    nodir = eq(md, 8)
    with c.when(nodir):
        c.tailcall('CHASE', [c.r(0)])
    with c.when(b_not(nodir)):
        sp = ttab(defs.TT_SPEED, mo.type)
        c.setr(1, wrap32(mo.x + mul(sp, lookup(np.array(XSPEED), md, split=0))))
        c.setr(2, wrap32(mo.y + mul(sp, lookup(np.array(YSPEED), md, split=0))))
        c.setr(3, -1)
        c.goto('VCHASE_NEXT')


@phase('VCHASE_NEXT')
def ph_vchase_next(c):
    m = geom.M
    n = Cfg.MAXM
    tx, ty = c.r(1), c.r(2)
    xl = geom.blockcoord(wrap32(tx - 2 * MAXRADIUS), m.bm_ox)
    xh = geom.blockcoord(wrap32(tx + 2 * MAXRADIUS), m.bm_ox)
    yl = geom.blockcoord(wrap32(ty - 2 * MAXRADIUS), m.bm_oy)
    yh = geom.blockcoord(wrap32(ty + 2 * MAXRADIUS), m.bm_oy)
    g = lambda f: c.g('mo_' + f)
    bx, by = g('bx'), g('by')
    inr = b_and(g('used'), ge(g('cell'), 0), ge(bx, bcast(xl, n)), le(bx, bcast(xh, n)), ge(by, bcast(yl, n)),
                le(by, bcast(yh, n)))
    typ = g('type')
    raisable = V.const(0)
    for t in np.nonzero(np.asarray(defs.TT_RAISE))[0]:      # the few types with a raise state
        raisable = raisable + eq(typ, int(t))
    maxd = g('radius') + VILE_RADIUS
    near = b_and(le(iabs(wrap32(g('x') - bcast(tx, n))), maxd), le(iabs(wrap32(g('y') - bcast(ty, n))), maxd))
    cand = b_and(inr, flag(g('flags'), 'corpse'), eq(g('tics'), -1), _bound(raisable, 0, 1), near)
    H = yh - yl + 1
    rank = mul(_clampc(bx - bcast(xl, n)), bcast(_clampc(H, 1), n)) + _clampc(by - bcast(yl, n))
    key = rank * (1 << 40) + ((1 << 40) - 1 - g('link'))
    BIGK = 1 << 60
    k2 = sel(b_and(cand, gt(key, bcast(c.rk(3), n))), key, BIGK)
    kmin = reduce_min(k2)
    found = lt(kmin, BIGK)
    with c.when(b_not(found)):
        c.tailcall('CHASE', [c.r(0)])
    with c.when(found):
        j = vsum(mul(eq(k2, bcast(kmin, n)), V.const(np.arange(n))))
        cj = Mo(c, j)
        cj.set('momx', 0)
        cj.set('momy', 0)
        cj.set('height', wrap32(cj.height * 4))
        c.setr(3, kmin)
        c.setr(4, j)
        call_trymove(c, j, cj.x, cj.y, 'VCHASE_FIT', mode=1)


@phase('VCHASE_FIT')
def ph_vchase_fit(c):
    j = c.r(4)
    cj = Mo(c, j)
    cj.set('height', shr(cj.height, 2))
    ok = c.rvb(0)
    with c.when(b_not(ok)):
        c.goto('VCHASE_NEXT')
    with c.when(ok):
        face_to(c, Mo(c, c.r(0)), j)
        call_setstate(c, c.r(0), S('arch-vile heal 1'), 'VCHASE_R2')


@phase('VCHASE_R2')
def ph_vchase_r2(c):
    j = c.r(4)
    sound(c, defs.snd('slop'), j)
    call_setstate(c, j, lookup(defs.TT_RAISE, Mo(c, j).type, split=0), 'VCHASE_R3')


@phase('VCHASE_R3')
def ph_vchase_r3(c):
    cj = Mo(c, c.r(4))
    cj.set('height', wrap32(cj.height * 4))
    cj.set('flags', ttab(defs.TT_FLAGS, cj.type))
    cj.set('health', ttab(defs.TT_HEALTH, cj.type))
    cj.set('target', -1)
    c.ret(0)


routine_action('arch-vile chase', 'VCHASE')


# fire placement: r5 the fire; continues after a sight check of (fire's target, fire's second target)
@phase('FIRE_PLACE')
def ph_fire_place(c):
    f = Mo(c, c.r(5))
    with c.when(c.g('sight_result')):
        d = Mo(c, f.tracer)
        i = geom.fine_idx(d.angle)
        set_position(c, c.r(5), wrap32(d.x + fixmul(24 * FU, geom.finecosine(i))),
                     wrap32(d.y + fixmul(24 * FU, geom.finesine(i))))
        f.set('z', d.z)
    c.ret(0)


def fire_follow(c, snd_name):
    mo = Mo(c, c.r(0))
    if snd_name:
        sound(c, defs.snd(snd_name), mo.slot)
    has = ge(mo.tracer, 0)
    with c.when(b_not(has)):
        c.ret(0)
    with c.when(has):
        c.setr(5, c.r(0))
        request_sight(c, mo.target, mo.tracer)
        c.goto('FIRE_PLACE')


for _lab, _snd, _nm in (('fire follows', None, 'FIRE_F'), ('fire follows with crackle', 'flame', 'FIRE_C'),
                        ('fire starts', 'flamst', 'FIRE_S')):
    phase(_nm)((lambda s: (lambda c: fire_follow(c, s)))(_snd))
    routine_action(_lab, _nm)


@phase('VMARK')
def ph_vmark(c):
    mo = Mo(c, c.r(0))
    has = ge(mo.target, 0)
    with c.when(b_not(has)):
        c.ret(0)
    with c.when(has):
        face(c, mo)
        tg = Mo(c, mo.target)
        request_spawn(c, T('arch-vile fire'), tg.x, tg.x, tg.z, ZGIVEN)   # y = target x: kept mistake
        c.goto('VMARK_2')


@phase('VMARK_2')
def ph_vmark2(c):
    mo = Mo(c, c.r(0))
    f = c.g('spawned')
    fm = Mo(c, f)
    mo.set('tracer', f)
    fm.set('target', c.r(0))
    fm.set('tracer', mo.target)
    c.setr(5, f)
    request_sight(c, c.r(0), mo.target)
    c.goto('FIRE_PLACE')


routine_action('arch-vile mark', 'VMARK')


@phase('VBLAST')
def ph_vblast(c):
    mo = Mo(c, c.r(0))
    has = ge(mo.target, 0)
    with c.when(b_not(has)):
        c.ret(0)
    with c.when(has):
        face(c, mo)
        request_sight(c, c.r(0), mo.target)
        c.goto('VBLAST_2')


@phase('VBLAST_2')
def ph_vblast2(c):
    s = c.g('sight_result')
    mo = Mo(c, c.r(0))
    with c.when(b_not(s)):
        c.ret(0)
    with c.when(s):
        sound(c, defs.snd('barexp'), c.r(0))
        c.call('DAMAGE', [mo.target, c.r(0), c.r(0), 20], 'VBLAST_3')


THROW = np.array([(1000 * FU) // max(int(mm), 1) for mm in defs.TT_MASS], np.int64)


@phase('VBLAST_3')
def ph_vblast3(c):
    mo = Mo(c, c.r(0))
    tg = Mo(c, mo.target)
    tg.set('momz', lookup(THROW, tg.type, split=0))
    f = mo.tracer
    has = ge(f, 0)
    with c.when(b_not(has)):
        c.ret(0)
    with c.when(has):
        fm = Mo(c, f)
        i = geom.fine_idx(mo.angle)
        fm.set('x', wrap32(tg.x - fixmul(24 * FU, geom.finecosine(i))))   # without updating map links
        fm.set('y', wrap32(tg.y - fixmul(24 * FU, geom.finesine(i))))
        c.tailcall('RADIUS', [f, c.r(0), 70])


routine_action('arch-vile blast', 'VBLAST')


# ------------------------------------------------------------------ chapter 07 §3.7 BFG rays (r0 the BFG shot, r1 ray)
@phase('BFG_RAYS')
def ph_bfg_rays(c):
    c.setr(1, 0)
    c.goto('BFG_AIM')


@phase('BFG_AIM')
def ph_bfg_aim(c):
    mo = Mo(c, c.r(0))
    done = ge(c.r(1), 40)
    with c.when(done):
        c.ret(0)
    with c.when(b_not(done)):
        an = wrapu32(mo.angle - ANG90 // 2 + mul(c.r(1), 0x01999999))
        c.call('AIM', [mo.target, an, 1024 * FU], 'BFG_HIT')


@phase('BFG_HIT')
def ph_bfg_hit(c):
    t = c.g('linetarget')
    found = ge(t, 0)
    with c.when(b_not(found)):
        c.setr(1, c.r(1) + 1)
        c.goto('BFG_AIM')
    with c.when(found):
        tm = Mo(c, t)
        request_spawn(c, T('BFG hit'), tm.x, tm.y, wrap32(tm.z + shr(tm.height, 2)), ZGIVEN)
        c.setr(2, t)
        c.goto('BFG_DMG')


@phase('BFG_DMG')
def ph_bfg_dmg(c):
    d = V.const(0)
    for _ in range(15):
        d = d + lowbits(rnd(c), 3) + 1
    mo = Mo(c, c.r(0))
    c.setr(1, c.r(1) + 1)
    c.call('DAMAGE', [c.r(2), mo.target, mo.target, d], 'BFG_AIM')


routine_action('BFG rays', 'BFG_RAYS')
