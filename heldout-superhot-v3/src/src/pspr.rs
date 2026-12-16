//! Player weapon sprites and weapon actions (spec/07 sections 1-2).
use crate::game::Game;
use crate::math::*;
use crate::mobj::*;
use crate::tables::*;
use crate::types::*;

const LOWERSPEED: i32 = 6 * FRACUNIT;
const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;
const BFGCELLS: i32 = 40;
const PS_WEAPON: usize = 0;
const PS_FLASH: usize = 1;

impl Game {
    pub fn p_set_psprite(&mut self, pn: usize, pos: usize, stnum: usize) {
        let mut stnum = stnum;
        loop {
            if stnum == S_NULL {
                self.players[pn].psprites[pos].state = NIL;
                break;
            }
            let st = self.states[stnum];
            let psp = &mut self.players[pn].psprites[pos];
            psp.state = stnum;
            psp.tics = st.tics;
            if st.misc1 != 0 {
                psp.sx = st.misc1 << 16;
                psp.sy = st.misc2 << 16;
            }
            if st.action != A::None {
                self.psp_action(st.action, pn, pos);
                if self.players[pn].psprites[pos].state == NIL {
                    break;
                }
            }
            let psp = &self.players[pn].psprites[pos];
            stnum = self.states[psp.state].next;
            if psp.tics != 0 {
                break;
            }
        }
    }

    pub fn p_move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = &mut self.players[pn].psprites[i];
            if psp.state != NIL && psp.tics != -1 {
                psp.tics -= 1;
                if psp.tics == 0 {
                    let n = self.states[psp.state].next;
                    self.p_set_psprite(pn, i, n);
                }
            }
        }
        let p = &mut self.players[pn].psprites;
        p[PS_FLASH].sx = p[PS_WEAPON].sx;
        p[PS_FLASH].sy = p[PS_WEAPON].sy;
    }

    pub fn p_setup_psprites(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.psprites[0].state = NIL;
        p.psprites[1].state = NIL;
        p.pendingweapon = p.readyweapon;
        self.p_bring_up_weapon(pn);
    }

    fn p_bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        let w = p.pendingweapon;
        if w == WP_CHAINSAW {
            let mo = p.mo;
            self.s_start(Origin::Mobj(mo), sfx_sawup);
        }
        let p = &mut self.players[pn];
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.p_set_psprite(pn, PS_WEAPON, WEAPONINFO[w].up);
    }

    fn p_check_ammo(&mut self, pn: usize) -> bool {
        let (mode, p) = (self.mode, &mut self.players[pn]);
        let ammo = WEAPONINFO[p.readyweapon].ammo;
        let count = match p.readyweapon {
            WP_BFG => BFGCELLS,
            WP_SUPERSHOTGUN => 2,
            _ => 1,
        };
        if ammo == 5 || p.ammo[ammo] >= count {
            return true;
        }
        let o = &p.weaponowned;
        let a = &p.ammo;
        let ns = mode != GameMode::Shareware;
        p.pendingweapon = if o[WP_PLASMA] && a[2] > 0 && ns {
            WP_PLASMA
        } else if o[WP_SUPERSHOTGUN] && a[1] > 2 && mode == GameMode::Commercial {
            WP_SUPERSHOTGUN
        } else if o[WP_CHAINGUN] && a[0] > 0 {
            WP_CHAINGUN
        } else if o[WP_SHOTGUN] && a[1] > 0 {
            WP_SHOTGUN
        } else if a[0] > 0 {
            WP_PISTOL
        } else if o[WP_CHAINSAW] {
            WP_CHAINSAW
        } else if o[WP_MISSILE] && a[3] > 0 {
            WP_MISSILE
        } else if o[WP_BFG] && a[2] > 40 && ns {
            WP_BFG
        } else {
            WP_FIST
        };
        self.p_drop_weapon(pn);
        false
    }

    fn p_fire_weapon(&mut self, pn: usize) {
        if !self.p_check_ammo(pn) {
            return;
        }
        let m = self.players[pn].mo;
        self.p_set_mobj_state(m, S_PLAY_ATK1);
        self.p_set_psprite(pn, PS_WEAPON, WEAPONINFO[self.players[pn].readyweapon].atk);
        self.p_noise_alert(m, m);
    }

    pub fn p_drop_weapon(&mut self, pn: usize) {
        self.p_set_psprite(pn, PS_WEAPON, WEAPONINFO[self.players[pn].readyweapon].down);
    }

    fn psp_action(&mut self, a: A, pn: usize, pos: usize) {
        let m = self.players[pn].mo;
        let o = Origin::Mobj(m);
        match a {
            A::WeaponReady => self.a_weapon_ready(pn, pos),
            A::ReFire => self.a_refire(pn),
            A::CheckReload => {
                self.p_check_ammo(pn);
            }
            A::Lower => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy += LOWERSPEED;
                if p.psprites[pos].sy < WEAPONBOTTOM {
                    return;
                }
                if p.playerstate == PState::Dead {
                    p.psprites[pos].sy = WEAPONBOTTOM;
                    return;
                }
                if p.health == 0 {
                    self.p_set_psprite(pn, PS_WEAPON, S_NULL);
                    return;
                }
                p.readyweapon = p.pendingweapon;
                self.p_bring_up_weapon(pn);
            }
            A::Raise => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy -= LOWERSPEED;
                if p.psprites[pos].sy > WEAPONTOP {
                    return;
                }
                p.psprites[pos].sy = WEAPONTOP;
                let s = WEAPONINFO[p.readyweapon].ready;
                self.p_set_psprite(pn, PS_WEAPON, s);
            }
            A::GunFlash => {
                self.p_set_mobj_state(m, S_PLAY_ATK2);
                self.p_set_psprite(pn, PS_FLASH, WEAPONINFO[self.players[pn].readyweapon].flash);
            }
            A::Light0 => self.players[pn].extralight = 0,
            A::Light1 => self.players[pn].extralight = 1,
            A::Light2 => self.players[pn].extralight = 2,
            A::Punch => {
                let mut damage = (self.p_random() % 10 + 1) << 1;
                if self.players[pn].powers[PW_STRENGTH] != 0 {
                    damage *= 10;
                }
                let angle = self.mo[m].angle.wrapping_add((self.p_random_diff() << 18) as u32);
                let slope = self.p_aim_line_attack(m, angle, MELEERANGE);
                self.p_line_attack(m, angle, MELEERANGE, slope, damage);
                if self.linetarget != NIL {
                    self.s_start(o, sfx_punch);
                    let (a, t) = (&self.mo[m], &self.mo[self.linetarget]);
                    self.mo[m].angle = point_to_angle2(a.x, a.y, t.x, t.y);
                }
            }
            A::Saw => self.a_saw(pn),
            A::FireMissile => {
                self.use_ammo(pn, 1);
                self.p_spawn_player_missile(m, MT_ROCKET);
            }
            A::FireBFG => {
                self.use_ammo(pn, BFGCELLS);
                self.p_spawn_player_missile(m, MT_BFG);
            }
            A::FirePlasma => {
                self.use_ammo(pn, 1);
                let f = WEAPONINFO[self.players[pn].readyweapon].flash + (self.p_random() & 1) as usize;
                self.p_set_psprite(pn, PS_FLASH, f);
                self.p_spawn_player_missile(m, MT_PLASMA);
            }
            A::FirePistol => {
                self.s_start(o, sfx_pistol);
                self.p_set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                self.p_set_psprite(pn, PS_FLASH, WEAPONINFO[self.players[pn].readyweapon].flash);
                self.p_bullet_slope(m);
                let acc = self.players[pn].refire == 0;
                self.p_gun_shot(m, acc);
            }
            A::FireShotgun => {
                self.s_start(o, sfx_shotgn);
                self.p_set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                self.p_set_psprite(pn, PS_FLASH, WEAPONINFO[self.players[pn].readyweapon].flash);
                self.p_bullet_slope(m);
                for _ in 0..7 {
                    self.p_gun_shot(m, false);
                }
            }
            A::FireShotgun2 => {
                self.s_start(o, sfx_dshtgn);
                self.p_set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 2);
                self.p_set_psprite(pn, PS_FLASH, WEAPONINFO[self.players[pn].readyweapon].flash);
                self.p_bullet_slope(m);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mo[m].angle.wrapping_add((self.p_random_diff() << 19) as u32);
                    let slope = self.bulletslope + (self.p_random_diff() << 5);
                    self.p_line_attack(m, angle, MISSILERANGE, slope, damage);
                }
            }
            A::FireCGun => {
                self.s_start(o, sfx_pistol);
                let w = &WEAPONINFO[self.players[pn].readyweapon];
                if self.players[pn].ammo[w.ammo] == 0 {
                    return;
                }
                self.p_set_mobj_state(m, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let f = w.flash + self.players[pn].psprites[pos].state - S_CHAIN1;
                self.p_set_psprite(pn, PS_FLASH, f);
                self.p_bullet_slope(m);
                let acc = self.players[pn].refire == 0;
                self.p_gun_shot(m, acc);
            }
            A::BFGsound => self.s_start(o, sfx_bfg),
            A::OpenShotgun2 => self.s_start(o, sfx_dbopn),
            A::LoadShotgun2 => self.s_start(o, sfx_dbload),
            A::CloseShotgun2 => {
                self.s_start(o, sfx_dbcls);
                self.a_refire(pn);
            }
            _ => {}
        }
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let p = &mut self.players[pn];
        let a = WEAPONINFO[p.readyweapon].ammo;
        if a < 4 {
            p.ammo[a] -= n;
        }
    }

    fn a_weapon_ready(&mut self, pn: usize, pos: usize) {
        let m = self.players[pn].mo;
        if self.mo[m].state == S_PLAY_ATK1 || self.mo[m].state == S_PLAY_ATK2 {
            self.p_set_mobj_state(m, S_PLAY);
        }
        if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[pos].state == S_SAW {
            self.s_start(Origin::Mobj(m), sfx_sawidl);
        }
        let p = &mut self.players[pn];
        if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
            self.p_drop_weapon(pn);
            return;
        }
        if p.cmd.buttons & BT_ATTACK != 0 {
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                p.attackdown = true;
                self.p_fire_weapon(pn);
                return;
            }
        } else {
            p.attackdown = false;
        }
        let angle = 128i32.wrapping_mul(self.leveltime) as usize & FINEMASK;
        let psp = &mut p.psprites[pos];
        psp.sx = FRACUNIT + fixed_mul(p.bob, finecosine(angle));
        psp.sy = WEAPONTOP + fixed_mul(p.bob, finesine(angle & 4095));
    }

    fn a_refire(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            p.refire += 1;
            self.p_fire_weapon(pn);
        } else {
            p.refire = 0;
            self.p_check_ammo(pn);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let m = self.players[pn].mo;
        let damage = 2 * (self.p_random() % 10 + 1);
        let angle = self.mo[m].angle.wrapping_add((self.p_random_diff() << 18) as u32);
        let slope = self.p_aim_line_attack(m, angle, MELEERANGE + 1);
        self.p_line_attack(m, angle, MELEERANGE + 1, slope, damage);
        if self.linetarget == NIL {
            self.s_start(Origin::Mobj(m), sfx_sawful);
            return;
        }
        self.s_start(Origin::Mobj(m), sfx_sawhit);
        let (tx, ty) = (self.mo[self.linetarget].x, self.mo[self.linetarget].y);
        let mo = &mut self.mo[m];
        let angle = point_to_angle2(mo.x, mo.y, tx, ty);
        let d = angle.wrapping_sub(mo.angle);
        mo.angle = if d > ANG180 {
            if d < 0u32.wrapping_sub(ANG90 / 20) {
                angle.wrapping_add(ANG90 / 21)
            } else {
                mo.angle.wrapping_sub(ANG90 / 20)
            }
        } else if d > ANG90 / 20 {
            angle.wrapping_sub(ANG90 / 21)
        } else {
            mo.angle.wrapping_add(ANG90 / 20)
        };
        mo.flags |= MF_JUSTATTACKED;
    }

    fn p_bullet_slope(&mut self, m: usize) {
        const R: i32 = 16 * 64 * FRACUNIT;
        let mut an = self.mo[m].angle;
        self.bulletslope = self.p_aim_line_attack(m, an, R);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.p_aim_line_attack(m, an, R);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.p_aim_line_attack(m, an, R);
            }
        }
    }

    fn p_gun_shot(&mut self, m: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mo[m].angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_random_diff() << 18) as u32);
        }
        self.p_line_attack(m, angle, MISSILERANGE, self.bulletslope, damage);
    }

    pub fn a_bfg_spray(&mut self, m: usize) {
        for i in 0..40u32 {
            let an = self.mo[m].angle.wrapping_sub(ANG90 / 2).wrapping_add(ANG90 / 40 * i);
            let src = self.mo[m].target;
            self.p_aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let t = self.linetarget;
            if t == NIL {
                continue;
            }
            let (x, y, z) = (self.mo[t].x, self.mo[t].y, self.mo[t].z + (self.mo[t].height >> 2));
            self.p_spawn_mobj(x, y, z, MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.p_damage_mobj(t, src, src, damage);
        }
    }
}
