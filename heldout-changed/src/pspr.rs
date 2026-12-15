//! Weapons (chapter 07 §1 to §3)
use crate::data::*;
use crate::game::*;
use crate::mobj::*;

const BOTTOM: i32 = 128 * FU;
const TOP: i32 = 32 * FU;
const NOCHANGE: i32 = 10;

impl Game {
    pub fn set_psprite(&mut self, p: usize, i: usize, st: i32) {
        let mut st = st;
        loop {
            if st == 0 {
                self.players[p].psp[i].state = 0;
                return;
            }
            let s = &self.d.states[st as usize];
            let (act, tics, m1, m2) = (s.act, s.tics, s.misc1, s.misc2);
            let ps = &mut self.players[p].psp[i];
            ps.state = st;
            ps.tics = tics;
            if m1 != 0 {
                ps.sx = m1 << 16;
                ps.sy = m2 << 16;
            }
            if act != Act::None {
                self.weapon_action(p, i, act);
                if self.players[p].psp[i].state == 0 {
                    return;
                }
            }
            let ps = &self.players[p].psp[i];
            st = self.d.states[ps.state as usize].next;
            if ps.tics != 0 {
                return;
            }
        }
    }
    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let ps = &mut self.players[p].psp[i];
            if ps.state != 0 && ps.tics != -1 {
                ps.tics -= 1;
                if ps.tics == 0 {
                    let n = self.d.states[ps.state as usize].next;
                    self.set_psprite(p, i, n);
                }
            }
        }
        let (x, y) = (self.players[p].psp[0].sx, self.players[p].psp[0].sy);
        self.players[p].psp[1].sx = x;
        self.players[p].psp[1].sy = y;
    }
    pub fn setup_psprites(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.psp[0].state = 0;
        pl.psp[1].state = 0;
        pl.pending = pl.ready;
        self.bring_up_weapon(p);
    }
    fn bring_up_weapon(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.pending == NOCHANGE {
            pl.pending = pl.ready;
        }
        let w = pl.pending;
        pl.pending = NOCHANGE;
        pl.psp[0].sy = BOTTOM;
        if w == 7 {
            let o = Org::Mobj(pl.mo);
            self.sound(o, "sawup");
        }
        let up = self.d.weapons[w as usize].up;
        self.set_psprite(p, 0, up);
    }
    pub fn drop_weapon(&mut self, p: usize) {
        let d = self.d.weapons[self.players[p].ready as usize].down;
        self.set_psprite(p, 0, d);
    }
    fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let am = self.d.weapons[pl.ready as usize].ammo;
        let need = match pl.ready {
            6 => 40,
            8 => 2,
            _ => 1,
        };
        if !(0..4).contains(&am) || pl.ammo[am as usize] >= need {
            return true;
        }
        let sw = self.edition == Edition::Shareware;
        let o = &pl.owned;
        let a = &pl.ammo;
        let n = if o[5] && a[2] > 0 && !sw {
            5
        } else if o[8] && a[1] > 2 && self.doom2() {
            8
        } else if o[3] && a[0] > 0 {
            3
        } else if o[2] && a[1] > 0 {
            2
        } else if a[0] > 0 {
            1
        } else if o[7] {
            7
        } else if o[4] && a[3] > 0 {
            4
        } else if o[6] && a[2] > 40 && !sw {
            6
        } else {
            0
        };
        self.players[p].pending = n;
        self.drop_weapon(p);
        false
    }
    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo as usize;
        self.set_state(mo, 154);
        let a = self.d.weapons[self.players[p].ready as usize].atk;
        self.set_psprite(p, 0, a);
        self.noise_alert(mo, mo);
    }
    fn use_ammo(&mut self, p: usize, n: i32) {
        let am = self.d.weapons[self.players[p].ready as usize].ammo;
        if (0..4).contains(&am) {
            self.players[p].ammo[am as usize] -= n;
        }
    }
    fn flash(&mut self, p: usize, plus: i32) {
        let f = self.d.weapons[self.players[p].ready as usize].flash;
        self.set_psprite(p, 1, f + plus);
    }
    fn bullet_slope(&mut self, m: usize) {
        let mut an = self.mobjs[m].angle;
        let r = 1024 * FU;
        self.bulletslope = self.aim_line_attack(m as i32, an, r);
        if self.linetarget == NONE {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(m as i32, an, r);
            if self.linetarget == NONE {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(m as i32, an, r);
            }
        }
    }
    fn gun_shot(&mut self, m: usize, accurate: bool) {
        let d = self.roll(PISTOL_ROLL.0, PISTOL_ROLL.1);
        let mut an = self.mobjs[m].angle;
        if !accurate {
            an = an.wrapping_add(self.spread(18) as u32);
        }
        let s = self.bulletslope;
        self.line_attack(m, an, 2048 * FU, s, d);
    }

    fn weapon_action(&mut self, p: usize, i: usize, a: Act) {
        let mo = self.players[p].mo;
        let m = mo as usize;
        let org = Org::Mobj(mo);
        match a {
            Act::WeaponReady => {
                if matches!(self.mobjs[m].state, 154 | 155) {
                    self.set_state(m, 149);
                }
                if self.players[p].ready == 7 && self.players[p].psp[i].state == 67 {
                    self.sound(org, "sawidl");
                }
                let pl = &mut self.players[p];
                if pl.pending != NOCHANGE || pl.health == 0 {
                    let d = self.d.weapons[pl.ready as usize].down;
                    self.set_psprite(p, i, d);
                    return;
                }
                if pl.cmd.buttons & BT_ATTACK != 0 {
                    if !pl.attackdown || (pl.ready != 4 && pl.ready != 6) {
                        pl.attackdown = true;
                        self.fire_weapon(p);
                        return;
                    }
                } else {
                    pl.attackdown = false;
                }
                let a = (128i32.wrapping_mul(self.leveltime) & 8191) as usize;
                pl.psp[i].sx = FU.wrapping_add(fmul(pl.bob, fcos(a)));
                pl.psp[i].sy = TOP.wrapping_add(fmul(pl.bob, fsin(a & 4095)));
            }
            Act::Raise => {
                let pl = &mut self.players[p];
                pl.psp[i].sy -= WEAPON_SPEED;
                if pl.psp[i].sy > TOP {
                    return;
                }
                pl.psp[i].sy = TOP;
                let r = self.d.weapons[pl.ready as usize].ready;
                self.set_psprite(p, i, r);
            }
            Act::Lower => {
                let pl = &mut self.players[p];
                pl.psp[i].sy += WEAPON_SPEED;
                if pl.psp[i].sy < BOTTOM {
                    return;
                }
                if pl.life == Life::Dead {
                    pl.psp[i].sy = BOTTOM;
                    return;
                }
                if pl.health == 0 {
                    self.set_psprite(p, i, 0);
                    return;
                }
                pl.ready = pl.pending;
                self.bring_up_weapon(p);
            }
            Act::ReFire => self.refire(p),
            Act::CheckReload => {
                self.check_ammo(p);
            }
            Act::Light0 => self.players[p].extralight = 0,
            Act::Light1 => self.players[p].extralight = 1,
            Act::Light2 => self.players[p].extralight = 2,
            Act::GunFlash => {
                self.set_state(m, 155);
                self.flash(p, 0);
            }
            Act::Punch | Act::Saw => {
                let saw = a == Act::Saw;
                let mut d = self.roll(10, 2);
                if !saw && self.players[p].powers[PW_STRENGTH] != 0 {
                    d *= 10;
                }
                let mut an = self.mobjs[m].angle;
                an = an.wrapping_add(self.spread(18) as u32);
                let r = 64 * FU + saw as i32;
                let s = self.aim_line_attack(mo, an, r);
                self.line_attack(m, an, r, s, d);
                if self.linetarget == NONE {
                    if saw {
                        self.sound(org, "sawful");
                    }
                    return;
                }
                self.sound(org, if saw { "sawhit" } else { "punch" });
                let (t, o) = (&self.mobjs[self.linetarget as usize], &self.mobjs[m]);
                let to = angle_to(o.x, o.y, t.x, t.y);
                let mo = &mut self.mobjs[m];
                if !saw {
                    mo.angle = to;
                    return;
                }
                let diff = to.wrapping_sub(mo.angle);
                mo.angle = if diff > ANG180 {
                    if diff < 0xFCCC_CCCD {
                        to.wrapping_add(0x030C_30C3)
                    } else {
                        mo.angle.wrapping_sub(0x0333_3333)
                    }
                } else if diff > 0x0333_3333 {
                    to.wrapping_sub(0x030C_30C3)
                } else {
                    mo.angle.wrapping_add(0x0333_3333)
                };
                mo.flags |= MF_JUSTATTACKED;
            }
            Act::FirePistol | Act::FireShotgun | Act::FireShotgun2 | Act::FireCGun => {
                self.sound(
                    org,
                    match a {
                        Act::FireShotgun => "shotgn",
                        Act::FireShotgun2 => "dshtgn",
                        _ => "pistol",
                    },
                );
                let am = self.d.weapons[self.players[p].ready as usize].ammo;
                if a == Act::FireCGun && (0..4).contains(&am) && self.players[p].ammo[am as usize] == 0 {
                    return;
                }
                self.set_state(m, 155);
                self.use_ammo(p, if a == Act::FireShotgun2 { 2 } else { 1 });
                let plus = if a == Act::FireCGun { self.players[p].psp[i].state - 52 } else { 0 };
                self.flash(p, plus);
                self.bullet_slope(m);
                match a {
                    Act::FireShotgun => {
                        for _ in 0..SHOTGUN_PELLETS {
                            self.gun_shot(m, false);
                        }
                    }
                    Act::FireShotgun2 => {
                        for _ in 0..20 {
                            let d = self.roll(3, 5);
                            let an = self.mobjs[m].angle.wrapping_add(self.spread(19) as u32);
                            let s = self.spread(5);
                            let s = self.bulletslope.wrapping_add(s);
                            self.line_attack(m, an, 2048 * FU, s, d);
                        }
                    }
                    _ => {
                        let acc = self.players[p].refire == 0;
                        self.gun_shot(m, acc)
                    }
                }
            }
            Act::OpenShotgun2 => self.sound(org, "dbopn"),
            Act::LoadShotgun2 => self.sound(org, "dbload"),
            Act::CloseShotgun2 => {
                self.sound(org, "dbcls");
                self.refire(p);
            }
            Act::FireMissile => {
                self.use_ammo(p, 1);
                self.spawn_player_missile(m, T_ROCKET);
            }
            Act::FirePlasma => {
                self.use_ammo(p, 1);
                let r = self.rnd() & 1;
                self.flash(p, r);
                self.spawn_player_missile(m, 34);
            }
            Act::BFGsound => self.sound(org, "bfg"),
            Act::FireBFG => {
                self.use_ammo(p, 40);
                self.spawn_player_missile(m, 35);
            }
            _ => {}
        }
    }
    fn refire(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pending == NOCHANGE && pl.health != 0 {
            pl.refire += 1;
            self.fire_weapon(p);
        } else {
            pl.refire = 0;
            self.check_ammo(p);
        }
    }
    /// §3.7
    pub fn a_bfg_spray(&mut self, m: usize) {
        let src = self.mobjs[m].target;
        for i in 0..40u32 {
            let an = self.mobjs[m].angle.wrapping_sub(ANG45).wrapping_add(i * 0x0199_9999);
            self.aim_line_attack(src, an, 1024 * FU);
            if self.linetarget == NONE {
                continue;
            }
            let t = self.linetarget as usize;
            let o = &self.mobjs[t];
            let (x, y, z) = (o.x, o.y, o.z.wrapping_add(o.height >> 2));
            self.spawn_mobj(x, y, z, T_EXTRABFG);
            let mut d = 0;
            for _ in 0..15 {
                d += (self.rnd() & 7) + 1;
            }
            self.damage_mobj(t, src, src, d);
        }
    }
}
