//! VARIANT.md: possession — OWNER: agent B. §1–§7 and the game-state parts of §9.
use super::mobj::*;
use super::*;
use crate::action::Action as A;
use crate::defs::*;
use crate::info::*;

pub const POSSESS_TICS: i32 = 1050;
pub const MSG_TAKE_OVER: &str = "YOU TAKE OVER THE BODY";
pub const MSG_BACK: &str = "BACK IN YOUR BODY";

/// Possessable types (VARIANT §1).
pub fn possessable_type(typ: usize) -> bool {
    matches!(
        typ,
        MT_ZOMBIEMAN
            | MT_SHOTGUN_GUY
            | MT_ARCH_VILE
            | MT_REVENANT
            | MT_MANCUBUS
            | MT_CHAINGUNNER
            | MT_IMP
            | MT_DEMON
            | MT_SPECTRE
            | MT_CACODEMON
            | MT_BARON
            | MT_HELL_KNIGHT
            | MT_ARACHNOTRON
            | MT_PAIN_ELEMENTAL
            | MT_SS_SOLDIER
    )
}

/// A host is free (VARIANT §1).
pub fn is_free(w: &World, h: MobjId) -> bool {
    let s = w.mobjs[h].state;
    if s == S_ARACHNOTRON_SIGHT {
        return true;
    }
    matches!(w.info.states[s].action, A::LookForATarget | A::Chase | A::ChaseWithArachnotronStep | A::ArchVileChase)
}

/// Taking over (VARIANT §3).
pub fn try_possess(w: &mut World, p: usize) {
    let body = match w.players[p].mo {
        Some(b) => b,
        None => return,
    };
    let angle = w.mobjs[body].angle;
    map::aim_line_attack(w, body, angle, MELEERANGE);
    let ok = match w.linetarget {
        Some(t) => {
            let m = &w.mobjs[t];
            possessable_type(m.typ)
                && m.health > 0
                && m.health <= w.info.mobjinfo[m.typ].spawnhealth / 2
                && m.possessor.is_none()
                && m.player.is_none()
        }
        None => false,
    };
    if !ok {
        w.start_sound(Some(body), SFX_NOWAY);
        return;
    }
    let h = w.linetarget.unwrap();
    w.players[p].possess_time = POSSESS_TICS;
    w.players[p].host = Some(h);
    {
        let m = &mut w.mobjs[h];
        m.possessor = Some(p);
        m.flags &= !MF_AMBUSH;
        m.target = None;
        m.tracer = None;
        m.threshold = 0;
        m.reactiontime = 0;
    }
    let s = w.info.mobjinfo[w.mobjs[h].typ].spawnstate;
    set_mobj_state(w, h, s);
    w.start_sound(Some(h), SFX_TELEPT);
    w.players[p].message = Some(MSG_TAKE_OVER.to_string());
}

/// The end of a possession (VARIANT §7). `steps` false at a level end: the possession ends without
/// steps 2 and 3 (and the possess button counts as not held, VARIANT §9).
pub fn end_possession(w: &mut World, player: usize, steps: bool) {
    let host = w.players[player].host.take();
    w.players[player].possess_time = 0;
    if let Some(h) = host {
        if w.mobjs[h].possessor == Some(player) {
            w.mobjs[h].possessor = None;
        }
    }
    if !steps {
        w.players[player].possessdown = false;
        return;
    }
    if let Some(h) = host {
        if w.mobjs[h].health > 0 && !w.mobjs[h].removed {
            let typ = w.mobjs[h].typ;
            let rt = if is_nightmare(w) { 0 } else { w.info.mobjinfo[typ].reactiontime };
            let body = w.players[player].mo;
            {
                let m = &mut w.mobjs[h];
                m.target = body;
                m.threshold = 0;
                m.reactiontime = rt;
            }
            let ps = w.info.mobjinfo[typ].painstate;
            set_mobj_state(w, h, ps);
        }
    }
    w.players[player].message = Some(MSG_BACK.to_string());
}

/// The possess button (VARIANT §2), right after step 9 of the player's turn, for a command that isn't special.
pub fn possess_button(w: &mut World, p: usize) {
    if w.players[p].cmd.buttons & BT_POSSESS != 0 {
        if !w.players[p].possessdown {
            w.players[p].possessdown = true;
            if w.players[p].host.is_none() {
                try_possess(w, p);
            } else {
                end_possession(w, p, true);
            }
        }
    } else {
        w.players[p].possessdown = false;
    }
}

/// Controlling the host (VARIANT §4), in place of step 4 of the player's turn.
pub fn host_control(w: &mut World, p: usize, special: bool) {
    // 1. time
    w.players[p].possess_time -= 1;
    if w.players[p].possess_time <= 0 {
        end_possession(w, p, true);
        return;
    }
    if special {
        return;
    }
    let h = match w.players[p].host {
        Some(h) => h,
        None => return,
    };
    let cmd = w.players[p].cmd;
    // 2. turning
    w.mobjs[h].angle = w.mobjs[h].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
    // 3. moving
    let fwd = (cmd.forwardmove as i32).clamp(-50, 50);
    let side = (cmd.sidemove as i32).clamp(-50, 50);
    let mut walked = false;
    if is_free(w, h) && (fwd != 0 || side != 0) {
        walked = true;
        let speed = w.info.mobjinfo[w.mobjs[h].typ].speed;
        let fpart = speed.wrapping_mul(FRACUNIT).wrapping_mul(fwd) / 50;
        let spart = speed.wrapping_mul(FRACUNIT).wrapping_mul(side) / 50;
        let an = w.mobjs[h].angle;
        let an2 = an.wrapping_sub(ANG90);
        let dx = fixed_mul(fpart, finecosine(fine(an))).wrapping_add(fixed_mul(spart, finecosine(fine(an2))));
        let dy = fixed_mul(fpart, finesine(fine(an))).wrapping_add(fixed_mul(spart, finesine(fine(an2))));
        let (x, y) = (w.mobjs[h].x, w.mobjs[h].y);
        let moved = map::try_move(w, h, x.wrapping_add(dx), y.wrapping_add(dy))
            || map::try_move(w, h, x.wrapping_add(dx), y)
            || map::try_move(w, h, x, y.wrapping_add(dy));
        if w.players[p].host != Some(h) {
            return;
        }
        if moved {
            let m = &mut w.mobjs[h];
            m.flags &= !MF_INFLOAT;
            if m.flags & MF_FLOAT == 0 {
                m.z = m.floorz;
            }
        } else if w.mobjs[h].flags & MF_FLOAT != 0 && w.floatok {
            let tf = w.tmfloorz;
            let m = &mut w.mobjs[h];
            if m.z < tf {
                m.z = m.z.wrapping_add(FLOATSPEED);
            } else {
                m.z = m.z.wrapping_sub(FLOATSPEED);
            }
            m.flags |= MF_INFLOAT;
        }
    }
    // 4. walking picture
    if is_free(w, h) {
        let typ = w.mobjs[h].typ;
        let looking = w.info.states[w.mobjs[h].state].action == A::LookForATarget;
        if walked && looking {
            let s = if typ == MT_ARACHNOTRON { S_ARACHNOTRON_CHASE_1 } else { w.info.mobjinfo[typ].seestate };
            set_mobj_state(w, h, s);
        } else if cmd.forwardmove == 0 && cmd.sidemove == 0 && !looking {
            let s = w.info.mobjinfo[typ].spawnstate;
            set_mobj_state(w, h, s);
        }
    }
    if w.players[p].host != Some(h) {
        return;
    }
    // 5. attacking
    if is_free(w, h) && cmd.buttons & BT_ATTACK != 0 {
        let an = w.mobjs[h].angle;
        map::aim_line_attack(w, h, an, MISSILERANGE);
        if w.linetarget.is_none() {
            map::aim_line_attack(w, h, an.wrapping_add(1 << 26), MISSILERANGE);
            if w.linetarget.is_none() {
                map::aim_line_attack(w, h, an.wrapping_sub(1 << 26), MISSILERANGE);
            }
        }
        w.mobjs[h].target = w.linetarget;
        let typ = w.mobjs[h].typ;
        let (melee, missile, asound) = {
            let i = &w.info.mobjinfo[typ];
            (i.meleestate, i.missilestate, i.attacksound)
        };
        if melee != 0 && enemy::check_melee_range(w, h) {
            if asound != 0 {
                w.start_sound(Some(h), asound);
            }
            set_mobj_state(w, h, melee);
        } else if missile != 0 {
            set_mobj_state(w, h, missile);
        } else {
            if asound != 0 {
                w.start_sound(Some(h), asound);
            }
            set_mobj_state(w, h, melee);
        }
    }
    if w.players[p].host != Some(h) {
        return;
    }
    // 6. use
    if cmd.buttons & BT_USE != 0 {
        if !w.players[p].usedown {
            w.players[p].usedown = true;
            map::use_lines(w, h);
        }
    } else {
        w.players[p].usedown = false;
    }
}

/// What a host's state actions do (VARIANT §5). Returns true if the action was handled here.
pub fn host_action(w: &mut World, id: MobjId, action: A) -> bool {
    match action {
        A::LookForATarget | A::Chase | A::ArchVileChase => true,
        A::ChaseWithArachnotronStep => {
            w.start_sound(Some(id), SFX_BSPWLK);
            true
        }
        A::FaceTarget => {
            w.mobjs[id].flags &= !MF_AMBUSH;
            true
        }
        A::ChaingunnerKeepsFiring | A::MastermindKeepsFiring => {
            w.mobjs[id].flags &= !MF_AMBUSH;
            let p = w.mobjs[id].possessor.unwrap();
            if w.players[p].cmd.buttons & BT_ATTACK == 0 {
                let s = w.info.mobjinfo[w.mobjs[id].typ].seestate;
                set_mobj_state(w, id, s);
            }
            true
        }
        _ => false,
    }
}
