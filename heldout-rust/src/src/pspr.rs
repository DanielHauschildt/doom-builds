// Player weapon sprites (p_pspr.c)
use crate::defs::*;
use crate::game::*;
use crate::info::*;

pub const LOWERSPEED: Fixed = 6 * FRACUNIT;
pub const RAISESPEED: Fixed = 6 * FRACUNIT;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const BFGCELLS: i32 = 40;
pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

impl Game {
    pub fn set_psprite(&mut self, pn: usize, pos: usize, mut stnum: i32) {
        loop {
            if stnum == S_NULL {
                self.players[pn].psprites[pos].state = None;
                break;
            }
            let st = self.states[stnum as usize];
            {
                let psp = &mut self.players[pn].psprites[pos];
                psp.state = Some(stnum as usize);
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.call_psp_action(st.action, pn, pos);
                if self.players[pn].psprites[pos].state.is_none() { break; }
            }
            let cur = self.players[pn].psprites[pos].state.unwrap();
            stnum = self.states[cur].nextstate;
            if self.players[pn].psprites[pos].tics != 0 { break; }
        }
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            if let Some(s) = psp.state {
                if psp.tics != -1 {
                    self.players[pn].psprites[i].tics -= 1;
                    if self.players[pn].psprites[i].tics == 0 {
                        let ns = self.states[s].nextstate;
                        self.set_psprite(pn, i, ns);
                    }
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[1].sx = p.psprites[0].sx;
        p.psprites[1].sy = p.psprites[0].sy;
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        for i in 0..2 { self.players[pn].psprites[i].state = None; }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.bring_up_weapon(pn);
    }

    pub fn bring_up_weapon(&mut self, pn: usize) {
        if self.players[pn].pendingweapon == WP_NOCHANGE {
            self.players[pn].pendingweapon = self.players[pn].readyweapon;
        }
        if self.players[pn].pendingweapon == WP_CHAINSAW {
            let mo = self.players[pn].mo.unwrap();
            self.mobj_sound(mo, sfx_sawup);
        }
        let ns = WEAPONINFO[self.players[pn].pendingweapon as usize].upstate;
        self.players[pn].pendingweapon = WP_NOCHANGE;
        self.players[pn].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pn, PS_WEAPON, ns);
    }

    pub fn check_ammo(&mut self, pn: usize) -> bool {
        let p = &self.players[pn];
        let ammo = WEAPONINFO[p.readyweapon as usize].ammo;
        let count = if p.readyweapon == WP_BFG { BFGCELLS } else if p.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || p.ammo[ammo as usize] >= count { return true; }
        let own = |w: i32| p.weaponowned[w as usize];
        let am = |a: i32| p.ammo[a as usize];
        let sw = self.gamemode == GameMode::Shareware;
        let pending = if own(WP_PLASMA) && am(AM_CELL) > 0 && !sw { WP_PLASMA }
            else if own(WP_SUPERSHOTGUN) && am(AM_SHELL) > 2 && self.gamemode == GameMode::Commercial { WP_SUPERSHOTGUN }
            else if own(WP_CHAINGUN) && am(AM_CLIP) > 0 { WP_CHAINGUN }
            else if own(WP_SHOTGUN) && am(AM_SHELL) > 0 { WP_SHOTGUN }
            else if am(AM_CLIP) > 0 { WP_PISTOL }
            else if own(WP_CHAINSAW) { WP_CHAINSAW }
            else if own(WP_MISSILE) && am(AM_MISL) > 0 { WP_MISSILE }
            else if own(WP_BFG) && am(AM_CELL) > 40 && !sw { WP_BFG }
            else { WP_FIST };
        self.players[pn].pendingweapon = pending;
        let ds = WEAPONINFO[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
        false
    }

    pub fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) { return; }
        let mo = self.players[pn].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let st = WEAPONINFO[self.players[pn].readyweapon as usize].atkstate;
        self.set_psprite(pn, PS_WEAPON, st);
        let mo = self.players[pn].mo.unwrap();
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = WEAPONINFO[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
    }

    fn pmo(&self, pn: usize) -> usize { self.players[pn].mo.unwrap() }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let a = WEAPONINFO[self.players[pn].readyweapon as usize].ammo as usize;
        if a < NUMAMMO { self.players[pn].ammo[a] -= n; }
    }

    pub fn call_psp_action(&mut self, a: Action, pn: usize, pos: usize) {
        match a {
            Action::A_WeaponReady => self.a_weapon_ready(pn, pos),
            Action::A_ReFire => self.a_refire(pn),
            Action::A_CheckReload => { self.check_ammo(pn); }
            Action::A_Lower => self.a_lower(pn, pos),
            Action::A_Raise => self.a_raise(pn, pos),
            Action::A_GunFlash => {
                let mo = self.pmo(pn);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
            }
            Action::A_Light0 => self.players[pn].extralight = 0,
            Action::A_Light1 => self.players[pn].extralight = 1,
            Action::A_Light2 => self.players[pn].extralight = 2,
            Action::A_Punch => self.a_punch(pn),
            Action::A_Saw => self.a_saw(pn),
            Action::A_FireMissile => {
                self.use_ammo(pn, 1);
                let mo = self.pmo(pn);
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            Action::A_FireBFG => {
                self.use_ammo(pn, BFGCELLS);
                let mo = self.pmo(pn);
                self.spawn_player_missile(mo, MT_BFG);
            }
            Action::A_FirePlasma => {
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(pn, PS_FLASH, fs + r);
                let mo = self.pmo(pn);
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            Action::A_FirePistol => {
                let mo = self.pmo(pn);
                self.mobj_sound(mo, sfx_pistol);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                let mo = self.pmo(pn);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            Action::A_FireShotgun => {
                let mo = self.pmo(pn);
                self.mobj_sound(mo, sfx_shotgn);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                let mo = self.pmo(pn);
                self.bullet_slope(mo);
                for _ in 0..7 { self.gun_shot(mo, false); }
            }
            Action::A_FireShotgun2 => {
                let mo = self.pmo(pn);
                self.mobj_sound(mo, sfx_dshtgn);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 2);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                let mo = self.pmo(pn);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.p_subrandom() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            Action::A_FireCGun => {
                let mo = self.pmo(pn);
                self.mobj_sound(mo, sfx_pistol);
                let a = WEAPONINFO[self.players[pn].readyweapon as usize].ammo as usize;
                if a < NUMAMMO && self.players[pn].ammo[a] == 0 { return; }
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                let cur = self.players[pn].psprites[pos].state.map(|s| s as i32).unwrap_or(0);
                self.set_psprite(pn, PS_FLASH, fs + (cur - S_CHAIN1));
                let mo = self.pmo(pn);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            Action::A_BFGsound => { let mo = self.pmo(pn); self.mobj_sound(mo, sfx_bfg); }
            Action::A_OpenShotgun2 => { let mo = self.pmo(pn); self.mobj_sound(mo, sfx_dbopn); }
            Action::A_LoadShotgun2 => { let mo = self.pmo(pn); self.mobj_sound(mo, sfx_dbload); }
            Action::A_CloseShotgun2 => {
                let mo = self.pmo(pn);
                self.mobj_sound(mo, sfx_dbcls);
                self.a_refire(pn);
            }
            _ => {}
        }
    }

    fn a_weapon_ready(&mut self, pn: usize, pos: usize) {
        let mo = self.pmo(pn);
        if self.mobjs[mo].state == S_PLAY_ATK1 || self.mobjs[mo].state == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[pos].state == Some(S_SAW as usize) {
            self.mobj_sound(mo, sfx_sawidl);
        }
        if self.players[pn].pendingweapon != WP_NOCHANGE || self.players[pn].health == 0 {
            let ds = WEAPONINFO[self.players[pn].readyweapon as usize].downstate;
            self.set_psprite(pn, PS_WEAPON, ds);
            return;
        }
        if self.players[pn].cmd.buttons & BT_ATTACK != 0 {
            let rw = self.players[pn].readyweapon;
            if !self.players[pn].attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
                self.players[pn].attackdown = true;
                self.fire_weapon(pn);
                return;
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let bob = self.players[pn].bob;
        let mut angle = (128i32.wrapping_mul(self.leveltime) & FINEMASK) as usize;
        let psp = &mut self.players[pn].psprites[pos];
        psp.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        angle &= (FINEANGLES / 2 - 1) as usize;
        psp.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
    }

    fn a_refire(&mut self, pn: usize) {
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
        self.players[pn].psprites[pos].sy += LOWERSPEED;
        if self.players[pn].psprites[pos].sy < WEAPONBOTTOM { return; }
        if self.players[pn].playerstate == PST_DEAD {
            self.players[pn].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[pn].health == 0 {
            self.set_psprite(pn, PS_WEAPON, S_NULL);
            return;
        }
        self.players[pn].readyweapon = self.players[pn].pendingweapon;
        self.bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, pos: usize) {
        self.players[pn].psprites[pos].sy -= RAISESPEED;
        if self.players[pn].psprites[pos].sy > WEAPONTOP { return; }
        self.players[pn].psprites[pos].sy = WEAPONTOP;
        let rs = WEAPONINFO[self.players[pn].readyweapon as usize].readystate;
        self.set_psprite(pn, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, pn: usize) {
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[pn].powers[PW_STRENGTH] != 0 { damage *= 10; }
        let mo = self.pmo(pn);
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.mobj_sound(mo, sfx_punch);
            self.mobjs[mo].angle = point_to_angle2(self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[lt].x, self.mobjs[lt].y);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let mo = self.pmo(pn);
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let lt = match self.linetarget {
            None => { self.mobj_sound(mo, sfx_sawful); return; }
            Some(lt) => lt,
        };
        self.mobj_sound(mo, sfx_sawhit);
        let angle = point_to_angle2(self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[lt].x, self.mobjs[lt].y);
        let a90_20 = ANG90 / 20;
        let a90_21 = ANG90 / 21;
        let cur = self.mobjs[mo].angle;
        if angle.wrapping_sub(cur) > ANG180 {
            if angle.wrapping_sub(cur) < a90_20.wrapping_neg() {
                self.mobjs[mo].angle = angle.wrapping_add(a90_21);
            } else {
                self.mobjs[mo].angle = cur.wrapping_sub(a90_20);
            }
        } else if angle.wrapping_sub(cur) > a90_20 {
            self.mobjs[mo].angle = angle.wrapping_sub(a90_21);
        } else {
            self.mobjs[mo].angle = cur.wrapping_add(a90_20);
        }
        self.mobjs[mo].flags |= MF_JUSTATTACKED;
    }

    pub fn bullet_slope(&mut self, mo: usize) {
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

    pub fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate { angle = angle.wrapping_add((self.p_subrandom() << 18) as u32); }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    pub fn a_bfg_spray(&mut self, mo: usize) {
        let target = match self.mobjs[mo].target { Some(t) => t, None => return };
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(target, an, 16 * 64 * FRACUNIT);
            let lt = match self.linetarget { Some(l) => l, None => continue };
            let (x, y, z, h) = (self.mobjs[lt].x, self.mobjs[lt].y, self.mobjs[lt].z, self.mobjs[lt].height);
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 { damage += (self.p_random() & 7) + 1; }
            self.damage_mobj(lt, Some(target), Some(target), damage);
        }
    }
}
