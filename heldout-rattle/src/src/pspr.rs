// Weapon pictures and weapon actions (chapter 07 §1-3).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::map::*;
use crate::tables::*;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;
pub const WEAPONBOTTOM: i32 = 128 * FRACUNIT;
pub const WEAPONTOP: i32 = 32 * FRACUNIT;
pub const LOWERSPEED: i32 = 6 * FRACUNIT;
pub const RAISESPEED: i32 = 6 * FRACUNIT;
pub const BFGCELLS: i32 = 40;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, stnum: i32) {
        let mut stnum = stnum;
        loop {
            if stnum == 0 {
                self.players[p].psprites[pos].state = -1;
                break;
            }
            let st = self.states[stnum as usize];
            self.players[p].psprites[pos].state = stnum;
            self.players[p].psprites[pos].tics = st.tics;
            if st.misc1 != 0 {
                self.players[p].psprites[pos].sx = st.misc1 << FRACBITS;
                self.players[p].psprites[pos].sy = st.misc2 << FRACBITS;
            }
            if st.action != A_NONE {
                self.psprite_action(st.action, p, pos);
                if self.players[p].psprites[pos].state < 0 {
                    break;
                }
            }
            let cur = self.players[p].psprites[pos].state;
            stnum = self.states[cur as usize].next;
            if self.players[p].psprites[pos].tics != 0 {
                break;
            }
        }
    }

    fn psprite_action(&mut self, act: u8, p: usize, pos: usize) {
        match act {
            A_WEAPON_READY => self.a_weapon_ready(p, pos),
            A_RAISE_WEAPON => self.a_raise(p, pos),
            A_LOWER_WEAPON => self.a_lower(p, pos),
            A_REFIRE => self.a_refire(p),
            A_CHECK_RELOAD => {
                self.check_ammo(p);
            }
            A_GUN_FLASH => {
                let mo = self.players[p].mo;
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            A_LIGHT_OFF => self.players[p].extralight = 0,
            A_LIGHT_1 => self.players[p].extralight = 1,
            A_LIGHT_2 => self.players[p].extralight = 2,
            A_PUNCH => self.a_punch(p),
            A_SAW => self.a_saw(p),
            A_FIRE_PISTOL => self.a_fire_pistol(p),
            A_FIRE_SHOTGUN => self.a_fire_shotgun(p),
            A_FIRE_SUPER_SHOTGUN => self.a_fire_shotgun2(p),
            A_FIRE_CHAINGUN => self.a_fire_cgun(p, pos),
            A_OPEN_SUPER_SHOTGUN => {
                let mo = self.players[p].mo;
                self.start_sound_mobj(mo, SFX_DBOPN);
            }
            A_LOAD_SUPER_SHOTGUN => {
                let mo = self.players[p].mo;
                self.start_sound_mobj(mo, SFX_DBLOAD);
            }
            A_CLOSE_SUPER_SHOTGUN => {
                let mo = self.players[p].mo;
                self.start_sound_mobj(mo, SFX_DBCLS);
                self.a_refire(p);
            }
            A_FIRE_ROCKET => {
                let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
                self.dec_ammo(p, am, 1);
                let mo = self.players[p].mo;
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            A_FIRE_PLASMA => {
                let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
                self.dec_ammo(p, am, 1);
                let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
                let r = self.rng.p() & 1;
                self.set_psprite(p, PS_FLASH, fs + r);
                let mo = self.players[p].mo;
                self.spawn_player_missile(mo, MT_PLASMA_SHOT);
            }
            A_BFG_CHARGE_SOUND => {
                let mo = self.players[p].mo;
                self.start_sound_mobj(mo, SFX_BFG);
            }
            A_FIRE_BFG => {
                let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
                self.dec_ammo(p, am, BFGCELLS);
                let mo = self.players[p].mo;
                self.spawn_player_missile(mo, MT_BFG_SHOT);
            }
            _ => {}
        }
    }

    fn dec_ammo(&mut self, p: usize, am: i32, n: i32) {
        if am >= 0 && (am as usize) < NUMAMMO {
            self.players[p].ammo[am as usize] -= n;
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            let mo = self.players[p].mo;
            self.start_sound_mobj(mo, SFX_SAWUP);
        }
        let newstate = self.weaponinfo[self.players[p].pendingweapon as usize].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let rw = self.players[p].readyweapon;
        let ammo = self.weaponinfo[rw as usize].ammo;
        let count = if rw == WP_BFG { BFGCELLS } else if rw == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || (ammo >= 0 && (ammo as usize) < NUMAMMO && self.players[p].ammo[ammo as usize] >= count) {
            return true;
        }
        let pl = &self.players[p];
        let shareware = self.gamemode == SHAREWARE;
        let commercial = self.gamemode == COMMERCIAL;
        let w = &pl.weaponowned;
        let a = &pl.ammo;
        let nw = if w[WP_PLASMA as usize] && a[AM_CELL as usize] > 0 && !shareware {
            WP_PLASMA
        } else if w[WP_SUPERSHOTGUN as usize] && a[AM_SHELL as usize] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if w[WP_CHAINGUN as usize] && a[AM_CLIP as usize] > 0 {
            WP_CHAINGUN
        } else if w[WP_SHOTGUN as usize] && a[AM_SHELL as usize] > 0 {
            WP_SHOTGUN
        } else if a[AM_CLIP as usize] > 0 {
            WP_PISTOL
        } else if w[WP_CHAINSAW as usize] {
            WP_CHAINSAW
        } else if w[WP_MISSILE as usize] && a[AM_MISL as usize] > 0 {
            WP_MISSILE
        } else if w[WP_BFG as usize] && a[AM_CELL as usize] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        self.players[p].pendingweapon = nw;
        let ds = self.weaponinfo[rw as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo;
        self.set_mobj_state(mo, S_PLAYER_ATTACK_1);
        let ns = self.weaponinfo[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo;
        let st = self.mobjs[mo as usize].state;
        if st == S_PLAYER_ATTACK_1 || st == S_PLAYER_ATTACK_2 {
            self.set_mobj_state(mo, S_PLAYER);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == S_CHAINSAW_READY {
            self.start_sound_mobj(mo, SFX_SAWIDL);
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.weaponinfo[self.players[p].readyweapon as usize].downstate;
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
        let angle = (128i32.wrapping_mul(self.leveltime) as usize) & FINEMASK;
        let bob = self.players[p].bob;
        self.players[p].psprites[pos].sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        let a2 = angle & (4096 - 1);
        self.players[p].psprites[pos].sy = WEAPONTOP + fixed_mul(bob, finesine(a2));
    }

    fn a_refire(&mut self, p: usize) {
        if self.players[p].cmd.buttons & BT_ATTACK != 0 && self.players[p].pendingweapon == WP_NOCHANGE && self.players[p].health != 0 {
            self.players[p].refire += 1;
            self.fire_weapon(p);
        } else {
            self.players[p].refire = 0;
            self.check_ammo(p);
        }
    }

    fn a_lower(&mut self, p: usize, pos: usize) {
        self.players[p].psprites[pos].sy += LOWERSPEED;
        if self.players[p].psprites[pos].sy < WEAPONBOTTOM {
            return;
        }
        if self.players[p].playerstate == PST_DEAD {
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
        self.players[p].psprites[pos].sy -= RAISESPEED;
        if self.players[p].psprites[pos].sy > WEAPONTOP {
            return;
        }
        self.players[p].psprites[pos].sy = WEAPONTOP;
        let rs = self.weaponinfo[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, p: usize) {
        let mut damage = (self.rng.p() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let mo = self.players[p].mo;
        let r = self.rng.sub_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add((r << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if self.linetarget >= 0 {
            self.start_sound_mobj(mo, SFX_PUNCH);
            let lt = self.mobjs[self.linetarget as usize];
            let m = self.mobjs[mo as usize];
            self.mobjs[mo as usize].angle = point_to_angle2(m.x, m.y, lt.x, lt.y);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let damage = 2 * (self.rng.p() % 10 + 1);
        let mo = self.players[p].mo;
        let r = self.rng.sub_random();
        let angle = self.mobjs[mo as usize].angle.wrapping_add((r << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        if self.linetarget < 0 {
            self.start_sound_mobj(mo, SFX_SAWFUL);
            return;
        }
        self.start_sound_mobj(mo, SFX_SAWHIT);
        let lt = self.mobjs[self.linetarget as usize];
        let m = self.mobjs[mo as usize];
        let angle = point_to_angle2(m.x, m.y, lt.x, lt.y);
        let d = angle.wrapping_sub(m.angle);
        let a5 = ANG90 / 20;
        let a21 = ANG90 / 21;
        let na = if d > ANG180 {
            if (d as i32) < -(a5 as i32) { angle.wrapping_add(a21) } else { m.angle.wrapping_sub(a5) }
        } else if d > a5 {
            angle.wrapping_sub(a21)
        } else {
            m.angle.wrapping_add(a5)
        };
        self.mobjs[mo as usize].angle = na;
        self.mobjs[mo as usize].flags |= MF_JUST_ATTACKED;
    }

    fn bullet_slope(&mut self, mo: i32) {
        let mut an = self.mobjs[mo as usize].angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget < 0 {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget < 0 {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: i32, accurate: bool) {
        let damage = 5 * (self.rng.p() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            let r = self.rng.sub_random();
            angle = angle.wrapping_add((r << 18) as u32);
        }
        let bs = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    fn a_fire_pistol(&mut self, p: usize) {
        let mo = self.players[p].mo;
        self.start_sound_mobj(mo, SFX_PISTOL);
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        self.dec_ammo(p, am, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
    }

    fn a_fire_shotgun(&mut self, p: usize) {
        let mo = self.players[p].mo;
        self.start_sound_mobj(mo, SFX_SHOTGN);
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        self.dec_ammo(p, am, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..7 {
            self.gun_shot(mo, false);
        }
    }

    fn a_fire_shotgun2(&mut self, p: usize) {
        let mo = self.players[p].mo;
        self.start_sound_mobj(mo, SFX_DSHTGN);
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        self.dec_ammo(p, am, 2);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.rng.p() % 3 + 1);
            let r = self.rng.sub_random();
            let angle = self.mobjs[mo as usize].angle.wrapping_add((r << 19) as u32);
            let r2 = self.rng.sub_random();
            let slope = self.bulletslope.wrapping_add(r2 << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_fire_cgun(&mut self, p: usize, pos: usize) {
        let mo = self.players[p].mo;
        self.start_sound_mobj(mo, SFX_PISTOL);
        let am = self.weaponinfo[self.players[p].readyweapon as usize].ammo;
        if am >= 0 && (am as usize) < NUMAMMO && self.players[p].ammo[am as usize] == 0 {
            return;
        }
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        self.dec_ammo(p, am, 1);
        let fs = self.weaponinfo[self.players[p].readyweapon as usize].flashstate;
        let cur = self.players[p].psprites[pos].state;
        self.set_psprite(p, PS_FLASH, fs + cur - S_CHAINGUN_FIRE_1);
        self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
    }

    /// BFG rays, an object action (chapter 07 §3.7).
    pub fn a_bfg_spray(&mut self, mo: i32) {
        for i in 0..40u32 {
            let an = self.mobjs[mo as usize].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            let tgt = self.mobjs[mo as usize].target;
            self.aim_line_attack(tgt, an, 16 * 64 * FRACUNIT);
            if self.linetarget < 0 {
                continue;
            }
            let lt = self.linetarget;
            let l = self.mobjs[lt as usize];
            self.spawn_mobj(l.x, l.y, l.z.wrapping_add(l.height >> 2), MT_BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.rng.p() & 7) + 1;
            }
            self.damage_mobj(lt, tgt, tgt, damage);
        }
    }

    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 {
            self.players[p].psprites[i].state = -1;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }

    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let st = self.players[p].psprites[i].state;
            if st >= 0 {
                if self.players[p].psprites[i].tics != -1 {
                    self.players[p].psprites[i].tics -= 1;
                    if self.players[p].psprites[i].tics == 0 {
                        let cur = self.players[p].psprites[i].state;
                        let next = self.states[cur as usize].next;
                        self.set_psprite(p, i, next);
                    }
                }
            }
        }
        self.players[p].psprites[PS_FLASH].sx = self.players[p].psprites[PS_WEAPON].sx;
        self.players[p].psprites[PS_FLASH].sy = self.players[p].psprites[PS_WEAPON].sy;
    }
}
