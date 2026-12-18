//! Weapon pictures and player attacks (chapter 07 §1-§3).
use super::*;
use super::map::*;
use super::mobj::*;
use crate::data::tables::*;
use crate::data::tables::Action as A;

pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const S_CHAIN1: usize = 52;
const S_SAW: usize = 67;

impl Game {
    fn ammo_of(&self, w: usize) -> usize { self.info.weapons[w].ammo as usize }

    pub fn set_psprite(&mut self, p: usize, pos: usize, mut stnum: usize) {
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[p].psprites[pos].state = None;
                break;
            }
            let st = self.info.states[stnum];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = Some(stnum);
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != A::None {
                self.weapon_action(p, pos, st.action);
                if self.players[p].psprites[pos].state.is_none() { break; }
            }
            stnum = self.info.states[self.players[p].psprites[pos].state.unwrap()].next as usize;
            if self.players[p].psprites[pos].tics != 0 { break; }
            guard += 1;
            if guard > 100000 { crate::fatal("endless chain of weapon states"); }
        }
    }

    fn weapon_action(&mut self, p: usize, pos: usize, action: A) {
        match action {
            A::WeaponReady => self.a_weapon_ready(p, pos),
            A::Refire => self.a_refire_weapon(p),
            A::CheckReload => { self.check_ammo(p); }
            A::LowerWeapon => self.a_lower(p, pos),
            A::RaiseWeapon => self.a_raise(p, pos),
            A::GunFlash => {
                let mo = self.players[p].mo.unwrap();
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let fs = self.info.weapons[self.players[p].readyweapon].flashstate as usize;
                self.set_psprite(p, 1, fs);
            }
            A::LightOff => self.players[p].extralight = 0,
            A::Light1 => self.players[p].extralight = 1,
            A::Light2 => self.players[p].extralight = 2,
            A::Punch => self.a_punch(p),
            A::Saw => self.a_saw(p),
            A::FirePistol => self.a_fire_bullets(p, 0, pos),
            A::FireShotgun => self.a_fire_bullets(p, 1, pos),
            A::FireSuperShotgun => self.a_fire_bullets(p, 2, pos),
            A::FireChaingun => self.a_fire_bullets(p, 3, pos),
            A::OpenSuperShotgun => { let mo = self.players[p].mo; self.start_sound(mo, SFX_DBOPN); }
            A::LoadSuperShotgun => { let mo = self.players[p].mo; self.start_sound(mo, SFX_DBLOAD); }
            A::CloseSuperShotgun => { let mo = self.players[p].mo; self.start_sound(mo, SFX_DBCLS); self.a_refire_weapon(p); }
            A::FireRocket => {
                let a = self.ammo_of(self.players[p].readyweapon);
                if a < 4 { self.players[p].ammo[a] -= 1; }
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            A::FirePlasma => {
                let a = self.ammo_of(self.players[p].readyweapon);
                if a < 4 { self.players[p].ammo[a] -= 1; }
                let fs = self.info.weapons[self.players[p].readyweapon].flashstate as usize;
                let r = (self.rng.p() & 1) as usize;
                self.set_psprite(p, 1, fs + r);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            A::BfgChargeSound => { let mo = self.players[p].mo; self.start_sound(mo, SFX_BFG); }
            A::FireBfg => {
                let a = self.ammo_of(self.players[p].readyweapon);
                if a < 4 { self.players[p].ammo[a] -= 40; }
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_BFG);
            }
            _ => {}
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            let mo = self.players[p].mo;
            self.start_sound(mo, SFX_SAWUP);
        }
        let newstate = self.info.weapons[self.players[p].pendingweapon].upstate as usize;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[0].sy = WEAPONBOTTOM;
        self.set_psprite(p, 0, newstate);
    }

    /// §2.5
    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.ammo_of(pl.readyweapon);
        let count = if pl.readyweapon == WP_BFG { 40 } else if pl.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || (ammo < 4 && pl.ammo[ammo] >= count) { return true; }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.gamemode == GameMode::Commercial;
        let pl = &mut self.players[p];
        pl.pendingweapon = if pl.weaponowned[WP_PLASMA] && pl.ammo[AM_CELL] > 0 && !shareware { WP_PLASMA }
            else if pl.weaponowned[WP_SUPERSHOTGUN] && pl.ammo[AM_SHELL] > 2 && commercial { WP_SUPERSHOTGUN }
            else if pl.weaponowned[WP_CHAINGUN] && pl.ammo[AM_CLIP] > 0 { WP_CHAINGUN }
            else if pl.weaponowned[WP_SHOTGUN] && pl.ammo[AM_SHELL] > 0 { WP_SHOTGUN }
            else if pl.ammo[AM_CLIP] > 0 { WP_PISTOL }
            else if pl.weaponowned[WP_CHAINSAW] { WP_CHAINSAW }
            else if pl.weaponowned[WP_MISSILE] && pl.ammo[AM_MISL] > 0 { WP_MISSILE }
            else if pl.weaponowned[WP_BFG] && pl.ammo[AM_CELL] > 40 && !shareware { WP_BFG }
            else { WP_FIST };
        let ds = self.info.weapons[self.players[p].readyweapon].downstate as usize;
        self.set_psprite(p, 0, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) { return; }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.info.weapons[self.players[p].readyweapon].atkstate as usize;
        self.set_psprite(p, 0, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.info.weapons[self.players[p].readyweapon].downstate as usize;
        self.set_psprite(p, 0, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let s = self.mo(mo).state;
        if s == S_PLAY_ATK1 || s == S_PLAY_ATK2 { self.set_mobj_state(mo, S_PLAY); }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == Some(S_SAW) {
            self.start_sound(Some(mo), SFX_SAWIDL);
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.info.weapons[self.players[p].readyweapon].downstate as usize;
            self.set_psprite(p, 0, ds);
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
        let angle = ((128i32.wrapping_mul(self.leveltime)) & FINEMASK as i32) as usize;
        let bob = self.players[p].bob;
        let psp = &mut self.players[p].psprites[pos];
        psp.sx = FRACUNIT + fmul(bob, finecosine(angle));
        let angle = angle & 4095;
        psp.sy = WEAPONTOP + fmul(bob, finesine(angle));
    }

    fn a_refire_weapon(&mut self, p: usize) {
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
        self.players[p].psprites[pos].sy += 6 * FRACUNIT;
        if self.players[p].psprites[pos].sy < WEAPONBOTTOM { return; }
        if self.players[p].playerstate == PlayerState::Dead {
            self.players[p].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[p].health == 0 {
            self.set_psprite(p, 0, 0);
            return;
        }
        self.players[p].readyweapon = self.players[p].pendingweapon;
        self.bring_up_weapon(p);
    }

    fn a_raise(&mut self, p: usize, pos: usize) {
        self.players[p].psprites[pos].sy -= 6 * FRACUNIT;
        if self.players[p].psprites[pos].sy > WEAPONTOP { return; }
        self.players[p].psprites[pos].sy = WEAPONTOP;
        let rs = self.info.weapons[self.players[p].readyweapon].readystate as usize;
        self.set_psprite(p, 0, rs);
    }

    fn a_punch(&mut self, p: usize) {
        let mut damage = (self.rng.p() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 { damage *= 10; }
        let mo = self.players[p].mo.unwrap();
        let angle = self.mo(mo).angle.wrapping_add(self.rng.spread(18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.g.linetarget {
            self.start_sound(Some(mo), SFX_PUNCH);
            let (tx, ty) = (self.mo(lt).x, self.mo(lt).y);
            let (x, y) = (self.mo(mo).x, self.mo(mo).y);
            self.mo_mut(mo).angle = point_to_angle2(x, y, tx, ty);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let damage = 2 * (self.rng.p() % 10 + 1);
        let mo = self.players[p].mo.unwrap();
        let angle = self.mo(mo).angle.wrapping_add(self.rng.spread(18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.g.linetarget else {
            self.start_sound(Some(mo), SFX_SAWFUL);
            return;
        };
        self.start_sound(Some(mo), SFX_SAWHIT);
        let (tx, ty) = (self.mo(lt).x, self.mo(lt).y);
        let (x, y, ang) = (self.mo(mo).x, self.mo(mo).y, self.mo(mo).angle);
        let angle = point_to_angle2(x, y, tx, ty);
        let d = angle.wrapping_sub(ang);
        let newang = if d > ANG180 {
            if d < 0u32.wrapping_sub(ANG90 / 20) { angle.wrapping_add(ANG90 / 21) } else { ang.wrapping_sub(ANG90 / 20) }
        } else if d > ANG90 / 20 { angle.wrapping_sub(ANG90 / 21) } else { ang.wrapping_add(ANG90 / 20) };
        self.mo_mut(mo).angle = newang;
        self.mo_mut(mo).flags |= MF_JUST_ATTACKED;
    }

    fn bullet_slope(&mut self, mo: Id) {
        let mut an = self.mo(mo).angle;
        self.g.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.g.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.g.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.g.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.g.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: Id, accurate: bool) {
        let damage = 5 * (self.rng.p() % 3 + 1);
        let mut angle = self.mo(mo).angle;
        if !accurate { angle = angle.wrapping_add(self.rng.spread(18) as u32); }
        let s = self.g.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    /// kind: 0 pistol, 1 shotgun, 2 super shotgun, 3 chaingun
    fn a_fire_bullets(&mut self, p: usize, kind: i32, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let snd = match kind { 1 => SFX_SHOTGN, 2 => SFX_DSHTGN, _ => SFX_PISTOL };
        self.start_sound(Some(mo), snd);
        let rw = self.players[p].readyweapon;
        let a = self.ammo_of(rw);
        if kind == 3 && (a >= 4 || self.players[p].ammo[a] == 0) { return; }
        self.set_mobj_state(mo, S_PLAY_ATK2);
        if a < 4 { self.players[p].ammo[a] -= if kind == 2 { 2 } else { 1 }; }
        let fs = self.info.weapons[rw].flashstate as usize;
        if kind == 3 {
            let cur = self.players[p].psprites[pos].state.unwrap_or(S_CHAIN1);
            self.set_psprite(p, 1, fs.wrapping_add(cur).wrapping_sub(S_CHAIN1));
        } else {
            self.set_psprite(p, 1, fs);
        }
        self.bullet_slope(mo);
        match kind {
            0 | 3 => { let acc = self.players[p].refire == 0; self.gun_shot(mo, acc); }
            1 => for _ in 0..7 { self.gun_shot(mo, false); },
            _ => {
                for _ in 0..20 {
                    let damage = 5 * (self.rng.p() % 3 + 1);
                    let angle = self.mo(mo).angle.wrapping_add(self.rng.spread(19) as u32);
                    let sl = self.g.bulletslope.wrapping_add(self.rng.spread(5));
                    self.line_attack(mo, angle, MISSILERANGE, sl, damage);
                }
            }
        }
    }

    /// §1.2
    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            if let Some(st) = self.players[p].psprites[i].state {
                if self.players[p].psprites[i].tics != -1 {
                    self.players[p].psprites[i].tics -= 1;
                    if self.players[p].psprites[i].tics == 0 {
                        let next = self.info.states[st].next as usize;
                        self.set_psprite(p, i, next);
                    }
                }
            }
        }
        let (sx, sy) = (self.players[p].psprites[0].sx, self.players[p].psprites[0].sy);
        self.players[p].psprites[1].sx = sx;
        self.players[p].psprites[1].sy = sy;
    }

    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 { self.players[p].psprites[i].state = None; }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }
}
