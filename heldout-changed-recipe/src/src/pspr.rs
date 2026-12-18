// Weapon pictures and player attacks (chapter 07 §1-§3).
use crate::enemy::{MELEERANGE, MISSILERANGE};
use crate::fixed::*;
use crate::game::*;
use crate::tables::{mt, sfx, Action};

pub const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;
const RAISESPEED: i32 = 8 * FRACUNIT;
const LOWERSPEED: i32 = 8 * FRACUNIT;
const BFGCELLS: i32 = 40;
pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

impl Game {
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
                self.psp_action(p, pos, st.action);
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
                crate::fatal("P_SetPsprite: endless chain of states");
            }
        }
    }

    fn psp_action(&mut self, p: usize, pos: usize, a: Action) {
        use Action::*;
        match a {
            WeaponReady => self.a_weapon_ready(p, pos),
            RaiseWeapon => self.a_raise(p, pos),
            LowerWeapon => self.a_lower(p, pos),
            Refire => self.a_refire_weapon(p),
            CheckReload => {
                self.check_ammo(p);
            }
            GunFlash => {
                let mo = self.players[p].mo.unwrap();
                self.set_mobj_state(mo, 155);
                let fs = self.info.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => self.a_punch(p),
            Saw => self.a_saw(p),
            FirePistol => self.a_fire_bullets(p, pos, 0),
            FireShotgun => self.a_fire_bullets(p, pos, 1),
            FireSuperShotgun => self.a_fire_bullets(p, pos, 2),
            FireChaingun => self.a_fire_bullets(p, pos, 3),
            OpenSuperShotgun => self.sound_mobj(self.players[p].mo, sfx::DBOPN),
            LoadSuperShotgun => self.sound_mobj(self.players[p].mo, sfx::DBLOAD),
            CloseSuperShotgun => {
                self.sound_mobj(self.players[p].mo, sfx::DBCLS);
                self.a_refire_weapon(p);
            }
            FireRocket => {
                let am = self.info.weaponinfo[self.players[p].readyweapon as usize].ammo;
                if (0..4).contains(&am) {
                    self.players[p].ammo[am as usize] -= 1;
                }
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::ROCKET);
            }
            FirePlasma => {
                let am = self.info.weaponinfo[self.players[p].readyweapon as usize].ammo;
                if (0..4).contains(&am) {
                    self.players[p].ammo[am as usize] -= 1;
                }
                let fs = self.info.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                let r = self.rng.p_random() & 1;
                self.set_psprite(p, PS_FLASH, fs + r);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::PLASMA_SHOT);
            }
            BfgChargeSound => self.sound_mobj(self.players[p].mo, sfx::BFG),
            FireBfg => {
                let am = self.info.weaponinfo[self.players[p].readyweapon as usize].ammo;
                if (0..4).contains(&am) {
                    self.players[p].ammo[am as usize] -= BFGCELLS;
                }
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::BFG_SHOT);
            }
            _ => {
                // object actions on weapon pictures: none
            }
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            self.sound_mobj(self.players[p].mo, sfx::SAWUP);
        }
        let pw = self.players[p].pendingweapon;
        let newstate = self.info.weaponinfo[pw as usize].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    /// P_CheckAmmo
    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let rw = pl.readyweapon;
        let ammo = self.info.weaponinfo[rw as usize].ammo;
        let count = if rw == WP_BFG { BFGCELLS } else if rw == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || ((0..4).contains(&ammo) && pl.ammo[ammo as usize] >= count) {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.is_commercial();
        let pl = &mut self.players[p];
        loop {
            let o = &pl.weaponowned;
            pl.pendingweapon = if o[WP_PLASMA as usize] && pl.ammo[AM_CELL] != 0 && !shareware {
                WP_PLASMA
            } else if o[WP_SUPERSHOTGUN as usize] && pl.ammo[AM_SHELL] > 2 && commercial {
                WP_SUPERSHOTGUN
            } else if o[WP_CHAINGUN as usize] && pl.ammo[AM_CLIP] != 0 {
                WP_CHAINGUN
            } else if o[WP_SHOTGUN as usize] && pl.ammo[AM_SHELL] != 0 {
                WP_SHOTGUN
            } else if pl.ammo[AM_CLIP] != 0 {
                WP_PISTOL
            } else if o[WP_CHAINSAW as usize] {
                WP_CHAINSAW
            } else if o[WP_MISSILE as usize] && pl.ammo[AM_MISL] != 0 {
                WP_MISSILE
            } else if o[WP_BFG as usize] && pl.ammo[AM_CELL] > 40 && !shareware {
                WP_BFG
            } else {
                WP_FIST
            };
            if pl.pendingweapon != WP_NOCHANGE {
                break;
            }
        }
        let ds = self.info.weaponinfo[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, 154);
        let st = self.info.weaponinfo[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, st);
        let mo = self.players[p].mo.unwrap();
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.info.weaponinfo[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let s = self.mobjs[mo].state;
        if s == 154 || s == 155 {
            self.set_mobj_state(mo, 149);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == 67 {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWIDL);
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.info.weaponinfo[self.players[p].readyweapon as usize].downstate;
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
        let angle = ((128i32.wrapping_mul(self.leveltime)) as usize) & FINEMASK;
        let bob = self.players[p].bob;
        let psp = &mut self.players[p].psprites[pos];
        psp.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        let angle = angle & (FINEANGLES / 2 - 1);
        psp.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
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
        self.players[p].psprites[pos].sy += if crate::vanilla() { 6 * FRACUNIT } else { LOWERSPEED };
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
        self.players[p].psprites[pos].sy -= if crate::vanilla() { 6 * FRACUNIT } else { RAISESPEED };
        if self.players[p].psprites[pos].sy > WEAPONTOP {
            return;
        }
        self.players[p].psprites[pos].sy = WEAPONTOP;
        let rs = self.info.weaponinfo[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let mut damage = (self.rng.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let angle = self.mobjs[mo].angle.wrapping_add((self.rng.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::PUNCH);
            let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
            self.mobjs[mo].angle = point_to_angle2(self.mobjs[mo].x, self.mobjs[mo].y, lx, ly);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let damage = 2 * (self.rng.p_random() % 10 + 1);
        let angle = self.mobjs[mo].angle.wrapping_add((self.rng.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.linetarget else {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWFUL);
            return;
        };
        self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWHIT);
        let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
        let angle = point_to_angle2(self.mobjs[mo].x, self.mobjs[mo].y, lx, ly);
        let m = &mut self.mobjs[mo];
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if d < (ANG90 / 20).wrapping_neg() {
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

    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mobjs[mo].angle;
        self.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool) {
        let damage = if crate::vanilla() { 5 * (self.rng.p_random() % 3 + 1) } else { 4 * (self.rng.p_random() % 4 + 1) };
        let mut angle = self.mobjs[mo].angle;
        if !accurate {
            angle = angle.wrapping_add((self.rng.p_subrandom() << 18) as u32);
        }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    /// kind: 0 pistol, 1 shotgun, 2 super shotgun, 3 chaingun
    fn a_fire_bullets(&mut self, p: usize, pos: usize, kind: i32) {
        let mo = self.players[p].mo.unwrap();
        let snd = match kind {
            1 => sfx::SHOTGN,
            2 => sfx::DSHTGN,
            _ => sfx::PISTOL,
        };
        self.start_sound(SoundOrigin::Mobj(mo), snd);
        let rw = self.players[p].readyweapon;
        let am = self.info.weaponinfo[rw as usize].ammo;
        if kind == 3 {
            if !(0..4).contains(&am) || self.players[p].ammo[am as usize] == 0 {
                return;
            }
        }
        self.set_mobj_state(mo, 155);
        if (0..4).contains(&am) {
            self.players[p].ammo[am as usize] -= if kind == 2 { 2 } else { 1 };
        }
        let fs = self.info.weaponinfo[rw as usize].flashstate;
        if kind == 3 {
            let cur = self.players[p].psprites[pos].state;
            self.set_psprite(p, PS_FLASH, fs + cur - 52);
        } else {
            self.set_psprite(p, PS_FLASH, fs);
        }
        let mo = self.players[p].mo.unwrap();
        self.bullet_slope(mo);
        match kind {
            1 => {
                for _ in 0..(if crate::vanilla() { 7 } else { 6 }) {
                    self.gun_shot(mo, false);
                }
            }
            2 => {
                for _ in 0..20 {
                    let damage = 5 * (self.rng.p_random() % 3 + 1);
                    let angle = self.mobjs[mo].angle.wrapping_add((self.rng.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.rng.p_subrandom() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            _ => {
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
        }
    }

    /// A_BFGSpray (an object action)
    pub fn a_bfg_spray(&mut self, mo: MobjId) {
        let src = self.mobjs[mo].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.linetarget else { continue };
            let (x, y, z, h) = (self.mobjs[lt].x, self.mobjs[lt].y, self.mobjs[lt].z, self.mobjs[lt].height);
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), mt::BFG_HIT);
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
        let w = self.players[p].psprites[PS_WEAPON];
        self.players[p].psprites[PS_FLASH].sx = w.sx;
        self.players[p].psprites[PS_FLASH].sy = w.sy;
    }
}
