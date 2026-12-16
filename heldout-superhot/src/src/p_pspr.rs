//! Chapter 07 §1-2: player weapon sprites and weapon actions.
use crate::data::*;
use crate::game::*;
use crate::info::Action;
use crate::math::*;
use crate::sound::Origin;

const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
const WEAPONTOP: i32 = 32 * FRACUNIT;
const AIMRANGE: i32 = 16 * 64 * FRACUNIT;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, st: usize) {
        let mut st = st;
        loop {
            if st == S_NULL { self.players[p].psprites[pos].state = S_NULL; return; }
            let s = self.states[st];
            let psp = &mut self.players[p].psprites[pos];
            psp.state = st;
            psp.tics = s.tics;
            if s.misc1 != 0 { psp.sx = s.misc1 << 16; psp.sy = s.misc2 << 16; }
            if s.action != Action::None {
                self.psp_action(s.action, p, pos);
                if self.players[p].psprites[pos].state == S_NULL { return; }
            }
            let psp = &self.players[p].psprites[pos];
            st = self.states[psp.state].next;
            if psp.tics != 0 { return; }
        }
    }
    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let psp = &mut self.players[p].psprites[i];
            if psp.state != S_NULL && psp.tics != -1 {
                psp.tics -= 1;
                if psp.tics == 0 { let n = self.states[psp.state].next; self.set_psprite(p, i, n); }
            }
        }
        let w = self.players[p].psprites[0];
        let f = &mut self.players[p].psprites[1];
        f.sx = w.sx; f.sy = w.sy;
    }
    pub fn setup_psprites(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.psprites[0].state = S_NULL; pl.psprites[1].state = S_NULL;
        pl.pendingweapon = pl.readyweapon;
        self.bring_up_weapon(p);
    }
    fn bring_up_weapon(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.pendingweapon == WP_NOCHANGE { pl.pendingweapon = pl.readyweapon; }
        let w = pl.pendingweapon;
        pl.pendingweapon = WP_NOCHANGE;
        pl.psprites[0].sy = WEAPONBOTTOM;
        if w == WP_CHAINSAW { let m = self.players[p].mo; self.start_sound(Origin::Mobj(m), sfx_sawup); }
        self.set_psprite(p, 0, WEAPONINFO[w].upstate);
    }
    fn check_ammo(&mut self, p: usize) -> bool {
        let share = self.mode == GameMode::Shareware;
        let com = self.commercial();
        let pl = &mut self.players[p];
        let ammo = WEAPONINFO[pl.readyweapon].ammo;
        let count = match pl.readyweapon { WP_BFG => 40, WP_SUPERSHOTGUN => 2, _ => 1 };
        if ammo == AM_NOAMMO || pl.ammo[ammo] >= count { return true; }
        let (o, a) = (&pl.weaponowned, &pl.ammo);
        pl.pendingweapon = if o[WP_PLASMA] && a[AM_CELL] > 0 && !share { WP_PLASMA }
            else if o[WP_SUPERSHOTGUN] && a[AM_SHELL] > 2 && com { WP_SUPERSHOTGUN }
            else if o[WP_CHAINGUN] && a[AM_CLIP] > 0 { WP_CHAINGUN }
            else if o[WP_SHOTGUN] && a[AM_SHELL] > 0 { WP_SHOTGUN }
            else if a[AM_CLIP] > 0 { WP_PISTOL }
            else if o[WP_CHAINSAW] { WP_CHAINSAW }
            else if o[WP_MISSILE] && a[AM_MISL] > 0 { WP_MISSILE }
            else if o[WP_BFG] && a[AM_CELL] > 40 && !share { WP_BFG }
            else { WP_FIST };
        let d = WEAPONINFO[pl.readyweapon].downstate;
        self.set_psprite(p, 0, d);
        false
    }
    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) { return; }
        let m = self.players[p].mo;
        self.set_mobj_state(m, S_PLAY_ATK1);
        let s = WEAPONINFO[self.players[p].readyweapon].atkstate;
        self.set_psprite(p, 0, s);
        self.noise_alert(m, m);
    }
    pub fn drop_weapon(&mut self, p: usize) {
        let s = WEAPONINFO[self.players[p].readyweapon].downstate;
        self.set_psprite(p, 0, s);
    }
    fn bullet_slope(&mut self, m: usize) {
        let mut an = self.mobjs[m].angle;
        self.bulletslope = self.aim_line_attack(m, an, AIMRANGE);
        if self.linetarget == NIL {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(m, an, AIMRANGE);
            if self.linetarget == NIL {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(m, an, AIMRANGE);
            }
        }
    }
    fn gun_shot(&mut self, m: usize, accurate: bool) {
        let d = 5 * (self.p_random() % 3 + 1);
        let mut an = self.mobjs[m].angle;
        if !accurate { an = an.wrapping_add((self.p_subrandom() << 18) as u32); }
        self.line_attack(m, an, MISSILERANGE, self.bulletslope, d);
    }
    fn a_refire(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
            pl.refire += 1;
            self.fire_weapon(p);
        } else { pl.refire = 0; self.check_ammo(p); }
    }
    fn psp_action(&mut self, a: Action, p: usize, pos: usize) {
        use Action::*;
        let m = self.players[p].mo;
        let rw = self.players[p].readyweapon;
        let wi = WEAPONINFO[rw];
        let here = Origin::Mobj(m);
        match a {
            WeaponReady => {
                if self.mobjs[m].state == S_PLAY_ATK1 || self.mobjs[m].state == S_PLAY_ATK2 { self.set_mobj_state(m, S_PLAY); }
                if rw == WP_CHAINSAW && self.players[p].psprites[pos].state == S_SAW { self.start_sound(here, sfx_sawidl); }
                let pl = &mut self.players[p];
                if pl.pendingweapon != WP_NOCHANGE || pl.health == 0 { self.set_psprite(p, 0, wi.downstate); return; }
                if pl.cmd.buttons & BT_ATTACK != 0 {
                    if !pl.attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
                        pl.attackdown = true;
                        self.fire_weapon(p);
                        return;
                    }
                } else { pl.attackdown = false; }
                let an = (128 * self.leveltime) & FINEMASK;
                let psp = &mut pl.psprites[pos];
                psp.sx = FRACUNIT + fixed_mul(pl.bob, finecosine(an as u32));
                psp.sy = WEAPONTOP + fixed_mul(pl.bob, finesine((an & 4095) as u32));
            }
            ReFire => self.a_refire(p),
            CheckReload => { self.check_ammo(p); }
            Lower => {
                let pl = &mut self.players[p];
                let psp = &mut pl.psprites[pos];
                psp.sy += 6 * FRACUNIT;
                if psp.sy < WEAPONBOTTOM { return; }
                if pl.playerstate == PST_DEAD { psp.sy = WEAPONBOTTOM; return; }
                if pl.health == 0 { self.set_psprite(p, 0, S_NULL); return; }
                pl.readyweapon = pl.pendingweapon;
                self.bring_up_weapon(p);
            }
            Raise => {
                let psp = &mut self.players[p].psprites[pos];
                psp.sy -= 6 * FRACUNIT;
                if psp.sy > WEAPONTOP { return; }
                psp.sy = WEAPONTOP;
                self.set_psprite(p, 0, wi.readystate);
            }
            GunFlash => { self.set_mobj_state(m, S_PLAY_ATK2); self.set_psprite(p, 1, wi.flashstate); }
            Light0 => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => {
                let mut d = (self.p_random() % 10 + 1) << 1;
                if self.players[p].powers[PW_STRENGTH] != 0 { d *= 10; }
                let an = self.mobjs[m].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let sl = self.aim_line_attack(m, an, MELEERANGE);
                self.line_attack(m, an, MELEERANGE, sl, d);
                if self.linetarget != NIL {
                    self.start_sound(here, sfx_punch);
                    let t = self.mobjs[self.linetarget];
                    let mo = &mut self.mobjs[m];
                    mo.angle = point_to_angle(mo.x, mo.y, t.x, t.y);
                }
            }
            Saw => {
                let d = 2 * (self.p_random() % 10 + 1);
                let an = self.mobjs[m].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let sl = self.aim_line_attack(m, an, MELEERANGE + 1);
                self.line_attack(m, an, MELEERANGE + 1, sl, d);
                if self.linetarget == NIL { self.start_sound(here, sfx_sawful); return; }
                self.start_sound(here, sfx_sawhit);
                let t = self.mobjs[self.linetarget];
                let mo = &mut self.mobjs[m];
                let an = point_to_angle(mo.x, mo.y, t.x, t.y);
                let delta = an.wrapping_sub(mo.angle);
                if delta > ANG180 {
                    if delta < (ANG90 / 20).wrapping_neg() { mo.angle = an.wrapping_add(ANG90 / 21); } else { mo.angle = mo.angle.wrapping_sub(ANG90 / 20); }
                } else if delta > ANG90 / 20 { mo.angle = an.wrapping_sub(ANG90 / 21); } else { mo.angle = mo.angle.wrapping_add(ANG90 / 20); }
                mo.flags |= MF_JUSTATTACKED;
            }
            FireMissile => { self.players[p].ammo[wi.ammo] -= 1; self.spawn_player_missile(m, MT_ROCKET); }
            FireBFG => { self.players[p].ammo[wi.ammo] -= 40; self.spawn_player_missile(m, MT_BFG); }
            FirePlasma => {
                self.players[p].ammo[wi.ammo] -= 1;
                let f = wi.flashstate + (self.p_random() & 1) as usize;
                self.set_psprite(p, 1, f);
                self.spawn_player_missile(m, MT_PLASMA);
            }
            FirePistol => {
                self.start_sound(here, sfx_pistol);
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.players[p].ammo[wi.ammo] -= 1;
                self.set_psprite(p, 1, wi.flashstate);
                self.bullet_slope(m);
                let acc = self.players[p].refire == 0;
                self.gun_shot(m, acc);
            }
            FireShotgun => {
                self.start_sound(here, sfx_shotgn);
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.players[p].ammo[wi.ammo] -= 1;
                self.set_psprite(p, 1, wi.flashstate);
                self.bullet_slope(m);
                for _ in 0..7 { self.gun_shot(m, false); }
            }
            FireShotgun2 => {
                self.start_sound(here, sfx_dshtgn);
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.players[p].ammo[wi.ammo] -= 2;
                self.set_psprite(p, 1, wi.flashstate);
                self.bullet_slope(m);
                for _ in 0..20 {
                    let d = 5 * (self.p_random() % 3 + 1);
                    let an = self.mobjs[m].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let sl = self.bulletslope + (self.p_subrandom() << 5);
                    self.line_attack(m, an, MISSILERANGE, sl, d);
                }
            }
            FireCGun => {
                self.start_sound(here, sfx_pistol);
                if self.players[p].ammo[wi.ammo] == 0 { return; }
                self.set_mobj_state(m, S_PLAY_ATK2);
                self.players[p].ammo[wi.ammo] -= 1;
                let f = wi.flashstate + self.players[p].psprites[pos].state - S_CHAIN1;
                self.set_psprite(p, 1, f);
                self.bullet_slope(m);
                let acc = self.players[p].refire == 0;
                self.gun_shot(m, acc);
            }
            BFGsound => self.start_sound(here, sfx_bfg),
            OpenShotgun2 => self.start_sound(here, sfx_dbopn),
            LoadShotgun2 => self.start_sound(here, sfx_dbload),
            CloseShotgun2 => { self.start_sound(here, sfx_dbcls); self.a_refire(p); }
            _ => {}
        }
    }
    pub fn a_bfg_spray(&mut self, m: usize) {
        let (angle, src) = (self.mobjs[m].angle, self.mobjs[m].target);
        for i in 0..40u32 {
            let an = angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40) * i);
            self.aim_line_attack(src, an, AIMRANGE);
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
