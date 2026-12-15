//! Player weapons (spec/07 §1-2).
use crate::fixed::*;
use crate::game::*;
use crate::mobj::*;
use crate::tables::*;

const LOWERSPEED: i32 = 6 * FRACUNIT;
const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;
const BFGCELLS: i32 = 40;
const AIMRANGE: i32 = 16 * 64 * FRACUNIT;
const PS_WEAPON: usize = 0;
const PS_FLASH: usize = 1;

impl Game {
    fn winfo(&self, p: usize) -> WeaponInfo {
        WEAPONINFO[self.players[p].readyweapon as usize]
    }
    fn pmo(&self, p: usize) -> Mo {
        self.players[p].mo.unwrap()
    }
    pub fn p_set_psprite(&mut self, p: usize, pos: usize, mut st: i32) {
        loop {
            if st == S_NULL {
                self.players[p].psprites[pos].state = None;
                return;
            }
            let state = self.states[st as usize];
            let psp = &mut self.players[p].psprites[pos];
            psp.state = Some(st);
            psp.tics = state.tics;
            if state.misc1 != 0 {
                psp.sx = state.misc1 << 16;
                psp.sy = state.misc2 << 16;
            }
            if state.action != Action::None {
                self.psp_action(p, pos, state.action);
            }
            let psp = &self.players[p].psprites[pos];
            let Some(cur) = psp.state else { return };
            st = self.states[cur as usize].next;
            if psp.tics != 0 {
                return;
            }
        }
    }
    pub fn p_move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let psp = &mut self.players[p].psprites[i];
            if let Some(s) = psp.state {
                if psp.tics != -1 {
                    psp.tics -= 1;
                    if psp.tics == 0 {
                        let next = self.states[s as usize].next;
                        self.p_set_psprite(p, i, next);
                    }
                }
            }
        }
        let ps = &mut self.players[p].psprites;
        ps[PS_FLASH].sx = ps[PS_WEAPON].sx;
        ps[PS_FLASH].sy = ps[PS_WEAPON].sy;
    }
    pub fn p_setup_psprites(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.psprites[0].state = None;
        pl.psprites[1].state = None;
        pl.pendingweapon = pl.readyweapon;
        self.p_bring_up_weapon(p);
    }
    fn p_bring_up_weapon(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.pendingweapon == WP_NOCHANGE {
            pl.pendingweapon = pl.readyweapon;
        }
        let w = pl.pendingweapon;
        if w == WP_CHAINSAW {
            self.sound_mo(self.pmo(p), SFX_SAWUP);
        }
        let pl = &mut self.players[p];
        pl.pendingweapon = WP_NOCHANGE;
        pl.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.p_set_psprite(p, PS_WEAPON, WEAPONINFO[w as usize].upstate);
    }
    fn p_check_ammo(&mut self, p: usize) -> bool {
        let wi = self.winfo(p);
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.commercial();
        let pl = &mut self.players[p];
        let count = match pl.readyweapon {
            WP_BFG => BFGCELLS,
            WP_SUPERSHOTGUN => 2,
            _ => 1,
        };
        if wi.ammo == AM_NOAMMO || pl.ammo[wi.ammo as usize] >= count {
            return true;
        }
        let own = |w: i32| pl.weaponowned[w as usize];
        let ammo = |a: i32| pl.ammo[a as usize];
        pl.pendingweapon = if own(WP_PLASMA) && ammo(AM_CELL) > 0 && !shareware {
            WP_PLASMA
        } else if own(WP_SUPERSHOTGUN) && ammo(AM_SHELL) > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if own(WP_CHAINGUN) && ammo(AM_CLIP) > 0 {
            WP_CHAINGUN
        } else if own(WP_SHOTGUN) && ammo(AM_SHELL) > 0 {
            WP_SHOTGUN
        } else if ammo(AM_CLIP) > 0 {
            WP_PISTOL
        } else if own(WP_CHAINSAW) {
            WP_CHAINSAW
        } else if own(WP_MISSILE) && ammo(AM_MISL) > 0 {
            WP_MISSILE
        } else if own(WP_BFG) && ammo(AM_CELL) > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        self.p_set_psprite(p, PS_WEAPON, wi.downstate);
        false
    }
    fn p_fire_weapon(&mut self, p: usize) {
        if !self.p_check_ammo(p) {
            return;
        }
        let mo = self.pmo(p);
        self.p_set_mobj_state(mo, S_PLAY_ATK1);
        let st = self.winfo(p).atkstate;
        self.p_set_psprite(p, PS_WEAPON, st);
        self.p_noise_alert(mo, mo);
    }
    pub fn p_drop_weapon(&mut self, p: usize) {
        let st = self.winfo(p).downstate;
        self.p_set_psprite(p, PS_WEAPON, st);
    }

    fn psp_action(&mut self, p: usize, pos: usize, a: Action) {
        use Action::*;
        let mo = self.pmo(p);
        match a {
            A_Light0 => self.players[p].extralight = 0,
            A_Light1 => self.players[p].extralight = 1,
            A_Light2 => self.players[p].extralight = 2,
            A_WeaponReady => self.a_weapon_ready(p, pos),
            A_Lower => self.a_lower(p, pos),
            A_Raise => {
                let psp = &mut self.players[p].psprites[pos];
                psp.sy -= LOWERSPEED;
                if psp.sy <= WEAPONTOP {
                    psp.sy = WEAPONTOP;
                    let st = self.winfo(p).readystate;
                    self.p_set_psprite(p, PS_WEAPON, st);
                }
            }
            A_ReFire => self.a_refire(p),
            A_CheckReload => {
                self.p_check_ammo(p);
            }
            A_GunFlash => {
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.flash(p, 0);
            }
            A_Punch => {
                let mut damage = (self.p_random() % 10 + 1) << 1;
                if self.players[p].powers[PW_STRENGTH] != 0 {
                    damage *= 10;
                }
                let an = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.p_aim_line_attack(mo, an, MELEERANGE);
                self.p_line_attack(mo, an, MELEERANGE, slope, damage);
                if let Some(t) = self.tm.linetarget {
                    self.sound_mo(mo, SFX_PUNCH);
                    self.mobjs[mo].angle =
                        point_to_angle(self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[t].x, self.mobjs[t].y);
                }
            }
            A_Saw => self.a_saw(mo),
            A_FireMissile => {
                self.use_ammo(p, 1);
                self.p_spawn_player_missile(mo, MT_ROCKET);
            }
            A_FireBFG => {
                self.use_ammo(p, BFGCELLS);
                self.p_spawn_player_missile(mo, MT_BFG);
            }
            A_FirePlasma => {
                self.use_ammo(p, 1);
                let r = self.p_random() & 1;
                self.flash(p, r);
                self.p_spawn_player_missile(mo, MT_PLASMA);
            }
            A_FirePistol => {
                self.sound_mo(mo, SFX_PISTOL);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                self.flash(p, 0);
                self.p_bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.p_gun_shot(mo, acc);
            }
            A_FireShotgun => {
                self.sound_mo(mo, SFX_SHOTGN);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                self.flash(p, 0);
                self.p_bullet_slope(mo);
                for _ in 0..7 {
                    self.p_gun_shot(mo, false);
                }
            }
            A_FireShotgun2 => {
                self.sound_mo(mo, SFX_DSHTGN);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 2);
                self.flash(p, 0);
                self.p_bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let an = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope + (self.p_subrandom() << 5);
                    self.p_line_attack(mo, an, MISSILERANGE, slope, damage);
                }
            }
            A_FireCGun => {
                self.sound_mo(mo, SFX_PISTOL);
                if self.players[p].ammo[self.winfo(p).ammo as usize] == 0 {
                    return;
                }
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let ofs = self.players[p].psprites[pos].state.unwrap() - S_CHAIN1;
                self.flash(p, ofs);
                self.p_bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.p_gun_shot(mo, acc);
            }
            A_BFGsound => self.sound_mo(mo, SFX_BFG),
            A_OpenShotgun2 => self.sound_mo(mo, SFX_DBOPN),
            A_LoadShotgun2 => self.sound_mo(mo, SFX_DBLOAD),
            A_CloseShotgun2 => {
                self.sound_mo(mo, SFX_DBCLS);
                self.a_refire(p);
            }
            _ => {}
        }
    }
    fn use_ammo(&mut self, p: usize, n: i32) {
        let a = self.winfo(p).ammo;
        // Only the four real ammo types are stored; a patched weapon with no ammo costs nothing.
        if let Some(v) = self.players[p].ammo.get_mut(a as usize) {
            *v -= n;
        }
    }
    fn flash(&mut self, p: usize, ofs: i32) {
        let st = self.winfo(p).flashstate + ofs;
        self.p_set_psprite(p, PS_FLASH, st);
    }
    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.pmo(p);
        if matches!(self.mobjs[mo].state, S_PLAY_ATK1 | S_PLAY_ATK2) {
            self.p_set_mobj_state(mo, S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == Some(S_SAW) {
            self.sound_mo(mo, SFX_SAWIDL);
        }
        let pl = &mut self.players[p];
        if pl.pendingweapon != WP_NOCHANGE || pl.health == 0 {
            self.p_drop_weapon(p);
            return;
        }
        if pl.cmd.buttons & BT_ATTACK != 0 {
            if !pl.attackdown || (pl.readyweapon != WP_MISSILE && pl.readyweapon != WP_BFG) {
                pl.attackdown = true;
                self.p_fire_weapon(p);
                return;
            }
        } else {
            pl.attackdown = false;
        }
        let angle = ((128 * self.leveltime) & FINEMASK) as usize;
        pl.psprites[pos].sx = FRACUNIT + fixed_mul(pl.bob, finecosine(angle));
        pl.psprites[pos].sy = WEAPONTOP + fixed_mul(pl.bob, finesine(angle & 4095));
    }
    fn a_refire(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
            pl.refire += 1;
            self.p_fire_weapon(p);
        } else {
            pl.refire = 0;
            self.p_check_ammo(p);
        }
    }
    fn a_lower(&mut self, p: usize, pos: usize) {
        let pl = &mut self.players[p];
        let psp = &mut pl.psprites[pos];
        psp.sy += LOWERSPEED;
        if psp.sy < WEAPONBOTTOM {
            return;
        }
        if pl.playerstate == PST_DEAD {
            psp.sy = WEAPONBOTTOM;
            return;
        }
        if pl.health == 0 {
            self.p_set_psprite(p, PS_WEAPON, S_NULL);
            return;
        }
        pl.readyweapon = pl.pendingweapon;
        self.p_bring_up_weapon(p);
    }
    fn a_saw(&mut self, mo: Mo) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let an = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.p_aim_line_attack(mo, an, MELEERANGE + 1);
        self.p_line_attack(mo, an, MELEERANGE + 1, slope, damage);
        let Some(t) = self.tm.linetarget else {
            self.sound_mo(mo, SFX_SAWFUL);
            return;
        };
        self.sound_mo(mo, SFX_SAWHIT);
        let an = point_to_angle(self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[t].x, self.mobjs[t].y);
        let m = &mut self.mobjs[mo];
        let d = an.wrapping_sub(m.angle);
        m.angle = if d > ANG180 {
            if d < (ANG90 / 20).wrapping_neg() { an.wrapping_add(ANG90 / 21) } else { m.angle.wrapping_sub(ANG90 / 20) }
        } else if d > ANG90 / 20 {
            an.wrapping_sub(ANG90 / 21)
        } else {
            m.angle.wrapping_add(ANG90 / 20)
        };
        m.flags |= MF_JUSTATTACKED;
    }
    fn p_bullet_slope(&mut self, mo: Mo) {
        let mut an = self.mobjs[mo].angle;
        self.bulletslope = self.p_aim_line_attack(mo, an, AIMRANGE);
        if self.tm.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.p_aim_line_attack(mo, an, AIMRANGE);
            if self.tm.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.p_aim_line_attack(mo, an, AIMRANGE);
            }
        }
    }
    fn p_gun_shot(&mut self, mo: Mo, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut an = self.mobjs[mo].angle;
        if !accurate {
            an = an.wrapping_add((self.p_subrandom() << 18) as u32);
        }
        self.p_line_attack(mo, an, MISSILERANGE, self.bulletslope, damage);
    }
    pub fn a_bfg_spray(&mut self, mo: Mo) {
        let Some(src) = self.mobjs[mo].target else { return };
        let base = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2);
        for i in 0..40 {
            self.p_aim_line_attack(src, base.wrapping_add(ANG90 / 40 * i), AIMRANGE);
            let Some(t) = self.tm.linetarget else { continue };
            let m = &self.mobjs[t];
            let (x, y, z) = (m.x, m.y, m.z + (m.height >> 2));
            self.p_spawn_mobj(x, y, z, MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.p_damage_mobj(t, Some(src), Some(src), damage);
        }
    }
}
