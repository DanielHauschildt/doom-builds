// p_pspr.c
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

pub const LOWERSPEED: Fixed = FRACUNIT * 6;
pub const RAISESPEED: Fixed = FRACUNIT * 6;
pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;

impl Game {
    pub fn p_set_psprite(&mut self, pn: usize, position: usize, mut stnum: usize) {
        loop {
            if stnum == 0 {
                self.players[pn].psprites[position].state = None;
                break;
            }
            let st = self.states[stnum];
            {
                let psp = &mut self.players[pn].psprites[position];
                psp.state = Some(stnum);
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.call_psp_action(st.action, pn, position);
                if self.players[pn].psprites[position].state.is_none() {
                    break;
                }
            }
            stnum = self.states[self.players[pn].psprites[position].state.unwrap()].nextstate;
            if self.players[pn].psprites[position].tics != 0 {
                break;
            }
        }
    }

    pub fn p_bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        if p.pendingweapon == WP_CHAINSAW {
            let mo = p.mo;
            self.s_start_sound(mo, SFX_SAWUP);
        }
        let p = &mut self.players[pn];
        let newstate = self.weaponinfo[p.pendingweapon].upstate;
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.p_set_psprite(pn, PS_WEAPON, newstate);
    }

    pub fn p_check_ammo(&mut self, pn: usize) -> bool {
        let shareware = self.gamemode == GameMode::Shareware;
        let commercial = self.commercial();
        let bfgcells = self.deh.bfg_cells;
        let p = &mut self.players[pn];
        let ammo = self.weaponinfo[p.readyweapon].ammo;
        let count = if p.readyweapon == WP_BFG { bfgcells } else if p.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || p.ammo[ammo] >= count {
            return true;
        }
        loop {
            if p.weaponowned[WP_PLASMA] && p.ammo[AM_CELL] != 0 && !shareware {
                p.pendingweapon = WP_PLASMA;
            } else if p.weaponowned[WP_SUPERSHOTGUN] && p.ammo[AM_SHELL] > 2 && commercial {
                p.pendingweapon = WP_SUPERSHOTGUN;
            } else if p.weaponowned[WP_CHAINGUN] && p.ammo[AM_CLIP] != 0 {
                p.pendingweapon = WP_CHAINGUN;
            } else if p.weaponowned[WP_SHOTGUN] && p.ammo[AM_SHELL] != 0 {
                p.pendingweapon = WP_SHOTGUN;
            } else if p.ammo[AM_CLIP] != 0 {
                p.pendingweapon = WP_PISTOL;
            } else if p.weaponowned[WP_CHAINSAW] {
                p.pendingweapon = WP_CHAINSAW;
            } else if p.weaponowned[WP_MISSILE] && p.ammo[AM_MISL] != 0 {
                p.pendingweapon = WP_MISSILE;
            } else if p.weaponowned[WP_BFG] && p.ammo[AM_CELL] > 40 && !shareware {
                p.pendingweapon = WP_BFG;
            } else {
                p.pendingweapon = WP_FIST;
            }
            if p.pendingweapon != WP_NOCHANGE { break; }
        }
        let ds = self.weaponinfo[p.readyweapon].downstate;
        self.p_set_psprite(pn, PS_WEAPON, ds);
        false
    }

    pub fn p_fire_weapon(&mut self, pn: usize) {
        if !self.p_check_ammo(pn) {
            return;
        }
        let mo = self.players[pn].mo.unwrap();
        self.p_set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.weaponinfo[self.players[pn].readyweapon].atkstate;
        self.p_set_psprite(pn, PS_WEAPON, ns);
        self.p_noise_alert(mo, mo);
    }

    pub fn p_drop_weapon(&mut self, pn: usize) {
        let ds = self.weaponinfo[self.players[pn].readyweapon].downstate;
        self.p_set_psprite(pn, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, pn: usize, psp: usize) {
        let mo = self.players[pn].mo.unwrap();
        let st = self.mobjs[mo].state;
        if st == S_PLAY_ATK1 || st == S_PLAY_ATK2 {
            self.p_set_mobj_state(mo, S_PLAY);
        }
        if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[psp].state == Some(S_SAW) {
            self.s_start_sound(Some(mo), SFX_SAWIDL);
        }
        let p = &self.players[pn];
        if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
            let ns = self.weaponinfo[p.readyweapon].downstate;
            self.p_set_psprite(pn, PS_WEAPON, ns);
            return;
        }
        if p.cmd.buttons & BT_ATTACK != 0 {
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                self.players[pn].attackdown = true;
                self.p_fire_weapon(pn);
                return;
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let lt = self.leveltime;
        let p = &mut self.players[pn];
        let mut angle = ((128 * lt) as usize) & FINEMASK;
        p.psprites[psp].sx = FRACUNIT + fixed_mul(p.bob, finecosine(angle));
        angle &= FINEANGLES / 2 - 1;
        p.psprites[psp].sy = WEAPONTOP + fixed_mul(p.bob, finesine(angle));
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

    fn a_lower(&mut self, pn: usize, psp: usize) {
        let p = &mut self.players[pn];
        p.psprites[psp].sy += LOWERSPEED;
        if p.psprites[psp].sy < WEAPONBOTTOM {
            return;
        }
        if p.playerstate == PlayerState::Dead {
            p.psprites[psp].sy = WEAPONBOTTOM;
            return;
        }
        if p.health == 0 {
            self.p_set_psprite(pn, PS_WEAPON, S_NULL);
            return;
        }
        p.readyweapon = p.pendingweapon;
        self.p_bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, psp: usize) {
        let p = &mut self.players[pn];
        p.psprites[psp].sy -= RAISESPEED;
        if p.psprites[psp].sy > WEAPONTOP {
            return;
        }
        p.psprites[psp].sy = WEAPONTOP;
        let ns = self.weaponinfo[p.readyweapon].readystate;
        self.p_set_psprite(pn, PS_WEAPON, ns);
    }

    fn a_gun_flash(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        let fs = self.weaponinfo[self.players[pn].readyweapon].flashstate;
        self.p_set_psprite(pn, PS_FLASH, fs);
    }

    fn a_punch(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let mut damage = (self.p_random() % 10 + 1) << 1;
        if self.players[pn].powers[PW_STRENGTH] != 0 {
            damage *= 10;
        }
        let r1 = self.p_random();
        let r2 = self.p_random();
        let angle = self.mobjs[mo].angle.wrapping_add(((r1 - r2) << 18) as u32);
        let slope = self.p_aim_line_attack(mo, angle, MELEERANGE);
        self.p_line_attack(mo, angle, MELEERANGE, slope, damage);
        if let Some(lt) = self.linetarget {
            self.s_start_sound(Some(mo), SFX_PUNCH);
            let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
            let m = &mut self.mobjs[mo];
            m.angle = point_to_angle2(m.x, m.y, lx, ly);
        }
    }

    fn a_saw(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let damage = 2 * (self.p_random() % 10 + 1);
        let r1 = self.p_random();
        let r2 = self.p_random();
        let angle = self.mobjs[mo].angle.wrapping_add(((r1 - r2) << 18) as u32);
        let slope = self.p_aim_line_attack(mo, angle, MELEERANGE + 1);
        self.p_line_attack(mo, angle, MELEERANGE + 1, slope, damage);
        let Some(lt) = self.linetarget else {
            self.s_start_sound(Some(mo), SFX_SAWFUL);
            return;
        };
        self.s_start_sound(Some(mo), SFX_SAWHIT);
        let (lx, ly) = (self.mobjs[lt].x, self.mobjs[lt].y);
        let m = &mut self.mobjs[mo];
        let angle = point_to_angle2(m.x, m.y, lx, ly);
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

    fn use_ammo(&mut self, pn: usize, n: i32) {
        let a = self.weaponinfo[self.players[pn].readyweapon].ammo;
        if a < NUMAMMO {
            self.players[pn].ammo[a] -= n;
        }
    }

    fn a_fire_missile(&mut self, pn: usize) {
        self.use_ammo(pn, 1);
        let mo = self.players[pn].mo.unwrap();
        self.p_spawn_player_missile(mo, MT_ROCKET);
    }

    fn a_fire_bfg(&mut self, pn: usize) {
        let c = self.deh.bfg_cells;
        self.use_ammo(pn, c);
        let mo = self.players[pn].mo.unwrap();
        self.p_spawn_player_missile(mo, MT_BFG);
    }

    fn a_fire_plasma(&mut self, pn: usize) {
        self.use_ammo(pn, 1);
        let fs = self.weaponinfo[self.players[pn].readyweapon].flashstate;
        let r = (self.p_random() & 1) as usize;
        self.p_set_psprite(pn, PS_FLASH, fs + r);
        let mo = self.players[pn].mo.unwrap();
        self.p_spawn_player_missile(mo, MT_PLASMA);
    }

    fn p_bullet_slope(&mut self, mo: MobjId) {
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

    fn p_gun_shot(&mut self, mo: MobjId, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo].angle;
        if !accurate {
            let r1 = self.p_random();
            let r2 = self.p_random();
            angle = angle.wrapping_add(((r1 - r2) << 18) as u32);
        }
        let bs = self.bulletslope;
        self.p_line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    fn a_fire_pistol(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.s_start_sound(Some(mo), SFX_PISTOL);
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(pn, 1);
        let fs = self.weaponinfo[self.players[pn].readyweapon].flashstate;
        self.p_set_psprite(pn, PS_FLASH, fs);
        self.p_bullet_slope(mo);
        let acc = self.players[pn].refire == 0;
        self.p_gun_shot(mo, acc);
    }

    fn a_fire_shotgun(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.s_start_sound(Some(mo), SFX_SHOTGN);
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(pn, 1);
        let fs = self.weaponinfo[self.players[pn].readyweapon].flashstate;
        self.p_set_psprite(pn, PS_FLASH, fs);
        self.p_bullet_slope(mo);
        for _ in 0..7 {
            self.p_gun_shot(mo, false);
        }
    }

    fn a_fire_shotgun2(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.s_start_sound(Some(mo), SFX_DSHTGN);
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(pn, 2);
        let fs = self.weaponinfo[self.players[pn].readyweapon].flashstate;
        self.p_set_psprite(pn, PS_FLASH, fs);
        self.p_bullet_slope(mo);
        for _ in 0..20 {
            let damage = 5 * (self.p_random() % 3 + 1);
            let r1 = self.p_random();
            let r2 = self.p_random();
            let angle = self.mobjs[mo].angle.wrapping_add(((r1 - r2) << 19) as u32);
            let r1 = self.p_random();
            let r2 = self.p_random();
            let slope = self.bulletslope + ((r1 - r2) << 5);
            self.p_line_attack(mo, angle, MISSILERANGE, slope, damage);
        }
    }

    fn a_fire_cgun(&mut self, pn: usize, psp: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.s_start_sound(Some(mo), SFX_PISTOL);
        let a = self.weaponinfo[self.players[pn].readyweapon].ammo;
        if a < NUMAMMO && self.players[pn].ammo[a] == 0 {
            return;
        }
        self.p_set_mobj_state(mo, S_PLAY_ATK2);
        self.use_ammo(pn, 1);
        let fs = self.weaponinfo[self.players[pn].readyweapon].flashstate;
        let cur = self.players[pn].psprites[psp].state.unwrap_or(S_CHAIN1);
        self.p_set_psprite(pn, PS_FLASH, fs + cur - S_CHAIN1);
        self.p_bullet_slope(mo);
        let acc = self.players[pn].refire == 0;
        self.p_gun_shot(mo, acc);
    }

    pub fn a_bfg_spray(&mut self, mo: MobjId) {
        let Some(src) = self.mobjs[mo].target else { return };
        for i in 0..40u32 {
            let an = self.mobjs[mo].angle.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.p_aim_line_attack(src, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.linetarget else { continue };
            let (x, y, z, h) = { let l = &self.mobjs[lt]; (l.x, l.y, l.z, l.height) };
            self.p_spawn_mobj(x, y, z + (h >> 2), MT_EXTRABFG);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            self.p_damage_mobj(lt, Some(src), Some(src), damage);
        }
    }

    pub fn p_setup_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            self.players[pn].psprites[i].state = None;
        }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.p_bring_up_weapon(pn);
    }

    pub fn p_move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            if let Some(st) = self.players[pn].psprites[i].state {
                if self.players[pn].psprites[i].tics != -1 {
                    self.players[pn].psprites[i].tics -= 1;
                    if self.players[pn].psprites[i].tics == 0 {
                        let ns = self.states[st].nextstate;
                        self.p_set_psprite(pn, i, ns);
                    }
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[PS_FLASH].sx = p.psprites[PS_WEAPON].sx;
        p.psprites[PS_FLASH].sy = p.psprites[PS_WEAPON].sy;
    }

    pub fn call_psp_action(&mut self, a: Action, pn: usize, psp: usize) {
        use Action::*;
        match a {
            Light0 => self.players[pn].extralight = 0,
            Light1 => self.players[pn].extralight = 1,
            Light2 => self.players[pn].extralight = 2,
            WeaponReady => self.a_weapon_ready(pn, psp),
            Lower => self.a_lower(pn, psp),
            Raise => self.a_raise(pn, psp),
            Punch => self.a_punch(pn),
            ReFire => self.a_refire(pn),
            FirePistol => self.a_fire_pistol(pn),
            FireShotgun => self.a_fire_shotgun(pn),
            FireShotgun2 => self.a_fire_shotgun2(pn),
            CheckReload => { self.p_check_ammo(pn); }
            OpenShotgun2 => { let mo = self.players[pn].mo; self.s_start_sound(mo, SFX_DBOPN); }
            LoadShotgun2 => { let mo = self.players[pn].mo; self.s_start_sound(mo, SFX_DBLOAD); }
            CloseShotgun2 => { let mo = self.players[pn].mo; self.s_start_sound(mo, SFX_DBCLS); self.a_refire(pn); }
            FireCGun => self.a_fire_cgun(pn, psp),
            GunFlash => self.a_gun_flash(pn),
            FireMissile => self.a_fire_missile(pn),
            Saw => self.a_saw(pn),
            FirePlasma => self.a_fire_plasma(pn),
            BFGsound => { let mo = self.players[pn].mo; self.s_start_sound(mo, SFX_BFG); }
            FireBFG => self.a_fire_bfg(pn),
            _ => {
                // monster action on a weapon frame: call with the player's mobj
                if let Some(mo) = self.players[pn].mo { self.call_mobj_action(a, mo); }
            }
        }
    }
}
