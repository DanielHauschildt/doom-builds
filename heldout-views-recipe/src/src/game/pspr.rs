//! Weapon pictures and player attacks (chapter 07 §1-§3).
use super::map::MISSILERANGE;
use super::mobj::*;
use super::*;
use crate::data::*;
use crate::sound::*;

pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;
const S_CHAIN1: i32 = 52;
const S_SAW: i32 = 67;

impl Game {
    pub fn set_psprite(&mut self, pn: usize, pos: usize, mut stnum: i32) {
        loop {
            if stnum == 0 {
                self.players[pn].psprites[pos].state = 0;
                return;
            }
            let st = self.d.states[stnum as usize];
            {
                let psp = &mut self.players[pn].psprites[pos];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.psp_action(st.action, pn, pos);
                if self.players[pn].psprites[pos].state == 0 {
                    return;
                }
            }
            let psp = self.players[pn].psprites[pos];
            if psp.tics != 0 {
                return;
            }
            stnum = self.d.states[psp.state as usize].next;
        }
    }

    fn psp_action(&mut self, a: Action, pn: usize, pos: usize) {
        use Action::*;
        match a {
            WeaponReady => self.a_weapon_ready(pn, pos),
            RaiseWeapon => self.a_raise(pn, pos),
            LowerWeapon => self.a_lower(pn, pos),
            Refire => self.a_refire_player(pn),
            CheckReload => {
                self.check_ammo(pn);
            }
            GunFlash => {
                let mo = self.players[pn].mo.unwrap();
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let fs = self.d.weaponinfo[self.players[pn].readyweapon].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
            }
            LightOff => self.players[pn].extralight = 0,
            Light1 => self.players[pn].extralight = 1,
            Light2 => self.players[pn].extralight = 2,
            Punch => self.a_punch(pn),
            Saw => self.a_saw(pn),
            FirePistol => self.a_fire_pistol(pn),
            FireShotgun => self.a_fire_shotgun(pn),
            FireSuperShotgun => self.a_fire_shotgun2(pn),
            FireChaingun => self.a_fire_cgun(pn, pos),
            OpenSuperShotgun => self.start_sound_mobj(self.players[pn].mo.unwrap(), SFX_DBOPN),
            LoadSuperShotgun => self.start_sound_mobj(self.players[pn].mo.unwrap(), SFX_DBLOAD),
            CloseSuperShotgun => {
                self.start_sound_mobj(self.players[pn].mo.unwrap(), SFX_DBCLS);
                self.a_refire_player(pn);
            }
            FireRocket => {
                self.dec_ammo(pn, 1);
                let mo = self.players[pn].mo.unwrap();
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            FirePlasma => {
                self.dec_ammo(pn, 1);
                let r = self.p_random() & 1;
                let fs = self.d.weaponinfo[self.players[pn].readyweapon].flashstate;
                self.set_psprite(pn, PS_FLASH, fs + r);
                let mo = self.players[pn].mo.unwrap();
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            BFGChargeSound => self.start_sound_mobj(self.players[pn].mo.unwrap(), SFX_BFG),
            FireBFG => {
                self.dec_ammo(pn, 40);
                let mo = self.players[pn].mo.unwrap();
                self.spawn_player_missile(mo, MT_BFG);
            }
            _ => {
                // monster action on a weapon state (only possible by a patch): run it on the body
                if let Some(mo) = self.players[pn].mo {
                    self.mobj_action(a, mo);
                }
            }
        }
    }

    fn dec_ammo(&mut self, pn: usize, n: i32) {
        let p = &mut self.players[pn];
        let am = self.d.weaponinfo[p.readyweapon].ammo as usize;
        if am < 4 {
            p.ammo[am] -= n;
        }
    }

    /// §1.3 P_SetupPsprites
    pub fn setup_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            self.players[pn].psprites[i].state = 0;
        }
        let p = &mut self.players[pn];
        p.pendingweapon = p.readyweapon;
        self.bring_up_weapon(pn);
    }

    fn bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        if p.pendingweapon == WP_CHAINSAW {
            let mo = p.mo;
            if let Some(mo) = mo {
                self.start_sound_mobj(mo, SFX_SAWUP);
            }
        }
        let p = &mut self.players[pn];
        let pw = p.pendingweapon;
        let newstate = self.d.weaponinfo[pw].upstate;
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pn, PS_WEAPON, newstate);
    }

    /// §2.5
    pub fn check_ammo(&mut self, pn: usize) -> bool {
        let p = &self.players[pn];
        let am = self.d.weaponinfo[p.readyweapon].ammo as usize;
        let count = if p.readyweapon == WP_BFG {
            40
        } else if p.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if am == AM_NOAMMO || am >= 4 || p.ammo[am] >= count {
            return true;
        }
        let shareware = self.mode == Mode::Shareware;
        let commercial = self.mode == Mode::Commercial;
        let p = &mut self.players[pn];
        p.pendingweapon = if p.weaponowned[WP_PLASMA] && p.ammo[AM_CELL] != 0 && !shareware {
            WP_PLASMA
        } else if p.weaponowned[WP_SUPERSHOTGUN] && p.ammo[AM_SHELL] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if p.weaponowned[WP_CHAINGUN] && p.ammo[AM_CLIP] != 0 {
            WP_CHAINGUN
        } else if p.weaponowned[WP_SHOTGUN] && p.ammo[AM_SHELL] != 0 {
            WP_SHOTGUN
        } else if p.ammo[AM_CLIP] != 0 {
            WP_PISTOL
        } else if p.weaponowned[WP_CHAINSAW] {
            WP_CHAINSAW
        } else if p.weaponowned[WP_MISSILE] && p.ammo[AM_MISL] != 0 {
            WP_MISSILE
        } else if p.weaponowned[WP_BFG] && p.ammo[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        let ds = self.d.weaponinfo[p.readyweapon].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
        false
    }

    /// §2.4
    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) {
            return;
        }
        let mo = self.players[pn].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let st = self.d.weaponinfo[self.players[pn].readyweapon].atkstate;
        self.set_psprite(pn, PS_WEAPON, st);
        self.noise_alert(mo, mo);
    }

    /// chapter 07 §7 step 3
    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = self.d.weaponinfo[self.players[pn].readyweapon].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, pn: usize, pos: usize) {
        let mo = self.players[pn].mo.unwrap();
        let st = self.mobjs[mo as usize].state;
        if st == S_PLAY_ATK1 || st == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        let p = &self.players[pn];
        if p.readyweapon == WP_CHAINSAW && p.psprites[pos].state == S_SAW {
            self.start_sound_mobj(mo, SFX_SAWIDL);
        }
        let p = &self.players[pn];
        if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
            let ds = self.d.weaponinfo[p.readyweapon].downstate;
            self.set_psprite(pn, PS_WEAPON, ds);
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
        let lt = self.leveltime;
        let p = &mut self.players[pn];
        let mut angle = (128i32.wrapping_mul(lt) & FINEMASK as i32) as usize;
        let bob = p.bob;
        p.psprites[pos].sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        angle &= FINEANGLES / 2 - 1;
        p.psprites[pos].sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
    }

    fn a_refire_player(&mut self, pn: usize) {
        let p = &self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            self.players[pn].refire += 1;
            self.fire_weapon(pn);
        } else {
            self.players[pn].refire = 0;
            self.check_ammo(pn);
        }
    }

    fn a_lower(&mut self, pn: usize, pos: usize) {
        let p = &mut self.players[pn];
        p.psprites[pos].sy += LOWERSPEED;
        if p.psprites[pos].sy < WEAPONBOTTOM {
            return;
        }
        if p.playerstate == PlayerState::Dead {
            p.psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if p.health == 0 {
            self.set_psprite(pn, PS_WEAPON, 0);
            return;
        }
        p.readyweapon = p.pendingweapon;
        self.bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, pos: usize) {
        let p = &mut self.players[pn];
        p.psprites[pos].sy -= RAISESPEED;
        if p.psprites[pos].sy > WEAPONTOP {
            return;
        }
        p.psprites[pos].sy = WEAPONTOP;
        let rs = self.d.weaponinfo[p.readyweapon].readystate;
        self.set_psprite(pn, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, pn: usize) {
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[pn].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let mo = self.players[pn].mo.unwrap();
        let a = self.p_random();
        let b = self.p_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add(((a - b) << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.m.linetarget {
            self.start_sound_mobj(mo, SFX_PUNCH);
            let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
            let m = &mut self.mobjs[mo as usize];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let mo = self.players[pn].mo.unwrap();
        let a = self.p_random();
        let b = self.p_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add(((a - b) << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let lt = match self.m.linetarget {
            None => {
                self.start_sound_mobj(mo, SFX_SAWFUL);
                return;
            }
            Some(l) => l,
        };
        self.start_sound_mobj(mo, SFX_SAWHIT);
        let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
        let m = &mut self.mobjs[mo as usize];
        let angle = point_to_angle2(m.x, m.y, lx, ly);
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if (d as i32) < -(ANG90 as i32 / 20) {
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

    /// §3.1
    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mobjs[mo as usize].angle;
        self.m.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.m.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.m.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            if self.m.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.m.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            let a = self.p_random();
            let b = self.p_random();
            angle = angle.wrapping_add(((a - b) << 18) as u32);
        }
        let s = self.m.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    fn a_fire_pistol(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.start_sound_mobj(mo, SFX_PISTOL);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.dec_ammo(pn, 1);
        let fs = self.d.weaponinfo[self.players[pn].readyweapon].flashstate;
        self.set_psprite(pn, PS_FLASH, fs);
        self.bullet_slope(mo);
        let acc = self.players[pn].refire == 0;
        self.gun_shot(mo, acc);
    }

    fn a_fire_shotgun(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.start_sound_mobj(mo, SFX_SHOTGN);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.dec_ammo(pn, 1);
        let fs = self.d.weaponinfo[self.players[pn].readyweapon].flashstate;
        self.set_psprite(pn, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..7 {
            self.gun_shot(mo, false);
        }
    }

    fn a_fire_shotgun2(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.start_sound_mobj(mo, SFX_DSHTGN);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.dec_ammo(pn, 2);
        let fs = self.d.weaponinfo[self.players[pn].readyweapon].flashstate;
        self.set_psprite(pn, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.p_random() % 3 + 1);
            let a = self.p_random();
            let b = self.p_random();
            let angle = self.mobjs[mo as usize].angle.wrapping_add(((a - b) << 19) as u32);
            let c = self.p_random();
            let d = self.p_random();
            let slope = self.m.bulletslope.wrapping_add((c - d) << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_fire_cgun(&mut self, pn: usize, pos: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.start_sound_mobj(mo, SFX_PISTOL);
        let am = self.d.weaponinfo[self.players[pn].readyweapon].ammo as usize;
        if am < 4 && self.players[pn].ammo[am] == 0 {
            return;
        }
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.dec_ammo(pn, 1);
        let fs = self.d.weaponinfo[self.players[pn].readyweapon].flashstate;
        let cur = self.players[pn].psprites[pos].state;
        self.set_psprite(pn, PS_FLASH, fs + cur - S_CHAIN1);
        self.bullet_slope(mo);
        let acc = self.players[pn].refire == 0;
        self.gun_shot(mo, acc);
    }

    /// §1.2 P_MovePsprites
    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            if psp.state != 0 && psp.tics != -1 {
                let t = psp.tics - 1;
                self.players[pn].psprites[i].tics = t;
                if t == 0 {
                    let next = self.d.states[psp.state as usize].next;
                    self.set_psprite(pn, i, next);
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[PS_FLASH].sx = p.psprites[PS_WEAPON].sx;
        p.psprites[PS_FLASH].sy = p.psprites[PS_WEAPON].sy;
    }
}
