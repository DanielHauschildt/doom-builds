//! Chapter 07 §1 to §3: the weapon pictures and the attacks of players.
use crate::math::*;
use crate::sound::Src;
use crate::tables::*;
use crate::*;

const PER_SHOT: [i32; 9] = [0, 1, 1, 1, 1, 1, 40, 0, 2];
/// "no ammo" in weapons.json
pub const AM_NONE: i32 = 5;

impl Game {
    /// §1.1
    pub fn set_psprite(&mut self, i: usize, n: usize, mut s: i32) {
        let mut guard = 0;
        loop {
            if s == 0 {
                self.players[i].psp[n].state = 0;
                return;
            }
            let st = self.states[s as usize];
            let p = &mut self.players[i].psp[n];
            p.state = s;
            p.tics = st.tics;
            if st.misc1 != 0 {
                p.x = st.misc1 << 16;
                p.y = st.misc2 << 16;
            }
            if st.action != Action::None {
                self.weapon_action(i, n, st.action);
                if self.players[i].psp[n].state == 0 {
                    return;
                }
            }
            let p = &self.players[i].psp[n];
            s = self.states[p.state as usize].next;
            if p.tics != 0 {
                return;
            }
            guard += 1;
            if guard > 1_000_000 {
                fatal("endless chain of weapon states");
            }
        }
    }
    pub fn move_psprites(&mut self, i: usize) {
        for n in 0..2 {
            let p = &mut self.players[i].psp[n];
            if p.state != 0 && p.tics != -1 {
                p.tics -= 1;
                if p.tics == 0 {
                    let s = self.states[p.state as usize].next;
                    self.set_psprite(i, n, s);
                }
            }
        }
        let p = &mut self.players[i].psp;
        p[1].x = p[0].x;
        p[1].y = p[0].y;
    }
    pub fn setup_psprites(&mut self, i: usize) {
        self.players[i].psp[0].state = 0;
        self.players[i].psp[1].state = 0;
        self.players[i].pending = self.players[i].weapon;
        self.bring_up(i);
    }
    fn bring_up(&mut self, i: usize) {
        let p = &mut self.players[i];
        if p.pending == NO_WEAPON {
            p.pending = p.weapon;
        }
        let w = p.pending;
        let m = p.mo;
        if w == 7 {
            self.sound(Src::Obj(m), SFX_SAWUP);
        }
        let p = &mut self.players[i];
        p.pending = NO_WEAPON;
        p.psp[0].y = 128 * U;
        self.set_psprite(i, 0, self.weapons[w as usize].up);
    }
    pub fn drop_weapon(&mut self, i: usize) {
        self.set_psprite(i, 0, self.weapons[self.players[i].weapon as usize].down);
    }
    /// §2.5
    fn check_ammo(&mut self, i: usize) -> bool {
        let share = self.edition == Edition::Shareware;
        let d2 = self.doom2();
        let p = &mut self.players[i];
        let w = &self.weapons[p.weapon as usize];
        if w.ammo == AM_NONE || p.ammo.get(w.ammo as usize).is_some_and(|&a| a >= PER_SHOT[p.weapon as usize]) {
            return true;
        }
        let (o, a) = (&p.owned, &p.ammo);
        p.pending = if o[5] && a[2] > 0 && !share {
            5
        } else if o[8] && a[1] > 2 && d2 {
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
        } else if o[6] && a[2] > 40 && !share {
            6
        } else {
            0
        };
        self.drop_weapon(i);
        false
    }
    fn fire_weapon(&mut self, i: usize) {
        if !self.check_ammo(i) {
            return;
        }
        let m = self.players[i].mo;
        self.set_state(m, S_PLAYER_ATTACK_1);
        self.set_psprite(i, 0, self.weapons[self.players[i].weapon as usize].fire);
        self.noise(m, m);
    }
    fn use_ammo(&mut self, i: usize) {
        let p = &mut self.players[i];
        let w = p.weapon as usize;
        if let Some(a) = p.ammo.get_mut(self.weapons[w].ammo as usize) {
            *a -= PER_SHOT[w];
        }
    }
    fn bullet_slope(&mut self, m: Id) {
        let a = self.obj[m].angle;
        for d in [0u32, 1 << 26, (1u32 << 26).wrapping_neg()] {
            self.tm.bulletslope = self.aim(m, a.wrapping_add(d), 1024 * U);
            if self.tm.linetarget != NIL {
                return;
            }
        }
    }
    fn gun_shot(&mut self, m: Id, accurate: bool) {
        let dmg = self.roll(3, 5);
        let mut a = self.obj[m].angle;
        if !accurate {
            a = a.wrapping_add(self.spread(18) as u32);
        }
        self.shoot(m, a, 2048 * U, self.tm.bulletslope, dmg);
    }
    fn weapon_action(&mut self, i: usize, n: usize, act: Action) {
        let m = self.players[i].mo;
        let wi = self.weapons[self.players[i].weapon as usize];
        let src = Src::Obj(m);
        match act {
            Action::LightOff => self.players[i].extralight = 0,
            Action::Light1 => self.players[i].extralight = 1,
            Action::Light2 => self.players[i].extralight = 2,
            Action::WeaponReady => {
                if self.obj[m].state == S_PLAYER_ATTACK_1 || self.obj[m].state == S_PLAYER_ATTACK_2 {
                    self.set_state(m, S_PLAYER);
                }
                if self.players[i].weapon == 7 && self.players[i].psp[n].state == S_CHAINSAW_READY {
                    self.sound(src, SFX_SAWIDL);
                }
                let lt = self.leveltime;
                let p = &mut self.players[i];
                if p.pending != NO_WEAPON || p.health == 0 {
                    self.set_psprite(i, n, wi.down);
                    return;
                }
                if p.cmd.buttons & BT_ATTACK != 0 {
                    if !p.attackdown || (p.weapon != 4 && p.weapon != 6) {
                        p.attackdown = true;
                        self.fire_weapon(i);
                        return;
                    }
                } else {
                    p.attackdown = false;
                }
                let a = (128i32.wrapping_mul(lt) & 8191) as usize;
                p.psp[n].x = U.wrapping_add(fmul(p.bob, SINE[a + 2048]));
                p.psp[n].y = (32 * U).wrapping_add(fmul(p.bob, SINE[a & 4095]));
            }
            Action::LowerWeapon => {
                let p = &mut self.players[i];
                p.psp[n].y += 6 * U;
                if p.psp[n].y < 128 * U {
                    return;
                }
                if p.life == 1 {
                    p.psp[n].y = 128 * U;
                    return;
                }
                if p.health == 0 {
                    self.set_psprite(i, n, 0);
                    return;
                }
                p.weapon = p.pending;
                if p.weapon == NO_WEAPON {
                    // only a patch can lead here
                    p.weapon = 0;
                }
                self.bring_up(i);
            }
            Action::RaiseWeapon => {
                let p = &mut self.players[i];
                p.psp[n].y -= 6 * U;
                if p.psp[n].y > 32 * U {
                    return;
                }
                p.psp[n].y = 32 * U;
                self.set_psprite(i, n, wi.ready);
            }
            Action::Refire => {
                let p = &mut self.players[i];
                if p.cmd.buttons & BT_ATTACK != 0 && p.pending == NO_WEAPON && p.health != 0 {
                    p.refire += 1;
                    self.fire_weapon(i);
                } else {
                    p.refire = 0;
                    self.check_ammo(i);
                }
            }
            Action::CheckReload => {
                self.check_ammo(i);
            }
            Action::GunFlash => {
                self.set_state(m, S_PLAYER_ATTACK_2);
                self.set_psprite(i, 1, wi.flash);
            }
            Action::Punch | Action::Saw => {
                let saw = act == Action::Saw;
                let mut dmg = self.roll(10, 2);
                if !saw && self.players[i].powers[PW_STRENGTH] != 0 {
                    dmg *= 10;
                }
                let a = self.obj[m].angle.wrapping_add(self.spread(18) as u32);
                let range = if saw { 64 * U + 1 } else { 64 * U };
                let slope = self.aim(m, a, range);
                self.shoot(m, a, range, slope, dmg);
                let t = self.tm.linetarget;
                if t == NIL {
                    if saw {
                        self.sound(src, SFX_SAWFUL);
                    }
                    return;
                }
                self.sound(src, if saw { SFX_SAWHIT } else { SFX_PUNCH });
                let o = self.obj[m];
                let an = point_to_angle(o.x, o.y, self.obj[t].x, self.obj[t].y);
                let o = &mut self.obj[m];
                if !saw {
                    o.angle = an;
                    return;
                }
                let d = an.wrapping_sub(o.angle);
                o.angle = if d > ANG180 {
                    if d < 0xFCCC_CCCD { an.wrapping_add(0x030C_30C3) } else { o.angle.wrapping_sub(0x0333_3333) }
                } else if d > 0x0333_3333 {
                    an.wrapping_sub(0x030C_30C3)
                } else {
                    o.angle.wrapping_add(0x0333_3333)
                };
                o.flags |= MF_JUST_ATTACKED;
            }
            Action::FirePistol | Action::FireShotgun | Action::FireSuperShotgun | Action::FireChaingun => {
                self.sound(
                    src,
                    match act {
                        Action::FireShotgun => SFX_SHOTGN,
                        Action::FireSuperShotgun => SFX_DSHTGN,
                        _ => SFX_PISTOL,
                    },
                );
                if act == Action::FireChaingun && self.players[i].ammo.get(wi.ammo as usize).is_some_and(|&a| a == 0) {
                    return;
                }
                self.set_state(m, S_PLAYER_ATTACK_2);
                self.use_ammo(i);
                let mut fl = wi.flash;
                if act == Action::FireChaingun {
                    fl += self.players[i].psp[n].state - S_CHAINGUN_FIRE_1;
                }
                self.set_psprite(i, 1, fl);
                self.bullet_slope(m);
                match act {
                    Action::FireShotgun => {
                        for _ in 0..7 {
                            self.gun_shot(m, false);
                        }
                    }
                    Action::FireSuperShotgun => {
                        for _ in 0..20 {
                            let dmg = self.roll(3, 5);
                            let a = self.obj[m].angle.wrapping_add(self.spread(19) as u32);
                            let s = self.spread(5);
                            self.shoot(m, a, 2048 * U, self.tm.bulletslope.wrapping_add(s), dmg);
                        }
                    }
                    _ => self.gun_shot(m, self.players[i].refire == 0),
                }
            }
            Action::OpenSuperShotgun => self.sound(src, SFX_DBOPN),
            Action::LoadSuperShotgun => self.sound(src, SFX_DBLOAD),
            Action::CloseSuperShotgun => {
                self.sound(src, SFX_DBCLS);
                self.weapon_action(i, n, Action::Refire);
            }
            Action::FireRocket => {
                self.use_ammo(i);
                self.player_missile(m, MT_ROCKET);
            }
            Action::FirePlasma => {
                self.use_ammo(i);
                let d = self.draw() & 1;
                self.set_psprite(i, 1, wi.flash + d);
                self.player_missile(m, MT_PLASMA_SHOT);
            }
            Action::BFGChargeSound => self.sound(src, SFX_BFG),
            Action::FireBFG => {
                self.use_ammo(i);
                self.player_missile(m, MT_BFG_SHOT);
            }
            _ => {}
        }
    }
    /// §3.7
    pub fn bfg_rays(&mut self, m: Id) {
        for i in 0..40u32 {
            let a = self.obj[m].angle.wrapping_sub(ANG45).wrapping_add(i * 0x0199_9999);
            let src = self.obj[m].target;
            self.aim(src, a, 1024 * U);
            let t = self.tm.linetarget;
            if t == NIL {
                continue;
            }
            let o = self.obj[t];
            self.spawn(o.x, o.y, o.z.wrapping_add(o.height >> 2), MT_BFG_HIT);
            let mut dmg = 0;
            for _ in 0..15 {
                dmg += (self.draw() & 7) + 1;
            }
            self.damage(t, src, src, dmg);
        }
    }
}
