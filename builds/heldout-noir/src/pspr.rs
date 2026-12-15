//! Player weapons (spec 07 §1-2).
use crate::fixed::*;
use crate::game::*;
use crate::pmap::{MELEERANGE, MISSILERANGE};
use crate::tables::*;

const LOWERSPEED: i32 = 6 * FRACUNIT;
const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;
const AIMRANGE: i32 = 16 * 64 * FRACUNIT;

impl Game {
    fn winfo(&self, p: usize) -> WeaponInfo {
        WEAPONINFO[self.players[p].readyweapon as usize]
    }

    pub fn p_set_psprite(&mut self, p: usize, i: usize, st: usize) {
        let mut st = st;
        loop {
            if st == S_NULL {
                self.players[p].psprites[i].state = 0;
                return;
            }
            let s = self.states[st];
            let ps = &mut self.players[p].psprites[i];
            ps.state = st;
            ps.tics = s.tics;
            if s.misc1 != 0 {
                ps.sx = s.misc1 << 16;
                ps.sy = s.misc2 << 16;
            }
            if s.action != Action::None {
                self.psp_action(s.action, p, i);
                if self.players[p].psprites[i].state == 0 {
                    return;
                }
            }
            let ps = &self.players[p].psprites[i];
            st = self.states[ps.state].next;
            if ps.tics != 0 {
                return;
            }
        }
    }

    pub fn p_move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let ps = &mut self.players[p].psprites[i];
            if ps.state != 0 && ps.tics != -1 {
                ps.tics -= 1;
                if ps.tics == 0 {
                    let n = self.states[ps.state].next;
                    self.p_set_psprite(p, i, n);
                }
            }
        }
        let ps = &mut self.players[p].psprites;
        ps[1].sx = ps[0].sx;
        ps[1].sy = ps[0].sy;
    }

    pub fn p_setup_psprites(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.psprites[0].state = 0;
        pl.psprites[1].state = 0;
        pl.pendingweapon = pl.readyweapon;
        self.p_bring_up_weapon(p);
    }

    fn p_bring_up_weapon(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.pendingweapon == WP_NOCHANGE {
            pl.pendingweapon = pl.readyweapon;
        }
        let w = pl.pendingweapon;
        let mo = pl.mo;
        if w == WP_CHAINSAW {
            self.sound(Org::Mo(mo), sfx_sawup);
        }
        let pl = &mut self.players[p];
        pl.pendingweapon = WP_NOCHANGE;
        pl.psprites[0].sy = WEAPONBOTTOM;
        self.p_set_psprite(p, 0, WEAPONINFO[w as usize].up);
    }

    fn p_check_ammo(&mut self, p: usize) -> bool {
        let wi = self.winfo(p);
        let com = self.commercial();
        let share = self.gamemode == GameMode::Shareware;
        let pl = &mut self.players[p];
        let count = match pl.readyweapon {
            WP_BFG => 40,
            WP_SUPERSHOTGUN => 2,
            _ => 1,
        };
        if wi.ammo == AM_NOAMMO || pl.ammo[wi.ammo] >= count {
            return true;
        }
        let own = |w: i32| pl.weaponowned[w as usize];
        pl.pendingweapon = if own(WP_PLASMA) && pl.ammo[AM_CELL] > 0 && !share {
            WP_PLASMA
        } else if own(WP_SUPERSHOTGUN) && pl.ammo[AM_SHELL] > 2 && com {
            WP_SUPERSHOTGUN
        } else if own(WP_CHAINGUN) && pl.ammo[AM_CLIP] > 0 {
            WP_CHAINGUN
        } else if own(WP_SHOTGUN) && pl.ammo[AM_SHELL] > 0 {
            WP_SHOTGUN
        } else if pl.ammo[AM_CLIP] > 0 {
            WP_PISTOL
        } else if own(WP_CHAINSAW) {
            WP_CHAINSAW
        } else if own(WP_MISSILE) && pl.ammo[AM_MISL] > 0 {
            WP_MISSILE
        } else if own(WP_BFG) && pl.ammo[AM_CELL] > 40 && !share {
            WP_BFG
        } else {
            WP_FIST
        };
        self.p_set_psprite(p, 0, wi.down);
        false
    }

    fn p_fire_weapon(&mut self, p: usize) {
        if !self.p_check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo;
        self.p_set_mobj_state(mo, S_PLAY_ATK1);
        let s = self.winfo(p).atk;
        self.p_set_psprite(p, 0, s);
        self.p_noise_alert(mo, mo);
    }

    pub fn p_drop_weapon(&mut self, p: usize) {
        let s = self.winfo(p).down;
        self.p_set_psprite(p, 0, s);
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

    fn use_ammo(&mut self, p: usize, n: i32) {
        let a = self.winfo(p).ammo;
        if a < 4 {
            self.players[p].ammo[a] -= n;
        }
    }

    fn p_bullet_slope(&mut self, mo: usize) {
        let mut an = self.mo[mo].angle;
        self.bulletslope = self.p_aim_line_attack(mo, an, AIMRANGE);
        if self.m.linetarget == NIL {
            an += 1 << 26;
            self.bulletslope = self.p_aim_line_attack(mo, an, AIMRANGE);
            if self.m.linetarget == NIL {
                an -= 2 << 26;
                self.bulletslope = self.p_aim_line_attack(mo, an, AIMRANGE);
            }
        }
    }

    fn p_gun_shot(&mut self, mo: usize, accurate: bool) {
        let d = 5 * (self.p_random() % 3 + 1);
        let mut a = self.mo[mo].angle;
        if !accurate {
            a += (self.p_subrandom() << 18) as u32;
        }
        let s = self.bulletslope;
        self.p_line_attack(mo, a, MISSILERANGE, s, d);
    }

    fn psp_action(&mut self, act: Action, p: usize, i: usize) {
        use Action::*;
        let mo = self.players[p].mo;
        let org = Org::Mo(mo);
        match act {
            A_WeaponReady => {
                let s = self.mo[mo].state;
                if s == S_PLAY_ATK1 || s == S_PLAY_ATK2 {
                    self.p_set_mobj_state(mo, S_PLAY);
                }
                let pl = &self.players[p];
                if pl.readyweapon == WP_CHAINSAW && pl.psprites[i].state == S_SAW {
                    self.sound(org, sfx_sawidl);
                }
                let down = self.winfo(p).down;
                let pl = &mut self.players[p];
                if pl.pendingweapon != WP_NOCHANGE || pl.health == 0 {
                    self.p_set_psprite(p, 0, down);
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
                let a = ((128 * self.leveltime) & FINEMASK) as u32;
                let bob = pl.bob;
                pl.psprites[i].sx = FRACUNIT + fmul(bob, finecosine(a));
                pl.psprites[i].sy = WEAPONTOP + fmul(bob, finesine(a & 4095));
            }
            A_ReFire => self.a_refire(p),
            A_CheckReload => {
                self.p_check_ammo(p);
            }
            A_Lower => {
                let pl = &mut self.players[p];
                let ps = &mut pl.psprites[i];
                ps.sy += LOWERSPEED;
                if ps.sy < WEAPONBOTTOM {
                    return;
                }
                if pl.playerstate == PST_DEAD {
                    ps.sy = WEAPONBOTTOM;
                    return;
                }
                if pl.health == 0 {
                    self.p_set_psprite(p, 0, S_NULL);
                    return;
                }
                pl.readyweapon = pl.pendingweapon;
                self.p_bring_up_weapon(p);
            }
            A_Raise => {
                let ps = &mut self.players[p].psprites[i];
                ps.sy -= LOWERSPEED;
                if ps.sy > WEAPONTOP {
                    return;
                }
                ps.sy = WEAPONTOP;
                let s = self.winfo(p).ready;
                self.p_set_psprite(p, 0, s);
            }
            A_GunFlash => {
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                let s = self.winfo(p).flash;
                self.p_set_psprite(p, 1, s);
            }
            A_Light0 => self.players[p].extralight = 0,
            A_Light1 => self.players[p].extralight = 1,
            A_Light2 => self.players[p].extralight = 2,
            A_Punch => {
                let mut d = (self.p_random() % 10 + 1) << 1;
                if self.players[p].powers[PW_STRENGTH] != 0 {
                    d *= 10;
                }
                let a = self.mo[mo].angle + (self.p_subrandom() << 18) as u32;
                let s = self.p_aim_line_attack(mo, a, MELEERANGE);
                self.p_line_attack(mo, a, MELEERANGE, s, d);
                let t = self.m.linetarget;
                if t != NIL {
                    self.sound(org, sfx_punch);
                    self.mo[mo].angle = point_to_angle2(self.mo[mo].x, self.mo[mo].y, self.mo[t].x, self.mo[t].y);
                }
            }
            A_Saw => {
                let d = 2 * (self.p_random() % 10 + 1);
                let a = self.mo[mo].angle + (self.p_subrandom() << 18) as u32;
                let s = self.p_aim_line_attack(mo, a, MELEERANGE + 1);
                self.p_line_attack(mo, a, MELEERANGE + 1, s, d);
                let t = self.m.linetarget;
                if t == NIL {
                    self.sound(org, sfx_sawful);
                    return;
                }
                self.sound(org, sfx_sawhit);
                let a = point_to_angle2(self.mo[mo].x, self.mo[mo].y, self.mo[t].x, self.mo[t].y);
                let o = &mut self.mo[mo];
                if a - o.angle > ANG180 {
                    if a - o.angle < 0u32 - ANG90 / 20 {
                        o.angle = a + ANG90 / 21;
                    } else {
                        o.angle -= ANG90 / 20;
                    }
                } else if a - o.angle > ANG90 / 20 {
                    o.angle = a - ANG90 / 21;
                } else {
                    o.angle += ANG90 / 20;
                }
                o.flags |= MF_JUSTATTACKED;
            }
            A_FireMissile => {
                self.use_ammo(p, 1);
                self.p_spawn_player_missile(mo, MT_ROCKET);
            }
            A_FireBFG => {
                self.use_ammo(p, 40);
                self.p_spawn_player_missile(mo, MT_BFG);
            }
            A_FirePlasma => {
                self.use_ammo(p, 1);
                let s = self.winfo(p).flash + (self.p_random() & 1) as usize;
                self.p_set_psprite(p, 1, s);
                self.p_spawn_player_missile(mo, MT_PLASMA);
            }
            A_FirePistol => {
                self.sound(org, sfx_pistol);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let s = self.winfo(p).flash;
                self.p_set_psprite(p, 1, s);
                self.p_bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.p_gun_shot(mo, acc);
            }
            A_FireShotgun => {
                self.sound(org, sfx_shotgn);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let s = self.winfo(p).flash;
                self.p_set_psprite(p, 1, s);
                self.p_bullet_slope(mo);
                for _ in 0..7 {
                    self.p_gun_shot(mo, false);
                }
            }
            A_FireShotgun2 => {
                self.sound(org, sfx_dshtgn);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 2);
                let s = self.winfo(p).flash;
                self.p_set_psprite(p, 1, s);
                self.p_bullet_slope(mo);
                for _ in 0..20 {
                    let d = 5 * (self.p_random() % 3 + 1);
                    let a = self.mo[mo].angle + (self.p_subrandom() << 19) as u32;
                    let s = self.bulletslope + (self.p_subrandom() << 5);
                    self.p_line_attack(mo, a, MISSILERANGE, s, d);
                }
            }
            A_FireCGun => {
                self.sound(org, sfx_pistol);
                let wi = self.winfo(p);
                if wi.ammo < 4 && self.players[p].ammo[wi.ammo] == 0 {
                    return;
                }
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let s = wi.flash + self.players[p].psprites[i].state - S_CHAIN1;
                self.p_set_psprite(p, 1, s);
                self.p_bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.p_gun_shot(mo, acc);
            }
            A_BFGsound => self.sound(org, sfx_bfg),
            A_OpenShotgun2 => self.sound(org, sfx_dbopn),
            A_LoadShotgun2 => self.sound(org, sfx_dbload),
            A_CloseShotgun2 => {
                self.sound(org, sfx_dbcls);
                self.a_refire(p);
            }
            _ => {}
        }
    }

    pub fn a_bfg_spray(&mut self, m: usize) {
        let src = self.mo[m].target;
        for i in 0..40 {
            let an = self.mo[m].angle - ANG90 / 2 + (ANG90 / 40) * i;
            self.p_aim_line_attack(src, an, AIMRANGE);
            let t = self.m.linetarget;
            if t == NIL {
                continue;
            }
            let (x, y, z) = (self.mo[t].x, self.mo[t].y, self.mo[t].z + (self.mo[t].height >> 2));
            self.p_spawn_mobj(x, y, z, MT_EXTRABFG);
            let mut d = 0;
            for _ in 0..15 {
                d += (self.p_random() & 7) + 1;
            }
            self.p_damage_mobj(t, src, src, d);
        }
    }
}
