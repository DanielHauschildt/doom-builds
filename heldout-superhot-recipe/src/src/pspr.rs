// Weapon pictures and player attacks (spec chapter 07 §1-3).
use crate::data::{sfx, Action};
use crate::defs::*;
use crate::enemy::{MELEERANGE, MISSILERANGE};
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

pub const LOWERSPEED: Fixed = 6 * FRACUNIT;
pub const RAISESPEED: Fixed = 6 * FRACUNIT;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const BFGCELLS: i32 = 40;
pub const S_CHAIN1: i32 = 52;
pub const S_SAW: i32 = 67;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, mut state: i32) {
        let mut guard = 0;
        loop {
            if state == 0 {
                self.players[p].psprites[pos].state = 0;
                break;
            }
            let st = self.states[state as usize];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = state;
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
            state = self.states[cur as usize].next;
            if self.players[p].psprites[pos].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal_error("P_SetPsprite: endless state chain");
            }
        }
    }

    fn psprite_action(&mut self, p: usize, pos: usize, a: Action) {
        match a {
            Action::WeaponReady => self.a_weapon_ready(p, pos),
            Action::RaiseWeapon => self.a_raise(p, pos),
            Action::LowerWeapon => self.a_lower(p, pos),
            Action::Refire => self.a_refire_weapon(p),
            Action::CheckReload => {
                self.check_ammo(p);
            }
            Action::GunFlash => self.a_gun_flash(p),
            Action::LightOff => self.players[p].extralight = 0,
            Action::Light1 => self.players[p].extralight = 1,
            Action::Light2 => self.players[p].extralight = 2,
            Action::Punch => self.a_punch(p),
            Action::Saw => self.a_saw(p),
            Action::FirePistol => self.a_fire_pistol(p),
            Action::FireShotgun => self.a_fire_shotgun(p),
            Action::FireSuperShotgun => self.a_fire_shotgun2(p),
            Action::FireChaingun => self.a_fire_cgun(p, pos),
            Action::OpenSuperShotgun => self.player_sound(p, sfx::DBOPN),
            Action::LoadSuperShotgun => self.player_sound(p, sfx::DBLOAD),
            Action::CloseSuperShotgun => {
                self.player_sound(p, sfx::DBCLS);
                self.a_refire_weapon(p);
            }
            Action::FireRocket => {
                self.use_ammo(p, 1);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::ROCKET);
            }
            Action::FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                let r = self.rng.p_random() & 1;
                self.set_psprite(p, PS_FLASH, fs + r);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::PLASMA);
            }
            Action::BfgChargeSound => self.player_sound(p, sfx::BFG),
            Action::FireBfg => {
                self.use_ammo(p, BFGCELLS);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::BFG);
            }
            _ => {
                // Monster actions on weapon states do nothing useful; ignore.
            }
        }
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        if (0..NUMAMMO as i32).contains(&am) {
            self.players[p].ammo[am as usize] -= n;
        }
    }

    fn player_sound(&mut self, p: usize, s: i32) {
        let mo = self.players[p].mo;
        self.start_sound_mobj(mo, s);
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            self.player_sound(p, sfx::SAWUP);
        }
        let pw = self.players[p].pendingweapon;
        let newstate = self.weaponinfo[pw as usize].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.weaponinfo[pl.readyweapon as usize].ammo;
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
        let o = &pl.weaponowned;
        let a = &pl.ammo;
        let w = if o[WP_PLASMA as usize] && a[AM_CELL] > 0 && !shareware {
            WP_PLASMA
        } else if o[WP_SUPERSHOTGUN as usize] && a[AM_SHELL] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if o[WP_CHAINGUN as usize] && a[AM_CLIP] > 0 {
            WP_CHAINGUN
        } else if o[WP_SHOTGUN as usize] && a[AM_SHELL] > 0 {
            WP_SHOTGUN
        } else if a[AM_CLIP] > 0 {
            WP_PISTOL
        } else if o[WP_CHAINSAW as usize] {
            WP_CHAINSAW
        } else if o[WP_MISSILE as usize] && a[AM_MISL] > 0 {
            WP_MISSILE
        } else if o[WP_BFG as usize] && a[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        self.players[p].pendingweapon = w;
        let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    pub fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let st = self.weaponinfo[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, st);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let ms = self.mobjs[mo as usize].state;
        if ms == S_PLAY_ATK1 || ms == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == S_SAW {
            self.start_sound_mobj(Some(mo), sfx::SAWIDL);
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate;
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
        let bob = self.players[p].bob;
        let mut angle = ((128i32.wrapping_mul(self.leveltime)) as usize) & FINEMASK;
        let psp = &mut self.players[p].psprites[pos];
        psp.sx = FRACUNIT.wrapping_add(fixed_mul(bob, finecosine(angle)));
        angle &= FINEANGLES / 2 - 1;
        psp.sy = WEAPONTOP.wrapping_add(fixed_mul(bob, finesine(angle)));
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
        let psp = &mut self.players[p].psprites[pos];
        psp.sy = psp.sy.wrapping_add(LOWERSPEED);
        if psp.sy < WEAPONBOTTOM {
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
        let psp = &mut self.players[p].psprites[pos];
        psp.sy = psp.sy.wrapping_sub(RAISESPEED);
        if psp.sy > WEAPONTOP {
            return;
        }
        psp.sy = WEAPONTOP;
        let rs = self.weaponinfo[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn a_gun_flash(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK2);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
    }

    fn a_punch(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let mut damage = (self.rng.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let r1 = self.rng.p_random();
        let r2 = self.rng.p_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add(((r1 - r2) << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound_mobj(Some(mo), sfx::PUNCH);
            let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
            let m = &mut self.mobjs[mo as usize];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let damage = 2 * (self.rng.p_random() % 10 + 1);
        let r1 = self.rng.p_random();
        let r2 = self.rng.p_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add(((r1 - r2) << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let lt = match self.linetarget {
            None => {
                self.start_sound_mobj(Some(mo), sfx::SAWFUL);
                return;
            }
            Some(lt) => lt,
        };
        self.start_sound_mobj(Some(mo), sfx::SAWHIT);
        let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
        let m = &mut self.mobjs[mo as usize];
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

    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mobjs[mo as usize].angle;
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
        let damage = 5 * (self.rng.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            let r1 = self.rng.p_random();
            let r2 = self.rng.p_random();
            angle = angle.wrapping_add(((r1 - r2) << 18) as u32);
        }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    fn a_fire_pistol(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound_mobj(Some(mo), sfx::PISTOL);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(p, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
    }

    fn a_fire_shotgun(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound_mobj(Some(mo), sfx::SHOTGN);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(p, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..7 {
            self.gun_shot(mo, false);
        }
    }

    fn a_fire_shotgun2(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound_mobj(Some(mo), sfx::DSHTGN);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(p, 2);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.rng.p_random() % 3 + 1);
            let r1 = self.rng.p_random();
            let r2 = self.rng.p_random();
            let angle = self.mobjs[mo as usize].angle.wrapping_add(((r1 - r2) << 19) as u32);
            let r3 = self.rng.p_random();
            let r4 = self.rng.p_random();
            let slope = self.bulletslope.wrapping_add((r3 - r4) << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_fire_cgun(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound_mobj(Some(mo), sfx::PISTOL);
        if self.players[p].ammo[AM_CLIP] == 0 {
            return;
        }
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(p, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        let st = self.players[p].psprites[pos].state;
        self.set_psprite(p, PS_FLASH, fs + st - S_CHAIN1);
        self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
    }

    /// BFG rays, an action of the BFG shot object.
    pub fn a_bfg_spray(&mut self, mo: MobjId) {
        let target = self.mobjs[mo as usize].target;
        let base = self.mobjs[mo as usize].angle;
        for i in 0..40u32 {
            let an = base.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(target, an, 16 * 64 * FRACUNIT);
            let lt = match self.linetarget {
                None => continue,
                Some(l) => l,
            };
            let (x, y, z, h) = {
                let l = &self.mobjs[lt as usize];
                (l.x, l.y, l.z, l.height)
            };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), mt::EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.rng.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, target, target, damage);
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
                    let next = self.states[psp.state as usize].next;
                    self.set_psprite(p, i, next);
                }
            }
        }
        let w = self.players[p].psprites[PS_WEAPON];
        self.players[p].psprites[PS_FLASH].sx = w.sx;
        self.players[p].psprites[PS_FLASH].sy = w.sy;
    }
}
