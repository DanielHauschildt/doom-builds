//! The weapon and flash pictures of a player and the weapon actions
//! (chapter 07 §1–§3).
use super::defs::*;
use super::fixed::*;
use super::info::Action;
use super::map::{MELEERANGE, MISSILERANGE};
use super::mobj::*;
use super::sound::sfx;
use super::tables::*;
use super::Game;

pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const LOWERSPEED: Fixed = 6 * FRACUNIT;
const RAISESPEED: Fixed = 6 * FRACUNIT;
pub const BFGCELLS: i32 = 40;
const S_SAW: i32 = 67;
const S_CHAIN1: i32 = 52;

impl Game {
    fn pmo(&self, p: usize) -> usize {
        self.players[p].mo.expect("player without body")
    }

    /// §1.1: a picture enters a state.
    pub fn set_psprite(&mut self, player: usize, position: usize, state: usize) {
        let mut stnum = state as i32;
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[player].psprites[position].state = 0;
                break;
            }
            let st = self.info.states[stnum as usize];
            {
                let psp = &mut self.players[player].psprites[position];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.weapon_action(st.action, player, position);
                if self.players[player].psprites[position].state == 0 {
                    break;
                }
            }
            let psp = self.players[player].psprites[position];
            stnum = self.info.states[psp.state as usize].next;
            if psp.tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100_000 {
                crate::fatal("P_SetPsprite: endless chain of states");
            }
        }
    }

    /// Runs a weapon action. Actions that are not weapon actions do nothing
    /// in a picture.
    fn weapon_action(&mut self, action: Action, p: usize, psp: usize) {
        use Action::*;
        match action {
            WeaponReady => self.a_weapon_ready(p, psp),
            RaiseWeapon => self.a_raise(p, psp),
            LowerWeapon => self.a_lower(p, psp),
            Refire => self.a_refire(p),
            CheckReload => {
                self.check_ammo(p);
            }
            GunFlash => self.a_gun_flash(p),
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            Punch => self.a_punch(p),
            Saw => self.a_saw(p),
            FirePistol => self.a_fire_pistol(p),
            FireShotgun => self.a_fire_shotgun(p),
            FireSuperShotgun => self.a_fire_shotgun2(p),
            FireChaingun => self.a_fire_cgun(p, psp),
            OpenSuperShotgun => {
                let mo = self.pmo(p);
                self.start_sound(Some(mo), sfx("dbopn"));
            }
            LoadSuperShotgun => {
                let mo = self.pmo(p);
                self.start_sound(Some(mo), sfx("dbload"));
            }
            CloseSuperShotgun => {
                let mo = self.pmo(p);
                self.start_sound(Some(mo), sfx("dbcls"));
                self.a_refire(p);
            }
            FireRocket => {
                self.use_ammo(p, 1);
                let mo = self.pmo(p);
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(p, PS_FLASH, (fs + r) as usize);
                let mo = self.pmo(p);
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            BFGChargeSound => {
                let mo = self.pmo(p);
                self.start_sound(Some(mo), sfx("bfg"));
            }
            FireBFG => {
                self.use_ammo(p, BFGCELLS);
                let mo = self.pmo(p);
                self.spawn_player_missile(mo, MT_BFG);
            }
            _ => {}
        }
    }

    /// Ammo number of the carried weapon, if it is a real ammo kind.
    fn ready_ammo(&self, p: usize) -> Option<usize> {
        let a = self.info.weapons[self.players[p].readyweapon as usize].ammo;
        if (0..NUMAMMO as i32).contains(&a) {
            Some(a as usize)
        } else {
            None
        }
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        if let Some(a) = self.ready_ammo(p) {
            self.players[p].ammo[a] -= n;
        }
    }

    /// §2.1 P_BringUpWeapon
    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE {
            self.players[p].pendingweapon = self.players[p].readyweapon;
        }
        if self.players[p].pendingweapon == WP_CHAINSAW {
            let mo = self.players[p].mo;
            self.start_sound(mo, sfx("sawup"));
        }
        let newstate = self.info.weapons[self.players[p].pendingweapon as usize].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate as usize);
    }

    /// §2.5 P_CheckAmmo: true if there is enough ammo.
    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.info.weapons[pl.readyweapon as usize].ammo;
        let count = if pl.readyweapon == WP_BFG {
            BFGCELLS
        } else if pl.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || (ammo >= 0 && (ammo as usize) < NUMAMMO && pl.ammo[ammo as usize] >= count) {
            return true;
        }
        let shareware = self.mode == GameMode::Shareware;
        let commercial = self.mode == GameMode::Commercial;
        let pl = &mut self.players[p];
        let own = pl.weaponowned;
        let am = pl.ammo;
        pl.pendingweapon = if own[WP_PLASMA as usize] && am[AM_CELL as usize] != 0 && !shareware {
            WP_PLASMA
        } else if own[WP_SUPERSHOTGUN as usize] && am[AM_SHELL as usize] > 2 && commercial {
            WP_SUPERSHOTGUN
        } else if own[WP_CHAINGUN as usize] && am[AM_CLIP as usize] != 0 {
            WP_CHAINGUN
        } else if own[WP_SHOTGUN as usize] && am[AM_SHELL as usize] != 0 {
            WP_SHOTGUN
        } else if am[AM_CLIP as usize] != 0 {
            WP_PISTOL
        } else if own[WP_CHAINSAW as usize] {
            WP_CHAINSAW
        } else if own[WP_MISSILE as usize] && am[AM_MISL as usize] != 0 {
            WP_MISSILE
        } else if own[WP_BFG as usize] && am[AM_CELL as usize] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds as usize);
        false
    }

    /// §2.4 P_FireWeapon
    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.pmo(p);
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let st = self.info.weapons[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, st as usize);
        let mo = self.pmo(p);
        self.noise_alert(mo, mo);
    }

    /// P_DropWeapon
    pub fn drop_weapon(&mut self, player: usize) {
        let ds = self.info.weapons[self.players[player].readyweapon as usize].downstate;
        self.set_psprite(player, PS_WEAPON, ds as usize);
    }

    fn a_weapon_ready(&mut self, p: usize, psp: usize) {
        let mo = self.pmo(p);
        let ms = self.mobjs[mo].state;
        if ms == S_PLAY_ATK1 || ms == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[psp].state == S_SAW {
            self.start_sound(Some(mo), sfx("sawidl"));
        }
        if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
            let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
            self.set_psprite(p, PS_WEAPON, ds as usize);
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
        let bob = self.players[p].bob;
        let angle = (128i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let sx = FRACUNIT.wrapping_add(fixed_mul(bob, finecosine(angle)));
        let angle2 = angle & 4095;
        let sy = WEAPONTOP.wrapping_add(fixed_mul(bob, finesine(angle2)));
        let ps = &mut self.players[p].psprites[psp];
        ps.sx = sx;
        ps.sy = sy;
    }

    fn a_refire(&mut self, p: usize) {
        let pl = &self.players[p];
        if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
            self.players[p].refire += 1;
            self.fire_weapon(p);
        } else {
            self.players[p].refire = 0;
            self.check_ammo(p);
        }
    }

    fn a_lower(&mut self, p: usize, psp: usize) {
        let ps = &mut self.players[p].psprites[psp];
        ps.sy = ps.sy.wrapping_add(LOWERSPEED);
        if ps.sy < WEAPONBOTTOM {
            return;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.players[p].psprites[psp].sy = WEAPONBOTTOM;
            return;
        }
        if self.players[p].health == 0 {
            self.set_psprite(p, PS_WEAPON, 0);
            return;
        }
        self.players[p].readyweapon = self.players[p].pendingweapon;
        self.bring_up_weapon(p);
    }

    fn a_raise(&mut self, p: usize, psp: usize) {
        let ps = &mut self.players[p].psprites[psp];
        ps.sy = ps.sy.wrapping_sub(RAISESPEED);
        if ps.sy > WEAPONTOP {
            return;
        }
        ps.sy = WEAPONTOP;
        let rs = self.info.weapons[self.players[p].readyweapon as usize].readystate;
        self.set_psprite(p, PS_WEAPON, rs as usize);
    }

    fn a_gun_flash(&mut self, p: usize) {
        let mo = self.pmo(p);
        self.set_mobj_state(mo, S_PLAY_ATK2);
        let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, fs as usize);
    }

    fn a_punch(&mut self, p: usize) {
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[p].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let mo = self.pmo(p);
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
        self.line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(t) = self.ms.linetarget {
            self.start_sound(Some(mo), sfx("punch"));
            let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
            let m = &mut self.mobjs[mo];
            m.angle = point_to_angle2(m.x, m.y, tx, ty);
        }
    }

    fn a_saw(&mut self, p: usize) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let mo = self.pmo(p);
        let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << 18) as u32);
        let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
        self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(t) = self.ms.linetarget else {
            self.start_sound(Some(mo), sfx("sawful"));
            return;
        };
        self.start_sound(Some(mo), sfx("sawhit"));
        let (tx, ty) = (self.mobjs[t].x, self.mobjs[t].y);
        let m = &mut self.mobjs[mo];
        let angle = point_to_angle2(m.x, m.y, tx, ty);
        let d = angle.wrapping_sub(m.angle);
        const STEP: u32 = ANG90 / 20;
        const STEP2: u32 = ANG90 / 21;
        if d > ANG180 {
            if d < STEP.wrapping_neg() {
                m.angle = angle.wrapping_add(STEP2);
            } else {
                m.angle = m.angle.wrapping_sub(STEP);
            }
        } else if d > STEP {
            m.angle = angle.wrapping_sub(STEP2);
        } else {
            m.angle = m.angle.wrapping_add(STEP);
        }
        m.flags |= MF_JUST_ATTACKED;
    }

    /// §3.1 P_BulletSlope
    fn bullet_slope(&mut self, mo: usize) {
        let mut an = self.mobjs[mo].angle;
        self.ms.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.ms.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.ms.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            if self.ms.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.ms.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            }
        }
    }

    /// §3.2 P_GunShot
    fn gun_shot(&mut self, mo: usize, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_subrandom() << 18) as u32);
        }
        let slope = self.ms.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, slope, damage);
    }

    fn fire_common(&mut self, p: usize, snd: &str, ammo: i32, flash_ofs: i32) -> usize {
        let mo = self.pmo(p);
        self.start_sound(Some(mo), sfx(snd));
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(p, ammo);
        let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, (fs + flash_ofs) as usize);
        let mo = self.pmo(p);
        self.bullet_slope(mo);
        mo
    }

    fn a_fire_pistol(&mut self, p: usize) {
        let mo = self.fire_common(p, "pistol", 1, 0);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
    }

    fn a_fire_shotgun(&mut self, p: usize) {
        let mo = self.fire_common(p, "shotgn", 1, 0);
        for _ in 0..7 {
            self.gun_shot(mo, false);
        }
    }

    fn a_fire_shotgun2(&mut self, p: usize) {
        let mo = self.fire_common(p, "dshtgn", 2, 0);
        for _ in 0..20 {
            let damage = 5 * (self.p_random() % 3 + 1);
            let angle = self.mobjs[mo].angle.wrapping_add((self.p_subrandom() << ANGLETOFINESHIFT) as u32);
            let slope = self.ms.bulletslope.wrapping_add(self.p_subrandom() << 5);
            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_fire_cgun(&mut self, p: usize, psp: usize) {
        let mo = self.pmo(p);
        self.start_sound(Some(mo), sfx("pistol"));
        match self.ready_ammo(p) {
            Some(a) if self.players[p].ammo[a] != 0 => {}
            _ => return,
        }
        self.set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(p, 1);
        let ofs = self.players[p].psprites[psp].state - S_CHAIN1;
        let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
        self.set_psprite(p, PS_FLASH, (fs + ofs).max(0) as usize);
        let mo = self.pmo(p);
        self.bullet_slope(mo);
        let acc = self.players[p].refire == 0;
        self.gun_shot(mo, acc);
    }

    /// §1.3 P_SetupPsprites
    pub fn setup_psprites(&mut self, player: usize) {
        for i in 0..2 {
            self.players[player].psprites[i].state = 0;
        }
        self.players[player].pendingweapon = self.players[player].readyweapon;
        self.bring_up_weapon(player);
    }

    /// §1.2 P_MovePsprites
    pub fn move_psprites(&mut self, player: usize) {
        for i in 0..2 {
            let ps = self.players[player].psprites[i];
            if ps.state != 0 && ps.tics != -1 {
                self.players[player].psprites[i].tics -= 1;
                if self.players[player].psprites[i].tics == 0 {
                    let next = self.info.states[ps.state as usize].next;
                    self.set_psprite(player, i, next as usize);
                }
            }
        }
        let w = self.players[player].psprites[PS_WEAPON];
        let f = &mut self.players[player].psprites[PS_FLASH];
        f.sx = w.sx;
        f.sy = w.sy;
    }
}

#[allow(dead_code)]
fn _unused() -> usize {
    STATES.len()
}
