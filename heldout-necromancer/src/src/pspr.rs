//! Player weapons (spec ch07 §1-§2).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;
const AIMRANGE: i32 = 16 * 64 * FRACUNIT;

impl Game {
    fn set_psprite(&mut self, pn: usize, pos: usize, mut st: usize) {
        loop {
            if st == S_NULL {
                self.players[pn].psprites[pos].state = S_NULL;
                return;
            }
            let s = self.states[st];
            let psp = &mut self.players[pn].psprites[pos];
            psp.state = st;
            psp.tics = s.tics;
            if s.misc1 != 0 {
                psp.sx = s.misc1 << 16;
                psp.sy = s.misc2 << 16;
            }
            if s.action != Act::None {
                self.psp_action(pn, pos, s.action);
                if self.players[pn].psprites[pos].state == S_NULL {
                    return;
                }
            }
            let psp = &self.players[pn].psprites[pos];
            st = self.states[psp.state].next;
            if psp.tics != 0 {
                return;
            }
        }
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = &mut self.players[pn].psprites[i];
            if psp.state != S_NULL && psp.tics != -1 {
                psp.tics -= 1;
                if psp.tics == 0 {
                    let next = self.states[psp.state].next;
                    self.set_psprite(pn, i, next);
                }
            }
        }
        let p = &mut self.players[pn].psprites;
        p[1].sx = p[0].sx;
        p[1].sy = p[0].sy;
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.psprites[0].state = S_NULL;
        p.psprites[1].state = S_NULL;
        p.pendingweapon = p.readyweapon;
        self.bring_up_weapon(pn);
    }

    fn bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        let w = p.pendingweapon;
        if w == WP_CHAINSAW {
            let o = Org::Mobj(p.mo);
            self.s_start(o, sfx_sawup);
        }
        let p = &mut self.players[pn];
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[0].sy = WEAPONBOTTOM;
        self.set_psprite(pn, 0, WEAPONINFO[w as usize].up);
    }

    fn winfo(&self, pn: usize) -> &'static WeaponInfo {
        &WEAPONINFO[self.players[pn].readyweapon as usize]
    }

    fn check_ammo(&mut self, pn: usize) -> bool {
        let wi = self.winfo(pn);
        let shareware = self.gamemode == SHAREWARE;
        let commercial = self.commercial();
        let p = &mut self.players[pn];
        let count = match p.readyweapon {
            WP_BFG => 40,
            WP_SUPERSHOTGUN => 2,
            _ => 1,
        };
        let am = wi.ammo as usize;
        if am == AM_NOAMMO || p.ammo[am] >= count {
            return true;
        }
        let own = |w: i32| p.weaponowned[w as usize];
        p.pendingweapon = if own(WP_PLASMA) && p.ammo[AM_CELL] > 0 && !shareware {
            WP_PLASMA
        } else if own(WP_SUPERSHOTGUN) && p.ammo[AM_SHELL] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if own(WP_CHAINGUN) && p.ammo[AM_CLIP] > 0 {
            WP_CHAINGUN
        } else if own(WP_SHOTGUN) && p.ammo[AM_SHELL] > 0 {
            WP_SHOTGUN
        } else if p.ammo[AM_CLIP] > 0 {
            WP_PISTOL
        } else if own(WP_CHAINSAW) {
            WP_CHAINSAW
        } else if own(WP_MISSILE) && p.ammo[AM_MISL] > 0 {
            WP_MISSILE
        } else if own(WP_BFG) && p.ammo[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        self.set_psprite(pn, 0, wi.down);
        false
    }

    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) {
            return;
        }
        let m = self.players[pn].mo;
        self.set_mobj_state(m, S_PLAY_ATK1);
        self.set_psprite(pn, 0, self.winfo(pn).atk);
        self.noise_alert(m, m);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        self.set_psprite(pn, 0, self.winfo(pn).down);
    }

    fn weapon_ready(&mut self, pn: usize, pos: usize) {
        let m = self.players[pn].mo;
        if matches!(self.mo[m].state, S_PLAY_ATK1 | S_PLAY_ATK2) {
            self.set_mobj_state(m, S_PLAY);
        }
        let p = &self.players[pn];
        if p.readyweapon == WP_CHAINSAW && p.psprites[pos].state == S_SAW {
            self.s_start(Org::Mobj(m), sfx_sawidl);
        }
        let p = &mut self.players[pn];
        if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
            self.set_psprite(pn, 0, self.winfo(pn).down);
            return;
        }
        if p.cmd.buttons & BT_ATTACK != 0 {
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                p.attackdown = true;
                self.fire_weapon(pn);
                return;
            }
        } else {
            p.attackdown = false;
        }
        let a = (128 * self.leveltime) as usize & FINEMASK;
        let psp = &mut p.psprites[pos];
        psp.sx = FRACUNIT + fmul(p.bob, cos(a));
        psp.sy = WEAPONTOP + fmul(p.bob, sin(a & 4095));
    }

    fn refire_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            p.refire += 1;
            self.fire_weapon(pn);
        } else {
            p.refire = 0;
            self.check_ammo(pn);
        }
    }

    fn bullet_slope(&mut self, m: usize) {
        let an = self.mo[m].angle;
        for a in [an, an + (1 << 26), an - (1 << 26)] {
            self.mv.bulletslope = self.aim_line_attack(m, a, AIMRANGE);
            if self.mv.linetarget != NIL {
                return;
            }
        }
    }

    fn gun_shot(&mut self, m: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut an = self.mo[m].angle;
        if !accurate {
            an += (self.p_subrandom() << 18) as u32;
        }
        self.line_attack(m, an, MISSILERANGE, self.mv.bulletslope, damage);
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let a = self.winfo(pn).ammo as usize;
        if let Some(a) = self.players[pn].ammo.get_mut(a) {
            *a -= n;
        }
    }

    fn psp_action(&mut self, pn: usize, pos: usize, act: Act) {
        let m = self.players[pn].mo;
        let org = Org::Mobj(m);
        match act {
            Act::WeaponReady => self.weapon_ready(pn, pos),
            Act::ReFire => self.refire_weapon(pn),
            Act::CheckReload => {
                self.check_ammo(pn);
            }
            Act::Lower => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy += 6 * FRACUNIT;
                if p.psprites[pos].sy < WEAPONBOTTOM {
                    return;
                }
                if p.playerstate == PST_DEAD {
                    p.psprites[pos].sy = WEAPONBOTTOM;
                    return;
                }
                if p.health == 0 {
                    self.set_psprite(pn, 0, S_NULL);
                    return;
                }
                p.readyweapon = p.pendingweapon;
                self.bring_up_weapon(pn);
            }
            Act::Raise => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy -= 6 * FRACUNIT;
                if p.psprites[pos].sy > WEAPONTOP {
                    return;
                }
                p.psprites[pos].sy = WEAPONTOP;
                self.set_psprite(pn, 0, self.winfo(pn).ready);
            }
            Act::GunFlash => {
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.set_psprite(pn, 1, self.winfo(pn).flash);
            }
            Act::Light0 => self.players[pn].extralight = 0,
            Act::Light1 => self.players[pn].extralight = 1,
            Act::Light2 => self.players[pn].extralight = 2,
            Act::Punch => {
                let mut d = (self.p_random() % 10 + 1) << 1;
                if self.players[pn].powers[PW_STRENGTH] != 0 {
                    d *= 10;
                }
                let an = self.mo[m].angle + (self.p_subrandom() << 18) as u32;
                let slope = self.aim_line_attack(m, an, MELEERANGE);
                self.line_attack(m, an, MELEERANGE, slope, d);
                let t = self.mv.linetarget;
                if t != NIL {
                    self.s_start(org, sfx_punch);
                    self.mo[m].angle = point_to_angle(self.mo[m].x, self.mo[m].y, self.mo[t].x, self.mo[t].y);
                }
            }
            Act::Saw => self.a_saw(m),
            Act::FireMissile => {
                self.use_ammo(pn, 1);
                self.spawn_player_missile(m, MT_ROCKET);
            }
            Act::FireBFG => {
                self.use_ammo(pn, 40);
                self.spawn_player_missile(m, MT_BFG);
            }
            Act::FirePlasma => {
                self.use_ammo(pn, 1);
                let s = self.winfo(pn).flash + (self.p_random() & 1) as usize;
                self.set_psprite(pn, 1, s);
                self.spawn_player_missile(m, MT_PLASMA);
            }
            Act::FirePistol => {
                self.s_start(org, sfx_pistol);
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                self.set_psprite(pn, 1, self.winfo(pn).flash);
                self.bullet_slope(m);
                self.gun_shot(m, self.players[pn].refire == 0);
            }
            Act::FireShotgun => {
                self.s_start(org, sfx_shotgn);
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                self.set_psprite(pn, 1, self.winfo(pn).flash);
                self.bullet_slope(m);
                for _ in 0..7 {
                    self.gun_shot(m, false);
                }
            }
            Act::FireShotgun2 => {
                self.s_start(org, sfx_dshtgn);
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 2);
                self.set_psprite(pn, 1, self.winfo(pn).flash);
                self.bullet_slope(m);
                for _ in 0..20 {
                    let d = 5 * (self.p_random() % 3 + 1);
                    let an = self.mo[m].angle + (self.p_subrandom() << 19) as u32;
                    let slope = self.mv.bulletslope + (self.p_subrandom() << 5);
                    self.line_attack(m, an, MISSILERANGE, slope, d);
                }
            }
            Act::FireCGun => {
                self.s_start(org, sfx_pistol);
                let a = self.winfo(pn).ammo as usize;
                if self.players[pn].ammo.get(a) == Some(&0) {
                    return;
                }
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let s = self.winfo(pn).flash + self.players[pn].psprites[pos].state - S_CHAIN1;
                self.set_psprite(pn, 1, s);
                self.bullet_slope(m);
                self.gun_shot(m, self.players[pn].refire == 0);
            }
            Act::BFGsound => self.s_start(org, sfx_bfg),
            Act::OpenShotgun2 => self.s_start(org, sfx_dbopn),
            Act::LoadShotgun2 => self.s_start(org, sfx_dbload),
            Act::CloseShotgun2 => {
                self.s_start(org, sfx_dbcls);
                self.refire_weapon(pn);
            }
            _ => {}
        }
    }

    fn a_saw(&mut self, m: usize) {
        let d = 2 * (self.p_random() % 10 + 1);
        let an = self.mo[m].angle + (self.p_subrandom() << 18) as u32;
        let slope = self.aim_line_attack(m, an, MELEERANGE + 1);
        self.line_attack(m, an, MELEERANGE + 1, slope, d);
        let t = self.mv.linetarget;
        if t == NIL {
            self.s_start(Org::Mobj(m), sfx_sawful);
            return;
        }
        self.s_start(Org::Mobj(m), sfx_sawhit);
        let t = self.mo[t];
        let mo = &mut self.mo[m];
        let an = point_to_angle(mo.x, mo.y, t.x, t.y);
        const A20: u32 = ANG90 / 20;
        const A21: u32 = ANG90 / 21;
        let delta = an - mo.angle;
        if delta > ANG180 {
            if delta < A20.wrapping_neg() {
                mo.angle = an + A21;
            } else {
                mo.angle -= A20;
            }
        } else if delta > A20 {
            mo.angle = an - A21;
        } else {
            mo.angle += A20;
        }
        mo.flags |= MF_JUSTATTACKED;
    }

    pub fn a_bfg_spray(&mut self, b: usize) {
        let src = self.mo[b].target;
        if src == NIL {
            return;
        }
        for i in 0..40u32 {
            let an = self.mo[b].angle - ANG90 / 2 + (ANG90 / 40) * i;
            self.aim_line_attack(src, an, AIMRANGE);
            let t = self.mv.linetarget;
            if t == NIL {
                continue;
            }
            let m = self.mo[t];
            self.spawn_mobj(m.x, m.y, m.z + (m.height >> 2), MT_EXTRABFG);
            let mut d = 0;
            for _ in 0..15 {
                d += (self.p_random() & 7) + 1;
            }
            self.damage_mobj(t, src, src, d);
        }
    }
}
