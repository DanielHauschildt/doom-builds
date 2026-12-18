// Player weapons (chapter 07 §1-3).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::map::{MELEERANGE, MISSILERANGE};
use crate::sound::Origin;

pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;
const BFGCELLS: i32 = 40;

impl G {
    pub fn set_psprite(&mut self, pl: usize, pos: usize, stnum: i32) {
        let mut stnum = stnum;
        loop {
            if stnum == 0 {
                self.players[pl].psprites[pos].state = 0;
                break;
            }
            let st = self.t.states[stnum as usize];
            {
                let psp = &mut self.players[pl].psprites[pos];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.psprite_action(pl, pos, st.action);
                if self.players[pl].psprites[pos].state == 0 {
                    break;
                }
            }
            let cur = self.players[pl].psprites[pos].state;
            stnum = self.t.states[cur as usize].next;
            if self.players[pl].psprites[pos].tics != 0 {
                break;
            }
        }
    }

    fn psprite_action(&mut self, pl: usize, pos: usize, a: Action) {
        use Action::*;
        match a {
            WeaponReady => self.a_weapon_ready(pl, pos),
            LowerWeapon => self.a_lower(pl, pos),
            RaiseWeapon => self.a_raise(pl, pos),
            Punch => self.a_punch(pl),
            Refire => self.a_refire_w(pl),
            FirePistol => self.a_fire_pistol(pl),
            FireShotgun => self.a_fire_shotgun(pl),
            FireSuperShotgun => self.a_fire_shotgun2(pl),
            CheckReload => {
                self.check_ammo(pl);
            }
            OpenSuperShotgun => {
                let mo = self.players[pl].mo;
                self.start_sound(Origin::Mobj(mo), SFX_DBOPN);
            }
            LoadSuperShotgun => {
                let mo = self.players[pl].mo;
                self.start_sound(Origin::Mobj(mo), SFX_DBLOAD);
            }
            CloseSuperShotgun => {
                let mo = self.players[pl].mo;
                self.start_sound(Origin::Mobj(mo), SFX_DBCLS);
                self.a_refire_w(pl);
            }
            FireChaingun => self.a_fire_cgun(pl, pos),
            GunFlash => {
                let mo = self.players[pl].mo;
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
                let fs = self.t.weaponinfo[self.players[pl].readyweapon as usize].flashstate;
                self.set_psprite(pl, PS_FLASH, fs);
            }
            FireRocket => {
                let am = self.t.weaponinfo[self.players[pl].readyweapon as usize].ammo as usize;
                if am < NUMAMMO {
                    self.players[pl].ammo[am] -= 1;
                }
                let mo = self.players[pl].mo;
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            FirePlasma => {
                let am = self.t.weaponinfo[self.players[pl].readyweapon as usize].ammo as usize;
                if am < NUMAMMO {
                    self.players[pl].ammo[am] -= 1;
                }
                let fs = self.t.weaponinfo[self.players[pl].readyweapon as usize].flashstate;
                let r = self.rng.p_random() & 1;
                self.set_psprite(pl, PS_FLASH, fs + r);
                let mo = self.players[pl].mo;
                self.spawn_player_missile(mo, MT_PLASMA_SHOT);
            }
            BfgChargeSound => {
                let mo = self.players[pl].mo;
                self.start_sound(Origin::Mobj(mo), SFX_BFG);
            }
            FireBfg => {
                let am = self.t.weaponinfo[self.players[pl].readyweapon as usize].ammo as usize;
                if am < NUMAMMO {
                    self.players[pl].ammo[am] -= BFGCELLS;
                }
                let mo = self.players[pl].mo;
                self.spawn_player_missile(mo, MT_BFG_SHOT);
            }
            Saw => self.a_saw(pl),
            LightOff => self.players[pl].extralight = 0,
            Light1 => self.players[pl].extralight = 1,
            Light2 => self.players[pl].extralight = 2,
            _ => {}
        }
    }

    pub fn bring_up_weapon(&mut self, pl: usize) {
        if self.players[pl].pendingweapon == WP_NOCHANGE {
            self.players[pl].pendingweapon = self.players[pl].readyweapon;
        }
        if self.players[pl].pendingweapon == WP_CHAINSAW {
            let mo = self.players[pl].mo;
            self.start_sound(Origin::Mobj(mo), SFX_SAWUP);
        }
        let newstate = self.t.weaponinfo[self.players[pl].pendingweapon as usize].upstate;
        self.players[pl].pendingweapon = WP_NOCHANGE;
        self.players[pl].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pl, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, pl: usize) -> bool {
        let p = &self.players[pl];
        let ammo = self.t.weaponinfo[p.readyweapon as usize].ammo as usize;
        let count = if p.readyweapon == WP_BFG {
            BFGCELLS
        } else if p.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || (ammo < NUMAMMO && p.ammo[ammo] >= count) {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.commercial;
        let p = &mut self.players[pl];
        p.pendingweapon = if p.weaponowned[WP_PLASMA as usize] && p.ammo[AM_CELL] != 0 && !shareware {
            WP_PLASMA
        } else if p.weaponowned[WP_SUPERSHOTGUN as usize] && p.ammo[AM_SHELL] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if p.weaponowned[WP_CHAINGUN as usize] && p.ammo[AM_CLIP] != 0 {
            WP_CHAINGUN
        } else if p.weaponowned[WP_SHOTGUN as usize] && p.ammo[AM_SHELL] != 0 {
            WP_SHOTGUN
        } else if p.ammo[AM_CLIP] != 0 {
            WP_PISTOL
        } else if p.weaponowned[WP_CHAINSAW as usize] {
            WP_CHAINSAW
        } else if p.weaponowned[WP_MISSILE as usize] && p.ammo[AM_MISL] != 0 {
            WP_MISSILE
        } else if p.weaponowned[WP_BFG as usize] && p.ammo[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        let ds = self.t.weaponinfo[self.players[pl].readyweapon as usize].downstate;
        self.set_psprite(pl, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, pl: usize) {
        if !self.check_ammo(pl) {
            return;
        }
        let mo = self.players[pl].mo;
        self.set_mobj_state(mo, S_PLAYER_ATTACK_1);
        let ns = self.t.weaponinfo[self.players[pl].readyweapon as usize].atkstate;
        self.set_psprite(pl, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pl: usize) {
        let ds = self.t.weaponinfo[self.players[pl].readyweapon as usize].downstate;
        self.set_psprite(pl, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, pl: usize, pos: usize) {
        let mo = self.players[pl].mo;
        let ms = self.mobjs[mo as usize].state;
        if ms == S_PLAYER_ATTACK_1 || ms == S_PLAYER_ATTACK_2 {
            self.set_mobj_state(mo, S_PLAYER);
        }
        if self.players[pl].readyweapon == WP_CHAINSAW && self.players[pl].psprites[pos].state == S_CHAINSAW_READY {
            self.start_sound(Origin::Mobj(mo), SFX_SAWIDL);
        }
        if self.players[pl].pendingweapon != WP_NOCHANGE || self.players[pl].health == 0 {
            let ds = self.t.weaponinfo[self.players[pl].readyweapon as usize].downstate;
            self.set_psprite(pl, PS_WEAPON, ds);
            return;
        }
        if self.players[pl].cmd.buttons & BT_ATTACK != 0 {
            let rw = self.players[pl].readyweapon;
            if !self.players[pl].attackdown || (rw != WP_MISSILE && rw != WP_BFG) {
                self.players[pl].attackdown = true;
                self.fire_weapon(pl);
                return;
            }
        } else {
            self.players[pl].attackdown = false;
        }
        let angle = ((128 * self.leveltime) & 8191) as usize;
        let bob = self.players[pl].bob;
        let psp = &mut self.players[pl].psprites[pos];
        psp.sx = FRACUNIT + fmul(bob, finecosine(angle));
        let angle = angle & 4095;
        psp.sy = WEAPONTOP + fmul(bob, finesine(angle));
    }

    fn a_refire_w(&mut self, pl: usize) {
        let p = &self.players[pl];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            self.players[pl].refire += 1;
            self.fire_weapon(pl);
        } else {
            self.players[pl].refire = 0;
            self.check_ammo(pl);
        }
    }

    fn a_lower(&mut self, pl: usize, pos: usize) {
        let psp = &mut self.players[pl].psprites[pos];
        psp.sy = psp.sy.wrapping_add(LOWERSPEED);
        if psp.sy < WEAPONBOTTOM {
            return;
        }
        if self.players[pl].playerstate == PST_DEAD {
            self.players[pl].psprites[pos].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[pl].health == 0 {
            self.set_psprite(pl, PS_WEAPON, 0);
            return;
        }
        self.players[pl].readyweapon = self.players[pl].pendingweapon;
        self.bring_up_weapon(pl);
    }

    fn a_raise(&mut self, pl: usize, pos: usize) {
        let psp = &mut self.players[pl].psprites[pos];
        psp.sy = psp.sy.wrapping_sub(RAISESPEED);
        if psp.sy > WEAPONTOP {
            return;
        }
        psp.sy = WEAPONTOP;
        let rs = self.t.weaponinfo[self.players[pl].readyweapon as usize].readystate;
        self.set_psprite(pl, PS_WEAPON, rs);
    }

    fn a_punch(&mut self, pl: usize) {
        let mut damage = (self.rng.p_random() % 10 + 1) << 1;
        if self.players[pl].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let mo = self.players[pl].mo;
        let d = self.rng.p_subrandom();
        let angle = self.mobjs[mo as usize].angle.wrapping_add((d << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if self.linetarget != NONE {
            self.start_sound(Origin::Mobj(mo), SFX_PUNCH);
            let lt = &self.mobjs[self.linetarget as usize];
            let (lx, ly) = (lt.x, lt.y);
            let m = &mut self.mobjs[mo as usize];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, pl: usize) {
        let damage = 2 * (self.rng.p_random() % 10 + 1);
        let mo = self.players[pl].mo;
        let d = self.rng.p_subrandom();
        let angle = self.mobjs[mo as usize].angle.wrapping_add((d << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        if self.linetarget == NONE {
            self.start_sound(Origin::Mobj(mo), SFX_SAWFUL);
            return;
        }
        self.start_sound(Origin::Mobj(mo), SFX_SAWHIT);
        let lt = &self.mobjs[self.linetarget as usize];
        let (lx, ly) = (lt.x, lt.y);
        let m = &mut self.mobjs[mo as usize];
        let angle = point_to_angle2(m.x, m.y, lx, ly);
        let d = angle.wrapping_sub(m.angle);
        if d > ANG180 {
            if d < (ANG90 / 20).wrapping_neg() {
                m.angle = angle.wrapping_add(ANG90 / 21);
            } else {
                m.angle = m.angle.wrapping_sub(ANG90 / 20);
            }
        } else if d > ANG90 / 20 {
            m.angle = angle.wrapping_sub(ANG90 / 21);
        } else {
            m.angle = m.angle.wrapping_add(ANG90 / 20);
        }
        m.flags |= MF_JUST_ATTACKED;
    }

    fn bullet_slope(&mut self, mo: u32) {
        let mut an = self.mobjs[mo as usize].angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NONE {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NONE {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: u32, accurate: bool) {
        let damage = 5 * (self.rng.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            let d = self.rng.p_subrandom();
            angle = angle.wrapping_add((d << 18) as u32);
        }
        let s = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    fn use_ammo(&mut self, pl: usize, n: i32) {
        let am = self.t.weaponinfo[self.players[pl].readyweapon as usize].ammo as usize;
        if am < NUMAMMO {
            self.players[pl].ammo[am] -= n;
        }
    }

    fn a_fire_pistol(&mut self, pl: usize) {
        let mo = self.players[pl].mo;
        self.start_sound(Origin::Mobj(mo), SFX_PISTOL);
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        self.use_ammo(pl, 1);
        let fs = self.t.weaponinfo[self.players[pl].readyweapon as usize].flashstate;
        self.set_psprite(pl, PS_FLASH, fs);
        self.bullet_slope(mo);
        let acc = self.players[pl].refire == 0;
        self.gun_shot(mo, acc);
    }

    fn a_fire_shotgun(&mut self, pl: usize) {
        let mo = self.players[pl].mo;
        self.start_sound(Origin::Mobj(mo), SFX_SHOTGN);
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        self.use_ammo(pl, 1);
        let fs = self.t.weaponinfo[self.players[pl].readyweapon as usize].flashstate;
        self.set_psprite(pl, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..7 {
            self.gun_shot(mo, false);
        }
    }

    fn a_fire_shotgun2(&mut self, pl: usize) {
        let mo = self.players[pl].mo;
        self.start_sound(Origin::Mobj(mo), SFX_DSHTGN);
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        self.use_ammo(pl, 2);
        let fs = self.t.weaponinfo[self.players[pl].readyweapon as usize].flashstate;
        self.set_psprite(pl, PS_FLASH, fs);
        self.bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.rng.p_random() % 3 + 1);
            let d = self.rng.p_subrandom();
            let angle = self.mobjs[mo as usize].angle.wrapping_add((d << 19) as u32);
            let d2 = self.rng.p_subrandom();
            let slope = self.bulletslope.wrapping_add(d2 << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_fire_cgun(&mut self, pl: usize, pos: usize) {
        let mo = self.players[pl].mo;
        self.start_sound(Origin::Mobj(mo), SFX_PISTOL);
        let am = self.t.weaponinfo[self.players[pl].readyweapon as usize].ammo as usize;
        if am < NUMAMMO && self.players[pl].ammo[am] == 0 {
            return;
        }
        self.set_mobj_state(mo, S_PLAYER_ATTACK_2);
        self.use_ammo(pl, 1);
        let fs = self.t.weaponinfo[self.players[pl].readyweapon as usize].flashstate;
        let cur = self.players[pl].psprites[pos].state;
        self.set_psprite(pl, PS_FLASH, fs + cur - S_CHAINGUN_FIRE_1);
        self.bullet_slope(mo);
        let acc = self.players[pl].refire == 0;
        self.gun_shot(mo, acc);
    }

    pub fn a_bfg_spray(&mut self, m: u32) {
        let src = self.mobjs[m as usize].target;
        for i in 0..40u32 {
            let an = self.mobjs[m as usize].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let lt = self.linetarget;
            if lt == NONE {
                continue;
            }
            let (x, y, z, h) = {
                let t = &self.mobjs[lt as usize];
                (t.x, t.y, t.z, t.height)
            };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.rng.p_random() & 7) + 1;
            }
            self.damage_mobj(lt, src, src, damage);
        }
    }

    pub fn setup_psprites(&mut self, pl: usize) {
        for i in 0..2 {
            self.players[pl].psprites[i].state = 0;
        }
        self.players[pl].pendingweapon = self.players[pl].readyweapon;
        self.bring_up_weapon(pl);
    }

    pub fn move_psprites(&mut self, pl: usize) {
        for i in 0..2 {
            let psp = self.players[pl].psprites[i];
            if psp.state != 0 && psp.tics != -1 {
                self.players[pl].psprites[i].tics -= 1;
                if self.players[pl].psprites[i].tics == 0 {
                    let next = self.t.states[self.players[pl].psprites[i].state as usize].next;
                    self.set_psprite(pl, i, next);
                }
            }
        }
        let (sx, sy) = (self.players[pl].psprites[0].sx, self.players[pl].psprites[0].sy);
        self.players[pl].psprites[1].sx = sx;
        self.players[pl].psprites[1].sy = sy;
    }
}
