// Player weapons (chapter 07 §1-3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::tables::{mf, mt, sfx, st, Action};

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const BFGCELLS: i32 = 40;

impl Game {
    #[inline]
    fn pmo(&self, p: usize) -> MobjId {
        self.players[p].mo
    }

    fn weapon_sound(&mut self, p: usize, s: i32) {
        let mo = self.pmo(p);
        self.start_sound(SoundOrigin::Mobj(mo), s);
    }

    pub fn set_psprite(&mut self, p: usize, pos: usize, mut state: usize) {
        loop {
            if state == 0 {
                self.players[p].psprites[pos].state = 0;
                break;
            }
            let s = self.states[state];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = state;
                psp.tics = s.tics;
                if s.misc1 != 0 {
                    psp.sx = s.misc1 << FRACBITS;
                    psp.sy = s.misc2 << FRACBITS;
                }
            }
            if s.action != Action::None {
                self.psprite_action(p, pos, s.action);
                if self.players[p].psprites[pos].state == 0 {
                    break;
                }
            }
            let psp = self.players[p].psprites[pos];
            if psp.tics != 0 {
                break;
            }
            state = self.states[psp.state].next as usize;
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
            Action::GunFlash => {
                let mo = self.pmo(p);
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            Action::LightOff => self.players[p].extralight = 0,
            Action::Light1 => self.players[p].extralight = 1,
            Action::Light2 => self.players[p].extralight = 2,
            Action::Punch => self.a_punch(p),
            Action::Saw => self.a_saw(p),
            Action::FirePistol => {
                self.weapon_sound(p, sfx::PISTOL);
                self.fire_bullets_common(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(p);
                let acc = self.players[p].refire == 0;
                self.gun_shot(p, acc);
            }
            Action::FireShotgun => {
                self.weapon_sound(p, sfx::SHOTGN);
                self.fire_bullets_common(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(p);
                for _ in 0..7 {
                    self.gun_shot(p, false);
                }
            }
            Action::FireSuperShotgun => {
                self.weapon_sound(p, sfx::DSHTGN);
                self.fire_bullets_common(p, 2);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(p);
                let mo = self.pmo(p);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mo(mo).angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.p_subrandom() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            Action::FireChaingun => {
                self.weapon_sound(p, sfx::PISTOL);
                let ammo = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
                if ammo >= 0 && (ammo as usize) < 4 && self.players[p].ammo[ammo as usize] == 0 {
                    return;
                }
                self.fire_bullets_common(p, 1);
                let pspstate = self.players[p].psprites[pos].state;
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                let ns = (fs as isize + pspstate as isize - st::CHAINGUN_FIRE_1 as isize).max(0) as usize;
                self.set_psprite(p, PS_FLASH, ns);
                self.bullet_slope(p);
                let acc = self.players[p].refire == 0;
                self.gun_shot(p, acc);
            }
            Action::OpenSuperShotgun => self.weapon_sound(p, sfx::DBOPN),
            Action::LoadSuperShotgun => self.weapon_sound(p, sfx::DBLOAD),
            Action::CloseSuperShotgun => {
                self.weapon_sound(p, sfx::DBCLS);
                self.a_refire_weapon(p);
            }
            Action::FireRocket => {
                self.use_ammo(p, 1);
                let mo = self.pmo(p);
                self.spawn_player_missile(mo, mt::ROCKET);
            }
            Action::FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                let r = (self.p_random() & 1) as usize;
                self.set_psprite(p, PS_FLASH, fs + r);
                let mo = self.pmo(p);
                self.spawn_player_missile(mo, mt::PLASMA_SHOT);
            }
            Action::BFGChargeSound => self.weapon_sound(p, sfx::BFG),
            Action::FireBFG => {
                self.use_ammo(p, BFGCELLS);
                let mo = self.pmo(p);
                self.spawn_player_missile(mo, mt::BFG_SHOT);
            }
            _ => {}
        }
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let ammo = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        if ammo >= 0 && (ammo as usize) < 4 {
            self.players[p].ammo[ammo as usize] -= n;
        }
    }

    fn fire_bullets_common(&mut self, p: usize, n: i32) {
        let mo = self.pmo(p);
        self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
        self.use_ammo(p, n);
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            self.weapon_sound(p, sfx::SAWUP);
        }
        let pw = self.players[p].pendingweapon as usize;
        let newstate = self.weaponinfo[pw].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let rw = pl.readyweapon;
        let ammo = self.weaponinfo[rw as usize].ammo;
        let count = if rw == WP_BFG {
            BFGCELLS
        } else if rw == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || (ammo >= 0 && ammo < 4 && pl.ammo[ammo as usize] >= count) {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.gamemode == GameMode::Commercial;
        let next = if pl.weaponowned[WP_PLASMA as usize] && pl.ammo[AM_CELL] > 0 && !shareware {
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
        self.players[p].pendingweapon = next;
        let ds = self.weaponinfo[rw as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.pmo(p);
        self.set_mobj_state(mo, st::PLAYER_ATTACK_1);
        let ns = self.weaponinfo[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.pmo(p);
        let ms = self.mo(mo).state;
        if ms == st::PLAYER_ATTACK_1 || ms == st::PLAYER_ATTACK_2 {
            self.set_mobj_state(mo, crate::mobj::S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == st::CHAINSAW_READY {
            self.weapon_sound(p, sfx::SAWIDL);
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
        let mut angle = ((128 * self.leveltime) & 8191) as usize;
        let sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        angle &= 4095;
        let sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
        let psp = &mut self.players[p].psprites[pos];
        psp.sx = sx;
        psp.sy = sy;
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
        let ns = self.weaponinfo[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, ns);
    }

    fn a_punch(&mut self, p: usize) {
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let mo = self.pmo(p);
        let angle = self.mo(mo).angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if self.linetarget != NONE {
            self.weapon_sound(p, sfx::PUNCH);
            let lt = self.linetarget;
            let (tx, ty) = (self.mo(lt).x, self.mo(lt).y);
            let m = self.mo_mut(mo);
            m.angle = point_to_angle2(m.x, m.y, tx, ty);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let mo = self.pmo(p);
        let angle = self.mo(mo).angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        if self.linetarget == NONE {
            self.weapon_sound(p, sfx::SAWFUL);
            return;
        }
        self.weapon_sound(p, sfx::SAWHIT);
        let lt = self.linetarget;
        let (tx, ty) = (self.mo(lt).x, self.mo(lt).y);
        let m = self.mo_mut(mo);
        let angle = point_to_angle2(m.x, m.y, tx, ty);
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if d < 0xFCCC_CCCD {
                m.angle = angle.wrapping_add(0x030C_30C3);
            } else {
                m.angle = m.angle.wrapping_sub(0x0333_3333);
            }
        } else if d > 0x0333_3333 {
            m.angle = angle.wrapping_sub(0x030C_30C3);
        } else {
            m.angle = m.angle.wrapping_add(0x0333_3333);
        }
        m.flags |= mf::JUST_ATTACKED;
    }

    fn bullet_slope(&mut self, p: usize) {
        let mo = self.pmo(p);
        let mut an = self.mo(mo).angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NONE {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NONE {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, p: usize, accurate: bool) {
        let mo = self.pmo(p);
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mo(mo).angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_subrandom() << 18) as u32);
        }
        let slope = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, slope, damage);
    }

    /// BFG shot: 40 rays (chapter 07 §3.7). Object action.
    pub fn a_bfg_spray(&mut self, id: MobjId) {
        let src = self.mo(id).target;
        let base = self.mo(id).angle;
        for i in 0..40u32 {
            let an = base.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            if src == NONE {
                // no shooter: as if from an object at 0,0,0 of height 0
                let tmp = self.spawn_dummy();
                self.aim_line_attack(tmp, an, 16 * 64 * FRACUNIT);
            } else {
                self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            }
            let lt = self.linetarget;
            if lt == NONE {
                continue;
            }
            let (x, y, z) = {
                let l = self.mo(lt);
                (l.x, l.y, l.z.wrapping_add(l.height >> 2))
            };
            self.spawn_mobj(x, y, z, mt::BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    /// Chapter 07 §1.2.
    pub fn move_psprites(&mut self, p: usize) {
        for pos in 0..2 {
            let psp = self.players[p].psprites[pos];
            if psp.state != 0 && psp.tics != -1 {
                let t = psp.tics - 1;
                self.players[p].psprites[pos].tics = t;
                if t == 0 {
                    let next = self.states[psp.state].next as usize;
                    self.set_psprite(p, pos, next);
                }
            }
        }
        let w = self.players[p].psprites[PS_WEAPON];
        let f = &mut self.players[p].psprites[PS_FLASH];
        f.sx = w.sx;
        f.sy = w.sy;
    }

    /// Chapter 07 §1.3.
    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 {
            self.players[p].psprites[i].state = 0;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }
}
