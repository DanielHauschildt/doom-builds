//! Chapter 07 §1–§3 — OWNER: agent B. Weapon pictures and weapon actions.
use super::mobj::*;
use super::*;
use crate::defs::*;

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const LOWERSPEED: Fixed = 6 * FRACUNIT;
pub const RAISESPEED: Fixed = 6 * FRACUNIT;
pub const BFGCELLS: i32 = 40;

#[inline]
fn body(w: &World, p: usize) -> MobjId {
    w.players[p].mo.expect("player without body")
}

pub fn body_sound(w: &mut World, p: usize, sfx: usize) {
    let b = w.players[p].mo;
    w.start_sound(b, sfx);
}

/// A weapon picture enters a state (ch07 §1.1).
pub fn set_psprite(w: &mut World, p: usize, pos: usize, state: usize) {
    let mut stnum = state;
    let mut count = 0usize;
    loop {
        if stnum == S_NONE {
            w.players[p].psprites[pos].state = None;
            break;
        }
        count += 1;
        if count > w.info.states.len() + 1 {
            crate::wad::fatal("endless chain of weapon states with duration 0");
        }
        let (tics, misc1, misc2, action) = {
            let st = &w.info.states[stnum];
            (st.tics, st.misc1, st.misc2, st.action)
        };
        {
            let psp = &mut w.players[p].psprites[pos];
            psp.state = Some(stnum);
            psp.tics = tics;
            if misc1 != 0 {
                psp.sx = misc1 << FRACBITS;
                psp.sy = misc2 << FRACBITS;
            }
        }
        if action != crate::action::Action::None {
            actions::psp_action(w, p, pos, action);
            if w.players[p].psprites[pos].state.is_none() {
                break;
            }
        }
        let cur = w.players[p].psprites[pos].state.unwrap();
        stnum = w.info.states[cur].next;
        if w.players[p].psprites[pos].tics != 0 {
            break;
        }
    }
}

/// Weapon pictures when a player enters a level / is created (ch07 §1.3).
pub fn setup_psprites(w: &mut World, player: usize) {
    for i in 0..2 {
        w.players[player].psprites[i].state = None;
    }
    w.players[player].pendingweapon = w.players[player].readyweapon;
    bring_up_weapon(w, player);
}

/// The weapon pictures take their tic (ch07 §1.2).
pub fn move_psprites(w: &mut World, player: usize) {
    for i in 0..2 {
        if let Some(s) = w.players[player].psprites[i].state {
            let psp = &mut w.players[player].psprites[i];
            if psp.tics != -1 {
                psp.tics -= 1;
                if psp.tics == 0 {
                    let next = w.info.states[s].next;
                    set_psprite(w, player, i, next);
                }
            }
        }
    }
    let pl = &mut w.players[player];
    pl.psprites[PS_FLASH].sx = pl.psprites[PS_WEAPON].sx;
    pl.psprites[PS_FLASH].sy = pl.psprites[PS_WEAPON].sy;
}

/// Bringing up a weapon (ch07 §2.1).
pub fn bring_up_weapon(w: &mut World, p: usize) {
    if w.players[p].pendingweapon == WP_NOCHANGE {
        w.players[p].pendingweapon = w.players[p].readyweapon;
    }
    let pw = w.players[p].pendingweapon;
    if pw == WP_CHAINSAW {
        body_sound(w, p, SFX_SAWUP);
    }
    let newstate = w.info.weapons[pw].upstate;
    w.players[p].pendingweapon = WP_NOCHANGE;
    w.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
    set_psprite(w, p, PS_WEAPON, newstate);
}

/// Checking the ammo (ch07 §2.5).
pub fn check_ammo(w: &mut World, p: usize) -> bool {
    let shareware = w.opts.mode == GameMode::Shareware;
    let commercial = w.commercial();
    let pl = &mut w.players[p];
    let ammo = w.info.weapons[pl.readyweapon].ammo;
    let count = if pl.readyweapon == WP_BFG {
        BFGCELLS
    } else if pl.readyweapon == WP_SUPERSHOTGUN {
        2
    } else {
        1
    };
    if ammo >= NUMAMMO || pl.ammo[ammo] >= count {
        return true;
    }
    let o = pl.weaponowned;
    let a = pl.ammo;
    pl.pendingweapon = if o[WP_PLASMA] && a[AM_CELL] > 0 && !shareware {
        WP_PLASMA
    } else if o[WP_SUPERSHOTGUN] && a[AM_SHELL] > 2 && commercial {
        WP_SUPERSHOTGUN
    } else if o[WP_CHAINGUN] && a[AM_CLIP] > 0 {
        WP_CHAINGUN
    } else if o[WP_SHOTGUN] && a[AM_SHELL] > 0 {
        WP_SHOTGUN
    } else if a[AM_CLIP] > 0 {
        WP_PISTOL
    } else if o[WP_CHAINSAW] {
        WP_CHAINSAW
    } else if o[WP_MISSILE] && a[AM_MISL] > 0 {
        WP_MISSILE
    } else if o[WP_BFG] && a[AM_CELL] > BFGCELLS && !shareware {
        WP_BFG
    } else {
        WP_FIST
    };
    let ds = w.info.weapons[pl.readyweapon].downstate;
    set_psprite(w, p, PS_WEAPON, ds);
    false
}

/// Firing (ch07 §2.4).
pub fn fire_weapon(w: &mut World, p: usize) {
    if !check_ammo(w, p) {
        return;
    }
    let b = body(w, p);
    set_mobj_state(w, b, S_PLAYER_ATTACK_1);
    let ns = w.info.weapons[w.players[p].readyweapon].atkstate;
    set_psprite(w, p, PS_WEAPON, ns);
    enemy::noise_alert(w, b, b);
}

/// The player drops the weapon at death (ch07 §7 step 3).
pub fn drop_weapon(w: &mut World, p: usize) {
    let ds = w.info.weapons[w.players[p].readyweapon].downstate;
    set_psprite(w, p, PS_WEAPON, ds);
}

/// `weapon ready` (ch07 §2.3).
pub fn a_weapon_ready(w: &mut World, p: usize, pos: usize) {
    let b = body(w, p);
    let s = w.mobjs[b].state;
    if s == S_PLAYER_ATTACK_1 || s == S_PLAYER_ATTACK_2 {
        set_mobj_state(w, b, S_PLAYER);
    }
    if w.players[p].readyweapon == WP_CHAINSAW && w.players[p].psprites[pos].state == Some(S_CHAINSAW_READY) {
        w.start_sound(Some(b), SFX_SAWIDL);
    }
    if w.players[p].pendingweapon != WP_NOCHANGE || w.players[p].health == 0 {
        let ds = w.info.weapons[w.players[p].readyweapon].downstate;
        set_psprite(w, p, PS_WEAPON, ds);
        return;
    }
    if w.players[p].cmd.buttons & BT_ATTACK != 0 {
        let rw = w.players[p].readyweapon;
        if !w.players[p].attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
            w.players[p].attackdown = true;
            fire_weapon(w, p);
            return;
        }
    } else {
        w.players[p].attackdown = false;
    }
    let angle = (128i32.wrapping_mul(w.leveltime) as usize) & FINEMASK;
    let bob = w.players[p].bob;
    let psp = &mut w.players[p].psprites[pos];
    psp.sx = FRACUNIT.wrapping_add(fixed_mul(bob, finecosine(angle)));
    let angle = angle & (FINEANGLES / 2 - 1);
    psp.sy = WEAPONTOP.wrapping_add(fixed_mul(bob, finesine(angle)));
}

/// `refire` (ch07 §2.6).
pub fn a_refire(w: &mut World, p: usize) {
    let pl = &w.players[p];
    if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
        w.players[p].refire += 1;
        fire_weapon(w, p);
    } else {
        w.players[p].refire = 0;
        check_ammo(w, p);
    }
}

/// `lower weapon` (ch07 §2.2).
pub fn a_lower(w: &mut World, p: usize, pos: usize) {
    {
        let psp = &mut w.players[p].psprites[pos];
        psp.sy = psp.sy.wrapping_add(LOWERSPEED);
        if psp.sy < WEAPONBOTTOM {
            return;
        }
    }
    if w.players[p].playerstate == PlayerState::Dead {
        w.players[p].psprites[pos].sy = WEAPONBOTTOM;
        return;
    }
    if w.players[p].health == 0 {
        set_psprite(w, p, PS_WEAPON, S_NONE);
        return;
    }
    w.players[p].readyweapon = w.players[p].pendingweapon;
    bring_up_weapon(w, p);
}

/// `raise weapon` (ch07 §2.1).
pub fn a_raise(w: &mut World, p: usize, pos: usize) {
    {
        let psp = &mut w.players[p].psprites[pos];
        psp.sy = psp.sy.wrapping_sub(RAISESPEED);
        if psp.sy > WEAPONTOP {
            return;
        }
        psp.sy = WEAPONTOP;
    }
    let ns = w.info.weapons[w.players[p].readyweapon].readystate;
    set_psprite(w, p, PS_WEAPON, ns);
}

/// `gun flash` (ch07 §2.7).
pub fn a_gun_flash(w: &mut World, p: usize) {
    let b = body(w, p);
    set_mobj_state(w, b, S_PLAYER_ATTACK_2);
    let fs = w.info.weapons[w.players[p].readyweapon].flashstate;
    set_psprite(w, p, PS_FLASH, fs);
}

/// `punch` (ch07 §3.4).
pub fn a_punch(w: &mut World, p: usize) {
    let b = body(w, p);
    let mut damage = (w.p_random() % 10 + 1) << 1;
    if w.players[p].powers[PW_STRENGTH] != 0 {
        damage *= 10;
    }
    let angle = w.mobjs[b].angle.wrapping_add(w.p_spread(18) as u32);
    let slope = map::aim_line_attack(w, b, angle, MELEERANGE);
    map::line_attack(w, b, angle, MELEERANGE, slope, damage);
    if let Some(t) = w.linetarget {
        w.start_sound(Some(b), SFX_PUNCH);
        let (tx, ty) = (w.mobjs[t].x, w.mobjs[t].y);
        let m = &mut w.mobjs[b];
        m.angle = point_to_angle2(m.x, m.y, tx, ty);
    }
}

/// `saw` (ch07 §3.5).
pub fn a_saw(w: &mut World, p: usize) {
    let b = body(w, p);
    let damage = 2 * (w.p_random() % 10 + 1);
    let angle = w.mobjs[b].angle.wrapping_add(w.p_spread(18) as u32);
    let slope = map::aim_line_attack(w, b, angle, MELEERANGE + 1);
    map::line_attack(w, b, angle, MELEERANGE + 1, slope, damage);
    let t = match w.linetarget {
        Some(t) => t,
        None => {
            w.start_sound(Some(b), SFX_SAWFUL);
            return;
        }
    };
    w.start_sound(Some(b), SFX_SAWHIT);
    let (tx, ty) = (w.mobjs[t].x, w.mobjs[t].y);
    let m = &mut w.mobjs[b];
    let angle = point_to_angle2(m.x, m.y, tx, ty);
    let d = angle.wrapping_sub(m.angle);
    if d > ANG180 {
        if (d as i32) < -((ANG90 / 20) as i32) {
            m.angle = angle.wrapping_add(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_sub(ANG90 / 20);
        }
    } else if d > ANG90 / 20 {
        m.angle = angle.wrapping_sub(ANG90 / 21);
    } else {
        m.angle = m.angle.wrapping_add(ANG90 / 20);
    }
    m.flags |= crate::info::MF_JUSTATTACKED;
}

fn use_ammo(w: &mut World, p: usize, n: i32) {
    let a = w.info.weapons[w.players[p].readyweapon].ammo;
    if a < NUMAMMO {
        w.players[p].ammo[a] = w.players[p].ammo[a].wrapping_sub(n);
    }
}

/// `fire rocket` (ch07 §3.6).
pub fn a_fire_missile(w: &mut World, p: usize) {
    use_ammo(w, p, 1);
    let b = body(w, p);
    spawn_player_missile(w, b, MT_ROCKET);
}

/// `fire BFG` (ch07 §3.6).
pub fn a_fire_bfg(w: &mut World, p: usize) {
    use_ammo(w, p, BFGCELLS);
    let b = body(w, p);
    spawn_player_missile(w, b, MT_BFG_SHOT);
}

/// `fire plasma` (ch07 §3.6).
pub fn a_fire_plasma(w: &mut World, p: usize) {
    use_ammo(w, p, 1);
    let fs = w.info.weapons[w.players[p].readyweapon].flashstate;
    let r = (w.p_random() & 1) as usize;
    set_psprite(w, p, PS_FLASH, fs + r);
    let b = body(w, p);
    spawn_player_missile(w, b, MT_PLASMA_SHOT);
}

/// Aiming bullets (ch07 §3.1).
fn bullet_slope(w: &mut World, b: MobjId) -> Fixed {
    let mut an = w.mobjs[b].angle;
    let mut slope = map::aim_line_attack(w, b, an, 16 * 64 * FRACUNIT);
    if w.linetarget.is_none() {
        an = an.wrapping_add(1 << 26);
        slope = map::aim_line_attack(w, b, an, 16 * 64 * FRACUNIT);
        if w.linetarget.is_none() {
            an = an.wrapping_sub(2 << 26);
            slope = map::aim_line_attack(w, b, an, 16 * 64 * FRACUNIT);
        }
    }
    slope
}

/// One bullet (ch07 §3.2).
fn gun_shot(w: &mut World, b: MobjId, accurate: bool, slope: Fixed) {
    let damage = 5 * (w.p_random() % 3 + 1);
    let mut angle = w.mobjs[b].angle;
    if !accurate {
        angle = angle.wrapping_add(w.p_spread(18) as u32);
    }
    map::line_attack(w, b, angle, MISSILERANGE, slope, damage);
}

pub fn a_fire_pistol(w: &mut World, p: usize) {
    let b = body(w, p);
    w.start_sound(Some(b), SFX_PISTOL);
    set_mobj_state(w, b, S_PLAYER_ATTACK_2);
    use_ammo(w, p, 1);
    let fs = w.info.weapons[w.players[p].readyweapon].flashstate;
    set_psprite(w, p, PS_FLASH, fs);
    let slope = bullet_slope(w, b);
    let acc = w.players[p].refire == 0;
    gun_shot(w, b, acc, slope);
}

pub fn a_fire_shotgun(w: &mut World, p: usize) {
    let b = body(w, p);
    w.start_sound(Some(b), SFX_SHOTGN);
    set_mobj_state(w, b, S_PLAYER_ATTACK_2);
    use_ammo(w, p, 1);
    let fs = w.info.weapons[w.players[p].readyweapon].flashstate;
    set_psprite(w, p, PS_FLASH, fs);
    let slope = bullet_slope(w, b);
    for _ in 0..7 {
        gun_shot(w, b, false, slope);
    }
}

pub fn a_fire_shotgun2(w: &mut World, p: usize) {
    let b = body(w, p);
    w.start_sound(Some(b), SFX_DSHTGN);
    set_mobj_state(w, b, S_PLAYER_ATTACK_2);
    use_ammo(w, p, 2);
    let fs = w.info.weapons[w.players[p].readyweapon].flashstate;
    set_psprite(w, p, PS_FLASH, fs);
    let slope = bullet_slope(w, b);
    for _ in 0..20 {
        let damage = 5 * (w.p_random() % 3 + 1);
        let angle = w.mobjs[b].angle.wrapping_add(w.p_spread(19) as u32);
        let s = slope.wrapping_add(w.p_spread(5));
        map::line_attack(w, b, angle, MISSILERANGE, s, damage);
    }
}

pub fn a_fire_cgun(w: &mut World, p: usize, pos: usize) {
    let b = body(w, p);
    w.start_sound(Some(b), SFX_PISTOL);
    let a = w.info.weapons[w.players[p].readyweapon].ammo;
    if a < NUMAMMO && w.players[p].ammo[a] == 0 {
        return;
    }
    set_mobj_state(w, b, S_PLAYER_ATTACK_2);
    use_ammo(w, p, 1);
    let fs = w.info.weapons[w.players[p].readyweapon].flashstate as i64;
    let cur = w.players[p].psprites[pos].state.unwrap_or(S_CHAINGUN_FIRE_1) as i64;
    let st = fs + cur - S_CHAINGUN_FIRE_1 as i64;
    set_psprite(w, p, PS_FLASH, st.max(0) as usize);
    let slope = bullet_slope(w, b);
    let acc = w.players[p].refire == 0;
    gun_shot(w, b, acc, slope);
}

/// `BFG rays` (ch07 §3.7), an action of the BFG shot.
pub fn a_bfg_spray(w: &mut World, mo: MobjId) {
    let shooter = w.mobjs[mo].target;
    for i in 0..40u32 {
        let an = w.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
        match shooter {
            Some(s) => {
                map::aim_line_attack(w, s, an, 16 * 64 * FRACUNIT);
            }
            None => {
                // no shooter: as if from an object at 0,0,0 with height 0. The shot itself stands in for it
                // (it isn't shootable, so the aim can't find it).
                let saved = (w.mobjs[mo].x, w.mobjs[mo].y, w.mobjs[mo].z, w.mobjs[mo].height);
                {
                    let m = &mut w.mobjs[mo];
                    m.x = 0;
                    m.y = 0;
                    m.z = 0;
                    m.height = 0;
                }
                map::aim_line_attack(w, mo, an, 16 * 64 * FRACUNIT);
                let m = &mut w.mobjs[mo];
                (m.x, m.y, m.z, m.height) = saved;
            }
        }
        let t = match w.linetarget {
            Some(t) => t,
            None => continue,
        };
        let (tx, ty, tz, th) = (w.mobjs[t].x, w.mobjs[t].y, w.mobjs[t].z, w.mobjs[t].height);
        spawn_mobj(w, tx, ty, tz.wrapping_add(th >> 2), MT_BFG_HIT);
        let mut damage = 0;
        for _ in 0..15 {
            damage += (w.p_random() & 7) + 1;
        }
        inter::damage_mobj(w, t, shooter, shooter, damage);
    }
}
