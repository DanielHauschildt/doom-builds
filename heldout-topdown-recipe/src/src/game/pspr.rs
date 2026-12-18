//! The player's weapon and flash pictures (chapter 07 §1–3).
use super::data::{sfx, st, Action};
use super::defs::*;
use super::fixed::*;
use super::Game;
use super::level::MobjId;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const BFGCELLS: i32 = 40;

impl Game {
    pub fn set_psprite(&mut self, pn: usize, position: usize, mut stnum: usize) {
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[pn].psprites[position].state = None;
                return;
            }
            let state = self.states[stnum];
            {
                let psp = &mut self.players[pn].psprites[position];
                psp.state = Some(stnum);
                psp.tics = state.tics;
                if state.misc1 != 0 {
                    psp.sx = state.misc1 << FRACBITS;
                    psp.sy = state.misc2 << FRACBITS;
                }
            }
            if state.action != Action::None {
                self.weapon_action(pn, position, state.action);
                if self.players[pn].psprites[position].state.is_none() {
                    return;
                }
            }
            let psp = &self.players[pn].psprites[position];
            if psp.tics != 0 {
                return;
            }
            stnum = self.states[psp.state.unwrap()].next as usize;
            guard += 1;
            if guard > 100000 {
                super::mobj::fatal_error("endless loop of weapon states with duration 0".into());
            }
        }
    }

    /// Chapter 07 §1.3.
    pub fn setup_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            self.players[pn].psprites[i].state = None;
        }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.bring_up_weapon(pn);
    }

    /// Chapter 07 §1.2.
    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = &mut self.players[pn].psprites[i];
            if let Some(s) = psp.state {
                if psp.tics != -1 {
                    psp.tics -= 1;
                    if psp.tics == 0 {
                        let next = self.states[s].next as usize;
                        self.set_psprite(pn, i, next);
                    }
                }
            }
        }
        let (sx, sy) = (self.players[pn].psprites[0].sx, self.players[pn].psprites[0].sy);
        self.players[pn].psprites[1].sx = sx;
        self.players[pn].psprites[1].sy = sy;
    }

    pub fn bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        if p.pendingweapon == WP_CHAINSAW {
            let mo = p.mo;
            self.start_sound(super::sound::Origin::from_opt(mo), sfx::SAWUP);
        }
        let p = &mut self.players[pn];
        let newstate = self.weaponinfo[p.pendingweapon].upstate as usize;
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pn, PS_WEAPON, newstate);
    }

    /// Chapter 07 §2.5. Returns whether there is enough ammo.
    pub fn check_ammo(&mut self, pn: usize) -> bool {
        let p = &self.players[pn];
        let ammo = self.weaponinfo[p.readyweapon].ammo as usize;
        let count = if p.readyweapon == WP_BFG {
            BFGCELLS
        } else if p.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || p.ammo[ammo] >= count {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.gamemode == GameMode::Commercial;
        let p = &mut self.players[pn];
        p.pendingweapon = if p.weaponowned[WP_PLASMA] && p.ammo[AM_CELL] > 0 && !shareware {
            WP_PLASMA
        } else if p.weaponowned[WP_SUPERSHOTGUN] && p.ammo[AM_SHELL] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if p.weaponowned[WP_CHAINGUN] && p.ammo[AM_CLIP] > 0 {
            WP_CHAINGUN
        } else if p.weaponowned[WP_SHOTGUN] && p.ammo[AM_SHELL] > 0 {
            WP_SHOTGUN
        } else if p.ammo[AM_CLIP] > 0 {
            WP_PISTOL
        } else if p.weaponowned[WP_CHAINSAW] {
            WP_CHAINSAW
        } else if p.weaponowned[WP_MISSILE] && p.ammo[AM_MISL] > 0 {
            WP_MISSILE
        } else if p.weaponowned[WP_BFG] && p.ammo[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        let down = self.weaponinfo[p.readyweapon].downstate as usize;
        self.set_psprite(pn, PS_WEAPON, down);
        false
    }

    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) {
            return;
        }
        let mo = self.players[pn].mo.unwrap();
        self.set_mobj_state(mo, st::PLAYER_ATTACK_1);
        let newstate = self.weaponinfo[self.players[pn].readyweapon].atkstate as usize;
        self.set_psprite(pn, PS_WEAPON, newstate);
        self.noise_alert(mo, mo);
    }

    /// Chapter 07 §7 step 3 (death).
    pub fn drop_weapon(&mut self, pn: usize) {
        let down = self.weaponinfo[self.players[pn].readyweapon].downstate as usize;
        self.set_psprite(pn, PS_WEAPON, down);
    }

    fn a_weapon_ready(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let s = self.mobjs[mo].state;
        if s == st::PLAYER_ATTACK_1 || s == st::PLAYER_ATTACK_2 {
            self.set_mobj_state(mo, st::PLAYER);
        }
        let p = &self.players[pn];
        if p.readyweapon == WP_CHAINSAW && p.psprites[PS_WEAPON].state == Some(st::CHAINSAW_READY) {
            self.start_sound_mobj(mo, sfx::SAWIDL);
        }
        let p = &self.players[pn];
        if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
            let down = self.weaponinfo[p.readyweapon].downstate as usize;
            self.set_psprite(pn, PS_WEAPON, down);
            return;
        }
        if p.cmd.buttons & BT_ATTACK != 0 {
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                self.players[pn].attackdown = true;
                self.fire_weapon(pn);
                return;
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let p = &mut self.players[pn];
        let mut angle = ((128 * self.leveltime) & FINEMASK as i32) as usize;
        let bob = p.bob;
        p.psprites[PS_WEAPON].sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        angle &= FINEANGLES / 2 - 1;
        p.psprites[PS_WEAPON].sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
    }

    fn a_refire_weapon(&mut self, pn: usize) {
        let p = &self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            self.players[pn].refire += 1;
            self.fire_weapon(pn);
        } else {
            self.players[pn].refire = 0;
            self.check_ammo(pn);
        }
    }

    fn a_lower(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.psprites[PS_WEAPON].sy = p.psprites[PS_WEAPON].sy.wrapping_add(LOWERSPEED);
        if p.psprites[PS_WEAPON].sy < WEAPONBOTTOM {
            return;
        }
        if p.playerstate == PlayerState::Dead {
            p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
            return;
        }
        if p.health == 0 {
            self.set_psprite(pn, PS_WEAPON, 0);
            return;
        }
        p.readyweapon = p.pendingweapon;
        self.bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.psprites[PS_WEAPON].sy = p.psprites[PS_WEAPON].sy.wrapping_sub(RAISESPEED);
        if p.psprites[PS_WEAPON].sy > WEAPONTOP {
            return;
        }
        p.psprites[PS_WEAPON].sy = WEAPONTOP;
        let ready = self.weaponinfo[p.readyweapon].readystate as usize;
        self.set_psprite(pn, PS_WEAPON, ready);
    }

    fn a_gun_flash(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
        let f = self.weaponinfo[self.players[pn].readyweapon].flashstate as usize;
        self.set_psprite(pn, PS_FLASH, f);
    }

    fn decrease_ammo(&mut self, pn: usize, n: i32) {
        let p = &mut self.players[pn];
        let a = self.weaponinfo[p.readyweapon].ammo as usize;
        if a < NUMAMMO {
            p.ammo[a] -= n;
        }
    }

    /// Variant §4: one aim straight ahead.
    pub(crate) fn bullet_slope(&mut self, mo: MobjId) -> Fixed {
        let an = self.mobjs[mo].angle;
        let mut slope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.classic {
            // chapter 07 §3.1 unchanged (test mode)
            if self.tm.linetarget.is_none() {
                slope = self.aim_line_attack(Some(mo), an.wrapping_add(1 << 26), 16 * 64 * FRACUNIT);
                if self.tm.linetarget.is_none() {
                    slope = self.aim_line_attack(Some(mo), an.wrapping_sub(1 << 26), 16 * 64 * FRACUNIT);
                }
            }
            return slope;
        }
        if self.tm.linetarget.is_some() {
            slope
        } else {
            0
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool, slope: Fixed) {
        let damage = 5 * (self.rng.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate {
            angle = angle.wrapping_add(self.rng.p_spread(18) as u32);
        }
        self.line_attack(Some(mo), angle, MISSILERANGE, slope, damage);
    }

    fn a_punch(&mut self, pn: usize, saw: bool) {
        let mo = self.players[pn].mo.unwrap();
        let mut damage = (self.rng.p_random() % 10 + 1) << 1;
        if !saw && self.players[pn].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let angle = self.mobjs[mo].angle.wrapping_add(self.rng.p_spread(18) as u32);
        let range = if saw { MELEERANGE + 1 } else { MELEERANGE };
        let slope = self.aim_line_attack(Some(mo), angle, range);
        let found = self.tm.linetarget;
        self.line_attack(Some(mo), angle, range, slope, damage);
        let Some(lt) = found else {
            if saw {
                self.start_sound_mobj(mo, sfx::SAWFUL);
            }
            return;
        };
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let (tx, ty) = (self.mobjs[lt].x, self.mobjs[lt].y);
        let to = point_to_angle2(mx, my, tx, ty);
        if !saw {
            self.start_sound_mobj(mo, sfx::PUNCH);
            self.mobjs[mo].angle = to;
            return;
        }
        self.start_sound_mobj(mo, sfx::SAWHIT);
        let m = &mut self.mobjs[mo];
        let d = to.wrapping_sub(m.angle);
        if d > ANG180 {
            if (d as i32) < -(ANG90 as i32) / 20 {
                m.angle = to.wrapping_add(ANG90 / 21);
            } else {
                m.angle = m.angle.wrapping_sub(ANG90 / 20);
            }
        } else if d > ANG90 / 20 {
            m.angle = to.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUSTATTACKED;
    }

    fn weapon_action(&mut self, pn: usize, position: usize, action: Action) {
        let _ = position;
        let Some(mo) = self.players[pn].mo else { return };
        use Action as A;
        match action {
            A::WeaponReady => self.a_weapon_ready(pn),
            A::RaiseWeapon => self.a_raise(pn),
            A::LowerWeapon => self.a_lower(pn),
            A::Refire => self.a_refire_weapon(pn),
            A::CheckReload => {
                self.check_ammo(pn);
            }
            A::GunFlash => self.a_gun_flash(pn),
            A::LightOff => self.players[pn].extralight = 0,
            A::Light1 => self.players[pn].extralight = 1,
            A::Light2 => self.players[pn].extralight = 2,
            A::Punch => self.a_punch(pn, false),
            A::Saw => self.a_punch(pn, true),
            A::FirePistol => {
                self.start_sound_mobj(mo, sfx::PISTOL);
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                self.decrease_ammo(pn, 1);
                let f = self.weaponinfo[self.players[pn].readyweapon].flashstate as usize;
                self.set_psprite(pn, PS_FLASH, f);
                let slope = self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc, slope);
            }
            A::FireShotgun => {
                self.start_sound_mobj(mo, sfx::SHOTGN);
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                self.decrease_ammo(pn, 1);
                let f = self.weaponinfo[self.players[pn].readyweapon].flashstate as usize;
                self.set_psprite(pn, PS_FLASH, f);
                let slope = self.bullet_slope(mo);
                for _ in 0..7 {
                    self.gun_shot(mo, false, slope);
                }
            }
            A::FireSuperShotgun => {
                self.start_sound_mobj(mo, sfx::DSHTGN);
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                self.decrease_ammo(pn, 2);
                let f = self.weaponinfo[self.players[pn].readyweapon].flashstate as usize;
                self.set_psprite(pn, PS_FLASH, f);
                let slope = self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.rng.p_random() % 3 + 1);
                    let angle = self.mobjs[mo].angle.wrapping_add(self.rng.p_spread(19) as u32);
                    let s = slope.wrapping_add(self.rng.p_spread(5));
                    self.line_attack(Some(mo), angle, MISSILERANGE, s, damage);
                }
            }
            A::FireChaingun => {
                self.start_sound_mobj(mo, sfx::PISTOL);
                let p = &self.players[pn];
                let a = self.weaponinfo[p.readyweapon].ammo as usize;
                if a < NUMAMMO && p.ammo[a] == 0 {
                    return;
                }
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                self.decrease_ammo(pn, 1);
                let base = self.weaponinfo[self.players[pn].readyweapon].flashstate as usize;
                let cur = self.players[pn].psprites[PS_WEAPON].state.unwrap_or(st::CHAINGUN_FIRE_1);
                let f = base + cur - st::CHAINGUN_FIRE_1;
                self.set_psprite(pn, PS_FLASH, f);
                let slope = self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc, slope);
            }
            A::OpenSuperShotgun => self.start_sound_mobj(mo, sfx::DBOPN),
            A::LoadSuperShotgun => self.start_sound_mobj(mo, sfx::DBLOAD),
            A::CloseSuperShotgun => {
                self.start_sound_mobj(mo, sfx::DBCLS);
                self.a_refire_weapon(pn);
            }
            A::FireRocket => {
                self.decrease_ammo(pn, 1);
                self.spawn_player_missile(mo, super::data::mt::ROCKET);
            }
            A::FirePlasma => {
                self.decrease_ammo(pn, 1);
                let base = self.weaponinfo[self.players[pn].readyweapon].flashstate as usize;
                let f = base + (self.rng.p_random() & 1) as usize;
                self.set_psprite(pn, PS_FLASH, f);
                self.spawn_player_missile(mo, super::data::mt::PLASMA_SHOT);
            }
            A::BFGChargeSound => self.start_sound_mobj(mo, sfx::BFG),
            A::FireBFG => {
                self.decrease_ammo(pn, BFGCELLS);
                self.spawn_player_missile(mo, super::data::mt::BFG_SHOT);
            }
            _ => {}
        }
    }
}
