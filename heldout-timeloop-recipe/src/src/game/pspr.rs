//! Weapon pictures and player attacks (chapter 07 §1-§3).
use super::mobj::*;
use super::*;
use crate::tables::*;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, mut st: i32) {
        loop {
            if st == 0 {
                self.players[p].psprites[pos].state = None;
                return;
            }
            let s = self.info.states[st as usize];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = Some(st);
                psp.tics = s.tics;
                if s.misc1 != 0 {
                    psp.sx = s.misc1 << FRACBITS;
                    psp.sy = s.misc2 << FRACBITS;
                }
            }
            if s.action != Action::None {
                self.psp_action(p, pos, s.action);
                if self.players[p].psprites[pos].state.is_none() {
                    return;
                }
            }
            let psp = self.players[p].psprites[pos];
            if psp.tics != 0 {
                return;
            }
            st = self.info.states[psp.state.unwrap() as usize].next;
        }
    }

    fn psp_action(&mut self, p: usize, pos: usize, a: Action) {
        use Action::*;
        match a {
            WeaponReady => self.a_weapon_ready(p, pos),
            RaiseWeapon => self.a_raise(p, pos),
            LowerWeapon => self.a_lower(p, pos),
            Refire => self.a_refire_w(p),
            CheckReload => {
                self.check_ammo(p);
            }
            GunFlash => {
                let mo = self.players[p].mo.unwrap();
                self.set_mobj_state(mo, S_PLAYERATTACK2);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => self.a_punch(p),
            Saw => self.a_saw(p),
            FirePistol => self.fire_bullets_weapon(p, pos, SFX_PISTOL, 1),
            FireShotgun => self.fire_bullets_weapon(p, pos, SFX_SHOTGN, 7),
            FireSuperShotgun => self.fire_bullets_weapon(p, pos, SFX_DSHTGN, 20),
            FireChaingun => self.fire_bullets_weapon(p, pos, SFX_PISTOL, -1),
            OpenSuperShotgun => self.weapon_sound(p, SFX_DBOPN),
            LoadSuperShotgun => self.weapon_sound(p, SFX_DBLOAD),
            CloseSuperShotgun => {
                self.weapon_sound(p, SFX_DBCLS);
                self.a_refire_w(p);
            }
            FireRocket => {
                self.dec_ammo(p, 1);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            FirePlasma => {
                self.dec_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                let r = self.rng.p_random() & 1;
                self.set_psprite(p, PS_FLASH, fs + r);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_PLASMASHOT);
            }
            BFGChargeSound => self.weapon_sound(p, SFX_BFG),
            FireBFG => {
                self.dec_ammo(p, 40);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_BFGSHOT);
            }
            _ => {
                // monster actions on a weapon picture: run as object action on the body
                let _ = pos;
                if let Some(mo) = self.players[p].mo {
                    self.mobj_action(mo, a);
                }
            }
        }
    }

    fn weapon_sound(&mut self, p: usize, sfx: i32) {
        let mo = self.players[p].mo;
        self.start_sound(match mo { Some(m) => sound::Origin::Mobj(m), None => sound::Origin::None }, sfx);
    }

    fn dec_ammo(&mut self, p: usize, n: i32) {
        let am = self.info.weapons[self.players[p].readyweapon as usize].ammo;
        if (0..4).contains(&am) {
            self.players[p].ammo[am as usize] -= n;
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            self.weapon_sound(p, SFX_SAWUP);
        }
        let w = self.players[p].pendingweapon;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        let up = self.info.weapons[w as usize].upstate;
        self.set_psprite(p, PS_WEAPON, up);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let w = pl.readyweapon;
        let am = self.info.weapons[w as usize].ammo;
        let count = if w == WP_BFG { 40 } else if w == WP_SUPERSHOTGUN { 2 } else { 1 };
        if am == AM_NOAMMO || !(0..4).contains(&am) || pl.ammo[am as usize] >= count {
            return true;
        }
        let shareware = self.mode == Mode::Shareware;
        let commercial = self.mode == Mode::Commercial;
        let pl = &mut self.players[p];
        pl.pendingweapon = if pl.weaponowned[WP_PLASMA as usize] && pl.ammo[AM_CELL] > 0 && !shareware {
            WP_PLASMA
        } else if pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.ammo[AM_SHELL] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if pl.weaponowned[WP_CHAINGUN as usize] && pl.ammo[AM_CLIP] > 0 {
            WP_CHAINGUN
        } else if pl.weaponowned[WP_SHOTGUN as usize] && pl.ammo[AM_SHELL] > 0 {
            WP_SHOTGUN
        } else if pl.ammo[AM_CLIP] > 0 {
            WP_PISTOL
        } else if pl.weaponowned[WP_CHAINSAW as usize] {
            WP_CHAINSAW
        } else if pl.weaponowned[WP_MISSILE as usize] && pl.ammo[AM_MISL] > 0 {
            WP_MISSILE
        } else if pl.weaponowned[WP_BFG as usize] && pl.ammo[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        let ds = self.info.weapons[w as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAYERATTACK1);
        let st = self.info.weapons[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, st);
        let mo = self.players[p].mo.unwrap();
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, _pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let st = self.mobjs[mo].state;
        if st == S_PLAYERATTACK1 || st == S_PLAYERATTACK2 {
            self.set_mobj_state(mo, S_PLAYER);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[PS_WEAPON].state == Some(S_CHAINSAWREADY) {
            self.weapon_sound(p, SFX_SAWIDL);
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
        let a = (128 * self.leveltime) & 8191;
        let bob = self.players[p].bob;
        let psp = &mut self.players[p].psprites[PS_WEAPON];
        psp.sx = FRACUNIT + fixed_mul(bob, finecosine(a as usize));
        let a2 = if a >= 4096 { a - 4096 } else { a };
        psp.sy = WEAPONTOP + fixed_mul(bob, finesine(a2 as usize));
    }

    fn a_refire_w(&mut self, p: usize) {
        let pl = &self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
            self.players[p].refire += 1;
            self.fire_weapon(p);
        } else {
            self.players[p].refire = 0;
            self.check_ammo(p);
        }
    }

    fn a_lower(&mut self, p: usize, _pos: usize) {
        self.players[p].psprites[PS_WEAPON].sy += LOWERSPEED;
        if self.players[p].psprites[PS_WEAPON].sy < WEAPONBOTTOM {
            return;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[p].health == 0 {
            self.set_psprite(p, PS_WEAPON, 0);
            return;
        }
        self.players[p].readyweapon = self.players[p].pendingweapon;
        self.bring_up_weapon(p);
    }

    fn a_raise(&mut self, p: usize, _pos: usize) {
        self.players[p].psprites[PS_WEAPON].sy -= RAISESPEED;
        if self.players[p].psprites[PS_WEAPON].sy > WEAPONTOP {
            return;
        }
        self.players[p].psprites[PS_WEAPON].sy = WEAPONTOP;
        let rs = self.info.weapons[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn bullet_slope(&mut self, mo: usize) {
        let an = self.mobjs[mo].angle;
        self.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            self.bulletslope = self.aim_line_attack(Some(mo), an.wrapping_add(1 << 26), 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                self.bulletslope = self.aim_line_attack(Some(mo), an.wrapping_sub(1 << 26), 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.rng.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate {
            let a = self.rng.p_random();
            let b = self.rng.p_random();
            angle = angle.wrapping_add(((a - b) << 18) as u32);
        }
        let s = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    /// bullets: 1 pistol, 7 shotgun, 20 super shotgun, -1 chaingun
    fn fire_bullets_weapon(&mut self, p: usize, pos: usize, sfx: i32, bullets: i32) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(sound::Origin::Mobj(mo), sfx);
        let rw = self.players[p].readyweapon;
        let am = self.info.weapons[rw as usize].ammo;
        if bullets < 0 {
            if !(0..4).contains(&am) || self.players[p].ammo[am as usize] == 0 {
                return;
            }
        }
        self.set_mobj_state(mo, S_PLAYERATTACK2);
        self.dec_ammo(p, if bullets == 20 { 2 } else { 1 });
        let fs = self.info.weapons[rw as usize].flashstate;
        if bullets < 0 {
            let cur = self.players[p].psprites[pos].state.unwrap_or(0);
            let base = self.info.weapons[rw as usize].atkstate;
            let _ = base;
            self.set_psprite(p, PS_FLASH, fs + cur - S_CHAINGUNFIRE1);
        } else {
            self.set_psprite(p, PS_FLASH, fs);
        }
        self.bullet_slope(mo);
        match bullets {
            1 | -1 => {
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            7 => {
                for _ in 0..7 {
                    self.gun_shot(mo, false);
                }
            }
            _ => {
                for _ in 0..20 {
                    let damage = 5 * (self.rng.p_random() % 3 + 1);
                    let a = self.rng.p_random();
                    let b = self.rng.p_random();
                    let angle = self.mobjs[mo].angle.wrapping_add(((a - b) << 19) as u32);
                    let a = self.rng.p_random();
                    let b = self.rng.p_random();
                    let slope = self.bulletslope.wrapping_add((a - b) << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
        }
    }

    fn a_punch(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let mut damage = (self.rng.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let angle = self.mobjs[mo].angle.wrapping_add(((a - b) << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound(sound::Origin::Mobj(mo), SFX_PUNCH);
            let m = &self.mobjs[mo];
            let a = point_to_angle2(m.x, m.y, self.mobjs[lt].x, self.mobjs[lt].y);
            self.mobjs[mo].angle = a;
        }
    }

    fn a_saw(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let damage = 2 * (self.rng.p_random() % 10 + 1);
        let a = self.rng.p_random();
        let b = self.rng.p_random();
        let angle = self.mobjs[mo].angle.wrapping_add(((a - b) << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.linetarget else {
            self.start_sound(sound::Origin::Mobj(mo), SFX_SAWFUL);
            return;
        };
        self.start_sound(sound::Origin::Mobj(mo), SFX_SAWHIT);
        let m = &self.mobjs[mo];
        let ang = point_to_angle2(m.x, m.y, self.mobjs[lt].x, self.mobjs[lt].y);
        let own = m.angle;
        let d = ang.wrapping_sub(own);
        let new = if d > ANG180 {
            if d < 0xFCCCCCCDu32 {
                ang.wrapping_add(0x030C30C3)
            } else {
                own.wrapping_sub(0x03333333)
            }
        } else if d > 0x03333333 {
            ang.wrapping_sub(0x030C30C3)
        } else {
            own.wrapping_add(0x03333333)
        };
        self.mobjs[mo].angle = new;
        self.mobjs[mo].flags |= MF_JUSTATTACKED;
    }

    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 {
            self.players[p].psprites[i].state = None;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }

    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let psp = self.players[p].psprites[i];
            if let Some(st) = psp.state {
                if psp.tics != -1 {
                    self.players[p].psprites[i].tics -= 1;
                    if self.players[p].psprites[i].tics == 0 {
                        let _ = st;
                        let cur = self.players[p].psprites[i].state.unwrap();
                        let next = self.info.states[cur as usize].next;
                        self.set_psprite(p, i, next);
                    }
                }
            }
        }
        let (sx, sy) = (self.players[p].psprites[0].sx, self.players[p].psprites[0].sy);
        self.players[p].psprites[1].sx = sx;
        self.players[p].psprites[1].sy = sy;
    }
}
