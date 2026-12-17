//! Chapter 04 §9 — OWNER: agent B. The player's turn. (Possession parts: VARIANT §2, §4.)
use super::mobj::*;
use super::*;
use crate::defs::*;
use crate::info::*;

pub const MAXBOB: Fixed = 0x100000;
const ANG5: Angle = ANG90 / 18;

/// Push along an angle (ch04 §9.3).
fn thrust(w: &mut World, mo: MobjId, angle: Angle, mv: Fixed) {
    let f = fine(angle);
    let m = &mut w.mobjs[mo];
    m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(f)));
    m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(f)));
}

/// Walking (ch04 §9.3).
fn move_player(w: &mut World, p: usize, mo: MobjId) {
    let cmd = w.players[p].cmd;
    w.mobjs[mo].angle = w.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
    w.onground = w.mobjs[mo].z <= w.mobjs[mo].floorz;
    let angle = w.mobjs[mo].angle;
    if cmd.forwardmove != 0 && w.onground {
        thrust(w, mo, angle, cmd.forwardmove as i32 * 2048);
    }
    if cmd.sidemove != 0 && w.onground {
        thrust(w, mo, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
    }
    if (cmd.forwardmove != 0 || cmd.sidemove != 0) && w.mobjs[mo].state == S_PLAYER {
        set_mobj_state(w, mo, S_PLAYER_CHASE_1);
    }
}

/// Eye height and bob (ch04 §9.4).
pub fn calc_height(w: &mut World, p: usize) {
    let mo = match w.players[p].mo {
        Some(m) => m,
        None => return,
    };
    let (momx, momy, z, ceilingz) = {
        let m = &w.mobjs[mo];
        (m.momx, m.momy, m.z, m.ceilingz)
    };
    let leveltime = w.leveltime;
    let onground = w.onground;
    let pl = &mut w.players[p];
    pl.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
    pl.bob >>= 2;
    if pl.bob > MAXBOB {
        pl.bob = MAXBOB;
    }
    if pl.cheats & CF_NOMOMENTUM != 0 || !onground {
        pl.viewz = z.wrapping_add(pl.viewheight);
        return;
    }
    let angle = (((FINEANGLES / 20) as i32).wrapping_mul(leveltime) as usize) & FINEMASK;
    let bob = fixed_mul(pl.bob / 2, finesine(angle));
    if pl.playerstate == PlayerState::Live {
        pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
        if pl.viewheight > VIEWHEIGHT {
            pl.viewheight = VIEWHEIGHT;
            pl.deltaviewheight = 0;
        }
        if pl.viewheight < VIEWHEIGHT / 2 {
            pl.viewheight = VIEWHEIGHT / 2;
            if pl.deltaviewheight <= 0 {
                pl.deltaviewheight = 1;
            }
        }
        if pl.deltaviewheight != 0 {
            pl.deltaviewheight = pl.deltaviewheight.wrapping_add(FRACUNIT / 4);
            if pl.deltaviewheight == 0 {
                pl.deltaviewheight = 1;
            }
        }
    }
    pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bob);
    if pl.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
        pl.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
    }
}

/// Dead (ch04 §9.6).
fn death_think(w: &mut World, p: usize, mo: MobjId) {
    pspr::move_psprites(w, p);
    {
        let pl = &mut w.players[p];
        if pl.viewheight > 6 * FRACUNIT {
            pl.viewheight -= FRACUNIT;
        }
        if pl.viewheight < 6 * FRACUNIT {
            pl.viewheight = 6 * FRACUNIT;
        }
        pl.deltaviewheight = 0;
    }
    w.onground = w.mobjs[mo].z <= w.mobjs[mo].floorz;
    calc_height(w, p);
    match w.players[p].attacker {
        Some(a) if a != mo => {
            let (ax, ay) = (w.mobjs[a].x, w.mobjs[a].y);
            let m = &mut w.mobjs[mo];
            let angle = point_to_angle2(m.x, m.y, ax, ay);
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                m.angle = angle;
                let pl = &mut w.players[p];
                if pl.damagecount != 0 {
                    pl.damagecount -= 1;
                }
            } else if delta < ANG180 {
                m.angle = m.angle.wrapping_add(ANG5);
            } else {
                m.angle = m.angle.wrapping_sub(ANG5);
            }
        }
        _ => {
            let pl = &mut w.players[p];
            if pl.damagecount != 0 {
                pl.damagecount -= 1;
            }
        }
    }
    if w.players[p].cmd.buttons & BT_USE != 0 {
        w.players[p].playerstate = PlayerState::Reborn;
    }
}

/// A player's tic (ch04 §9.2), with the possession steps (VARIANT §2, §4).
pub fn player_think(w: &mut World, player: usize) {
    let p = player;
    let mo = match w.players[p].mo {
        Some(m) => m,
        None => return,
    };
    // 1.
    if w.players[p].cheats & CF_NOCLIP != 0 {
        w.mobjs[mo].flags |= MF_NOCLIP;
    } else {
        w.mobjs[mo].flags &= !MF_NOCLIP;
    }
    // 2. chainsaw drags forward
    if w.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
        let cmd = &mut w.players[p].cmd;
        cmd.angleturn = 0;
        cmd.forwardmove = 100;
        cmd.sidemove = 0;
        w.mobjs[mo].flags &= !MF_JUSTATTACKED;
    }
    // 3.
    if w.players[p].playerstate == PlayerState::Dead {
        death_think(w, p, mo);
        return;
    }
    let special = w.players[p].cmd.buttons & BT_SPECIAL != 0;
    // 4. (VARIANT §4: with a host, the host is controlled instead)
    if w.players[p].host.is_some() {
        possess::host_control(w, p, special);
    } else if w.mobjs[mo].reactiontime != 0 {
        w.mobjs[mo].reactiontime -= 1;
    } else {
        move_player(w, p, mo);
    }
    // 5.
    calc_height(w, p);
    // 6.
    let sec = mobj_sector(w, mo);
    if w.level.sectors[sec].special != 0 {
        spec::player_in_special_sector(w, p);
    }
    // 7.
    if special {
        w.players[p].cmd.buttons = 0;
    }
    // 8. choosing a weapon
    if w.players[p].host.is_none() && w.players[p].cmd.buttons & BT_CHANGE != 0 {
        let pl = &w.players[p];
        let mut newweapon = ((pl.cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
        if newweapon == WP_FIST
            && pl.weaponowned[WP_CHAINSAW]
            && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0)
        {
            newweapon = WP_CHAINSAW;
        }
        if w.commercial() && newweapon == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN] && pl.readyweapon != WP_SUPERSHOTGUN {
            newweapon = WP_SUPERSHOTGUN;
        }
        if pl.weaponowned[newweapon]
            && newweapon != pl.readyweapon
            && ((newweapon != WP_PLASMA && newweapon != WP_BFG) || w.opts.mode != GameMode::Shareware)
        {
            w.players[p].pendingweapon = newweapon;
        }
    }
    // 9. use
    if w.players[p].host.is_none() {
        if w.players[p].cmd.buttons & BT_USE != 0 {
            if !w.players[p].usedown {
                map::use_lines(w, mo);
                w.players[p].usedown = true;
            }
        } else {
            w.players[p].usedown = false;
        }
    }
    // VARIANT §2: the possess button
    if !special {
        possess::possess_button(w, p);
    }
    // 10.
    if w.players[p].host.is_none() {
        pspr::move_psprites(w, p);
    }
    // 11. powers and flashes
    let pl = &mut w.players[p];
    if pl.powers[PW_STRENGTH] != 0 {
        pl.powers[PW_STRENGTH] += 1;
    }
    if pl.powers[PW_INVULNERABILITY] != 0 {
        pl.powers[PW_INVULNERABILITY] -= 1;
    }
    if pl.powers[PW_INVISIBILITY] != 0 {
        pl.powers[PW_INVISIBILITY] -= 1;
        if pl.powers[PW_INVISIBILITY] == 0 {
            w.mobjs[mo].flags &= !MF_SHADOW;
        }
    }
    if pl.powers[PW_INFRARED] != 0 {
        pl.powers[PW_INFRARED] -= 1;
    }
    if pl.powers[PW_IRONFEET] != 0 {
        pl.powers[PW_IRONFEET] -= 1;
    }
    if pl.damagecount != 0 {
        pl.damagecount -= 1;
    }
    if pl.bonuscount != 0 {
        pl.bonuscount -= 1;
    }
    let showing = |t: i32| t > 4 * 32 || t & 8 != 0;
    pl.fixedcolormap = if pl.powers[PW_INVULNERABILITY] != 0 {
        if showing(pl.powers[PW_INVULNERABILITY]) {
            32
        } else {
            0
        }
    } else if pl.powers[PW_INFRARED] != 0 {
        if showing(pl.powers[PW_INFRARED]) {
            1
        } else {
            0
        }
    } else {
        0
    };
}
