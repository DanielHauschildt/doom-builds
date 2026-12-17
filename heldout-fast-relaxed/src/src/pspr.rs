// Weapon pictures and player attacks (chapter 07 §1-§3).
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
const WEAPONTOP: Fixed = 32 * FRACUNIT;
const S_PLAY: i32 = 149;
const S_PLAY_ATK1: i32 = 154;
const S_PLAY_ATK2: i32 = 155;
const S_CHAIN1: i32 = 52;

impl Game {
    pub fn set_psprite(&mut self, pn: usize, position: usize, mut stnum: i32) {
        loop {
            if stnum == 0 {
                self.players[pn].psprites[position].state = -1;
                break;
            }
            let st = self.states[stnum as usize];
            {
                let psp = &mut self.players[pn].psprites[position];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.call_psp_action(st.action, pn, position);
                if self.players[pn].psprites[position].state == -1 {
                    break;
                }
            }
            let psp = self.players[pn].psprites[position];
            stnum = self.states[psp.state as usize].next as i32;
            if psp.tics != 0 {
                break;
            }
        }
    }

    fn bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        let newstate = self.weaponinfo[p.pendingweapon as usize].upstate;
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pn, PS_WEAPON, newstate);
    }

    fn check_ammo(&mut self, pn: usize) -> bool {
        let p = &mut self.players[pn];
        let ammo = self.weaponinfo[p.readyweapon as usize].ammo;
        let count = if p.readyweapon == WP_BFG {
            40
        } else if p.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || p.ammo[ammo as usize] >= count {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.gamemode == GameMode::Commercial;
        loop {
            if p.weaponowned[WP_PLASMA as usize] && p.ammo[AM_CELL] != 0 && !shareware {
                p.pendingweapon = WP_PLASMA;
            } else if p.weaponowned[WP_SUPERSHOTGUN as usize] && p.ammo[AM_SHELL] > 2 && commercial {
                p.pendingweapon = WP_SUPERSHOTGUN;
            } else if p.weaponowned[WP_CHAINGUN as usize] && p.ammo[AM_CLIP] != 0 {
                p.pendingweapon = WP_CHAINGUN;
            } else if p.weaponowned[WP_SHOTGUN as usize] && p.ammo[AM_SHELL] != 0 {
                p.pendingweapon = WP_SHOTGUN;
            } else if p.ammo[AM_CLIP] != 0 {
                p.pendingweapon = WP_PISTOL;
            } else if p.weaponowned[WP_CHAINSAW as usize] {
                p.pendingweapon = WP_CHAINSAW;
            } else if p.weaponowned[WP_MISSILE as usize] && p.ammo[AM_MISL] != 0 {
                p.pendingweapon = WP_MISSILE;
            } else if p.weaponowned[WP_BFG as usize] && p.ammo[AM_CELL] > 40 && !shareware {
                p.pendingweapon = WP_BFG;
            } else {
                p.pendingweapon = WP_FIST;
            }
            if p.pendingweapon != WP_NOCHANGE {
                break;
            }
        }
        let ds = self.weaponinfo[p.readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) {
            return;
        }
        let mo = self.players[pn].mo;
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.weaponinfo[self.players[pn].readyweapon as usize].atkstate;
        self.set_psprite(pn, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = self.weaponinfo[self.players[pn].readyweapon as usize].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, pn: usize, position: usize) {
        let mo = self.players[pn].mo;
        let st = self.mo(mo).state;
        if st == S_PLAY_ATK1 || st == S_PLAY_ATK2 {
            self.set_mobj_state(mo, S_PLAY);
        }
        let p = &self.players[pn];
        if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
            let ds = self.weaponinfo[p.readyweapon as usize].downstate;
            self.set_psprite(pn, PS_WEAPON, ds);
            return;
        }
        if p.cmd.buttons & BT_ATTACK != 0 {
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                self.players[pn].attackdown = true;
                self.fire_weapon(pn);
                return;
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let lt = self.leveltime;
        let p = &mut self.players[pn];
        let mut angle = (128i32.wrapping_mul(lt) & FINEMASK as i32) as usize;
        let bob = p.bob;
        let psp = &mut p.psprites[position];
        psp.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
        angle &= 4095;
        psp.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
    }

    fn a_refire(&mut self, pn: usize) {
        let p = &self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            self.players[pn].refire += 1;
            self.fire_weapon(pn);
        } else {
            self.players[pn].refire = 0;
            self.check_ammo(pn);
        }
    }

    fn a_lower(&mut self, pn: usize, position: usize) {
        {
            let p = &mut self.players[pn];
            p.psprites[position].sy += 6 * FRACUNIT;
            if p.psprites[position].sy < WEAPONBOTTOM {
                return;
            }
            if p.playerstate == PST_DEAD {
                p.psprites[position].sy = WEAPONBOTTOM;
                return;
            }
        }
        if self.players[pn].health == 0 {
            self.set_psprite(pn, PS_WEAPON, 0);
            return;
        }
        let p = &mut self.players[pn];
        p.readyweapon = p.pendingweapon;
        self.bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, position: usize) {
        {
            let p = &mut self.players[pn];
            p.psprites[position].sy -= 6 * FRACUNIT;
            if p.psprites[position].sy > WEAPONTOP {
                return;
            }
            p.psprites[position].sy = WEAPONTOP;
        }
        let ns = self.weaponinfo[self.players[pn].readyweapon as usize].readystate;
        self.set_psprite(pn, PS_WEAPON, ns);
    }

    fn a_gun_flash(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        self.set_mobj_state(mo, S_PLAY_ATK2);
        let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
        self.set_psprite(pn, PS_FLASH, fs);
    }

    fn a_punch(&mut self, pn: usize) {
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[pn].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let mo = self.players[pn].mo;
        let r = self.p_subrandom();
        let angle = self.mo(mo).angle.wrapping_add((r << 18) as u32);
        let slope = self.aim_line_attack(mo, angle, crate::mobj::MELEERANGE);
        self.line_attack(mo, angle, crate::mobj::MELEERANGE, slope, damage);
        let lt = self.linetarget;
        if lt != -1 {
            let (lx, ly) = (self.mo(lt).x, self.mo(lt).y);
            let m = self.mom(mo);
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let damage = 2 * (self.p_random() % 10 + 1);
        let mo = self.players[pn].mo;
        let r = self.p_subrandom();
        let angle = self.mo(mo).angle.wrapping_add((r << 18) as u32);
        let range = crate::mobj::MELEERANGE + 1;
        let slope = self.aim_line_attack(mo, angle, range);
        self.line_attack(mo, angle, range, slope, damage);
        let lt = self.linetarget;
        if lt == -1 {
            return;
        }
        let (lx, ly) = (self.mo(lt).x, self.mo(lt).y);
        let m = self.mom(mo);
        let angle = point_to_angle2(m.x, m.y, lx, ly);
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
        m.flags |= MF_JUST_ATTACKED;
    }

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let p = &mut self.players[pn];
        let a = self.weaponinfo[p.readyweapon as usize].ammo;
        if a >= 0 && (a as usize) < NUMAMMO {
            p.ammo[a as usize] -= n;
        }
    }

    fn bullet_slope(&mut self, mo: i32) {
        let mut an = self.mo(mo).angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget == -1 {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget == -1 {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: i32, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mo(mo).angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_subrandom() << 18) as u32);
        }
        let s = self.bulletslope;
        self.line_attack(mo, angle, crate::enemy::MISSILERANGE, s, damage);
    }

    fn call_psp_action(&mut self, a: Action, pn: usize, position: usize) {
        let mo = self.players[pn].mo;
        match a {
            Action::WeaponReady => self.a_weapon_ready(pn, position),
            Action::RaiseWeapon => self.a_raise(pn, position),
            Action::LowerWeapon => self.a_lower(pn, position),
            Action::Refire => self.a_refire(pn),
            Action::CheckReload => {
                self.check_ammo(pn);
            }
            Action::GunFlash => self.a_gun_flash(pn),
            Action::LightOff => self.players[pn].extralight = 0,
            Action::Light1 => self.players[pn].extralight = 1,
            Action::Light2 => self.players[pn].extralight = 2,
            Action::Punch => self.a_punch(pn),
            Action::Saw => self.a_saw(pn),
            Action::FirePistol => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            Action::FireShotgun => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..7 {
                    self.gun_shot(mo, false);
                }
            }
            Action::FireSuperShotgun => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 2);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mo(mo).angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.p_subrandom() << 5);
                    self.line_attack(mo, angle, crate::enemy::MISSILERANGE, slope, damage);
                }
            }
            Action::FireChaingun => {
                let a = self.weaponinfo[self.players[pn].readyweapon as usize].ammo;
                if a >= 0 && (a as usize) < NUMAMMO && self.players[pn].ammo[a as usize] == 0 {
                    return;
                }
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                let cur = self.players[pn].psprites[position].state;
                self.set_psprite(pn, PS_FLASH, fs + cur - S_CHAIN1);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc);
            }
            Action::OpenSuperShotgun | Action::LoadSuperShotgun => {}
            Action::CloseSuperShotgun => self.a_refire(pn),
            Action::FireRocket => {
                self.use_ammo(pn, 1);
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            Action::FirePlasma => {
                self.use_ammo(pn, 1);
                let fs = self.weaponinfo[self.players[pn].readyweapon as usize].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(pn, PS_FLASH, fs + r);
                self.spawn_player_missile(mo, MT_PLASMA);
            }
            Action::BFGChargeSound => {}
            Action::FireBFG => {
                self.use_ammo(pn, 40);
                self.spawn_player_missile(mo, MT_BFG);
            }
            _ => {}
        }
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        for i in 0..2 {
            p.psprites[i].state = -1;
        }
        p.pendingweapon = p.readyweapon;
        self.bring_up_weapon(pn);
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            if psp.state != -1 && psp.tics != -1 {
                let t = psp.tics - 1;
                self.players[pn].psprites[i].tics = t;
                if t == 0 {
                    let next = self.states[psp.state as usize].next as i32;
                    self.set_psprite(pn, i, next);
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[PS_FLASH].sx = p.psprites[PS_WEAPON].sx;
        p.psprites[PS_FLASH].sy = p.psprites[PS_WEAPON].sy;
    }
}
