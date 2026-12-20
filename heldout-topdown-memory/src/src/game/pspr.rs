//! Weapons (p_pspr). In this variant bullets aim once, straight along the body's angle.

use super::*;

pub const LOWERSPEED: Fixed = FRACUNIT * 6;
pub const RAISESPEED: Fixed = FRACUNIT * 6;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;

impl Game {
    /// P_SetPsprite
    pub fn set_psprite(&mut self, p: usize, position: usize, mut stnum: usize) {
        loop {
            if stnum == S_NULL {
                self.players[p].psprites[position].state = None;
                break;
            }
            let st = self.info.states[stnum];
            {
                let psp = &mut self.players[p].psprites[position];
                psp.state = Some(stnum);
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.weapon_action(st.action, p, position);
                if self.players[p].psprites[position].state.is_none() {
                    break;
                }
            }
            let cur = self.players[p].psprites[position].state.unwrap();
            stnum = self.info.states[cur].nextstate;
            if self.players[p].psprites[position].tics != 0 {
                break;
            }
        }
    }

    fn weapon_action(&mut self, a: Action, p: usize, psp: usize) {
        use Action::*;
        match a {
            Light0 => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            WeaponReady => self.a_weapon_ready(p, psp),
            Lower => self.a_lower(p, psp),
            Raise => self.a_raise(p, psp),
            Punch => self.a_punch(p),
            ReFire => self.a_refire_weapon(p),
            FirePistol => self.a_fire_bullets(p, 0),
            FireShotgun => self.a_fire_bullets(p, 1),
            FireShotgun2 => self.a_fire_bullets(p, 2),
            FireCGun => self.a_fire_bullets(p, 3),
            CheckReload => {
                self.check_ammo(p);
            }
            OpenShotgun2 => self.player_sound(p, SFX_DBOPN),
            LoadShotgun2 => self.player_sound(p, SFX_DBLOAD),
            CloseShotgun2 => {
                self.player_sound(p, SFX_DBCLS);
                self.a_refire_weapon(p);
            }
            GunFlash => {
                if let Some(mo) = self.players[p].mo {
                    self.set_mobj_state(mo, S_PLAY_ATK2);
                }
                let fs = self.info.weapons[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            FireMissile => {
                self.use_ammo(p, 1);
                if let Some(mo) = self.players[p].mo {
                    self.spawn_player_missile(mo, MT_ROCKET);
                }
            }
            Saw => self.a_saw(p),
            FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon].flashstate;
                let r = (self.p_random() & 1) as usize;
                self.set_psprite(p, PS_FLASH, fs + r);
                if let Some(mo) = self.players[p].mo {
                    self.spawn_player_missile(mo, MT_PLASMA);
                }
            }
            BFGsound => self.player_sound(p, SFX_BFG),
            FireBFG => {
                let n = self.info.misc.bfg_cells_per_shot;
                self.use_ammo(p, n);
                if let Some(mo) = self.players[p].mo {
                    self.spawn_player_missile(mo, MT_BFG);
                }
            }
            // object actions called from a weapon state: run them on the body
            other => {
                if let Some(mo) = self.players[p].mo {
                    self.mobj_action(other, mo);
                }
            }
        }
    }

    fn player_sound(&mut self, p: usize, sfx: usize) {
        if let Some(mo) = self.players[p].mo {
            self.mobj_sound(mo, sfx);
        }
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let a = self.info.weapons[self.players[p].readyweapon].ammo;
        if a < 4 {
            self.players[p].ammo[a] -= n;
        }
    }

    /// P_BringUpWeapon
    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            self.player_sound(p, SFX_SAWUP);
        }
        let newstate = self.info.weapons[self.players[p].pendingweapon.min(8)].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    /// P_CheckAmmo
    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.info.weapons[pl.readyweapon].ammo;
        let count = if pl.readyweapon == WP_BFG {
            self.info.misc.bfg_cells_per_shot
        } else if pl.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || ammo >= 4 || pl.ammo[ammo] >= count {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.is_commercial();
        let pl = &mut self.players[p];
        pl.pendingweapon = if pl.weaponowned[WP_PLASMA] && pl.ammo[AM_CELL] != 0 && !shareware {
            WP_PLASMA
        } else if pl.weaponowned[WP_SUPERSHOTGUN] && pl.ammo[AM_SHELL] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if pl.weaponowned[WP_CHAINGUN] && pl.ammo[AM_CLIP] != 0 {
            WP_CHAINGUN
        } else if pl.weaponowned[WP_SHOTGUN] && pl.ammo[AM_SHELL] != 0 {
            WP_SHOTGUN
        } else if pl.ammo[AM_CLIP] != 0 {
            WP_PISTOL
        } else if pl.weaponowned[WP_CHAINSAW] {
            WP_CHAINSAW
        } else if pl.weaponowned[WP_MISSILE] && pl.ammo[AM_MISL] != 0 {
            WP_MISSILE
        } else if pl.weaponowned[WP_BFG] && pl.ammo[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        let ds = self.info.weapons[self.players[p].readyweapon].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    /// P_FireWeapon
    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let Some(mo) = self.players[p].mo else { return };
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.info.weapons[self.players[p].readyweapon].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    /// P_DropWeapon
    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.info.weapons[self.players[p].readyweapon].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, psp: usize) {
        let Some(mo) = self.players[p].mo else { return };
        let st = self.mo(mo).state;
        if st == S_PLAY_ATK1 || st == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        let pl = &self.players[p];
        if pl.readyweapon == WP_CHAINSAW && pl.psprites[psp].state == Some(S_SAW) {
            self.mobj_sound(mo, SFX_SAWIDL);
        }
        let pl = &self.players[p];
        if pl.pendingweapon != WP_NOCHANGE || pl.health == 0 {
            let ds = self.info.weapons[pl.readyweapon].downstate;
            self.set_psprite(p, PS_WEAPON, ds);
            return;
        }
        if pl.cmd.buttons & BT_ATTACK != 0 {
            if !pl.attackdown || (pl.readyweapon != WP_MISSILE && pl.readyweapon != WP_BFG) {
                self.players[p].attackdown = true;
                self.fire_weapon(p);
                return;
            }
        } else {
            self.players[p].attackdown = false;
        }
        let angle = ((128 * self.leveltime) as usize) & FINEMASK;
        let bob = self.players[p].bob;
        let ps = &mut self.players[p].psprites[psp];
        ps.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        let angle = angle & (FINEANGLES / 2 - 1);
        ps.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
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

    fn a_lower(&mut self, p: usize, psp: usize) {
        self.players[p].psprites[psp].sy += LOWERSPEED;
        if self.players[p].psprites[psp].sy < WEAPONBOTTOM {
            return;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.players[p].psprites[psp].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[p].health == 0 {
            self.set_psprite(p, PS_WEAPON, S_NULL);
            return;
        }
        self.players[p].readyweapon = self.players[p].pendingweapon.min(8);
        self.bring_up_weapon(p);
    }

    fn a_raise(&mut self, p: usize, psp: usize) {
        self.players[p].psprites[psp].sy -= RAISESPEED;
        if self.players[p].psprites[psp].sy > WEAPONTOP {
            return;
        }
        self.players[p].psprites[psp].sy = WEAPONTOP;
        let rs = self.info.weapons[self.players[p].readyweapon].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, p: usize) {
        let Some(mo) = self.players[p].mo else { return };
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let a = self.p_random();
        let b = self.p_random();
        let angle = self.mo(mo).angle.wrapping_add(((a - b) << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.mobj_sound(mo, SFX_PUNCH);
            let (m, t) = (self.mo(mo).clone(), self.mo(lt).clone());
            self.mo_mut(mo).angle = point_to_angle2(m.x, m.y, t.x, t.y);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let Some(mo) = self.players[p].mo else { return };
        let damage = 2 * (self.p_random() % 10 + 1);
        let a = self.p_random();
        let b = self.p_random();
        let angle = self.mo(mo).angle.wrapping_add(((a - b) << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.linetarget else {
            self.mobj_sound(mo, SFX_SAWFUL);
            return;
        };
        self.mobj_sound(mo, SFX_SAWHIT);
        let (m, t) = (self.mo(mo).clone(), self.mo(lt).clone());
        let angle = point_to_angle2(m.x, m.y, t.x, t.y);
        let ma = m.angle;
        let d = angle.wrapping_sub(ma);
        let newa = if d > ANG180 {
            if d < 0u32.wrapping_sub(ANG90 / 20) {
                angle.wrapping_add(ANG90 / 21)
            } else {
                ma.wrapping_sub(ANG90 / 20)
            }
        } else if d > ANG90 / 20 {
            angle.wrapping_sub(ANG90 / 21)
        } else {
            ma.wrapping_add(ANG90 / 20)
        };
        let mm = self.mo_mut(mo);
        mm.angle = newa;
        mm.flags |= MF_JUSTATTACKED;
    }

    /// Pistol (0), shotgun (1), super shotgun (2), chaingun (3).
    fn a_fire_bullets(&mut self, p: usize, kind: i32) {
        let Some(mo) = self.players[p].mo else { return };
        match kind {
            0 | 3 => self.mobj_sound(mo, SFX_PISTOL),
            1 => self.mobj_sound(mo, SFX_SHOTGN),
            _ => self.mobj_sound(mo, SFX_DSHTGN),
        }
        let ready = self.players[p].readyweapon;
        let ammo = self.info.weapons[ready].ammo;
        if kind == 3 && ammo < 4 && self.players[p].ammo[ammo] == 0 {
            return;
        }
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(p, if kind == 2 { 2 } else { 1 });
        let mut fs = self.info.weapons[ready].flashstate;
        if kind == 3 {
            if let Some(st) = self.players[p].psprites[PS_WEAPON].state {
                fs = (fs + st).wrapping_sub(S_CHAIN1);
            }
        }
        self.set_psprite(p, PS_FLASH, fs);
        // P_BulletSlope of this variant: one aim straight ahead, 0 if nothing was found
        let an = self.mo(mo).angle;
        let slope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        match kind {
            0 | 3 => {
                let accurate = self.players[p].refire == 0;
                self.gun_shot(mo, accurate, slope);
            }
            1 => {
                for _ in 0..7 {
                    self.gun_shot(mo, false, slope);
                }
            }
            _ => {
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let a = self.p_random();
                    let b = self.p_random();
                    let angle = self.mo(mo).angle.wrapping_add(((a - b) << 19) as u32);
                    let a = self.p_random();
                    let b = self.p_random();
                    self.line_attack(mo, angle, MISSILERANGE, slope + ((a - b) << 5), damage);
                }
            }
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool, slope: Fixed) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mo(mo).angle;
        if !accurate {
            let a = self.p_random();
            let b = self.p_random();
            angle = angle.wrapping_add(((a - b) << 18) as u32);
        }
        self.line_attack(mo, angle, MISSILERANGE, slope, damage);
    }

    /// P_SetupPsprites
    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 {
            self.players[p].psprites[i].state = None;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }

    /// P_MovePsprites
    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            if let Some(st) = self.players[p].psprites[i].state {
                let psp = &mut self.players[p].psprites[i];
                if psp.tics != -1 {
                    psp.tics -= 1;
                    if psp.tics == 0 {
                        let ns = self.info.states[st].nextstate;
                        self.set_psprite(p, i, ns);
                    }
                }
            }
        }
        let (sx, sy) = (self.players[p].psprites[0].sx, self.players[p].psprites[0].sy);
        self.players[p].psprites[1].sx = sx;
        self.players[p].psprites[1].sy = sy;
    }
}
