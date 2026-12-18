//! Player weapons (chapter 07 §1-3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, stnum: i32) {
        let mut stnum = stnum;
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[p].psprites[pos].state = None;
                break;
            }
            let st = self.states[stnum as usize];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = Some(stnum);
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.weapon_action(p, pos, st.action);
                if self.players[p].psprites[pos].state.is_none() { break; }
            }
            let cur = self.players[p].psprites[pos].state.unwrap();
            stnum = self.states[cur as usize].next;
            if self.players[p].psprites[pos].tics != 0 { break; }
            guard += 1;
            if guard > 1_000_000 { crate::wad::fatal("P_SetPsprite: endless chain"); }
        }
    }

    fn weapon_action(&mut self, p: usize, pos: usize, a: Action) {
        use Action::*;
        let mo = self.players[p].mo.unwrap();
        match a {
            WeaponReady => self.a_weapon_ready(p, pos),
            RaiseWeapon => self.a_raise(p, pos),
            LowerWeapon => self.a_lower(p, pos),
            Refire => self.a_refire_w(p),
            CheckReload => { self.check_ammo(p); }
            GunFlash => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let fs = self.weaponinfo[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => self.a_punch(p),
            Saw => self.a_saw(p),
            FirePistol => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_PISTOL);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            FireShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_SHOTGN);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..7 { self.gun_shot(mo, false); }
            }
            FireSuperShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_DSHTGN);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 2);
                let fs = self.weaponinfo[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.p_subrandom() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            FireChaingun => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_PISTOL);
                let am = self.weaponinfo[self.players[p].readyweapon].ammo;
                if am >= 0 && (am as usize) < NUMAMMO && self.players[p].ammo[am as usize] == 0 { return; }
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon].flashstate;
                let cur = self.players[p].psprites[pos].state.unwrap_or(S_CHAIN1);
                self.set_psprite(p, PS_FLASH, fs + cur - S_CHAIN1);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            OpenSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), SFX_DBOPN),
            LoadSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), SFX_DBLOAD),
            CloseSuperShotgun => { self.start_sound(SoundOrigin::Mobj(mo), SFX_DBCLS); self.a_refire_w(p); }
            FireRocket => { self.use_ammo(p, 1); self.spawn_player_missile(mo, MT_ROCKET); }
            FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(p, PS_FLASH, fs + r);
                self.spawn_player_missile(mo, MT_PLASMASHOT);
            }
            BfgChargeSound => self.start_sound(SoundOrigin::Mobj(mo), SFX_BFG),
            FireBfg => { self.use_ammo(p, 40); self.spawn_player_missile(mo, MT_BFGSHOT); }
            _ => {}
        }
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let am = self.weaponinfo[self.players[p].readyweapon].ammo;
        if am >= 0 && (am as usize) < NUMAMMO {
            self.players[p].ammo[am as usize] -= n;
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            let mo = self.players[p].mo.unwrap();
            self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWUP);
        }
        let newstate = self.weaponinfo[self.players[p].pendingweapon].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let am = self.weaponinfo[pl.readyweapon].ammo;
        let count = if pl.readyweapon == WP_BFG { 40 } else if pl.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if am == AM_NOAMMO || (am >= 0 && (am as usize) < NUMAMMO && pl.ammo[am as usize] >= count) { return true; }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.gamemode == GameMode::Commercial;
        let pl = &mut self.players[p];
        pl.pendingweapon = if pl.weaponowned[WP_PLASMA] && pl.ammo[AM_CELL] != 0 && !shareware { WP_PLASMA }
            else if pl.weaponowned[WP_SUPERSHOTGUN] && pl.ammo[AM_SHELL] > 2 && commercial { WP_SUPERSHOTGUN }
            else if pl.weaponowned[WP_CHAINGUN] && pl.ammo[AM_CLIP] != 0 { WP_CHAINGUN }
            else if pl.weaponowned[WP_SHOTGUN] && pl.ammo[AM_SHELL] != 0 { WP_SHOTGUN }
            else if pl.ammo[AM_CLIP] != 0 { WP_PISTOL }
            else if pl.weaponowned[WP_CHAINSAW] { WP_CHAINSAW }
            else if pl.weaponowned[WP_MISSILE] && pl.ammo[AM_MISL] != 0 { WP_MISSILE }
            else if pl.weaponowned[WP_BFG] && pl.ammo[AM_CELL] > 40 && !shareware { WP_BFG }
            else { WP_FIST };
        let ds = self.weaponinfo[self.players[p].readyweapon].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) { return; }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.weaponinfo[self.players[p].readyweapon].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.weaponinfo[self.players[p].readyweapon].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo.unwrap();
        let s = self.mobjs[mo].state;
        if s == S_PLAY_ATK1 || s == S_PLAY_ATK2 { self.set_mobj_state(mo, S_PLAY); }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == Some(S_SAW) {
            self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWIDL);
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.weaponinfo[self.players[p].readyweapon].downstate;
            self.set_psprite(p, PS_WEAPON, ds);
            return;
        }
        if self.players[p].cmd.buttons & BT_ATTACK != 0 {
            let rw = self.players[p].readyweapon;
            if !self.players[p].attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
                self.players[p].attackdown = true;
                self.fire_weapon(p);
                return;
            }
        } else {
            self.players[p].attackdown = false;
        }
        let pl = &mut self.players[p];
        let angle = (128i32.wrapping_mul(self.leveltime) as usize) & FINEMASK;
        pl.psprites[pos].sx = FRACUNIT.wrapping_add(fixed_mul(pl.bob, finecosine(angle)));
        let angle = angle & (FINEANGLES / 2 - 1);
        pl.psprites[pos].sy = WEAPONTOP.wrapping_add(fixed_mul(pl.bob, finesine(angle)));
    }

    fn a_refire_w(&mut self, p: usize) {
        let pl = &self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
            self.players[p].refire += 1;
            self.fire_weapon(p);
        } else {
            self.players[p].refire = 0;
            self.check_ammo(p);
        }
    }

    fn a_lower(&mut self, p: usize, pos: usize) {
        let psp = &mut self.players[p].psprites[pos];
        psp.sy = psp.sy.wrapping_add(LOWERSPEED);
        if psp.sy < WEAPONBOTTOM { return; }
        if self.players[p].playerstate == PlayerState::Dead {
            self.players[p].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[p].health == 0 {
            self.set_psprite(p, PS_WEAPON, 0);
            return;
        }
        self.players[p].readyweapon = self.players[p].pendingweapon;
        self.bring_up_weapon(p);
    }

    fn a_raise(&mut self, p: usize, pos: usize) {
        let psp = &mut self.players[p].psprites[pos];
        psp.sy = psp.sy.wrapping_sub(RAISESPEED);
        if psp.sy > WEAPONTOP { return; }
        psp.sy = WEAPONTOP;
        let rs = self.weaponinfo[self.players[p].readyweapon].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 { damage *= 10; }
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound(SoundOrigin::Mobj(mo), SFX_PUNCH);
            let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
            let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
            self.mobjs[mo].angle = point_to_angle2(mx, my, lx, ly);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let damage = 2 * (self.p_random() % 10 + 1);
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.linetarget else {
            self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWFUL);
            return;
        };
        self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWHIT);
        let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
        let angle = point_to_angle2(mx, my, lx, ly);
        let m = &mut self.mobjs[mo];
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if (d as i32) < -((ANG90 / 20) as i32) { m.angle = angle.wrapping_add(ANG90 / 21); }
            else { m.angle = m.angle.wrapping_sub(ANG90 / 20); }
        } else if d > ANG90 / 20 {
            m.angle = angle.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUSTATTACKED;
    }

    fn bullet_slope(&mut self, mo: usize) {
        let mut an = self.mobjs[mo].angle;
        self.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate { angle = angle.wrapping_add((self.p_subrandom() << 18) as u32); }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    /// The BFG shot's rays (chapter 07 §3.7). Belongs to the shot object.
    pub fn a_bfg_spray(&mut self, mo: usize) {
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            let src = self.mobjs[mo].target;
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.linetarget else { continue; };
            let l = &self.mobjs[lt];
            let (x, y, z) = (l.x, l.y, l.z.wrapping_add(l.height >> 2));
            self.spawn_mobj(x, y, z, MT_BFGHIT);
            let mut damage = 0;
            for _ in 0..15 { damage += (self.p_random() & 7) + 1; }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 { self.players[p].psprites[i].state = None; }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }

    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let psp = self.players[p].psprites[i];
            if let Some(st) = psp.state {
                if psp.tics != -1 {
                    self.players[p].psprites[i].tics -= 1;
                    if self.players[p].psprites[i].tics == 0 {
                        let next = self.states[st as usize].next;
                        self.set_psprite(p, i, next);
                    }
                }
            }
        }
        let w = self.players[p].psprites[PS_WEAPON];
        self.players[p].psprites[PS_FLASH].sx = w.sx;
        self.players[p].psprites[PS_FLASH].sy = w.sy;
    }
}
