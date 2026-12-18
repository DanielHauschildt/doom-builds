//! Weapon pictures and player attacks (chapter 07 §1-3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;

impl Game {
    pub fn set_psprite(&mut self, pn: usize, pos: usize, mut stnum: i32) {
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[pn].psprites[pos].state = 0;
                break;
            }
            let st = self.states[stnum as usize];
            {
                let psp = &mut self.players[pn].psprites[pos];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != A::None {
                self.call_weapon_action(st.action, pn, pos);
                if self.players[pn].psprites[pos].state == 0 { break; }
            }
            let cur = self.players[pn].psprites[pos].state;
            stnum = self.states[cur as usize].next;
            if self.players[pn].psprites[pos].tics != 0 { break; }
            guard += 1;
            if guard > 100000 { fatal("P_SetPsprite: endless chain of states"); }
        }
    }

    fn call_weapon_action(&mut self, a: A, pn: usize, pos: usize) {
        match a {
            A::WeaponReady => self.a_weapon_ready(pn, pos),
            A::RaiseWeapon => self.a_raise(pn, pos),
            A::LowerWeapon => self.a_lower(pn, pos),
            A::Refire => self.a_refire_w(pn),
            A::CheckReload => { self.check_ammo(pn); }
            A::GunFlash => {
                let mo = self.players[pn].mo.unwrap();
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
            }
            A::LightOff => self.players[pn].extralight = 0,
            A::Light1 => self.players[pn].extralight = 1,
            A::Light2 => self.players[pn].extralight = 2,
            A::Punch => self.a_punch(pn),
            A::Saw => self.a_saw(pn),
            A::FirePistol => self.a_fire_bullets(pn, 0, pos),
            A::FireShotgun => self.a_fire_bullets(pn, 1, pos),
            A::FireChaingun => self.a_fire_bullets(pn, 3, pos),
            A::FireSuperShotgun => self.a_fire_shotgun2(pn),
            A::OpenSuperShotgun => { let mo = self.players[pn].mo.unwrap(); self.start_sound(SoundOrigin::Mobj(mo), SFX_DBOPN) }
            A::LoadSuperShotgun => { let mo = self.players[pn].mo.unwrap(); self.start_sound(SoundOrigin::Mobj(mo), SFX_DBLOAD) }
            A::CloseSuperShotgun => {
                let mo = self.players[pn].mo.unwrap();
                self.start_sound(SoundOrigin::Mobj(mo), SFX_DBCLS);
                self.a_refire_w(pn);
            }
            A::FireRocket => {
                self.use_ammo(pn, 1);
                let mo = self.players[pn].mo.unwrap();
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            A::FirePlasma => {
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(pn, PS_FLASH, fs + r);
                let mo = self.players[pn].mo.unwrap();
                self.spawn_player_missile(mo, MT_PLASMA_SHOT);
            }
            A::BFGChargeSound => { let mo = self.players[pn].mo.unwrap(); self.start_sound(SoundOrigin::Mobj(mo), SFX_BFG) }
            A::FireBFG => {
                self.use_ammo(pn, 40);
                let mo = self.players[pn].mo.unwrap();
                self.spawn_player_missile(mo, MT_BFG_SHOT);
            }
            _ => {}
        }
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let am = self.weaponinfo[self.players[pn].readyweapon as usize].ammo;
        if am >= 0 && (am as usize) < NUMAMMO {
            self.players[pn].ammo[am as usize] -= n;
        }
    }

    pub fn bring_up_weapon(&mut self, pn: usize) {
        if self.players[pn].pendingweapon == WP_NOCHANGE {
            self.players[pn].pendingweapon = self.players[pn].readyweapon;
        }
        if self.players[pn].pendingweapon == WP_CHAINSAW {
            let mo = self.players[pn].mo.unwrap();
            self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWUP);
        }
        let pw = self.players[pn].pendingweapon;
        let newstate = self.weaponinfo[pw as usize].upstate;
        self.players[pn].pendingweapon = WP_NOCHANGE;
        self.players[pn].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pn, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, pn: usize) -> bool {
        let p = &self.players[pn];
        let ammo = self.weaponinfo[p.readyweapon as usize].ammo;
        let count = if p.readyweapon == WP_BFG { 40 } else if p.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || (ammo >= 0 && (ammo as usize) < NUMAMMO && p.ammo[ammo as usize] >= count) { return true; }
        let shareware = self.mode == GameMode::Shareware;
        let commercial = self.mode == GameMode::Commercial;
        let p = &mut self.players[pn];
        let o = |w: i32| p.weaponowned[w as usize];
        p.pendingweapon = if o(WP_PLASMA) && p.ammo[AM_CELL as usize] != 0 && !shareware { WP_PLASMA }
            else if o(WP_SUPERSHOTGUN) && p.ammo[AM_SHELL as usize] > 2 && commercial { WP_SUPERSHOTGUN }
            else if o(WP_CHAINGUN) && p.ammo[AM_CLIP as usize] != 0 { WP_CHAINGUN }
            else if o(WP_SHOTGUN) && p.ammo[AM_SHELL as usize] != 0 { WP_SHOTGUN }
            else if p.ammo[AM_CLIP as usize] != 0 { WP_PISTOL }
            else if o(WP_CHAINSAW) { WP_CHAINSAW }
            else if o(WP_MISSILE) && p.ammo[AM_MISL as usize] != 0 { WP_MISSILE }
            else if o(WP_BFG) && p.ammo[AM_CELL as usize] > 40 && !shareware { WP_BFG }
            else { WP_FIST };
        let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) { return; }
        let mo = self.players[pn].mo.unwrap();
        self.set_mobj_state(mo, S_PLAYER_ATTACK_1);
        let ns = self.weaponinfo[self.players[pn].readyweapon as usize].atkstate;
        self.set_psprite(pn, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, pn: usize, pos: usize) {
        let mo = self.players[pn].mo.unwrap();
        let ms = self.mobjs[mo].state;
        if ms == S_PLAYER_ATTACK_1 || ms == S_PLAYER_ATTACK_2 { self.set_mobj_state(mo, S_PLAYER); }
        if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[pos].state == S_CHAINSAW_READY {
            self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWIDL);
        }
        if self.players[pn].pendingweapon != WP_NOCHANGE || self.players[pn].health == 0 {
            let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
            self.set_psprite(pn, PS_WEAPON, ds);
            return;
        }
        if self.players[pn].cmd.buttons & BT_ATTACK != 0 {
            let p = &self.players[pn];
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                self.players[pn].attackdown = true;
                self.fire_weapon(pn);
                return;
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let mut angle = ((128i32.wrapping_mul(self.leveltime)) & FINEMASK as i32) as usize;
        let bob = self.players[pn].bob;
        let psp = &mut self.players[pn].psprites[pos];
        psp.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        angle &= FINEANGLES / 2 - 1;
        psp.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
    }

    fn a_refire_w(&mut self, pn: usize) {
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
        self.players[pn].psprites[pos].sy += 6 * FRACUNIT;
        if self.players[pn].psprites[pos].sy < WEAPONBOTTOM { return; }
        if self.players[pn].playerstate == PST_DEAD {
            self.players[pn].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[pn].health == 0 {
            self.set_psprite(pn, PS_WEAPON, 0);
            return;
        }
        self.players[pn].readyweapon = self.players[pn].pendingweapon;
        self.bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, pos: usize) {
        self.players[pn].psprites[pos].sy -= 6 * FRACUNIT;
        if self.players[pn].psprites[pos].sy > WEAPONTOP { return; }
        self.players[pn].psprites[pos].sy = WEAPONTOP;
        let rs = self.weaponinfo[self.players[pn].readyweapon as usize].readystate;
        self.set_psprite(pn, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, pn: usize) {
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[pn].powers[PW_STRENGTH] != 0 { damage *= 10; }
        let mo = self.players[pn].mo.unwrap();
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound(SoundOrigin::Mobj(mo), SFX_PUNCH);
            let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
            let m = &mut self.mobjs[mo];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let mo = self.players[pn].mo.unwrap();
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let lt = match self.linetarget {
            None => { self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWFUL); return; }
            Some(l) => l,
        };
        self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWHIT);
        let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
        let m = &mut self.mobjs[mo];
        let angle = point_to_angle2(m.x, m.y, lx, ly);
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if (d as i32) < -((ANG90 / 20) as i32) { m.angle = angle.wrapping_add(ANG90 / 21); } else { m.angle = m.angle.wrapping_sub(ANG90 / 20); }
        } else if d > ANG90 / 20 {
            m.angle = angle.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUST_ATTACKED;
    }

    fn bullet_slope(&mut self, mo: usize) {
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

    fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate { angle = angle.wrapping_add((self.p_subrandom() << 18) as u32); }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    /// kind: 0 pistol, 1 shotgun, 3 chaingun
    fn a_fire_bullets(&mut self, pn: usize, kind: i32, pos: usize) {
        let mo = self.players[pn].mo.unwrap();
        let snd = if kind == 1 { SFX_SHOTGN } else { SFX_PISTOL };
        self.start_sound(SoundOrigin::Mobj(mo), snd);
        if kind == 3 {
            let am = self.weaponinfo[self.players[pn].readyweapon as usize].ammo;
            if am >= 0 && (am as usize) < NUMAMMO && self.players[pn].ammo[am as usize] == 0 { return; }
        }
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        self.use_ammo(pn, 1);
        let mut fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
        if kind == 3 { fs += self.players[pn].psprites[pos].state - S_CHAINGUN_FIRE_1; }
        self.set_psprite(pn, PS_FLASH, fs);
        self.bullet_slope(mo);
        if kind == 1 {
            for _ in 0..7 { self.gun_shot(mo, false); }
        } else {
            let acc = self.players[pn].refire == 0;
            self.gun_shot(mo, acc);
        }
    }

    fn a_fire_shotgun2(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.start_sound(SoundOrigin::Mobj(mo), SFX_DSHTGN);
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        self.use_ammo(pn, 2);
        let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
        self.set_psprite(pn, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.p_random() % 3 + 1);
            let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << ANGLETOFINESHIFT) as u32);
            let slope = self.bulletslope.wrapping_add(self.p_subrandom() << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        for i in 0..2 { self.players[pn].psprites[i].state = 0; }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.bring_up_weapon(pn);
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let st = self.players[pn].psprites[i].state;
            if st != 0 && self.players[pn].psprites[i].tics != -1 {
                self.players[pn].psprites[i].tics -= 1;
                if self.players[pn].psprites[i].tics == 0 {
                    let cur = self.players[pn].psprites[i].state;
                    let next = self.states[cur as usize].next;
                    self.set_psprite(pn, i, next);
                }
            }
        }
        let w = self.players[pn].psprites[PS_WEAPON];
        self.players[pn].psprites[PS_FLASH].sx = w.sx;
        self.players[pn].psprites[PS_FLASH].sy = w.sy;
    }
}
