//! Player weapons / psprites (spec chapter 07 §1-2).
use crate::fixed::*;
use crate::game::*;
use crate::mobj::*;
use crate::tables::*;

pub const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;
const LOWERSPEED: i32 = 6 * FRACUNIT;
const RAISESPEED: i32 = 6 * FRACUNIT;

impl Game {
    pub fn p_set_psprite(&mut self, pn: usize, pos: usize, stnum: usize) {
        let mut stnum = stnum;
        loop {
            if stnum == S_NULL {
                self.players[pn].psprites[pos].state = None;
                break;
            }
            let st = self.states[stnum];
            {
                let psp = &mut self.players[pn].psprites[pos];
                psp.state = Some(stnum);
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.call_psprite_action(st.action, pn, pos);
                if self.players[pn].psprites[pos].state.is_none() {
                    break;
                }
            }
            stnum = self.states[self.players[pn].psprites[pos].state.unwrap()].nextstate;
            if self.players[pn].psprites[pos].tics != 0 {
                break;
            }
        }
    }

    fn call_psprite_action(&mut self, a: Action, pn: usize, pos: usize) {
        use Action::*;
        let mo = self.players[pn].mo.unwrap();
        match a {
            A_WeaponReady => self.a_weapon_ready(pn, pos),
            A_ReFire => self.a_refire(pn),
            A_CheckReload => {
                self.p_check_ammo(pn);
            }
            A_Lower => self.a_lower(pn, pos),
            A_Raise => self.a_raise(pn, pos),
            A_GunFlash => {
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.p_set_psprite(pn, 1, fs);
            }
            A_Light0 => self.players[pn].extralight = 0,
            A_Light1 => self.players[pn].extralight = 1,
            A_Light2 => self.players[pn].extralight = 2,
            A_Punch => self.a_punch(pn),
            A_Saw => self.a_saw(pn),
            A_FireMissile => {
                self.use_ammo(pn, 1);
                self.p_spawn_player_missile(mo, MT_ROCKET);
            }
            A_FireBFG => {
                self.use_ammo(pn, 40);
                self.p_spawn_player_missile(mo, MT_BFG);
            }
            A_FirePlasma => {
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                let r = (self.p_random() & 1) as usize;
                self.p_set_psprite(pn, 1, fs + r);
                self.p_spawn_player_missile(mo, MT_PLASMA);
            }
            A_FirePistol => {
                self.start_sound_mo(mo, sfx_pistol);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.p_set_psprite(pn, 1, fs);
                self.p_bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.p_gun_shot(mo, acc);
            }
            A_FireShotgun => {
                self.start_sound_mo(mo, sfx_shotgn);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.p_set_psprite(pn, 1, fs);
                self.p_bullet_slope(mo);
                for _ in 0..7 {
                    self.p_gun_shot(mo, false);
                }
            }
            A_FireShotgun2 => {
                self.start_sound_mo(mo, sfx_dshtgn);
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 2);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                self.p_set_psprite(pn, 1, fs);
                self.p_bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mobjs[mo].angle.wrapping_add((self.p_random_diff() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.p_random_diff() << 5);
                    self.p_line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            A_FireCGun => {
                self.start_sound_mo(mo, sfx_pistol);
                let am = WEAPONINFO[self.players[pn].readyweapon as usize].ammo;
                if am < 4 && self.players[pn].ammo[am] == 0 {
                    return;
                }
                self.p_set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = WEAPONINFO[self.players[pn].readyweapon as usize].flashstate;
                let cur = self.players[pn].psprites[pos].state.unwrap();
                self.p_set_psprite(pn, 1, fs + cur - S_CHAIN1);
                self.p_bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.p_gun_shot(mo, acc);
            }
            A_BFGsound => self.start_sound_mo(mo, sfx_bfg),
            A_OpenShotgun2 => self.start_sound_mo(mo, sfx_dbopn),
            A_LoadShotgun2 => self.start_sound_mo(mo, sfx_dbload),
            A_CloseShotgun2 => {
                self.start_sound_mo(mo, sfx_dbcls);
                self.a_refire(pn);
            }
            _ => {}
        }
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let am = WEAPONINFO[self.players[pn].readyweapon as usize].ammo;
        if am < 4 {
            self.players[pn].ammo[am] -= n;
        }
    }

    pub fn p_move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            if let Some(st) = psp.state {
                if psp.tics != -1 {
                    self.players[pn].psprites[i].tics -= 1;
                    if self.players[pn].psprites[i].tics == 0 {
                        let ns = self.states[st].nextstate;
                        self.p_set_psprite(pn, i, ns);
                    }
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[1].sx = p.psprites[0].sx;
        p.psprites[1].sy = p.psprites[0].sy;
    }

    pub fn p_setup_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            self.players[pn].psprites[i].state = None;
        }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.p_bring_up_weapon(pn);
    }

    fn p_bring_up_weapon(&mut self, pn: usize) {
        if self.players[pn].pendingweapon == WP_NOCHANGE {
            self.players[pn].pendingweapon = self.players[pn].readyweapon;
        }
        if self.players[pn].pendingweapon == WP_CHAINSAW {
            let mo = self.players[pn].mo.unwrap();
            self.start_sound_mo(mo, sfx_sawup);
        }
        let ns = WEAPONINFO[self.players[pn].pendingweapon as usize].upstate;
        self.players[pn].pendingweapon = WP_NOCHANGE;
        self.players[pn].psprites[0].sy = WEAPONBOTTOM;
        self.p_set_psprite(pn, 0, ns);
    }

    pub fn p_check_ammo(&mut self, pn: usize) -> bool {
        let p = &self.players[pn];
        let am = WEAPONINFO[p.readyweapon as usize].ammo;
        let count = if p.readyweapon == WP_BFG {
            40
        } else if p.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if am == AM_NOAMMO || p.ammo[am] >= count {
            return true;
        }
        let o = &p.weaponowned;
        let a = &p.ammo;
        let gm = self.gamemode;
        let pending = if o[WP_PLASMA as usize] && a[AM_CELL] > 0 && gm != GameMode::Shareware {
            WP_PLASMA
        } else if o[WP_SUPERSHOTGUN as usize] && a[AM_SHELL] > 2 && gm == GameMode::Commercial {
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
        } else if o[WP_BFG as usize] && a[AM_CELL] > 40 && gm != GameMode::Shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        self.players[pn].pendingweapon = pending;
        let ds = WEAPONINFO[self.players[pn].readyweapon as usize].downstate;
        self.p_set_psprite(pn, 0, ds);
        false
    }

    fn p_fire_weapon(&mut self, pn: usize) {
        if !self.p_check_ammo(pn) {
            return;
        }
        let mo = self.players[pn].mo.unwrap();
        self.p_set_mobj_state(mo, S_PLAY_ATK1);
        let ns = WEAPONINFO[self.players[pn].readyweapon as usize].atkstate;
        self.p_set_psprite(pn, 0, ns);
        self.p_noise_alert(mo, mo);
    }

    pub fn p_drop_weapon(&mut self, pn: usize) {
        let ds = WEAPONINFO[self.players[pn].readyweapon as usize].downstate;
        self.p_set_psprite(pn, 0, ds);
    }

    fn a_weapon_ready(&mut self, pn: usize, pos: usize) {
        let mo = self.players[pn].mo.unwrap();
        let s = self.mobjs[mo].state;
        if s == S_PLAY_ATK1 || s == S_PLAY_ATK2 {
            self.p_set_mobj_state(mo, S_PLAY);
        }
        if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[pos].state == Some(S_SAW) {
            self.start_sound_mo(mo, sfx_sawidl);
        }
        if self.players[pn].pendingweapon != WP_NOCHANGE || self.players[pn].health == 0 {
            let ds = WEAPONINFO[self.players[pn].readyweapon as usize].downstate;
            self.p_set_psprite(pn, 0, ds);
            return;
        }
        if self.players[pn].cmd.buttons & BT_ATTACK != 0 {
            let rw = self.players[pn].readyweapon;
            if !self.players[pn].attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
                self.players[pn].attackdown = true;
                self.p_fire_weapon(pn);
                return;
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let p = &mut self.players[pn];
        let angle = ((128 * self.leveltime) & FINEMASK) as usize;
        p.psprites[pos].sx = FRACUNIT + fixed_mul(p.bob, finecosine(angle));
        let angle = angle & (FINEANGLES as usize / 2 - 1);
        p.psprites[pos].sy = WEAPONTOP + fixed_mul(p.bob, finesine(angle));
    }

    fn a_refire(&mut self, pn: usize) {
        let p = &self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            self.players[pn].refire += 1;
            self.p_fire_weapon(pn);
        } else {
            self.players[pn].refire = 0;
            self.p_check_ammo(pn);
        }
    }

    fn a_lower(&mut self, pn: usize, pos: usize) {
        self.players[pn].psprites[pos].sy += LOWERSPEED;
        if self.players[pn].psprites[pos].sy < WEAPONBOTTOM {
            return;
        }
        if self.players[pn].playerstate == PST_DEAD {
            self.players[pn].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[pn].health == 0 {
            self.p_set_psprite(pn, 0, S_NULL);
            return;
        }
        self.players[pn].readyweapon = self.players[pn].pendingweapon;
        self.p_bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, pos: usize) {
        self.players[pn].psprites[pos].sy -= RAISESPEED;
        if self.players[pn].psprites[pos].sy > WEAPONTOP {
            return;
        }
        self.players[pn].psprites[pos].sy = WEAPONTOP;
        let rs = WEAPONINFO[self.players[pn].readyweapon as usize].readystate;
        self.p_set_psprite(pn, 0, rs);
    }

    fn a_punch(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[pn].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_random_diff() << 18) as u32);
        let slope = self.p_aim_line_attack(mo, angle, MELEERANGE);
        self.p_line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.start_sound_mo(mo, sfx_punch);
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            self.mobjs[mo].angle = point_to_angle2(x, y, self.mobjs[lt].x, self.mobjs[lt].y);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let damage = 2 * (self.p_random() % 10 + 1);
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_random_diff() << 18) as u32);
        let slope = self.p_aim_line_attack(mo, angle, MELEERANGE + 1);
        self.p_line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.linetarget else {
            self.start_sound_mo(mo, sfx_sawful);
            return;
        };
        self.start_sound_mo(mo, sfx_sawhit);
        let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let angle = point_to_angle2(x, y, self.mobjs[lt].x, self.mobjs[lt].y);
        let m = &mut self.mobjs[mo];
        if angle.wrapping_sub(m.angle) > ANG180 {
            if angle.wrapping_sub(m.angle) < (ANG90 / 20).wrapping_neg() {
                m.angle = angle.wrapping_add(ANG90 / 21);
            } else {
                m.angle = m.angle.wrapping_sub(ANG90 / 20);
            }
        } else if angle.wrapping_sub(m.angle) > ANG90 / 20 {
            m.angle = angle.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUSTATTACKED;
    }

    fn p_bullet_slope(&mut self, mo: usize) {
        let mut an = self.mobjs[mo].angle;
        self.bulletslope = self.p_aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.p_aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.p_aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn p_gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_random_diff() << 18) as u32);
        }
        let bs = self.bulletslope;
        self.p_line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    pub fn a_bfg_spray(&mut self, mo: usize) {
        let Some(src) = self.mobjs[mo].target else { return };
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.p_aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.linetarget else { continue };
            let l = &self.mobjs[lt];
            let (x, y, z) = (l.x, l.y, l.z.wrapping_add(l.height >> 2));
            self.p_spawn_mobj(x, y, z, MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.p_damage_mobj(lt, Some(src), Some(src), damage);
        }
    }
}
