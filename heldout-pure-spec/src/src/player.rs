//! The player's tic and the weapons (spec chapters 04 section 9 and 07 sections 1 to 3).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const VIEWHEIGHT: i32 = 41 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;
const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const PS_WEAPON: usize = 0;
const PS_FLASH: usize = 1;
const NOAMMO: i32 = 5;

impl Game {
    fn body(&self, p: usize) -> Id {
        self.players[p].mo.unwrap()
    }

    pub fn player_think(&mut self, p: usize) {
        let m = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mm(m).flags |= MF_NO_CLIPPING;
        } else {
            self.mm(m).flags &= !MF_NO_CLIPPING;
        }
        if self.m(m).flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.turn = 0;
            c.forward = 100;
            c.side = 0;
            self.mm(m).flags &= !MF_JUST_ATTACKED;
        }
        if self.players[p].life == Life::Dead {
            self.death_think(p);
            return;
        }
        if self.m(m).reactiontime != 0 {
            self.mm(m).reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        if self.sectors[self.m(m).sector].special != 0 {
            self.player_in_special_sector(p);
        }
        let pl = &mut self.players[p];
        if pl.cmd.buttons & BT_SPECIAL != 0 {
            pl.cmd.buttons = 0;
        }
        let cmd = pl.cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let mut w = ((cmd.buttons & 56) >> 3) as usize;
            if w == WP_FIST && pl.weaponowned[WP_CHAINSAW] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                w = WP_CHAINSAW;
            }
            if self.edition == Edition::Commercial && w == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN] && pl.readyweapon != WP_SUPERSHOTGUN {
                w = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[w] && w != pl.readyweapon && !((w == WP_PLASMA || w == WP_BFG) && self.edition == Edition::Shareware) {
                pl.pendingweapon = w;
            }
        }
        if cmd.buttons & BT_USE != 0 {
            if !pl.usedown {
                pl.usedown = true;
                self.use_lines(p);
            }
        } else {
            pl.usedown = false;
        }
        self.move_psprites(p);

        let pl = &mut self.players[p];
        let pw = &mut pl.powers;
        if pw[PW_STRENGTH] != 0 {
            pw[PW_STRENGTH] = pw[PW_STRENGTH].wrapping_add(1);
        }
        if pw[PW_INVUL] != 0 {
            pw[PW_INVUL] -= 1;
        }
        let mut unshadow = false;
        if pw[PW_INVIS] != 0 {
            pw[PW_INVIS] -= 1;
            unshadow = pw[PW_INVIS] == 0;
        }
        if pw[PW_INFRARED] != 0 {
            pw[PW_INFRARED] -= 1;
        }
        if pw[PW_IRONFEET] != 0 {
            pw[PW_IRONFEET] -= 1;
        }
        if pl.damagecount != 0 {
            pl.damagecount -= 1;
        }
        if pl.bonuscount != 0 {
            pl.bonuscount -= 1;
        }
        let showing = |v: i32| v > 128 || v & 8 != 0;
        pl.fixedcolormap = if pl.powers[PW_INVUL] != 0 {
            if showing(pl.powers[PW_INVUL]) { 32 } else { 0 }
        } else if pl.powers[PW_INFRARED] != 0 {
            showing(pl.powers[PW_INFRARED]) as i32
        } else {
            0
        };
        if unshadow {
            let m = self.body(p);
            self.mm(m).flags &= !MF_SHADOWED;
        }
    }

    fn thrust(&mut self, m: Id, angle: u32, push: i32) {
        let mo = self.mm(m);
        mo.momx = mo.momx.wrapping_add(fmul(push, cos_a(angle)));
        mo.momy = mo.momy.wrapping_add(fmul(push, sin_a(angle)));
    }

    fn move_player(&mut self, p: usize) {
        let m = self.body(p);
        let cmd = self.players[p].cmd;
        let mo = self.mm(m);
        mo.angle = mo.angle.wrapping_add(((cmd.turn as i32) << 16) as u32);
        let a = mo.angle;
        self.onground = mo.z <= mo.floorz;
        if self.onground {
            if cmd.forward != 0 {
                self.thrust(m, a, cmd.forward as i32 * 2048);
            }
            if cmd.side != 0 {
                self.thrust(m, a.wrapping_sub(ANG90), cmd.side as i32 * 2048);
            }
        }
        if (cmd.forward != 0 || cmd.side != 0) && self.m(m).state == S_PLAYER {
            self.set_state(m, S_PLAYER_CHASE_1);
        }
    }

    fn calc_height(&mut self, p: usize) {
        let mo = self.m(self.body(p)).clone();
        let pl = &mut self.players[p];
        pl.bob = (fmul(mo.momx, mo.momx).wrapping_add(fmul(mo.momy, mo.momy)) >> 2).min(16 * FRACUNIT);
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            pl.viewz = mo.z.wrapping_add(pl.viewheight);
            return;
        }
        let a = (409i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bob = fmul(pl.bob / 2, sin_i(a));
        if pl.life == Life::Alive {
            pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
            if pl.viewheight > VIEWHEIGHT {
                pl.viewheight = VIEWHEIGHT;
                pl.deltaviewheight = 0;
            }
            if pl.viewheight < VIEWHEIGHT / 2 {
                pl.viewheight = VIEWHEIGHT / 2;
                if pl.deltaviewheight <= 0 {
                    pl.deltaviewheight = 1;
                }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight = pl.deltaviewheight.wrapping_add(FRACUNIT / 4);
                if pl.deltaviewheight == 0 {
                    pl.deltaviewheight = 1;
                }
            }
        }
        pl.viewz = mo.z.wrapping_add(pl.viewheight).wrapping_add(bob);
        let lim = mo.ceilingz.wrapping_sub(4 * FRACUNIT);
        if pl.viewz > lim {
            pl.viewz = lim;
        }
    }

    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let m = self.body(p);
        let pl = &mut self.players[p];
        if pl.viewheight > 6 * FRACUNIT {
            pl.viewheight -= FRACUNIT;
        }
        if pl.viewheight < 6 * FRACUNIT {
            pl.viewheight = 6 * FRACUNIT;
        }
        pl.deltaviewheight = 0;
        self.onground = self.m(m).z <= self.m(m).floorz;
        self.calc_height(p);
        const ANG5: u32 = 0x038E_38E3;
        let mut fade = true;
        if let Some(a) = self.players[p].attacker {
            if a != m {
                let (ax, ay) = (self.m(a).x, self.m(a).y);
                let mo = self.mm(m);
                let an = point_to_angle2(mo.x, mo.y, ax, ay);
                let d = an.wrapping_sub(mo.angle);
                if d < ANG5 || d > 0u32.wrapping_sub(ANG5) {
                    mo.angle = an;
                } else {
                    fade = false;
                    mo.angle = if d < ANG180 { mo.angle.wrapping_add(ANG5) } else { mo.angle.wrapping_sub(ANG5) };
                }
            }
        }
        let pl = &mut self.players[p];
        if fade && pl.damagecount != 0 {
            pl.damagecount -= 1;
        }
        if pl.cmd.buttons & BT_USE != 0 {
            pl.life = Life::Reborn;
        }
    }

    // ---- the two pictures ----
    fn set_psprite(&mut self, p: usize, i: usize, state: usize) {
        let mut st = state;
        let mut count = 0;
        loop {
            if st == 0 {
                self.players[p].psprites[i].state = None;
                return;
            }
            let s = self.states[st];
            let ps = &mut self.players[p].psprites[i];
            ps.state = Some(st);
            ps.tics = s.tics;
            if s.misc1 != 0 {
                ps.sx = s.misc1 << 16;
                ps.sy = s.misc2 << 16;
            }
            if s.action != Action::None {
                self.weapon_action(p, i, s.action);
            }
            let ps = &self.players[p].psprites[i];
            match ps.state {
                None => return,
                Some(now) => {
                    if ps.tics != 0 {
                        return;
                    }
                    st = self.states[now].next;
                }
            }
            count += 1;
            if count > 1_000_000 {
                crate::fatal("P_SetPsprite: Infinite state cycle detected!");
            }
        }
    }

    fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let ps = &mut self.players[p].psprites[i];
            if let Some(s) = ps.state {
                if ps.tics != -1 {
                    ps.tics = ps.tics.wrapping_sub(1);
                    if ps.tics == 0 {
                        let n = self.states[s].next;
                        self.set_psprite(p, i, n);
                    }
                }
            }
        }
        let ps = &mut self.players[p].psprites;
        ps[1].sx = ps[0].sx;
        ps[1].sy = ps[0].sy;
    }

    pub fn setup_psprites(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.psprites[0].state = None;
        pl.psprites[1].state = None;
        pl.pendingweapon = pl.readyweapon;
        self.bring_up_weapon(p);
    }

    fn bring_up_weapon(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.pendingweapon == WP_NOCHANGE {
            pl.pendingweapon = pl.readyweapon;
        }
        let w = pl.pendingweapon;
        if w == WP_CHAINSAW {
            let m = self.body(p);
            self.sound_mobj(m, SFX_SAWUP);
        }
        let pl = &mut self.players[p];
        pl.pendingweapon = WP_NOCHANGE;
        pl.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        let s = self.weapons[w].up;
        self.set_psprite(p, PS_WEAPON, s);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let s = self.weapons[self.players[p].readyweapon].down;
        self.set_psprite(p, PS_WEAPON, s);
    }

    fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.weapons[pl.readyweapon].ammo;
        let need = match pl.readyweapon {
            WP_BFG => 40,
            WP_SUPERSHOTGUN => 2,
            _ => 1,
        };
        if ammo == NOAMMO || pl.ammo[ammo as usize] >= need {
            return true;
        }
        let o = &pl.weaponowned;
        let a = &pl.ammo;
        let share = self.edition == Edition::Shareware;
        let w = if o[WP_PLASMA] && a[2] != 0 && !share {
            WP_PLASMA
        } else if o[WP_SUPERSHOTGUN] && a[1] > 2 && self.commercial() {
            WP_SUPERSHOTGUN
        } else if o[WP_CHAINGUN] && a[0] != 0 {
            WP_CHAINGUN
        } else if o[WP_SHOTGUN] && a[1] != 0 {
            WP_SHOTGUN
        } else if a[0] != 0 {
            WP_PISTOL
        } else if o[WP_CHAINSAW] {
            WP_CHAINSAW
        } else if o[WP_MISSILE] && a[3] != 0 {
            WP_MISSILE
        } else if o[WP_BFG] && a[2] > 40 && !share {
            WP_BFG
        } else {
            WP_FIST
        };
        self.players[p].pendingweapon = w;
        self.drop_weapon(p);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let m = self.body(p);
        self.set_state(m, S_PLAYER_ATTACK_1);
        let s = self.weapons[self.players[p].readyweapon].atk;
        self.set_psprite(p, PS_WEAPON, s);
        self.noise_alert(m);
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let a = self.weapons[self.players[p].readyweapon].ammo;
        if (0..4).contains(&a) {
            self.players[p].ammo[a as usize] -= n;
        }
    }

    fn bullet_slope(&mut self, m: Id) {
        let a = self.m(m).angle;
        let r = 1024 * FRACUNIT;
        self.bulletslope = self.aim_line_attack(Some(m), a, r);
        if self.linetarget.is_none() {
            self.bulletslope = self.aim_line_attack(Some(m), a.wrapping_add(1 << 26), r);
            if self.linetarget.is_none() {
                self.bulletslope = self.aim_line_attack(Some(m), a.wrapping_sub(1 << 26), r);
            }
        }
    }

    fn gun_shot(&mut self, m: Id, accurate: bool) {
        let damage = 5 * (self.rnd() % 3 + 1);
        let mut a = self.m(m).angle;
        if !accurate {
            a = a.wrapping_add((self.subrnd() << 18) as u32);
        }
        self.line_attack(Some(m), a, 2048 * FRACUNIT, self.bulletslope, damage);
    }

    fn flash(&mut self, p: usize, ofs: usize) {
        let s = self.weapons[self.players[p].readyweapon].flash + ofs;
        self.set_psprite(p, PS_FLASH, s);
    }

    fn weapon_action(&mut self, p: usize, i: usize, a: Action) {
        let m = self.body(p);
        use std::option::Option::None;
        use Action::*;
        match a {
            WeaponReady => {
                if matches!(self.m(m).state, S_PLAYER_ATTACK_1 | S_PLAYER_ATTACK_2) {
                    self.set_state(m, S_PLAYER);
                }
                if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[i].state == Some(S_CHAINSAW_READY) {
                    self.sound_mobj(m, SFX_SAWIDL);
                }
                let pl = &mut self.players[p];
                if pl.pendingweapon != WP_NOCHANGE || pl.health == 0 {
                    let s = self.weapons[pl.readyweapon].down;
                    self.set_psprite(p, PS_WEAPON, s);
                    return;
                }
                if pl.cmd.buttons & BT_ATTACK != 0 {
                    if !pl.attackdown || (pl.readyweapon != WP_MISSILE && pl.readyweapon != WP_BFG) {
                        pl.attackdown = true;
                        self.fire_weapon(p);
                        return;
                    }
                } else {
                    pl.attackdown = false;
                }
                let an = (128i32.wrapping_mul(self.leveltime) & 8191) as usize;
                let bob = pl.bob;
                let ps = &mut pl.psprites[i];
                ps.sx = FRACUNIT.wrapping_add(fmul(bob, cos_i(an)));
                ps.sy = WEAPONTOP.wrapping_add(fmul(bob, sin_i(an & 4095)));
            }
            LowerWeapon => {
                let pl = &mut self.players[p];
                let ps = &mut pl.psprites[i];
                ps.sy = ps.sy.wrapping_add(6 * FRACUNIT);
                if ps.sy < WEAPONBOTTOM {
                    return;
                }
                if pl.life == Life::Dead {
                    ps.sy = WEAPONBOTTOM;
                    return;
                }
                if pl.health == 0 {
                    self.set_psprite(p, PS_WEAPON, 0);
                    return;
                }
                pl.readyweapon = pl.pendingweapon;
                if pl.readyweapon == WP_NOCHANGE {
                    crate::fatal("weapon lowered without a next weapon");
                }
                self.bring_up_weapon(p);
            }
            RaiseWeapon => {
                let pl = &mut self.players[p];
                let ps = &mut pl.psprites[i];
                ps.sy = ps.sy.wrapping_sub(6 * FRACUNIT);
                if ps.sy > WEAPONTOP {
                    return;
                }
                ps.sy = WEAPONTOP;
                let s = self.weapons[pl.readyweapon].ready;
                self.set_psprite(p, PS_WEAPON, s);
            }
            Refire => self.refire(p),
            CheckReload => {
                self.check_ammo(p);
            }
            GunFlash => {
                self.set_state(m, S_PLAYER_ATTACK_2);
                self.flash(p, 0);
            }
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => {
                let mut damage = (self.rnd() % 10 + 1) << 1;
                if self.players[p].powers[PW_STRENGTH] != 0 {
                    damage *= 10;
                }
                let an = self.m(m).angle.wrapping_add((self.subrnd() << 18) as u32);
                let slope = self.aim_line_attack(Some(m), an, 64 * FRACUNIT);
                self.line_attack(Some(m), an, 64 * FRACUNIT, slope, damage);
                if let Some(t) = self.linetarget {
                    self.sound_mobj(m, SFX_PUNCH);
                    let (tx, ty) = (self.m(t).x, self.m(t).y);
                    let mo = self.mm(m);
                    mo.angle = point_to_angle2(mo.x, mo.y, tx, ty);
                }
            }
            Saw => {
                let damage = 2 * (self.rnd() % 10 + 1);
                let an = self.m(m).angle.wrapping_add((self.subrnd() << 18) as u32);
                let slope = self.aim_line_attack(Some(m), an, 64 * FRACUNIT + 1);
                self.line_attack(Some(m), an, 64 * FRACUNIT + 1, slope, damage);
                let t = match self.linetarget {
                    None => {
                        self.sound_mobj(m, SFX_SAWFUL);
                        return;
                    }
                    Some(t) => t,
                };
                self.sound_mobj(m, SFX_SAWHIT);
                let (tx, ty) = (self.m(t).x, self.m(t).y);
                let mo = self.mm(m);
                let an = point_to_angle2(mo.x, mo.y, tx, ty);
                let d = an.wrapping_sub(mo.angle);
                mo.angle = if d > ANG180 {
                    if d < 0xFCCC_CCCD { an.wrapping_add(0x030C_30C3) } else { mo.angle.wrapping_sub(0x0333_3333) }
                } else if d > 0x0333_3333 {
                    an.wrapping_sub(0x030C_30C3)
                } else {
                    mo.angle.wrapping_add(0x0333_3333)
                };
                mo.flags |= MF_JUST_ATTACKED;
            }
            FirePistol => {
                self.sound_mobj(m, SFX_PISTOL);
                self.set_state(m, S_PLAYER_ATTACK_2);
                self.use_ammo(p, 1);
                self.flash(p, 0);
                self.bullet_slope(m);
                let acc = self.players[p].refire == 0;
                self.gun_shot(m, acc);
            }
            FireShotgun => {
                self.sound_mobj(m, SFX_SHOTGN);
                self.set_state(m, S_PLAYER_ATTACK_2);
                self.use_ammo(p, 1);
                self.flash(p, 0);
                self.bullet_slope(m);
                for _ in 0..7 {
                    self.gun_shot(m, false);
                }
            }
            FireSuperShotgun => {
                self.sound_mobj(m, SFX_DSHTGN);
                self.set_state(m, S_PLAYER_ATTACK_2);
                self.use_ammo(p, 2);
                self.flash(p, 0);
                self.bullet_slope(m);
                for _ in 0..20 {
                    let damage = 5 * (self.rnd() % 3 + 1);
                    let an = self.m(m).angle.wrapping_add((self.subrnd() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.subrnd() << 5);
                    self.line_attack(Some(m), an, 2048 * FRACUNIT, slope, damage);
                }
            }
            FireChaingun => {
                self.sound_mobj(m, SFX_PISTOL);
                let am = self.weapons[self.players[p].readyweapon].ammo;
                if (0..4).contains(&am) && self.players[p].ammo[am as usize] == 0 {
                    return;
                }
                self.set_state(m, S_PLAYER_ATTACK_2);
                self.use_ammo(p, 1);
                let ofs = if self.players[p].psprites[i].state == Some(S_CHAINGUN_FIRE_2) { 1 } else { 0 };
                self.flash(p, ofs);
                self.bullet_slope(m);
                let acc = self.players[p].refire == 0;
                self.gun_shot(m, acc);
            }
            OpenSuperShotgun => self.sound_mobj(m, SFX_DBOPN),
            LoadSuperShotgun => self.sound_mobj(m, SFX_DBLOAD),
            CloseSuperShotgun => {
                self.sound_mobj(m, SFX_DBCLS);
                self.refire(p);
            }
            FireRocket => {
                self.use_ammo(p, 1);
                self.spawn_player_missile(m, MT_ROCKET);
            }
            FirePlasma => {
                self.use_ammo(p, 1);
                let r = (self.rnd() & 1) as usize;
                self.flash(p, r);
                self.spawn_player_missile(m, MT_PLASMA_SHOT);
            }
            BFGChargeSound => self.sound_mobj(m, SFX_BFG),
            FireBFG => {
                self.use_ammo(p, 40);
                self.spawn_player_missile(m, MT_BFG_SHOT);
            }
            _ => {}
        }
    }

    fn refire(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
            pl.refire += 1;
            self.fire_weapon(p);
        } else {
            pl.refire = 0;
            self.check_ammo(p);
        }
    }
}
