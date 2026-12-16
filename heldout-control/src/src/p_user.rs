//! Player movement (p_user.c) and weapon sprites (p_pspr.c).
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::p_enemy::MISSILERANGE;
use crate::p_mobj::MELEERANGE;
use crate::tables::*;

const PS_WEAPON: usize = 0;
const PS_FLASH: usize = 1;
const LOWERSPEED: i32 = 6 * FU;
const RAISESPEED: i32 = 6 * FU;
const WEAPONBOTTOM: i32 = 128 * FU;
const WEAPONTOP: i32 = 32 * FU;
const MAXBOB: i32 = 0x100000;
const ANG5: u32 = ANG90 / 18;
const AIMRANGE: i32 = 16 * 64 * FU;

impl Game {
    fn thrust(&mut self, mo: usize, angle: u32, mv: i32) {
        let m = &mut self.m[mo];
        m.momx = m.momx.wrapping_add(fmul(mv, fcos(fa(angle))));
        m.momy = m.momy.wrapping_add(fmul(mv, fsin(fa(angle))));
    }

    fn calc_height(&mut self, n: usize) {
        let leveltime = self.leveltime;
        let p = &mut self.players[n];
        let m = &self.m[p.mo];
        // regular movement bobbing
        p.bob = (fmul(m.momx, m.momx).wrapping_add(fmul(m.momy, m.momy)) >> 2).min(MAXBOB);
        if p.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            p.viewz = m.z.wrapping_add(p.viewheight);
            return;
        }
        let angle = (8192 / 20i32).wrapping_mul(leveltime) as usize & FINEMASK;
        let bob = fmul(p.bob / 2, fsin(angle));
        // move viewheight
        if p.playerstate == PST_LIVE {
            p.viewheight += p.deltaviewheight;
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 {
                    p.deltaviewheight = 1;
                }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FU / 4;
                if p.deltaviewheight == 0 {
                    p.deltaviewheight = 1;
                }
            }
        }
        p.viewz = m.z.wrapping_add(p.viewheight).wrapping_add(bob).min(m.ceilingz.wrapping_sub(4 * FU));
    }

    fn move_player(&mut self, n: usize) {
        let cmd = self.players[n].cmd;
        let mo = self.players[n].mo;
        self.m[mo].angle = self.m[mo].angle.wrapping_add((cmd.angleturn as i32 as u32) << 16);
        // do not let the player control movement if not onground
        self.onground = self.m[mo].z <= self.m[mo].floorz;
        let angle = self.m[mo].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(mo, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(mo, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.m[mo].state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    fn death_think(&mut self, n: usize) {
        self.move_psprites(n);
        let p = &mut self.players[n];
        let mo = p.mo;
        // fall to the ground
        if p.viewheight > 6 * FU {
            p.viewheight -= FU;
        }
        if p.viewheight < 6 * FU {
            p.viewheight = 6 * FU;
        }
        p.deltaviewheight = 0;
        self.onground = self.m[mo].z <= self.m[mo].floorz;
        self.calc_height(n);
        let at = self.players[n].attacker;
        if at != NIL && at != mo {
            let angle = point_to_angle2(self.m[mo].x, self.m[mo].y, self.m[at].x, self.m[at].y);
            let m = &mut self.m[mo];
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                // looking at killer, so fade damage flash down
                m.angle = angle;
                if self.players[n].damagecount != 0 {
                    self.players[n].damagecount -= 1;
                }
            } else if delta < ANG180 {
                m.angle = m.angle.wrapping_add(ANG5);
            } else {
                m.angle = m.angle.wrapping_sub(ANG5);
            }
        } else if self.players[n].damagecount != 0 {
            self.players[n].damagecount -= 1;
        }
        if self.players[n].cmd.buttons & BT_USE != 0 {
            self.players[n].playerstate = PST_REBORN;
        }
    }

    pub fn player_think(&mut self, n: usize) {
        let mo = self.players[n].mo;
        if self.players[n].cheats & CF_NOCLIP != 0 {
            self.m[mo].flags |= MF_NOCLIP;
        } else {
            self.m[mo].flags &= !MF_NOCLIP;
        }
        // chain saw run forward
        if self.m[mo].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[n].cmd;
            c.angleturn = 0;
            c.forwardmove = (0xc800 / 512) as i8;
            c.sidemove = 0;
            self.m[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[n].playerstate == PST_DEAD {
            self.death_think(n);
            return;
        }
        // move around; reactiontime prevents movement for a bit after a teleport
        if self.m[mo].reactiontime != 0 {
            self.m[mo].reactiontime -= 1;
        } else {
            self.move_player(n);
        }
        self.calc_height(n);
        let sec = self.subsectors[self.m[mo].subsector].sector;
        if self.sectors[sec].special != 0 {
            self.player_in_special_sector(n, sec);
        }
        // check for weapon change; a special event has no other buttons
        let p = &mut self.players[n];
        if p.cmd.buttons & BT_SPECIAL != 0 {
            p.cmd.buttons = 0;
        }
        let buttons = p.cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            // the actual changing of the weapon is done when the weapon psprite can do it
            let mut w = ((buttons >> 3) & 7) as i32;
            let own = |w: i32| p.weaponowned[w as usize];
            if w == WP_FIST
                && own(WP_CHAINSAW)
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                w = WP_CHAINSAW;
            }
            if self.res.commercial && w == WP_SHOTGUN && own(WP_SSG) && p.readyweapon != WP_SSG {
                w = WP_SSG;
            }
            if own(w) && w != p.readyweapon {
                p.pendingweapon = w;
            }
        }
        // check for use
        if buttons & BT_USE != 0 {
            if !p.usedown {
                self.use_lines(n);
                self.players[n].usedown = true;
            }
        } else {
            p.usedown = false;
        }
        self.move_psprites(n);
        // counters, time dependent power ups
        let p = &mut self.players[n];
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1; // strength counts up to diminish fade
        }
        if p.powers[PW_INVULN] != 0 {
            p.powers[PW_INVULN] -= 1;
        }
        if p.powers[PW_INVIS] != 0 {
            p.powers[PW_INVIS] -= 1;
            if p.powers[PW_INVIS] == 0 {
                self.m[mo].flags &= !MF_SHADOW;
            }
        }
        if p.powers[PW_INFRARED] != 0 {
            p.powers[PW_INFRARED] -= 1;
        }
        if p.powers[PW_IRONFEET] != 0 {
            p.powers[PW_IRONFEET] -= 1;
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        // handling colormaps
        let on = |t: i32| t > 4 * 32 || t & 8 != 0;
        p.fixedcolormap = if p.powers[PW_INVULN] != 0 {
            if on(p.powers[PW_INVULN]) { 32 } else { 0 }
        } else if p.powers[PW_INFRARED] != 0 && on(p.powers[PW_INFRARED]) {
            1 // almost full bright
        } else {
            0
        };
    }

    // ---- weapon sprites ----

    fn set_psprite(&mut self, n: usize, pos: usize, mut st: i32) {
        loop {
            if st == 0 {
                self.players[n].psprites[pos].state = 0; // object removed itself
                return;
            }
            let s = self.res.states[st as usize];
            let psp = &mut self.players[n].psprites[pos];
            psp.state = st;
            psp.tics = s.tics; // could be 0
            if s.action != A::None {
                self.weapon_action(n, pos, s.action);
                if self.players[n].psprites[pos].state == 0 {
                    return;
                }
            }
            let psp = &self.players[n].psprites[pos];
            st = self.res.states[psp.state as usize].next;
            if psp.tics != 0 {
                return; // an initial state of 0 could cycle through
            }
        }
    }

    fn bring_up_weapon(&mut self, n: usize) {
        let p = &mut self.players[n];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        let (mo, w) = (p.mo, p.pendingweapon);
        if w == WP_CHAINSAW {
            self.sound_mo(mo, sfx_sawup);
        }
        let p = &mut self.players[n];
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(n, PS_WEAPON, WEAPONINFO[w as usize].up);
    }

    pub fn setup_psprites(&mut self, n: usize) {
        let p = &mut self.players[n];
        for s in p.psprites.iter_mut() {
            s.state = 0;
        }
        p.pendingweapon = p.readyweapon;
        self.bring_up_weapon(n);
    }

    fn move_psprites(&mut self, n: usize) {
        for i in 0..2 {
            let p = &mut self.players[n].psprites[i];
            // a null state means not active; a -1 tic count never changes
            if p.state != 0 && p.tics != -1 {
                p.tics -= 1;
                if p.tics == 0 {
                    let next = self.res.states[p.state as usize].next;
                    self.set_psprite(n, i, next);
                }
            }
        }
        let p = &mut self.players[n].psprites;
        p[PS_FLASH].sx = p[PS_WEAPON].sx;
        p[PS_FLASH].sy = p[PS_WEAPON].sy;
    }

    fn winfo(&self, n: usize) -> WeaponInfo {
        WEAPONINFO[self.players[n].readyweapon as usize]
    }

    /// Returns true if there is enough ammo to shoot; if not, selects the next weapon to use.
    fn check_ammo(&mut self, n: usize) -> bool {
        let wi = self.winfo(n);
        let commercial = self.res.commercial;
        let p = &mut self.players[n];
        let count = match p.readyweapon {
            WP_BFG => 40,
            WP_SSG => 2,
            _ => 1,
        };
        if wi.ammo == AM_NOAMMO || p.ammo[wi.ammo as usize] >= count {
            return true;
        }
        // out of ammo, pick a weapon to change to
        let own = |w: i32| p.weaponowned[w as usize];
        p.pendingweapon = if own(WP_PLASMA) && p.ammo[AM_CELL] != 0 {
            WP_PLASMA
        } else if own(WP_SSG) && p.ammo[AM_SHELL] > 2 && commercial {
            WP_SSG
        } else if own(WP_CHAINGUN) && p.ammo[AM_CLIP] != 0 {
            WP_CHAINGUN
        } else if own(WP_SHOTGUN) && p.ammo[AM_SHELL] != 0 {
            WP_SHOTGUN
        } else if p.ammo[AM_CLIP] != 0 {
            WP_PISTOL
        } else if own(WP_CHAINSAW) {
            WP_CHAINSAW
        } else if own(WP_MISSILE) && p.ammo[AM_MISL] != 0 {
            WP_MISSILE
        } else if own(WP_BFG) && p.ammo[AM_CELL] > 40 {
            WP_BFG
        } else {
            WP_FIST
        };
        self.set_psprite(n, PS_WEAPON, wi.down);
        false
    }

    fn fire_weapon(&mut self, n: usize) {
        if !self.check_ammo(n) {
            return;
        }
        let mo = self.players[n].mo;
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let st = self.winfo(n).atk;
        self.set_psprite(n, PS_WEAPON, st);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, n: usize) {
        let st = self.winfo(n).down;
        self.set_psprite(n, PS_WEAPON, st);
    }

    fn a_weapon_ready(&mut self, n: usize, pos: usize) {
        let mo = self.players[n].mo;
        // get out of attack state
        if self.m[mo].state == S_PLAY_ATK1 || self.m[mo].state == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        if self.players[n].readyweapon == WP_CHAINSAW && self.players[n].psprites[pos].state == S_SAW {
            self.sound_mo(mo, sfx_sawidl);
        }
        // check for change; if player is dead, put the weapon away
        if self.players[n].pendingweapon != WP_NOCHANGE || self.players[n].health == 0 {
            let st = self.winfo(n).down;
            self.set_psprite(n, PS_WEAPON, st);
            return;
        }
        // check for fire; the missile launcher and bfg do not auto fire
        let p = &mut self.players[n];
        if p.cmd.buttons & BT_ATTACK != 0 {
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                p.attackdown = true;
                self.fire_weapon(n);
                return;
            }
        } else {
            p.attackdown = false;
        }
        // bob the weapon based on movement speed
        let angle = 128i32.wrapping_mul(self.leveltime) as usize & FINEMASK;
        let p = &mut self.players[n];
        p.psprites[pos].sx = FU + fmul(p.bob, fcos(angle));
        p.psprites[pos].sy = WEAPONTOP + fmul(p.bob, fsin(angle & 4095));
    }

    fn a_refire(&mut self, n: usize) {
        let p = &mut self.players[n];
        // check for fire (if a weaponchange is pending, let it go through instead)
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            p.refire += 1;
            self.fire_weapon(n);
        } else {
            p.refire = 0;
            self.check_ammo(n);
        }
    }

    fn a_lower(&mut self, n: usize, pos: usize) {
        let p = &mut self.players[n];
        p.psprites[pos].sy += LOWERSPEED;
        if p.psprites[pos].sy < WEAPONBOTTOM {
            return; // is already down
        }
        if p.playerstate == PST_DEAD {
            p.psprites[pos].sy = WEAPONBOTTOM;
            return; // don't bring weapon back up
        }
        if p.health == 0 {
            // player is dead, so keep the weapon off screen
            self.set_psprite(n, PS_WEAPON, S_NULL);
            return;
        }
        p.readyweapon = p.pendingweapon;
        self.bring_up_weapon(n);
    }

    fn a_raise(&mut self, n: usize, pos: usize) {
        let p = &mut self.players[n];
        p.psprites[pos].sy -= RAISESPEED;
        if p.psprites[pos].sy > WEAPONTOP {
            return;
        }
        p.psprites[pos].sy = WEAPONTOP;
        // the weapon has been raised all the way, so change to the ready state
        let st = self.winfo(n).ready;
        self.set_psprite(n, PS_WEAPON, st);
    }

    fn melee_weapon(&mut self, n: usize, saw: bool) {
        let mo = self.players[n].mo;
        let mut damage = (self.random() % 10 + 1) << 1;
        if !saw && self.players[n].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let angle = self.m[mo].angle.wrapping_add((self.subrandom() << 18) as u32);
        // use meleerange + 1 so the puff doesn't skip the flash
        let range = if saw { MELEERANGE + 1 } else { MELEERANGE };
        let slope = self.aim_line_attack(mo, angle, range);
        self.line_attack(mo, angle, range, slope, damage);
        let lt = self.linetarget;
        if lt == NIL {
            if saw {
                self.sound_mo(mo, sfx_sawful);
            }
            return;
        }
        self.sound_mo(mo, if saw { sfx_sawhit } else { sfx_punch });
        // turn to face target
        let angle = point_to_angle2(self.m[mo].x, self.m[mo].y, self.m[lt].x, self.m[lt].y);
        let m = &mut self.m[mo];
        if !saw {
            m.angle = angle;
            return;
        }
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if (d as i32) < -((ANG90 / 20) as i32) {
                m.angle = angle.wrapping_add(ANG90 / 21);
            } else {
                m.angle = m.angle.wrapping_sub(ANG90 / 20);
            }
        } else if d > ANG90 / 20 {
            m.angle = angle.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUSTATTACKED;
    }

    fn use_ammo(&mut self, n: usize, count: i32) {
        let a = self.winfo(n).ammo;
        self.players[n].ammo[a as usize] -= count;
    }

    /// Common part of the bullet weapons: state, ammo, flash and the aiming slope.
    fn gun_start(&mut self, n: usize, count: i32, flash_ofs: i32) {
        let mo = self.players[n].mo;
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(n, count);
        let f = self.winfo(n).flash + flash_ofs;
        self.set_psprite(n, PS_FLASH, f);
        // see which target is to be aimed at
        let mut an = self.m[mo].angle;
        self.bulletslope = self.aim_line_attack(mo, an, AIMRANGE);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, AIMRANGE);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, AIMRANGE);
            }
        }
    }

    fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.random() % 3 + 1);
        let mut angle = self.m[mo].angle;
        if !accurate {
            angle = angle.wrapping_add((self.subrandom() << 18) as u32);
        }
        self.line_attack(mo, angle, MISSILERANGE, self.bulletslope, damage);
    }

    pub fn a_bfg_spray(&mut self, a: usize) {
        for i in 0..40 {
            let an = self.m[a].angle.wrapping_sub(ANG90 / 2).wrapping_add(ANG90 / 40 * i);
            // a's target is the originator (player) of the missile
            let src = self.m[a].target;
            self.aim_line_attack(src, an, AIMRANGE);
            let lt = self.linetarget;
            if lt == NIL {
                continue;
            }
            let m = &self.m[lt];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height >> 2));
            self.spawn_mobj(x, y, z, MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.random() & 7) + 1;
            }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    fn weapon_action(&mut self, n: usize, pos: usize, act: A) {
        let mo = self.players[n].mo;
        match act {
            A::WeaponReady => self.a_weapon_ready(n, pos),
            A::ReFire => self.a_refire(n),
            A::CheckReload => {
                self.check_ammo(n);
            }
            A::Lower => self.a_lower(n, pos),
            A::Raise => self.a_raise(n, pos),
            A::GunFlash => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let f = self.winfo(n).flash;
                self.set_psprite(n, PS_FLASH, f);
            }
            A::Punch => self.melee_weapon(n, false),
            A::Saw => self.melee_weapon(n, true),
            A::FireMissile => {
                self.use_ammo(n, 1);
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            A::FireBFG => {
                self.use_ammo(n, 40);
                self.spawn_player_missile(mo, MT_BFG);
            }
            A::FirePlasma => {
                self.use_ammo(n, 1);
                let f = self.winfo(n).flash + (self.random() & 1);
                self.set_psprite(n, PS_FLASH, f);
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            A::FirePistol => {
                self.sound_mo(mo, sfx_pistol);
                self.gun_start(n, 1, 0);
                let acc = self.players[n].refire == 0;
                self.gun_shot(mo, acc);
            }
            A::FireShotgun => {
                self.sound_mo(mo, sfx_shotgn);
                self.gun_start(n, 1, 0);
                for _ in 0..7 {
                    self.gun_shot(mo, false);
                }
            }
            A::FireShotgun2 => {
                self.sound_mo(mo, sfx_dshtgn);
                self.gun_start(n, 2, 0);
                for _ in 0..20 {
                    let damage = 5 * (self.random() % 3 + 1);
                    let angle = self.m[mo].angle.wrapping_add((self.subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.subrandom() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            A::FireCGun => {
                self.sound_mo(mo, sfx_pistol);
                if self.players[n].ammo[self.winfo(n).ammo as usize] == 0 {
                    return;
                }
                let ofs = self.players[n].psprites[pos].state - S_CHAIN1;
                self.gun_start(n, 1, ofs);
                let acc = self.players[n].refire == 0;
                self.gun_shot(mo, acc);
            }
            A::Light0 => self.players[n].extralight = 0,
            A::Light1 => self.players[n].extralight = 1,
            A::Light2 => self.players[n].extralight = 2,
            A::OpenShotgun2 => self.sound_mo(mo, sfx_dbopn),
            A::LoadShotgun2 => self.sound_mo(mo, sfx_dbload),
            A::CloseShotgun2 => {
                self.sound_mo(mo, sfx_dbcls);
                self.a_refire(n);
            }
            A::BFGsound => self.sound_mo(mo, sfx_bfg),
            _ => eprintln!("weapon state has a mobj action"),
        }
    }
}
