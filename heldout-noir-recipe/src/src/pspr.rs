// The player's weapons (chapter 07 §1-§3).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::math::*;
use crate::tables::{mt, sfx, st, Action};

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;

impl Game {
    pub fn set_psprite(&mut self, pn: usize, pos: usize, stnum: i32) {
        let mut stnum = stnum;
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[pn].psprites[pos].state = 0;
                break;
            }
            let sd = self.states[stnum as usize];
            {
                let psp = &mut self.players[pn].psprites[pos];
                psp.state = stnum;
                psp.tics = sd.tics;
                if sd.misc1 != 0 {
                    psp.sx = sd.misc1 << FRACBITS;
                    psp.sy = sd.misc2 << FRACBITS;
                }
            }
            if sd.action != Action::None {
                self.psprite_action(sd.action, pn, pos);
                if self.players[pn].psprites[pos].state == 0 {
                    break;
                }
            }
            let cur = self.players[pn].psprites[pos].state;
            stnum = self.states[cur as usize].next;
            if self.players[pn].psprites[pos].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("P_SetPsprite: endless chain of states");
            }
        }
    }

    pub fn bring_up_weapon(&mut self, pn: usize) {
        if self.players[pn].pendingweapon == WP_NOCHANGE {
            self.players[pn].pendingweapon = self.players[pn].readyweapon;
        }
        if self.players[pn].pendingweapon == WP_CHAINSAW {
            let mo = self.players[pn].mo.unwrap();
            self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWUP);
        }
        let newstate = self.weaponinfo[self.players[pn].pendingweapon as usize].upstate;
        self.players[pn].pendingweapon = WP_NOCHANGE;
        self.players[pn].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pn, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, pn: usize) -> bool {
        let shareware = self.mode == GameMode::Shareware;
        let commercial = self.is_commercial();
        let p = &mut self.players[pn];
        let ammo = self.weaponinfo[p.readyweapon as usize].ammo;
        let count = if p.readyweapon == WP_BFG { 40 } else if p.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || (ammo >= 0 && ammo < 4 && p.ammo[ammo as usize] >= count) {
            return true;
        }
        loop {
            let w = &p.weaponowned;
            p.pendingweapon = if w[WP_PLASMA as usize] && p.ammo[AM_CELL] != 0 && !shareware {
                WP_PLASMA
            } else if w[WP_SUPERSHOTGUN as usize] && p.ammo[AM_SHELL] > 2 && commercial {
                WP_SUPERSHOTGUN
            } else if w[WP_CHAINGUN as usize] && p.ammo[AM_CLIP] != 0 {
                WP_CHAINGUN
            } else if w[WP_SHOTGUN as usize] && p.ammo[AM_SHELL] != 0 {
                WP_SHOTGUN
            } else if p.ammo[AM_CLIP] != 0 {
                WP_PISTOL
            } else if w[WP_CHAINSAW as usize] {
                WP_CHAINSAW
            } else if w[WP_MISSILE as usize] && p.ammo[AM_MISL] != 0 {
                WP_MISSILE
            } else if w[WP_BFG as usize] && p.ammo[AM_CELL] > 40 && !shareware {
                WP_BFG
            } else {
                WP_FIST
            };
            if p.pendingweapon != WP_NOCHANGE {
                break;
            }
        }
        let ds = self.weaponinfo[p.readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
        false
    }

    pub fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) {
            return;
        }
        let mo = self.players[pn].mo.unwrap();
        self.set_mobj_state(mo, st::S_PLAYER_ATTACK_1);
        let newstate = self.weaponinfo[self.players[pn].readyweapon as usize].atkstate;
        self.set_psprite(pn, PS_WEAPON, newstate);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            self.players[pn].psprites[i].state = 0;
        }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.bring_up_weapon(pn);
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            if psp.state != 0 && psp.tics != -1 {
                self.players[pn].psprites[i].tics -= 1;
                if self.players[pn].psprites[i].tics == 0 {
                    let next = self.states[self.players[pn].psprites[i].state as usize].next;
                    self.set_psprite(pn, i, next);
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[PS_FLASH].sx = p.psprites[PS_WEAPON].sx;
        p.psprites[PS_FLASH].sy = p.psprites[PS_WEAPON].sy;
    }

    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mobjs[mo as usize].angle;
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
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_subrandom() << 18) as u32);
        }
        let s = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let a = self.weaponinfo[self.players[pn].readyweapon as usize].ammo;
        if (0..4).contains(&a) {
            self.players[pn].ammo[a as usize] -= n;
        }
    }

    pub fn psprite_action(&mut self, action: Action, pn: usize, pos: usize) {
        let mo = match self.players[pn].mo {
            Some(m) => m,
            None => return,
        };
        match action {
            Action::WeaponReady => {
                let s = self.mobjs[mo as usize].state;
                if s == st::S_PLAYER_ATTACK_1 || s == st::S_PLAYER_ATTACK_2 {
                    self.set_mobj_state(mo, st::S_PLAYER);
                }
                if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[pos].state == st::S_CHAINSAW_READY {
                    self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWIDL);
                }
                if self.players[pn].pendingweapon != WP_NOCHANGE || self.players[pn].health == 0 {
                    let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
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
                let lt = self.leveltime;
                let p = &mut self.players[pn];
                let mut angle = (128i32.wrapping_mul(lt) as usize) & FINEMASK;
                p.psprites[pos].sx = FRACUNIT + fixed_mul(p.bob, finecosine(angle));
                angle &= FINEANGLES / 2 - 1;
                p.psprites[pos].sy = WEAPONTOP + fixed_mul(p.bob, finesine(angle));
            }
            Action::LowerWeapon => {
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
            Action::RaiseWeapon => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy -= RAISESPEED;
                if p.psprites[pos].sy > WEAPONTOP {
                    return;
                }
                p.psprites[pos].sy = WEAPONTOP;
                let rs = self.weaponinfo[p.readyweapon as usize].readystate;
                self.set_psprite(pn, PS_WEAPON, rs);
            }
            Action::Refire => self.a_refire(pn),
            Action::CheckReload => {
                self.check_ammo(pn);
            }
            Action::GunFlash => {
                self.set_mobj_state(mo, st::S_PLAYER_ATTACK_2);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
            }
            Action::LightOff => self.players[pn].extralight = 0,
            Action::Light1 => self.players[pn].extralight = 1,
            Action::Light2 => self.players[pn].extralight = 2,
            Action::Punch => {
                let mut damage = (self.p_random() % 10 + 1) << 1;
                if self.players[pn].powers[PW_STRENGTH] != 0 {
                    damage *= 10;
                }
                let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE);
                self.line_attack(mo, angle, MELEERANGE, slope, damage);
                if let Some(lt) = self.linetarget {
                    self.start_sound(SoundOrigin::Mobj(mo), sfx::PUNCH);
                    let (tx, ty) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
                    let m = &mut self.mobjs[mo as usize];
                    m.angle = point_to_angle2(m.x, m.y, tx, ty);
                }
            }
            Action::Saw => {
                let damage = 2 * (self.p_random() % 10 + 1);
                let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
                self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
                let lt = match self.linetarget {
                    None => {
                        self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWFUL);
                        return;
                    }
                    Some(t) => t,
                };
                self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWHIT);
                let (tx, ty) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
                let m = &mut self.mobjs[mo as usize];
                let angle = point_to_angle2(m.x, m.y, tx, ty);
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
            Action::FireRocket => {
                self.use_ammo(pn, 1);
                self.spawn_player_missile(mo, mt::MT_ROCKET);
            }
            Action::FireBfg => {
                self.use_ammo(pn, 40);
                self.spawn_player_missile(mo, mt::MT_BFG_SHOT);
            }
            Action::FirePlasma => {
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(pn, PS_FLASH, fs + r);
                self.spawn_player_missile(mo, mt::MT_PLASMA_SHOT);
            }
            Action::FirePistol => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::PISTOL);
                self.set_mobj_state(mo, st::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            Action::FireShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::SHOTGN);
                self.set_mobj_state(mo, st::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..7 {
                    self.gun_shot(mo, false);
                }
            }
            Action::FireSuperShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::DSHTGN);
                self.set_mobj_state(mo, st::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 2);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.p_subrandom() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            Action::FireChaingun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::PISTOL);
                let a = self.weaponinfo[self.players[pn].readyweapon as usize].ammo;
                if (0..4).contains(&a) && self.players[pn].ammo[a as usize] == 0 {
                    return;
                }
                self.set_mobj_state(mo, st::S_PLAYER_ATTACK_2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                let off = self.players[pn].psprites[pos].state - st::S_CHAINGUN_FIRE_1;
                self.set_psprite(pn, PS_FLASH, fs + off);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            Action::BfgChargeSound => self.start_sound(SoundOrigin::Mobj(mo), sfx::BFG),
            Action::OpenSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), sfx::DBOPN),
            Action::LoadSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), sfx::DBLOAD),
            Action::CloseSuperShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), sfx::DBCLS);
                self.a_refire(pn);
            }
            _ => {}
        }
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

    pub fn a_bfg_spray(&mut self, mo: MobjId) {
        let target = self.mobjs[mo as usize].target;
        for i in 0..40u32 {
            let an = self.mobjs[mo as usize].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack_opt(target, an, 16 * 64 * FRACUNIT);
            let lt = match self.linetarget {
                Some(t) => t,
                None => continue,
            };
            let (x, y, z) = {
                let t = &self.mobjs[lt as usize];
                (t.x, t.y, t.z.wrapping_add(t.height >> 2))
            };
            self.spawn_mobj(x, y, z, mt::MT_BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, target, target, damage);
        }
    }
}
