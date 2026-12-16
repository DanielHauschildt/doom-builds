//! Player weapons (spec 07 §1-2).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const LOWERSPEED: i32 = 6 * FRACUNIT;
const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;

impl Game {
    fn set_psprite(&mut self, pn: usize, pos: usize, mut st: i32) {
        loop {
            if st == S_NULL {
                self.players[pn].psprites[pos].state = 0;
                return;
            }
            let s = self.states[st as usize];
            let psp = &mut self.players[pn].psprites[pos];
            psp.state = st;
            psp.tics = s.tics;
            if s.misc1 != 0 {
                psp.sx = s.misc1 << 16;
                psp.sy = s.misc2 << 16;
            }
            if s.action != Act::None {
                self.psp_action(s.action, pn, pos);
                if self.players[pn].psprites[pos].state == 0 { return; }
            }
            let psp = &self.players[pn].psprites[pos];
            st = self.states[psp.state as usize].next;
            if psp.tics != 0 { return; }
        }
    }
    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = &mut self.players[pn].psprites[i];
            if psp.state != 0 && psp.tics != -1 {
                psp.tics -= 1;
                if psp.tics == 0 {
                    let n = self.states[psp.state as usize].next;
                    self.set_psprite(pn, i, n);
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[1].sx = p.psprites[0].sx;
        p.psprites[1].sy = p.psprites[0].sy;
    }
    pub fn setup_psprites(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.psprites[0].state = 0;
        p.psprites[1].state = 0;
        p.pendingweapon = p.readyweapon;
        self.bring_up_weapon(pn);
    }
    fn bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE { p.pendingweapon = p.readyweapon; }
        let w = p.pendingweapon;
        let mo = p.mo;
        if w == WP_CHAINSAW { self.start_sound(Origin::Mobj(mo), sfx_sawup); }
        let p = &mut self.players[pn];
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[0].sy = WEAPONBOTTOM;
        self.set_psprite(pn, 0, WEAPONINFO[w as usize].up);
    }
    fn winfo(&self, pn: usize) -> &'static WeaponInfo { &WEAPONINFO[self.players[pn].readyweapon as usize] }
    fn check_ammo(&mut self, pn: usize) -> bool {
        let gm = self.gamemode;
        let wi = self.winfo(pn);
        let p = &mut self.players[pn];
        let count = match p.readyweapon { WP_BFG => 40, WP_SUPERSHOTGUN => 2, _ => 1 };
        if wi.ammo == AM_NOAMMO || p.ammo[wi.ammo] >= count { return true; }
        let own = |w: i32| p.weaponowned[w as usize];
        p.pendingweapon = if own(WP_PLASMA) && p.ammo[AM_CELL] > 0 && gm != SHAREWARE { WP_PLASMA }
            else if own(WP_SUPERSHOTGUN) && p.ammo[AM_SHELL] > 2 && gm == COMMERCIAL { WP_SUPERSHOTGUN }
            else if own(WP_CHAINGUN) && p.ammo[AM_CLIP] > 0 { WP_CHAINGUN }
            else if own(WP_SHOTGUN) && p.ammo[AM_SHELL] > 0 { WP_SHOTGUN }
            else if p.ammo[AM_CLIP] > 0 { WP_PISTOL }
            else if own(WP_CHAINSAW) { WP_CHAINSAW }
            else if own(WP_MISSILE) && p.ammo[AM_MISL] > 0 { WP_MISSILE }
            else if own(WP_BFG) && p.ammo[AM_CELL] > 40 && gm != SHAREWARE { WP_BFG }
            else { WP_FIST };
        self.set_psprite(pn, 0, wi.down);
        false
    }
    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) { return; }
        let mo = self.players[pn].mo;
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let a = self.winfo(pn).atk;
        self.set_psprite(pn, 0, a);
        self.noise_alert(mo, mo);
    }
    pub fn drop_weapon(&mut self, pn: usize) {
        let d = self.winfo(pn).down;
        self.set_psprite(pn, 0, d);
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let a = self.winfo(pn).ammo;
        self.players[pn].ammo[a] -= n;
    }
    fn refire_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.cmd.buttons as i32 & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            p.refire += 1;
            self.fire_weapon(pn);
        } else {
            p.refire = 0;
            self.check_ammo(pn);
        }
    }
    fn flash(&mut self, pn: usize, off: i32) {
        let f = self.winfo(pn).flash + off;
        self.set_psprite(pn, 1, f);
    }
    fn bullet_slope(&mut self, mo: usize) {
        const R: i32 = 16 * 64 * FRACUNIT;
        let an = self.mobjs[mo].angle;
        self.bulletslope = self.aim_line_attack(mo, an, R);
        if self.linetarget == NIL {
            let an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, R);
            if self.linetarget == NIL { self.bulletslope = self.aim_line_attack(mo, an.wrapping_sub(2 << 26), R); }
        }
    }
    fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate { angle = angle.wrapping_add((self.p_subrandom() << 18) as u32); }
        let s = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    fn psp_action(&mut self, a: Act, pn: usize, pos: usize) {
        use Act::*;
        let mo = self.players[pn].mo;
        let org = Origin::Mobj(mo);
        match a {
            A_WeaponReady => {
                let st = self.mobjs[mo].state;
                if st == S_PLAY_ATK1 || st == S_PLAY_ATK2 { self.set_mobj_state(mo, S_PLAY); }
                let p = &self.players[pn];
                if p.readyweapon == WP_CHAINSAW && p.psprites[pos].state == S_SAW { self.start_sound(org, sfx_sawidl); }
                let p = &mut self.players[pn];
                if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
                    let d = self.winfo(pn).down;
                    self.set_psprite(pn, 0, d);
                    return;
                }
                if p.cmd.buttons as i32 & BT_ATTACK != 0 {
                    if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                        p.attackdown = true;
                        self.fire_weapon(pn);
                        return;
                    }
                } else {
                    p.attackdown = false;
                }
                let angle = (128 * self.leveltime) & FINEMASK;
                let bob = p.bob;
                let psp = &mut p.psprites[pos];
                psp.sx = FRACUNIT + fmul(bob, FINESINE[angle as usize + 2048]);
                psp.sy = WEAPONTOP + fmul(bob, FINESINE[(angle & 4095) as usize]);
            }
            A_ReFire => self.refire_weapon(pn),
            A_CheckReload => { self.check_ammo(pn); }
            A_Lower => {
                let p = &mut self.players[pn];
                p.psprites[pos].sy += LOWERSPEED;
                if p.psprites[pos].sy < WEAPONBOTTOM { return; }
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
            A_Raise => {
                let psp = &mut self.players[pn].psprites[pos];
                psp.sy -= LOWERSPEED;
                if psp.sy > WEAPONTOP { return; }
                psp.sy = WEAPONTOP;
                let r = self.winfo(pn).ready;
                self.set_psprite(pn, 0, r);
            }
            A_GunFlash => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.flash(pn, 0);
            }
            A_Light0 => self.players[pn].extralight = 0,
            A_Light1 => self.players[pn].extralight = 1,
            A_Light2 => self.players[pn].extralight = 2,
            A_Punch => {
                let mut d = (self.p_random() % 10 + 1) << 1;
                if self.players[pn].powers[PW_STRENGTH] != 0 { d *= 10; }
                let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE);
                self.line_attack(mo, angle, MELEERANGE, slope, d);
                if self.linetarget != NIL {
                    self.start_sound(org, sfx_punch);
                    let (m, t) = (self.mobjs[mo], self.mobjs[self.linetarget]);
                    self.mobjs[mo].angle = point_to_angle(m.x, m.y, t.x, t.y);
                }
            }
            A_Saw => {
                let d = 2 * (self.p_random() % 10 + 1);
                let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
                self.line_attack(mo, angle, MELEERANGE + 1, slope, d);
                if self.linetarget == NIL {
                    self.start_sound(org, sfx_sawful);
                    return;
                }
                self.start_sound(org, sfx_sawhit);
                let t = self.mobjs[self.linetarget];
                let m = &mut self.mobjs[mo];
                let angle = point_to_angle(m.x, m.y, t.x, t.y);
                let delta = angle.wrapping_sub(m.angle);
                if delta > ANG180 {
                    if delta < (ANG90 / 20).wrapping_neg() { m.angle = angle.wrapping_add(ANG90 / 21); } else { m.angle = m.angle.wrapping_sub(ANG90 / 20); }
                } else if delta > ANG90 / 20 {
                    m.angle = angle.wrapping_sub(ANG90 / 21);
                } else {
                    m.angle = m.angle.wrapping_add(ANG90 / 20);
                }
                m.flags |= MF_JUSTATTACKED;
            }
            A_FireMissile => { self.use_ammo(pn, 1); self.spawn_player_missile(mo, MT_ROCKET) }
            A_FireBFG => { self.use_ammo(pn, 40); self.spawn_player_missile(mo, MT_BFG) }
            A_FirePlasma => {
                self.use_ammo(pn, 1);
                let r = self.p_random() & 1;
                self.flash(pn, r);
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            A_FirePistol => {
                self.start_sound(org, sfx_pistol);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                self.flash(pn, 0);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            A_FireShotgun => {
                self.start_sound(org, sfx_shotgn);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                self.flash(pn, 0);
                self.bullet_slope(mo);
                for _ in 0..7 { self.gun_shot(mo, false); }
            }
            A_FireShotgun2 => {
                self.start_sound(org, sfx_dshtgn);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 2);
                self.flash(pn, 0);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let d = 5 * (self.p_random() % 3 + 1);
                    let a = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let s = self.bulletslope + (self.p_subrandom() << 5);
                    self.line_attack(mo, a, MISSILERANGE, s, d);
                }
            }
            A_FireCGun => {
                self.start_sound(org, sfx_pistol);
                let am = self.winfo(pn).ammo;
                if self.players[pn].ammo[am] == 0 { return; }
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let off = self.players[pn].psprites[pos].state - S_CHAIN1;
                self.flash(pn, off);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            A_BFGsound => self.start_sound(org, sfx_bfg),
            A_OpenShotgun2 => self.start_sound(org, sfx_dbopn),
            A_LoadShotgun2 => self.start_sound(org, sfx_dbload),
            A_CloseShotgun2 => { self.start_sound(org, sfx_dbcls); self.refire_weapon(pn) }
            other => panic!("mobj action {:?} on a psprite", other),
        }
    }

    pub fn a_bfgspray(&mut self, mo: usize) {
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40) * i);
            let src = self.mobjs[mo].target;
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NIL { continue; }
            let lt = self.linetarget;
            let t = self.mobjs[lt];
            self.spawn_mobj(t.x, t.y, t.z + (t.height >> 2), MT_EXTRABFG);
            let mut d = 0;
            for _ in 0..15 { d += (self.p_random() & 7) + 1; }
            self.damage_mobj(lt, src, src, d);
        }
    }
}
