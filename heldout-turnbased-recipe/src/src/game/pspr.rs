//! Weapon pictures and weapons (chapter 07 §1-3).

use super::data::{mt, Action};
use super::fixed::*;
use super::mobj::*;
use super::*;

pub const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;
pub const RAISESPEED: i32 = 6 * FRACUNIT;
pub const LOWERSPEED: i32 = 6 * FRACUNIT;
pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;
pub const S_PLAY: i32 = 149;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
const S_SAW: i32 = 67;
const S_CHAIN1: i32 = 52;
const BFGCELLS: i32 = 40;

impl Game {
    /// Enters a state of a weapon picture (chapter 07 §1.1).
    pub fn set_psprite(&mut self, p: usize, pos: usize, mut stnum: i32) {
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[p].psprites[pos].state = 0;
                break;
            }
            let st = self.info.states[stnum as usize];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.psprite_action(p, pos, st.action);
                if self.players[p].psprites[pos].state == 0 {
                    break;
                }
            }
            let cur = self.players[p].psprites[pos].state;
            stnum = self.info.states[cur as usize].next;
            if self.players[p].psprites[pos].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal("endless chain of weapon states");
            }
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            let mo = self.players[p].mo;
            self.start_sound(mo.map(SoundOrigin::Mobj).unwrap_or(SoundOrigin::None), sfx::SAWUP);
        }
        let newstate = self.info.weapons[self.players[p].pendingweapon as usize].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    fn ammo_of(&self, w: i32) -> i32 {
        self.info.weapons[w as usize].ammo
    }

    /// Checking the ammo (chapter 07 §2.5).
    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.ammo_of(pl.readyweapon);
        let count = if pl.readyweapon == WP_BFG {
            BFGCELLS
        } else if pl.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || (ammo >= 0 && (ammo as usize) < NUMAMMO && pl.ammo[ammo as usize] >= count) {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.gamemode == GameMode::Commercial;
        let pl = &mut self.players[p];
        loop {
            pl.pendingweapon = if pl.weaponowned[WP_PLASMA as usize] && pl.ammo[AM_CELL] != 0 && !shareware {
                WP_PLASMA
            } else if pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.ammo[AM_SHELL] > 2 && commercial {
                WP_SUPERSHOTGUN
            } else if pl.weaponowned[WP_CHAINGUN as usize] && pl.ammo[AM_CLIP] != 0 {
                WP_CHAINGUN
            } else if pl.weaponowned[WP_SHOTGUN as usize] && pl.ammo[AM_SHELL] != 0 {
                WP_SHOTGUN
            } else if pl.ammo[AM_CLIP] != 0 {
                WP_PISTOL
            } else if pl.weaponowned[WP_CHAINSAW as usize] {
                WP_CHAINSAW
            } else if pl.weaponowned[WP_MISSILE as usize] && pl.ammo[AM_MISL] != 0 {
                WP_MISSILE
            } else if pl.weaponowned[WP_BFG as usize] && pl.ammo[AM_CELL] > 40 && !shareware {
                WP_BFG
            } else {
                WP_FIST
            };
            if pl.pendingweapon != WP_NOCHANGE {
                break;
            }
        }
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.info.weapons[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let s = self.mobjs[mo].state;
        if s == S_PLAY_ATK1 || s == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == S_SAW {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWIDL);
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
            self.set_psprite(p, PS_WEAPON, ds);
            return;
        }
        if self.players[p].cmd.buttons & BT_ATTACK != 0 {
            let rw = self.players[p].readyweapon;
            if !self.players[p].attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
                self.players[p].attackdown = true;
                self.fire_weapon(p);
                return;
            }
        } else {
            self.players[p].attackdown = false;
        }
        let angle = ((128 * self.leveltime) as usize) & FINEMASK;
        let bob = self.players[p].bob;
        let psp = &mut self.players[p].psprites[pos];
        psp.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        let angle = angle & (FINEANGLES / 2 - 1);
        psp.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
    }

    fn a_refire(&mut self, p: usize) {
        let pl = &self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
            self.players[p].refire += 1;
            self.fire_weapon(p);
        } else {
            self.players[p].refire = 0;
            self.check_ammo(p);
        }
    }

    fn a_lower(&mut self, p: usize, pos: usize) {
        self.players[p].psprites[pos].sy += LOWERSPEED;
        if self.players[p].psprites[pos].sy < WEAPONBOTTOM {
            return;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.players[p].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[p].health == 0 {
            self.set_psprite(p, PS_WEAPON, 0);
            return;
        }
        self.players[p].readyweapon = self.players[p].pendingweapon;
        self.bring_up_weapon(p);
    }

    fn a_raise(&mut self, p: usize, pos: usize) {
        self.players[p].psprites[pos].sy -= RAISESPEED;
        if self.players[p].psprites[pos].sy > WEAPONTOP {
            return;
        }
        self.players[p].psprites[pos].sy = WEAPONTOP;
        let rs = self.info.weapons[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn a_gun_flash(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK2);
        let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
    }

    fn a_punch(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let mut damage = (self.rng.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let angle = self.mobjs[mo].angle.wrapping_add((self.rng.p_sub_random() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::PUNCH);
            let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
            let m = &mut self.mobjs[mo];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let damage = 2 * (self.rng.p_random() % 10 + 1);
        let angle = self.mobjs[mo].angle.wrapping_add((self.rng.p_sub_random() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let lt = match self.linetarget {
            Some(l) => l,
            None => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWFUL);
                return;
            }
        };
        self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWHIT);
        let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
        let m = &mut self.mobjs[mo];
        let angle = point_to_angle2(m.x, m.y, lx, ly);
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
        m.flags |= MF_JUSTATTACKED;
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let a = self.ammo_of(self.players[p].readyweapon);
        if a >= 0 && (a as usize) < NUMAMMO {
            self.players[p].ammo[a as usize] -= n;
        }
    }

    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mobjs[mo].angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool) {
        let damage = 5 * (self.rng.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate {
            angle = angle.wrapping_add((self.rng.p_sub_random() << 18) as u32);
        }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    fn psprite_action(&mut self, p: usize, pos: usize, action: Action) {
        use Action::*;
        use std::option::Option::None;
        let mo = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        match action {
            WeaponReady => self.a_weapon_ready(p, pos),
            RaiseWeapon => self.a_raise(p, pos),
            LowerWeapon => self.a_lower(p, pos),
            Refire => self.a_refire(p),
            CheckReload => {
                self.check_ammo(p);
            }
            GunFlash => self.a_gun_flash(p),
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => self.a_punch(p),
            Saw => self.a_saw(p),
            FirePistol => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::PISTOL);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            FireShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::SHOTGN);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..7 {
                    self.gun_shot(mo, false);
                }
            }
            FireSuperShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::DSHTGN);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 2);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.rng.p_random() % 3 + 1);
                    let angle = self.mobjs[mo].angle.wrapping_add((self.rng.p_sub_random() << ANGLETOFINESHIFT) as u32);
                    let slope = self.bulletslope.wrapping_add(self.rng.p_sub_random() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            FireChaingun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::PISTOL);
                let a = self.ammo_of(self.players[p].readyweapon);
                if a >= 0 && (a as usize) < NUMAMMO && self.players[p].ammo[a as usize] == 0 {
                    return;
                }
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                let cur = self.players[p].psprites[pos].state;
                self.set_psprite(p, PS_FLASH, fs + cur - S_CHAIN1);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            OpenSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), sfx::DBOPN),
            LoadSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), sfx::DBLOAD),
            CloseSuperShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::DBCLS);
                self.a_refire(p);
            }
            FireRocket => {
                self.use_ammo(p, 1);
                self.spawn_player_missile(mo, mt::ROCKET);
            }
            FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                let r = self.rng.p_random() & 1;
                self.set_psprite(p, PS_FLASH, fs + r);
                self.spawn_player_missile(mo, mt::PLASMA_SHOT);
            }
            BFGChargeSound => self.start_sound(SoundOrigin::Mobj(mo), sfx::BFG),
            FireBFG => {
                self.use_ammo(p, BFGCELLS);
                self.spawn_player_missile(mo, mt::BFG_SHOT);
            }
            _ => {}
        }
    }

    /// BFG rays (chapter 07 §3.7).
    pub fn a_bfg_spray(&mut self, mo: MobjId) {
        let src = self.mobjs[mo].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack_opt(src, an, 16 * 64 * FRACUNIT);
            let lt = match self.linetarget {
                Some(l) => l,
                None => continue,
            };
            let (x, y, z) = (self.mobjs[lt].x, self.mobjs[lt].y, self.mobjs[lt].z.wrapping_add(self.mobjs[lt].height >> 2));
            self.spawn_mobj(x, y, z, mt::BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.rng.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 {
            self.players[p].psprites[i].state = 0;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }

    /// The weapon pictures take their tic (chapter 07 §1.2).
    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let psp = self.players[p].psprites[i];
            if psp.state != 0 && psp.tics != -1 {
                self.players[p].psprites[i].tics -= 1;
                if self.players[p].psprites[i].tics == 0 {
                    let next = self.info.states[self.players[p].psprites[i].state as usize].next;
                    self.set_psprite(p, i, next);
                }
            }
        }
        let w = self.players[p].psprites[0];
        self.players[p].psprites[1].sx = w.sx;
        self.players[p].psprites[1].sy = w.sy;
    }
}
