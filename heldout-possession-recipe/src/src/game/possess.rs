//! VARIANT: Possession (taking over a wounded monster).
use super::*;
use super::map::*;
use super::mobj::*;
use crate::data::tables::*;
use crate::data::tables::Action as A;

pub const POSSESS_TICS: i32 = 1050;
pub const MSG_TAKE_OVER: &str = "YOU TAKE OVER THE BODY";
pub const MSG_BACK: &str = "BACK IN YOUR BODY";

/// VARIANT §1 possessable types.
pub fn possessable(kind: usize) -> bool {
    matches!(kind, MT_POSSESSED | MT_SHOTGUY | MT_VILE | MT_UNDEAD | MT_FATSO | MT_CHAINGUY | MT_TROOP | MT_SERGEANT | MT_SHADOWS
        | MT_HEAD | MT_BRUISER | MT_KNIGHT | MT_BABY | MT_PAIN | MT_WOLFSS)
}

impl Game {
    /// VARIANT §1 "free".
    pub fn host_free(&self, host: Id) -> bool {
        let st = self.mo(host).state;
        if st == super::enemy::S_BSPI_SIGHT { return true; }
        matches!(self.info.states[st].action, A::LookForATarget | A::Chase | A::ChaseWithArachnotronStep | A::ArchVileChase)
    }

    /// VARIANT §3
    pub fn try_possess(&mut self, p: usize) {
        let Some(body) = self.players[p].mo else { return };
        let angle = self.mo(body).angle;
        self.aim_line_attack(body, angle, MELEERANGE);
        let ok = match self.g.linetarget {
            Some(t) => {
                let m = self.mo(t);
                possessable(m.kind) && m.health > 0 && m.health <= self.info.things[m.kind].spawnhealth / 2 && m.possessor.is_none()
            }
            None => false,
        };
        if !ok {
            crate::evlog!("EV tic {} p{} possess-fail target {:?}", self.gametic, p, self.g.linetarget.map(|t| (t, self.mo(t).kind, self.mo(t).health)));
            self.start_sound(Some(body), SFX_NOWAY);
            return;
        }
        let t = self.g.linetarget.unwrap();
        crate::evlog!("EV tic {} p{} possess #{} kind {} hp {}", self.gametic, p, t, self.mo(t).kind, self.mo(t).health);
        self.players[p].possess_time = POSSESS_TICS;
        self.players[p].host = Some(t);
        {
            let m = self.mo_mut(t);
            m.possessor = Some(p);
            m.flags &= !MF_AMBUSH;
            m.target = None;
            m.tracer = None;
            m.threshold = 0;
            m.reactiontime = 0;
        }
        let s = self.info.things[self.mo(t).kind].spawnstate as usize;
        if self.set_mobj_state(t, s) {
            self.start_sound(Some(t), SFX_TELEPT);
        } else {
            self.start_sound(Some(t), SFX_TELEPT);
        }
        self.players[p].message = Some(MSG_TAKE_OVER.to_string());
    }

    /// VARIANT §7
    pub fn end_possession(&mut self, p: usize) {
        let Some(host) = self.players[p].host else { return };
        crate::evlog!("EV tic {} p{} end #{} hp {} time {} bodyhp {}", self.gametic, p, host, self.mo(host).health, self.players[p].possess_time, self.players[p].health);
        self.players[p].possess_time = 0;
        self.players[p].host = None;
        self.mo_mut(host).possessor = None;
        if self.mo(host).health > 0 && !self.mo(host).removed {
            let kind = self.mo(host).kind;
            let rt = if self.skill == 4 { 0 } else { self.info.things[kind].reactiontime };
            let body = self.players[p].mo;
            {
                let m = self.mo_mut(host);
                m.target = body;
                m.threshold = 0;
                m.reactiontime = rt;
            }
            let ps = self.info.things[kind].painstate as usize;
            self.set_mobj_state(host, ps);
        }
        self.players[p].message = Some(MSG_BACK.to_string());
    }

    /// Called when an object dies (after the death rule) or is removed.
    pub fn possess_host_gone(&mut self, id: Id, _died: bool) {
        if let Some(p) = self.level.mobjs[id].possessor {
            if self.players[p].host == Some(id) { self.end_possession(p); }
            else { self.level.mobjs[id].possessor = None; }
        }
    }

    /// End every possession without the steps of §7 (level end / level start).
    pub fn clear_possessions(&mut self) {
        for p in 0..4 {
            if let Some(h) = self.players[p].host {
                crate::evlog!("EV tic {} p{} cleared #{} time {}", self.gametic, p, h, self.players[p].possess_time);
                if h < self.level.mobjs.len() { self.level.mobjs[h].possessor = None; }
            }
            self.players[p].host = None;
            self.players[p].possess_time = 0;
            self.players[p].possessdown = false;
        }
    }

    /// VARIANT §4: in place of step 4 of the player's tic.
    pub fn host_control(&mut self, p: usize, special: bool) {
        // 1. time
        self.players[p].possess_time -= 1;
        if self.players[p].possess_time == 0 {
            self.end_possession(p);
            return;
        }
        if special { return; }
        let host = self.players[p].host.unwrap();
        let cmd = self.players[p].cmd;
        // 2. turning
        { let m = self.mo_mut(host); m.angle = m.angle.wrapping_add((cmd.angleturn as i32 as u32) << 16); }
        // 3. moving
        let mut walked = false;
        if self.host_free(host) && (cmd.forwardmove != 0 || cmd.sidemove != 0) {
            let fwd = (cmd.forwardmove as i32).clamp(-50, 50);
            let side = (cmd.sidemove as i32).clamp(-50, 50);
            let speed = self.info.things[self.mo(host).kind].speed;
            let fpart = speed * 65536 * fwd / 50;
            let spart = speed * 65536 * side / 50;
            let ang = self.mo(host).angle;
            let f1 = fine(ang);
            let f2 = fine(ang.wrapping_sub(ANG90));
            let dx = fmul(fpart, finecosine(f1)).wrapping_add(fmul(spart, finecosine(f2)));
            let dy = fmul(fpart, finesine(f1)).wrapping_add(fmul(spart, finesine(f2)));
            let (x, y) = (self.mo(host).x, self.mo(host).y);
            let ok = self.try_move(host, x.wrapping_add(dx), y.wrapping_add(dy))
                || self.try_move(host, x.wrapping_add(dx), y)
                || self.try_move(host, x, y.wrapping_add(dy));
            if ok {
                walked = true;
                self.mo_mut(host).flags &= !MF_ADJUSTING_HEIGHT;
                if self.mo(host).flags & MF_FLOATS == 0 { let m = self.mo_mut(host); m.z = m.floorz; }
            } else if self.mo(host).flags & MF_FLOATS != 0 && self.g.floatok {
                let fz = self.g.tmfloorz;
                let m = self.mo_mut(host);
                if m.z < fz { m.z += 4 * FRACUNIT; } else { m.z -= 4 * FRACUNIT; }
                m.flags |= MF_ADJUSTING_HEIGHT;
            }
        }
        if self.mo(host).removed || self.players[p].host != Some(host) { return; }
        // 4. walking picture
        if self.host_free(host) {
            let st = self.mo(host).state;
            let looking = self.info.states[st].action == A::LookForATarget;
            if walked && looking {
                let kind = self.mo(host).kind;
                let s = if kind == MT_BABY { super::enemy::S_BSPI_CHASE1 } else { self.info.things[kind].seestate as usize };
                self.set_mobj_state(host, s);
            } else if cmd.forwardmove == 0 && cmd.sidemove == 0 && !looking {
                let s = self.info.things[self.mo(host).kind].spawnstate as usize;
                self.set_mobj_state(host, s);
            }
        }
        if self.mo(host).removed || self.players[p].host != Some(host) { return; }
        // 5. attacking
        if self.host_free(host) && cmd.buttons & BT_ATTACK != 0 {
            let ang = self.mo(host).angle;
            self.aim_line_attack(host, ang, MISSILERANGE);
            if self.g.linetarget.is_none() { self.aim_line_attack(host, ang.wrapping_add(1 << 26), MISSILERANGE); }
            if self.g.linetarget.is_none() { self.aim_line_attack(host, ang.wrapping_sub(1 << 26), MISSILERANGE); }
            self.mo_mut(host).target = self.g.linetarget;
            let info = self.info.things[self.mo(host).kind];
            if info.meleestate != 0 && self.check_melee_range(host) {
                if info.attacksound != 0 { self.start_sound(Some(host), info.attacksound); }
                self.set_mobj_state(host, info.meleestate as usize);
            } else if info.missilestate != 0 {
                self.set_mobj_state(host, info.missilestate as usize);
            } else {
                if info.attacksound != 0 { self.start_sound(Some(host), info.attacksound); }
                self.set_mobj_state(host, info.meleestate as usize);
            }
        }
        if self.players[p].host != Some(host) { return; }
        // 6. use
        if cmd.buttons & BT_USE != 0 {
            if !self.players[p].usedown {
                self.players[p].usedown = true;
                if !self.mo(host).removed { self.use_lines(host); }
            }
        } else {
            self.players[p].usedown = false;
        }
    }

    /// The object the player sees and hears from (VARIANT §8).
    pub fn view_object(&self, p: usize) -> Option<Id> {
        self.players[p].host.or(self.players[p].mo)
    }

    /// The eye of player `p` (chapter 09 §3, VARIANT §8). None if the player has no body.
    pub fn view_params(&self, p: usize) -> Option<ViewParams> {
        let pl = &self.players[p];
        if let Some(h) = pl.host {
            let m = &self.level.mobjs[h];
            let mut z = m.z.wrapping_add(m.height).wrapping_sub(m.height >> 2);
            let top = m.ceilingz.wrapping_sub(4 * FRACUNIT);
            if z > top { z = top; }
            return Some(ViewParams { x: m.x, y: m.y, z, angle: m.angle, extralight: 0, fixedcolormap: pl.fixedcolormap, draw_weapon: false, mobj: h });
        }
        let mo = pl.mo?;
        let m = &self.level.mobjs[mo];
        Some(ViewParams { x: m.x, y: m.y, z: pl.viewz, angle: m.angle, extralight: pl.extralight, fixedcolormap: pl.fixedcolormap, draw_weapon: true, mobj: mo })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ViewParams { pub x: Fixed, pub y: Fixed, pub z: Fixed, pub angle: Angle, pub extralight: i32, pub fixedcolormap: i32, pub draw_weapon: bool, pub mobj: Id }
