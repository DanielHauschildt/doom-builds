//! Weapon pictures and player attacks (chapter 07 §1-§3).
#![allow(dead_code)]
use super::*;
use crate::data::Action;

pub const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;
const S_SAW: usize = 67;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, mut stnum: usize) {
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[p].psprites[pos].state = None;
                break;
            }
            let st = self.states[stnum];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = Some(stnum);
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.psprite_action(p, pos, st.action);
                if self.players[p].psprites[pos].state.is_none() { break; }
            }
            let cur = self.players[p].psprites[pos].state.unwrap();
            stnum = self.states[cur].next as usize;
            if self.players[p].psprites[pos].tics != 0 { break; }
            guard += 1;
            if guard > 100000 { crate::fatal("P_SetPsprite: endless chain of states"); }
        }
    }

    fn psprite_action(&mut self, p: usize, pos: usize, a: Action) {
        use Action::*;
        match a {
            AWeaponReady => self.a_weapon_ready(p, pos),
            ARaiseWeapon => self.a_raise(p, pos),
            ALowerWeapon => self.a_lower(p, pos),
            ARefire => self.a_refire(p),
            ACheckReload => { self.check_ammo(p); }
            AGunFlash => {
                if let Some(mo) = self.players[p].mo { self.set_mobj_state(mo, super::mobj::S_PLAY_ATK2); }
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate as usize;
                self.set_psprite(p, 1, fs);
            }
            ALightOff => self.players[p].extralight = 0,
            ALight1 => self.players[p].extralight = 1,
            ALight2 => self.players[p].extralight = 2,
            APunch => self.a_punch(p),
            ASaw => self.a_saw(p),
            AFirePistol => self.a_fire_pistol(p),
            AFireShotgun => self.a_fire_shotgun(p),
            AFireSuperShotgun => self.a_fire_shotgun2(p),
            AFireChaingun => self.a_fire_cgun(p, pos),
            AOpenSuperShotgun => { let mo = self.players[p].mo; self.start_sound(mo, sound_num("dbopn")); }
            ALoadSuperShotgun => { let mo = self.players[p].mo; self.start_sound(mo, sound_num("dbload")); }
            ACloseSuperShotgun => { let mo = self.players[p].mo; self.start_sound(mo, sound_num("dbcls")); self.a_refire(p); }
            AFireRocket => {
                let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
                if (0..4).contains(&am) { self.players[p].ammo[am as usize] -= 1; }
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            AFirePlasma => {
                let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
                if (0..4).contains(&am) { self.players[p].ammo[am as usize] -= 1; }
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate as usize;
                let r = (self.rng.p() & 1) as usize;
                self.set_psprite(p, 1, fs + r);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            ABfgChargeSound => { let mo = self.players[p].mo; self.start_sound(mo, sound_num("bfg")); }
            AFireBfg => {
                let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
                if (0..4).contains(&am) { self.players[p].ammo[am as usize] -= 40; }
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
            self.start_sound(mo, sound_num("sawup"));
        }
        let newstate = self.weaponinfo[self.players[p].pendingweapon as usize].upstate as usize;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[0].sy = WEAPONBOTTOM;
        self.set_psprite(p, 0, newstate);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.weaponinfo[pl.readyweapon as usize].ammo;
        let count = if pl.readyweapon == WP_BFG { 40 } else if pl.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || pl.ammo[ammo as usize] >= count { return true; }
        let shareware = self.mode == Mode::Shareware;
        let commercial = self.mode == Mode::Commercial;
        let pl = &mut self.players[p];
        let own = |w: i32| pl.weaponowned[w as usize];
        pl.pendingweapon = if own(WP_PLASMA) && pl.ammo[2] != 0 && !shareware { WP_PLASMA }
            else if own(WP_SUPERSHOTGUN) && pl.ammo[1] > 2 && commercial { WP_SUPERSHOTGUN }
            else if own(WP_CHAINGUN) && pl.ammo[0] != 0 { WP_CHAINGUN }
            else if own(WP_SHOTGUN) && pl.ammo[1] != 0 { WP_SHOTGUN }
            else if pl.ammo[0] != 0 { WP_PISTOL }
            else if own(WP_CHAINSAW) { WP_CHAINSAW }
            else if own(WP_MISSILE) && pl.ammo[3] != 0 { WP_MISSILE }
            else if own(WP_BFG) && pl.ammo[2] > 40 && !shareware { WP_BFG }
            else { WP_FIST };
        let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate as usize;
        self.set_psprite(p, 0, ds);
        false
    }

    pub fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) { return; }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, super::mobj::S_PLAY_ATK1);
        let ns = self.weaponinfo[self.players[p].readyweapon as usize].atkstate as usize;
        self.set_psprite(p, 0, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate as usize;
        self.set_psprite(p, 0, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let s = self.mobjs[mo].state;
        if s == super::mobj::S_PLAY_ATK1 || s == super::mobj::S_PLAY_ATK2 {
            self.set_mobj_state(mo, super::mobj::S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == Some(S_SAW) {
            self.start_sound(Some(mo), sound_num("sawidl"));
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate as usize;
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
        let angle = ((128 * self.leveltime) & 8191) as usize;
        let bob = self.players[p].bob;
        let psp = &mut self.players[p].psprites[pos];
        psp.sx = FRACUNIT + fmul(bob, finecosine(angle));
        let a2 = angle & (4096 - 1);
        psp.sy = WEAPONTOP + fmul(bob, finesine(a2));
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
        self.players[p].psprites[pos].sy += 6 * FRACUNIT;
        if self.players[p].psprites[pos].sy < WEAPONBOTTOM { return; }
        if self.players[p].playerstate == PST_DEAD {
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
        let rs = self.weaponinfo[self.players[p].readyweapon as usize].readystate as usize;
        self.set_psprite(p, 0, rs);
    }

    fn a_punch(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let mut damage = (self.rng.p() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 { damage *= 10; }
        self.variant_aim(mo);
        let angle = self.mobjs[mo].angle.wrapping_add(self.rng.spread(18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.m.linetarget {
            self.start_sound(Some(mo), sound_num("punch"));
            let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
            let m = &mut self.mobjs[mo];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let damage = 2 * (self.rng.p() % 10 + 1);
        self.variant_aim(mo);
        let angle = self.mobjs[mo].angle.wrapping_add(self.rng.spread(18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let lt = match self.m.linetarget {
            None => { self.start_sound(Some(mo), sound_num("sawful")); return; }
            Some(l) => l,
        };
        self.start_sound(Some(mo), sound_num("sawhit"));
        let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
        let m = &mut self.mobjs[mo];
        let angle = point_to_angle2(m.x, m.y, lx, ly);
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if d < 0u32.wrapping_sub(ANG90 / 20) { m.angle = angle.wrapping_add(ANG90 / 21); } else { m.angle = m.angle.wrapping_sub(ANG90 / 20); }
        } else if d > ANG90 / 20 {
            m.angle = angle.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUSTATTACKED;
    }

    fn bullet_slope(&mut self, mo: Mid) -> Fixed {
        self.variant_aim(mo);
        let mut an = self.mobjs[mo].angle;
        let mut slope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.m.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            slope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            if self.m.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                slope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            }
        }
        slope
    }

    fn gun_shot(&mut self, mo: Mid, accurate: bool, slope: Fixed) {
        let damage = 5 * (self.rng.p() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate { angle = angle.wrapping_add(self.rng.spread(18) as u32); }
        self.line_attack(mo, angle, MISSILERANGE, slope, damage);
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        if (0..4).contains(&am) { self.players[p].ammo[am as usize] -= n; }
    }

    fn a_fire_pistol(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(Some(mo), sound_num("pistol"));
        self.set_mobj_state(mo, super::mobj::S_PLAY_ATK2);
        self.use_ammo(p, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate as usize;
        self.set_psprite(p, 1, fs);
        let slope = self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc, slope);
    }

    fn a_fire_shotgun(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(Some(mo), sound_num("shotgn"));
        self.set_mobj_state(mo, super::mobj::S_PLAY_ATK2);
        self.use_ammo(p, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate as usize;
        self.set_psprite(p, 1, fs);
        let slope = self.bullet_slope(mo);
        for _ in 0..7 { self.gun_shot(mo, false, slope); }
    }

    fn a_fire_shotgun2(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(Some(mo), sound_num("dshtgn"));
        self.set_mobj_state(mo, super::mobj::S_PLAY_ATK2);
        self.use_ammo(p, 2);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate as usize;
        self.set_psprite(p, 1, fs);
        let slope = self.bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.rng.p() % 3 + 1);
            let angle = self.mobjs[mo].angle.wrapping_add(self.rng.spread(19) as u32);
            let s = slope.wrapping_add(self.rng.spread(5));
            self.line_attack(mo, angle, MISSILERANGE, s, damage);
        }
    }

    fn a_fire_cgun(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(Some(mo), sound_num("pistol"));
        let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        if (0..4).contains(&am) && self.players[p].ammo[am as usize] == 0 { return; }
        self.set_mobj_state(mo, super::mobj::S_PLAY_ATK2);
        self.use_ammo(p, 1);
        let wi = self.weaponinfo[self.players[p].readyweapon as usize];
        let cur = self.players[p].psprites[pos].state.unwrap_or(wi.atkstate as usize);
        let fs = (wi.flashstate as i64 + cur as i64 - self.weaponinfo[WP_CHAINGUN as usize].atkstate as i64) as usize;
        self.set_psprite(p, 1, fs);
        let slope = self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc, slope);
    }

    pub fn a_bfg_spray(&mut self, mo: Mid) {
        let src = self.mobjs[mo].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let lt = match self.m.linetarget { Some(l) => l, None => continue };
            let (x, y, z, h) = { let m = &self.mobjs[lt]; (m.x, m.y, m.z, m.height) };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 { damage += (self.rng.p() & 7) + 1; }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            if let Some(st) = self.players[p].psprites[i].state {
                if self.players[p].psprites[i].tics != -1 {
                    self.players[p].psprites[i].tics -= 1;
                    if self.players[p].psprites[i].tics == 0 {
                        let next = self.states[st].next as usize;
                        // the state may have changed meanwhile; use the one it has now
                        let cur = self.players[p].psprites[i].state.unwrap_or(st);
                        let next = if cur != st { self.states[cur].next as usize } else { next };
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
