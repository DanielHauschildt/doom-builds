//! The weapon in the hand (chapter 07 §1 to §3, and §3 of the variant).
use super::moving::ShotPaint;
use super::*;
use sound::Org;

const WEAPONTOP: i32 = 32 * FU;
const WEAPONBOTTOM: i32 = 128 * FU;

impl Game {
    /// Paint per shot. The storm needs its meter instead.
    fn paint_cost(w: usize) -> i32 {
        match w {
            WP_FIST | WP_BFG => 0,
            WP_CHAINSAW => 1,
            WP_PISTOL | WP_CHAINGUN | WP_PLASMA => 2,
            WP_SHOTGUN => 12,
            WP_SUPERSHOTGUN => 24,
            _ => 20,
        }
    }
    fn enough_paint(&self, n: usize, w: usize) -> bool {
        let p = &self.players[n];
        if w == WP_BFG { p.storm >= 100 } else { p.ammo[0] >= Self::paint_cost(w) }
    }

    fn set_psprite(&mut self, n: usize, i: usize, state: usize) {
        let mut s = state;
        let mut count = 0;
        loop {
            if s == 0 {
                self.players[n].psp[i].state = -1;
                return;
            }
            let d = self.pat.states[s];
            let p = &mut self.players[n].psp[i];
            p.state = s as i32;
            p.tics = d.tics;
            if d.misc1 != 0 {
                p.sx = d.misc1 << 16;
                p.sy = d.misc2 << 16;
            }
            if d.act != Act::None {
                self.weapon_action(n, i, d.act);
                if self.players[n].psp[i].state == -1 {
                    return;
                }
            }
            let p = &self.players[n].psp[i];
            if p.tics != 0 {
                return;
            }
            s = self.pat.states[p.state as usize].next as usize;
            count += 1;
            if count > 1_000_000 {
                fatal("P_SetPsprite: endless chain of states");
            }
        }
    }

    pub fn setup_psprites(&mut self, n: usize) {
        let p = &mut self.players[n];
        p.psp[0].state = -1;
        p.psp[1].state = -1;
        p.pending = p.ready;
        self.bring_up(n);
    }

    fn bring_up(&mut self, n: usize) {
        if self.players[n].pending == WP_NOCHANGE {
            self.players[n].pending = self.players[n].ready;
        }
        let w = self.players[n].pending;
        if w == WP_CHAINSAW {
            self.body_sound(n, sfx::SAWUP);
        }
        self.players[n].pending = WP_NOCHANGE;
        self.players[n].psp[0].sy = WEAPONBOTTOM;
        self.set_psprite(n, 0, self.pat.weapons[w].up as usize);
    }

    pub fn move_psprites(&mut self, n: usize) {
        for i in 0..2 {
            let p = &mut self.players[n].psp[i];
            if p.state != -1 && p.tics != -1 {
                p.tics -= 1;
                if p.tics == 0 {
                    let s = self.pat.states[p.state as usize].next as usize;
                    self.set_psprite(n, i, s);
                }
            }
        }
        let p = &mut self.players[n];
        p.psp[1].sx = p.psp[0].sx;
        p.psp[1].sy = p.psp[0].sy;
    }

    fn body_sound(&mut self, n: usize, s: i32) {
        let m = self.players[n].mo;
        self.sound(Org::Mobj(m), s);
    }

    fn fire_weapon(&mut self, n: usize) {
        let m = self.players[n].mo;
        self.set_state(m, st::PLAYER_ATTACK_1);
        let w = self.players[n].ready;
        self.set_psprite(n, 0, self.pat.weapons[w].atk as usize);
        self.noise_alert(m);
    }

    /// The first weapon of the table of chapter 07 §2.5 that the player owns, without the BFG and whatever the ammo is.
    fn after_storm(&self, n: usize) -> usize {
        let p = &self.players[n];
        let ok = |w: usize| {
            p.owned[w]
                && match w {
                    WP_PLASMA => self.edition != Edition::Shareware,
                    WP_SUPERSHOTGUN => self.doom2(),
                    _ => true,
                }
        };
        [WP_PLASMA, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_SHOTGUN, WP_PISTOL, WP_CHAINSAW, WP_MISSILE]
            .into_iter()
            .find(|&w| ok(w))
            .unwrap_or(WP_FIST)
    }

    fn weapon_ready(&mut self, n: usize) {
        let m = self.players[n].mo;
        if self.mo[m].state == st::PLAYER_ATTACK_1 || self.mo[m].state == st::PLAYER_ATTACK_2 {
            self.set_state(m, st::PLAYER);
        }
        let w = self.players[n].ready;
        if w == WP_CHAINSAW && self.players[n].psp[0].state == st::CHAINSAW_READY as i32 {
            self.body_sound(n, sfx::SAWIDL);
        }
        if w == WP_BFG && self.players[n].storm < 100 && self.players[n].pending == WP_NOCHANGE {
            self.players[n].pending = self.after_storm(n);
        }
        if self.players[n].pending != WP_NOCHANGE || self.players[n].health == 0 {
            self.set_psprite(n, 0, self.pat.weapons[w].down as usize);
            return;
        }
        if self.fire_pressed(n) {
            let held = self.players[n].attackdown;
            if !held || (w != WP_MISSILE && w != WP_BFG) {
                if self.enough_paint(n, w) {
                    self.players[n].attackdown = true;
                    self.fire_weapon(n);
                    return;
                }
                if !held {
                    self.players[n].attackdown = true;
                    self.body_sound(n, sfx::NOWAY);
                }
            }
        } else {
            self.players[n].attackdown = false;
        }
        let a = (128i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let p = &mut self.players[n];
        p.psp[0].sx = FU + fmul(p.bob, tables::SINE[a + 2048]);
        p.psp[0].sy = WEAPONTOP + fmul(p.bob, tables::SINE[a & 4095]);
    }

    fn fire_pressed(&self, n: usize) -> bool {
        let p = &self.players[n];
        p.cmd.buttons & BT_ATTACK != 0 && !p.diving
    }

    fn refire(&mut self, n: usize) {
        let p = &self.players[n];
        if self.fire_pressed(n) && p.pending == WP_NOCHANGE && p.health != 0 && self.enough_paint(n, p.ready) {
            self.players[n].refire += 1;
            self.fire_weapon(n);
        } else {
            self.players[n].refire = 0;
        }
    }

    fn gun_flash(&mut self, n: usize, state: usize) {
        let m = self.players[n].mo;
        self.set_state(m, st::PLAYER_ATTACK_2);
        self.set_psprite(n, 1, state);
    }

    fn weapon_action(&mut self, n: usize, i: usize, a: Act) {
        let m = self.players[n].mo;
        let w = self.players[n].ready;
        match a {
            Act::WeaponReady => self.weapon_ready(n),
            Act::RaiseWeapon => {
                let p = &mut self.players[n].psp[i];
                p.sy -= 6 * FU;
                if p.sy <= WEAPONTOP {
                    p.sy = WEAPONTOP;
                    self.set_psprite(n, 0, self.pat.weapons[w].ready as usize);
                }
            }
            Act::LowerWeapon => {
                let p = &mut self.players[n];
                p.psp[i].sy += 6 * FU;
                if p.psp[i].sy < WEAPONBOTTOM {
                    return;
                }
                if p.life == Life::Dead {
                    p.psp[i].sy = WEAPONBOTTOM;
                    return;
                }
                if p.health == 0 {
                    self.set_psprite(n, 0, 0);
                    return;
                }
                p.ready = if p.pending == WP_NOCHANGE { p.ready } else { p.pending };
                self.bring_up(n);
            }
            Act::Refire => self.refire(n),
            Act::CheckReload => {}
            Act::GunFlash => self.gun_flash(n, self.pat.weapons[w].flash as usize),
            Act::LightOff => self.players[n].extralight = 0,
            Act::Light1 => self.players[n].extralight = 1,
            Act::Light2 => self.players[n].extralight = 2,
            Act::Punch => {
                let mut d = (self.rnd() % 10 + 1) * 2;
                if self.players[n].powers[PW_STRENGTH] != 0 {
                    d *= 10;
                }
                let an = self.mo[m].angle.wrapping_add((self.subrnd() << 18) as u32);
                let slope = self.aim_line_attack(m, an, 64 * FU);
                self.blow_paint(n, 24);
                let t = self.linetarget;
                self.line_attack(m, an, 64 * FU, slope, d, None);
                if t != NONE {
                    self.body_sound(n, sfx::PUNCH);
                    let t = self.linetarget;
                    self.mo[m].angle = angle_to(self.mo[m].x, self.mo[m].y, self.mo[t].x, self.mo[t].y);
                }
            }
            Act::Saw => {
                if self.players[n].ammo[0] < 1 {
                    return;
                }
                self.players[n].ammo[0] -= 1;
                let d = (self.rnd() % 10 + 1) * 2;
                let an = self.mo[m].angle.wrapping_add((self.subrnd() << 18) as u32);
                let slope = self.aim_line_attack(m, an, 64 * FU + 1);
                self.blow_paint(n, 48);
                self.line_attack(m, an, 64 * FU + 1, slope, d, None);
                let t = self.linetarget;
                if t == NONE {
                    self.body_sound(n, sfx::SAWFUL);
                    return;
                }
                self.body_sound(n, sfx::SAWHIT);
                let an = angle_to(self.mo[m].x, self.mo[m].y, self.mo[t].x, self.mo[t].y);
                let o = &mut self.mo[m];
                let d = an.wrapping_sub(o.angle);
                o.angle = if d > ANG180 {
                    if d < 0xFCCCCCCD { an.wrapping_add(0x030C30C3) } else { o.angle.wrapping_sub(0x03333333) }
                } else {
                    if d > 0x03333333 { an.wrapping_sub(0x030C30C3) } else { o.angle.wrapping_add(0x03333333) }
                };
                o.flags |= MF_JUSTATTACKED;
            }
            Act::FirePistol => {
                self.body_sound(n, sfx::PISTOL);
                self.use_paint(n);
                self.gun_flash(n, self.pat.weapons[w].flash as usize);
                self.bullet_slope(m);
                let acc = self.players[n].refire == 0;
                self.gun_shot(n, acc, 32);
            }
            Act::FireShotgun => {
                self.body_sound(n, sfx::SHOTGN);
                self.use_paint(n);
                self.gun_flash(n, self.pat.weapons[w].flash as usize);
                self.bullet_slope(m);
                for _ in 0..7 {
                    self.gun_shot(n, false, 24);
                }
            }
            Act::FireSuperShotgun => {
                self.body_sound(n, sfx::DSHTGN);
                self.use_paint(n);
                self.gun_flash(n, self.pat.weapons[w].flash as usize);
                self.bullet_slope(m);
                for _ in 0..20 {
                    let d = (self.rnd() % 3 + 1) * 5;
                    let an = self.mo[m].angle.wrapping_add((self.subrnd() << 19) as u32);
                    let sl = self.bulletslope + (self.subrnd() << 5);
                    let p = self.bullet_of(n, an, 24);
                    self.line_attack(m, an, 2048 * FU, sl, d, Some(p));
                }
            }
            Act::FireChaingun => {
                if !self.enough_paint(n, WP_CHAINGUN) {
                    return;
                }
                self.body_sound(n, sfx::PISTOL);
                self.use_paint(n);
                let off = (self.players[n].psp[i].state - st::CHAINGUN_FIRE_1 as i32) as usize;
                self.gun_flash(n, self.pat.weapons[w].flash as usize + off);
                self.bullet_slope(m);
                let acc = self.players[n].refire == 0;
                self.gun_shot(n, acc, 32);
            }
            Act::OpenSuperShotgun => self.body_sound(n, sfx::DBOPN),
            Act::LoadSuperShotgun => self.body_sound(n, sfx::DBLOAD),
            Act::CloseSuperShotgun => {
                self.body_sound(n, sfx::DBCLS);
                self.refire(n);
            }
            Act::FireRocket => {
                self.use_paint(n);
                self.spawn_player_missile(m, mt::ROCKET);
            }
            Act::FirePlasma => {
                self.use_paint(n);
                let r = (self.rnd() & 1) as usize;
                self.set_psprite(n, 1, self.pat.weapons[w].flash as usize + r);
                self.spawn_player_missile(m, mt::PLASMA_SHOT);
            }
            Act::BfgChargeSound => self.body_sound(n, sfx::BFG),
            Act::FireBfg => {
                self.players[n].storm = 0;
                self.players[n].points = 0;
                self.spawn_player_missile(m, mt::BFG_SHOT);
                self.players[n].pending = self.after_storm(n);
            }
            _ => {}
        }
    }

    fn use_paint(&mut self, n: usize) {
        let c = Self::paint_cost(self.players[n].ready);
        self.players[n].ammo[0] -= c;
    }

    fn bullet_slope(&mut self, m: usize) {
        let an = self.mo[m].angle;
        self.bulletslope = self.aim_line_attack(m, an, 16 * 64 * FU);
        if self.linetarget == NONE {
            self.bulletslope = self.aim_line_attack(m, an.wrapping_add(1 << 26), 16 * 64 * FU);
            if self.linetarget == NONE {
                self.bulletslope = self.aim_line_attack(m, an.wrapping_sub(1 << 26), 16 * 64 * FU);
            }
        }
    }

    fn bullet_of(&self, n: usize, an: u32, radius: i32) -> ShotPaint {
        let o = &self.mo[self.players[n].mo];
        ShotPaint { radius, theirs: false, owner: n as i32, drip: Some((o.x, o.y, an)) }
    }

    fn gun_shot(&mut self, n: usize, accurate: bool, radius: i32) {
        let m = self.players[n].mo;
        let d = (self.rnd() % 3 + 1) * 5;
        let mut an = self.mo[m].angle;
        if !accurate {
            an = an.wrapping_add((self.subrnd() << 18) as u32);
        }
        let p = self.bullet_of(n, an, radius);
        self.line_attack(m, an, 2048 * FU, self.bulletslope, d, Some(p));
    }

    /// The splat of a fist or the roller, 40 units in front of the player.
    fn blow_paint(&mut self, n: usize, radius: i32) {
        let o = &self.mo[self.players[n].mo];
        let (x, y, an) = (o.x, o.y, o.angle);
        let (fx, fy) = (x + fmul(40 * FU, cos(an)), y + fmul(40 * FU, sin(an)));
        let (px, py) = if self.way_blocked(x, y, fx, fy) { (x, y) } else { (fx, fy) };
        self.splat(px, py, radius, false, n as i32);
    }

    /// BFG rays, §3.7.
    pub fn bfg_rays(&mut self, shot: usize) {
        for i in 0..40u32 {
            let an = self.mo[shot].angle.wrapping_sub(ANG90 / 2).wrapping_add(ANG90 / 40 * i);
            let shooter = self.mo[shot].target;
            self.aim_line_attack(shooter, an, 16 * 64 * FU);
            let t = self.linetarget;
            if t == NONE {
                continue;
            }
            let o = &self.mo[t];
            let (x, y, z) = (o.x, o.y, o.z + (o.height >> 2));
            self.spawn_mobj(x, y, z, mt::BFG_HIT);
            let mut d = 0;
            for _ in 0..15 {
                d += (self.rnd() & 7) + 1;
            }
            self.splat(x, y, 96, false, -1);
            self.paint.storm_ray = true;
            self.damage_mobj(t, shooter, shooter, d);
            self.paint.storm_ray = false;
        }
    }
}
