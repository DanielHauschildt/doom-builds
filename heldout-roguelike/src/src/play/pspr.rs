//! Weapon pictures and player attacks (chapter 07 §1-3).
use crate::level::MobjId;
use super::map::sfx;
use super::world::*;
use crate::data::Action;
use crate::fixed::*;
use crate::info::*;

const WEAPONTOP: Fixed = 32 * FRACUNIT;
const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const LOWERSPEED: Fixed = FRACUNIT * 6;
const RAISESPEED: Fixed = FRACUNIT * 6;
const BFGCELLS: i32 = 40;

impl World {
    pub fn set_psprite(&mut self, p: usize, pos: usize, mut stnum: i32) {
        loop {
            if stnum == 0 {
                self.players[p].psprites[pos].state = None;
                break;
            }
            let st = self.info.states[stnum as usize];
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
                self.call_weapon_action(p, pos, st.action);
                if self.players[p].psprites[pos].state.is_none() {
                    break;
                }
            }
            let psp = self.players[p].psprites[pos];
            if psp.tics != 0 {
                break;
            }
            stnum = self.info.states[psp.state.unwrap() as usize].next;
        }
    }

    fn call_weapon_action(&mut self, p: usize, pos: usize, act: Action) {
        use Action::*;
        match act {
            WeaponReady => self.a_weapon_ready(p, pos),
            RaiseWeapon => self.a_raise(p, pos),
            LowerWeapon => self.a_lower(p, pos),
            Refire => self.a_refire(p),
            CheckReload => {
                self.check_ammo(p);
            }
            GunFlash => {
                let mo = self.players[p].mo.unwrap();
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => self.a_punch(p),
            Saw => self.a_saw(p),
            FirePistol => self.a_fire_pistol(p),
            FireShotgun => self.a_fire_shotgun(p),
            FireSuperShotgun => self.a_fire_shotgun2(p),
            FireChaingun => self.a_fire_cgun(p, pos),
            OpenSuperShotgun => self.start_sound_mo(self.players[p].mo, sfx::DBOPN),
            LoadSuperShotgun => self.start_sound_mo(self.players[p].mo, sfx::DBLOAD),
            CloseSuperShotgun => {
                self.start_sound_mo(self.players[p].mo, sfx::DBCLS);
                self.a_refire(p);
            }
            FireRocket => {
                let w = self.players[p].readyweapon as usize;
                let a = self.info.weapons[w].ammo as usize;
                self.players[p].ammo[a] -= 1;
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::ROCKET);
            }
            FirePlasma => {
                let w = self.players[p].readyweapon as usize;
                let a = self.info.weapons[w].ammo as usize;
                self.players[p].ammo[a] -= 1;
                let fs = self.info.weapons[w].flashstate + (self.p_random() & 1);
                self.set_psprite(p, PS_FLASH, fs);
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::PLASMA);
            }
            BfgChargeSound => self.start_sound_mo(self.players[p].mo, sfx::BFG),
            FireBfg => {
                let w = self.players[p].readyweapon as usize;
                let a = self.info.weapons[w].ammo as usize;
                self.players[p].ammo[a] -= BFGCELLS;
                let mo = self.players[p].mo.unwrap();
                self.spawn_player_missile(mo, mt::BFG);
            }
            _ => {}
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            self.start_sound_mo(self.players[p].mo, sfx::SAWUP);
        }
        let newstate = self.info.weapons[self.players[p].pendingweapon as usize].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    /// Returns true if there is enough ammo to shoot.
    pub fn check_ammo(&mut self, p: usize) -> bool {
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.commercial;
        let pl = &mut self.players[p];
        let ammo = self.info.weapons[pl.readyweapon as usize].ammo;
        let count = if pl.readyweapon == WP_BFG {
            BFGCELLS
        } else if pl.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || pl.ammo[ammo as usize] >= count {
            return true;
        }
        loop {
            if pl.weaponowned[WP_PLASMA as usize] && pl.ammo[AM_CELL] != 0 && !shareware {
                pl.pendingweapon = WP_PLASMA;
            } else if pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.ammo[AM_SHELL] > 2 && commercial {
                pl.pendingweapon = WP_SUPERSHOTGUN;
            } else if pl.weaponowned[WP_CHAINGUN as usize] && pl.ammo[AM_CLIP] != 0 {
                pl.pendingweapon = WP_CHAINGUN;
            } else if pl.weaponowned[WP_SHOTGUN as usize] && pl.ammo[AM_SHELL] != 0 {
                pl.pendingweapon = WP_SHOTGUN;
            } else if pl.ammo[AM_CLIP] != 0 {
                pl.pendingweapon = WP_PISTOL;
            } else if pl.weaponowned[WP_CHAINSAW as usize] {
                pl.pendingweapon = WP_CHAINSAW;
            } else if pl.weaponowned[WP_MISSILE as usize] && pl.ammo[AM_MISL] != 0 {
                pl.pendingweapon = WP_MISSILE;
            } else if pl.weaponowned[WP_BFG as usize] && pl.ammo[AM_CELL] > 40 && !shareware {
                pl.pendingweapon = WP_BFG;
            } else {
                pl.pendingweapon = WP_FIST;
            }
            if pl.pendingweapon != WP_NOCHANGE {
                break;
            }
        }
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.info.weapons[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let st = self.mo(mo).state;
        if st == S_PLAY_ATK1 || st == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == Some(67) {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWIDL);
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
        let angle = (128i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bob = self.players[p].bob;
        let psp = &mut self.players[p].psprites[pos];
        psp.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        let angle = angle & 4095;
        psp.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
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
        self.players[p].psprites[pos].sy += LOWERSPEED;
        if self.players[p].psprites[pos].sy < WEAPONBOTTOM {
            return;
        }
        if self.players[p].playerstate == PST_DEAD {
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
        let rs = self.info.weapons[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let mut angle = self.mo(mo).angle;
        angle = angle.wrapping_add((self.rng.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::PUNCH);
            let (x, y) = (self.mo(mo).x, self.mo(mo).y);
            let t = self.mo(lt).clone();
            self.mom(mo).angle = point_to_angle2(x, y, t.x, t.y);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let damage = 2 * (self.p_random() % 10 + 1);
        let mut angle = self.mo(mo).angle;
        angle = angle.wrapping_add((self.rng.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.linetarget else {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWFUL);
            return;
        };
        self.start_sound(SoundOrigin::Mobj(mo), sfx::SAWHIT);
        let m = self.mo(mo).clone();
        let t = self.mo(lt).clone();
        let angle = point_to_angle2(m.x, m.y, t.x, t.y);
        let d = angle.wrapping_sub(m.angle);
        let newangle = if d > ANG180 {
            if (d as i32) < -(ANG90 as i32) / 20 {
                angle.wrapping_add(ANG90 / 21)
            } else {
                m.angle.wrapping_sub(ANG90 / 20)
            }
        } else if d > ANG90 / 20 {
            angle.wrapping_sub(ANG90 / 21)
        } else {
            m.angle.wrapping_add(ANG90 / 20)
        };
        let mm = self.mom(mo);
        mm.angle = newangle;
        mm.flags |= MF_JUSTATTACKED;
    }

    fn bullet_slope(&mut self, mo: MobjId) {
        let an = self.mo(mo).angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            let an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                let an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mo(mo).angle;
        if !accurate {
            angle = angle.wrapping_add((self.rng.p_subrandom() << 18) as u32);
        }
        let s = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    fn a_fire_pistol(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(SoundOrigin::Mobj(mo), sfx::PISTOL);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        let w = self.players[p].readyweapon as usize;
        let a = self.info.weapons[w].ammo as usize;
        self.players[p].ammo[a] -= 1;
        let fs = self.info.weapons[w].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
    }

    fn a_fire_shotgun(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(SoundOrigin::Mobj(mo), sfx::SHOTGN);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        let w = self.players[p].readyweapon as usize;
        let a = self.info.weapons[w].ammo as usize;
        self.players[p].ammo[a] -= 1;
        let fs = self.info.weapons[w].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..7 {
            self.gun_shot(mo, false);
        }
    }

    fn a_fire_shotgun2(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(SoundOrigin::Mobj(mo), sfx::DSHTGN);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        let w = self.players[p].readyweapon as usize;
        let a = self.info.weapons[w].ammo as usize;
        self.players[p].ammo[a] -= 2;
        let fs = self.info.weapons[w].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.p_random() % 3 + 1);
            let mut angle = self.mo(mo).angle;
            angle = angle.wrapping_add((self.rng.p_subrandom() << 19) as u32);
            let slope = self.bulletslope.wrapping_add(self.rng.p_subrandom() << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_fire_cgun(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        self.start_sound(SoundOrigin::Mobj(mo), sfx::PISTOL);
        let w = self.players[p].readyweapon as usize;
        let a = self.info.weapons[w].ammo as usize;
        if self.players[p].ammo[a] == 0 {
            return;
        }
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.players[p].ammo[a] -= 1;
        let cur = self.players[p].psprites[pos].state.unwrap_or(0);
        let fs = self.info.weapons[w].flashstate + cur - 52;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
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
                        let next = self.info.states[st as usize].next;
                        self.set_psprite(p, i, next);
                    }
                }
            }
        }
        let w = self.players[p].psprites[PS_WEAPON];
        self.players[p].psprites[PS_FLASH].sx = w.sx;
        self.players[p].psprites[PS_FLASH].sy = w.sy;
    }
}
