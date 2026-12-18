//! Weapon pictures and player attacks (chapter 07 §1-§3).
use super::fixed::*;
use super::info::{mt, Action};
use super::map::{MELEERANGE, MISSILERANGE};
use super::*;

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const S_PLAY: i32 = 149;
const S_PLAY_ATK1: i32 = 154;
const S_PLAY_ATK2: i32 = 155;
const S_SAW: i32 = 67;

impl Game {
    pub fn set_psprite(&mut self, pn: usize, pos: usize, mut stnum: i32) {
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[pn].psprites[pos].state = None;
                break;
            }
            let st = &self.info.states[stnum as usize];
            let (tics, misc1, misc2, action) = (st.tics, st.misc1, st.misc2, st.action);
            {
                let psp = &mut self.players[pn].psprites[pos];
                psp.state = Some(stnum);
                psp.tics = tics;
                if misc1 != 0 {
                    psp.sx = misc1 << FRACBITS;
                    psp.sy = misc2 << FRACBITS;
                }
            }
            if action != Action::None {
                self.psprite_action(pn, pos, action);
                if self.players[pn].psprites[pos].state.is_none() {
                    break;
                }
            }
            let cur = self.players[pn].psprites[pos].state.unwrap();
            stnum = self.info.states[cur as usize].next;
            if self.players[pn].psprites[pos].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 10000 {
                self.fatal("endless weapon state chain");
            }
        }
    }

    fn bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        if p.pendingweapon == WP_CHAINSAW {
            if let Some(mo) = p.mo {
                let s = self.info.sfx_num("sawup") as i32;
                self.s_start_sound(SndOrigin::Mobj(mo), s);
            }
        }
        let p = &mut self.players[pn];
        let newstate = self.info.weapons[p.pendingweapon as usize].upstate;
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[0].sy = WEAPONBOTTOM;
        self.set_psprite(pn, 0, newstate);
    }

    pub fn check_ammo(&mut self, pn: usize) -> bool {
        let shareware = self.edition == Edition::Shareware;
        let doom2 = self.is_doom2();
        let p = &mut self.players[pn];
        let ammo = self.info.weapons[p.readyweapon as usize].ammo;
        let count = if p.readyweapon == WP_BFG {
            40
        } else if p.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || !(0..4).contains(&ammo) || p.ammo[ammo as usize] >= count {
            return true;
        }
        let o = p.weaponowned;
        let a = p.ammo;
        p.pendingweapon = if o[WP_PLASMA as usize] && a[AM_CELL] > 0 && !shareware {
            WP_PLASMA
        } else if o[WP_SUPERSHOTGUN as usize] && a[AM_SHELL] > 2 && doom2 {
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
        let ds = self.info.weapons[p.readyweapon as usize].downstate;
        self.set_psprite(pn, 0, ds);
        false
    }

    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) {
            return;
        }
        let Some(mo) = self.players[pn].mo else { return };
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.info.weapons[self.players[pn].readyweapon as usize].atkstate;
        self.set_psprite(pn, 0, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = self.info.weapons[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, 0, ds);
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            self.players[pn].psprites[i].state = None;
        }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.bring_up_weapon(pn);
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            if let Some(st) = self.players[pn].psprites[i].state {
                if self.players[pn].psprites[i].tics != -1 {
                    self.players[pn].psprites[i].tics -= 1;
                    if self.players[pn].psprites[i].tics == 0 {
                        let next = self.info.states[st as usize].next;
                        self.set_psprite(pn, i, next);
                    }
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[1].sx = p.psprites[0].sx;
        p.psprites[1].sy = p.psprites[0].sy;
    }

    fn bullet_slope(&mut self, mo: usize) {
        let mut an = self.lvl.mobjs[mo].angle;
        self.tm.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.tm.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.tm.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.tm.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.tm.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.lvl.mobjs[mo].angle;
        if !accurate {
            angle = angle.wrapping_add((self.rng.sub() << 18) as u32);
        }
        let s = self.tm.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    fn psnd(&mut self, mo: usize, name: &str) {
        let s = self.info.sfx_num(name) as i32;
        self.s_start_sound(SndOrigin::Mobj(mo), s);
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let p = &mut self.players[pn];
        let a = self.info.weapons[p.readyweapon as usize].ammo;
        if (0..4).contains(&a) {
            p.ammo[a as usize] -= n;
        }
    }

    fn psprite_action(&mut self, pn: usize, pos: usize, action: Action) {
        use Action::*;
        let Some(mo) = self.players[pn].mo else { return };
        match action {
            WeaponReady => {
                let ms = self.lvl.mobjs[mo].state;
                if ms == S_PLAY_ATK1 || ms == S_PLAY_ATK2 {
                    self.set_mobj_state(mo, S_PLAY);
                }
                if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[pos].state == Some(S_SAW) {
                    self.psnd(mo, "sawidl");
                }
                let p = &self.players[pn];
                if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
                    let ds = self.info.weapons[p.readyweapon as usize].downstate;
                    self.set_psprite(pn, 0, ds);
                    return;
                }
                if p.cmd.buttons & BT_ATTACK != 0 {
                    if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                        self.players[pn].attackdown = true;
                        self.fire_weapon(pn);
                        return;
                    }
                } else {
                    self.players[pn].attackdown = false;
                }
                let angle = ((128i32.wrapping_mul(self.leveltime)) & FINEMASK as i32) as usize;
                let p = &mut self.players[pn];
                let bob = p.bob;
                p.psprites[pos].sx = FRACUNIT + fmul(bob, finecosine(angle));
                let a2 = angle & (FINEANGLES / 2 - 1);
                p.psprites[pos].sy = WEAPONTOP + fmul(bob, finesine(a2));
            }
            ReFire => self.a_refire(pn),
            CheckReload => {
                self.check_ammo(pn);
            }
            Lower => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy += 6 * FRACUNIT;
                if p.psprites[pos].sy < WEAPONBOTTOM {
                    return;
                }
                if p.playerstate == PlayerState::Dead {
                    p.psprites[pos].sy = WEAPONBOTTOM;
                    return;
                }
                if p.health == 0 {
                    self.set_psprite(pn, 0, 0);
                    return;
                }
                p.readyweapon = p.pendingweapon;
                self.bring_up_weapon(pn);
            }
            Raise => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy -= 6 * FRACUNIT;
                if p.psprites[pos].sy > WEAPONTOP {
                    return;
                }
                p.psprites[pos].sy = WEAPONTOP;
                let rs = self.info.weapons[p.readyweapon as usize].readystate;
                self.set_psprite(pn, 0, rs);
            }
            GunFlash => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let fs = self.info.weapons[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
            }
            Punch => {
                let mut damage = (self.p_random() % 10 + 1) << 1;
                if self.players[pn].powers[PW_STRENGTH] != 0 {
                    damage *= 10;
                }
                let angle = self.lvl.mobjs[mo].angle.wrapping_add((self.rng.sub() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE);
                self.line_attack(mo, angle, MELEERANGE, slope, damage);
                if let Some(lt) = self.tm.linetarget {
                    self.psnd(mo, "punch");
                    let (m, t) = (&self.lvl.mobjs[mo], &self.lvl.mobjs[lt]);
                    let a = point_to_angle2(m.x, m.y, t.x, t.y);
                    self.lvl.mobjs[mo].angle = a;
                }
            }
            Saw => {
                let damage = 2 * (self.p_random() % 10 + 1);
                let angle = self.lvl.mobjs[mo].angle.wrapping_add((self.rng.sub() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
                self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
                let Some(lt) = self.tm.linetarget else {
                    self.psnd(mo, "sawful");
                    return;
                };
                self.psnd(mo, "sawhit");
                let (m, t) = (&self.lvl.mobjs[mo], &self.lvl.mobjs[lt]);
                let angle = point_to_angle2(m.x, m.y, t.x, t.y);
                let ma = m.angle;
                let d = angle.wrapping_sub(ma);
                let newa = if d > ANG180 {
                    if (d as i32) < -((ANG90 / 20) as i32) {
                        angle.wrapping_add(ANG90 / 21)
                    } else {
                        ma.wrapping_sub(ANG90 / 20)
                    }
                } else if d > ANG90 / 20 {
                    angle.wrapping_sub(ANG90 / 21)
                } else {
                    ma.wrapping_add(ANG90 / 20)
                };
                let m = &mut self.lvl.mobjs[mo];
                m.angle = newa;
                m.flags |= info::mf::JUSTATTACKED;
            }
            FireMissile => {
                self.use_ammo(pn, 1);
                self.spawn_player_missile(mo, mt::ROCKET);
            }
            FireBfg => {
                self.use_ammo(pn, 40);
                self.spawn_player_missile(mo, mt::BFG);
            }
            FirePlasma => {
                self.use_ammo(pn, 1);
                let fs = self.info.weapons[self.players[pn].readyweapon as usize].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(pn, 1, fs + r);
                self.spawn_player_missile(mo, mt::PLASMA);
            }
            FirePistol => {
                self.psnd(mo, "pistol");
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = self.info.weapons[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            FireShotgun => {
                self.psnd(mo, "shotgn");
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = self.info.weapons[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
                self.bullet_slope(mo);
                for _ in 0..7 {
                    self.gun_shot(mo, false);
                }
            }
            FireShotgun2 => {
                self.psnd(mo, "dshtgn");
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 2);
                let fs = self.info.weapons[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, 1, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.lvl.mobjs[mo].angle.wrapping_add((self.rng.sub() << 19) as u32);
                    let slope = self.tm.bulletslope.wrapping_add(self.rng.sub() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            FireCGun => {
                self.psnd(mo, "pistol");
                let a = self.info.weapons[self.players[pn].readyweapon as usize].ammo;
                if (0..4).contains(&a) && self.players[pn].ammo[a as usize] == 0 {
                    return;
                }
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = self.info.weapons[self.players[pn].readyweapon as usize].flashstate;
                let cur = self.players[pn].psprites[pos].state.unwrap_or(0);
                let chain1 = self.chain1_state();
                self.set_psprite(pn, 1, fs + cur - chain1);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            Light0 => self.players[pn].extralight = 0,
            Light1 => self.players[pn].extralight = 1,
            Light2 => self.players[pn].extralight = 2,
            OpenShotgun2 => self.psnd(mo, "dbopn"),
            LoadShotgun2 => self.psnd(mo, "dbload"),
            CloseShotgun2 => {
                self.psnd(mo, "dbcls");
                self.a_refire(pn);
            }
            BfgSound => self.psnd(mo, "bfg"),
            _ => {}
        }
    }

    fn chain1_state(&self) -> i32 {
        self.info.states.iter().position(|s| s.label == "chaingun fire 1").unwrap_or(52) as i32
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
}
