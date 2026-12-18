//! Weapon pictures and attacks (chapter 07 §1-§3) with the paint tank.
use super::fixed::*;
use super::info::*;
use super::map::*;
use super::sound::Origin;
use super::*;

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
pub const LOWERSPEED: Fixed = 6 * FRACUNIT;
pub const RAISESPEED: Fixed = 6 * FRACUNIT;
pub const BFGCELLS: i32 = 40;

/// Paint per shot (paint variant).
pub const PAINT_COST: [i32; 9] = [0, 2, 12, 2, 20, 2, 0, 1, 24];

impl Game {
    pub fn set_psprite(&mut self, pn: usize, position: usize, mut stnum: usize) {
        let mut guard = 0;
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
                self.psprite_action(pn, position, st.action);
                if self.players[pn].psprites[position].state.is_none() {
                    break;
                }
            }
            let cur = self.players[pn].psprites[position].state.unwrap();
            stnum = self.states[cur].next as usize;
            if self.players[pn].psprites[position].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                fatal("P_SetPsprite: endless chain of states");
            }
        }
    }

    pub fn bring_up_weapon(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        if p.pendingweapon == WP_NOCHANGE {
            p.pendingweapon = p.readyweapon;
        }
        if p.pendingweapon == WP_CHAINSAW {
            if let Some(mo) = p.mo {
                self.start_sound(Origin::Mobj(mo), sfx::SAWUP);
            }
        }
        let p = &mut self.players[pn];
        let newstate = self.weaponinfo[p.pendingweapon].upstate;
        p.pendingweapon = WP_NOCHANGE;
        p.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(pn, PS_WEAPON, newstate);
    }

    /// Paint: whether the carried weapon can shoot now.
    pub fn paint_enough(&self, pn: usize) -> bool {
        let p = &self.players[pn];
        if p.readyweapon == WP_BFG {
            return p.storm >= 100;
        }
        p.ammo[AM_CLIP] >= PAINT_COST[p.readyweapon]
    }

    /// Paint §3.3: first owned weapon of the table of §2.5, without the BFG and ammo.
    pub fn paint_choose_non_bfg(&self, pn: usize) -> usize {
        let p = &self.players[pn];
        let shareware = self.gamemode == GameMode::Shareware;
        if p.weaponowned[WP_PLASMA] && !shareware {
            return WP_PLASMA;
        }
        if p.weaponowned[WP_SUPERSHOTGUN] && self.commercial {
            return WP_SUPERSHOTGUN;
        }
        for w in [WP_CHAINGUN, WP_SHOTGUN, WP_PISTOL, WP_CHAINSAW, WP_MISSILE] {
            if p.weaponowned[w] {
                return w;
            }
        }
        WP_FIST
    }

    pub fn check_ammo(&mut self, pn: usize) -> bool {
        if self.variant_on {
            return self.paint_enough(pn);
        }
        let p = &mut self.players[pn];
        let ammo = self.weaponinfo[p.readyweapon].ammo;
        let count = if p.readyweapon == WP_BFG {
            BFGCELLS
        } else if p.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if ammo == AM_NOAMMO || p.ammo[ammo] >= count {
            return true;
        }
        let shareware = self.gamemode == GameMode::Shareware;
        p.pendingweapon = if p.weaponowned[WP_PLASMA] && p.ammo[AM_CELL] != 0 && !shareware {
            WP_PLASMA
        } else if p.weaponowned[WP_SUPERSHOTGUN] && p.ammo[AM_SHELL] > 2 && self.commercial {
            WP_SUPERSHOTGUN
        } else if p.weaponowned[WP_CHAINGUN] && p.ammo[AM_CLIP] != 0 {
            WP_CHAINGUN
        } else if p.weaponowned[WP_SHOTGUN] && p.ammo[AM_SHELL] != 0 {
            WP_SHOTGUN
        } else if p.ammo[AM_CLIP] != 0 {
            WP_PISTOL
        } else if p.weaponowned[WP_CHAINSAW] {
            WP_CHAINSAW
        } else if p.weaponowned[WP_MISSILE] && p.ammo[AM_MISL] != 0 {
            WP_MISSILE
        } else if p.weaponowned[WP_BFG] && p.ammo[AM_CELL] > 40 && !shareware {
            WP_BFG
        } else {
            WP_FIST
        };
        let ds = self.weaponinfo[p.readyweapon].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
        false
    }

    pub fn fire_weapon(&mut self, pn: usize) {
        if !self.check_ammo(pn) {
            return;
        }
        let mo = self.players[pn].mo.unwrap();
        self.set_mobj_state(mo, st::PLAYER_ATTACK_1);
        let ns = self.weaponinfo[self.players[pn].readyweapon].atkstate;
        self.set_psprite(pn, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, pn: usize) {
        let ds = self.weaponinfo[self.players[pn].readyweapon].downstate;
        self.set_psprite(pn, PS_WEAPON, ds);
    }

    fn a_weapon_ready(&mut self, pn: usize, position: usize) {
        let mo = self.players[pn].mo.unwrap();
        let s = self.mobjs[mo as usize].state;
        if s == st::PLAYER_ATTACK_1 || s == st::PLAYER_ATTACK_2 {
            self.set_mobj_state(mo, st::PLAYER);
        }
        if self.players[pn].readyweapon == WP_CHAINSAW && self.players[pn].psprites[position].state == Some(st::CHAINSAW_READY) {
            self.start_sound(Origin::Mobj(mo), sfx::SAWIDL);
        }
        if self.variant_on {
            let p = &self.players[pn];
            if p.readyweapon == WP_BFG && p.storm < 100 && p.pendingweapon == WP_NOCHANGE {
                let w = self.paint_choose_non_bfg(pn);
                self.players[pn].pendingweapon = w;
            }
        }
        let p = &self.players[pn];
        if p.pendingweapon != WP_NOCHANGE || p.health == 0 {
            let ds = self.weaponinfo[p.readyweapon].downstate;
            self.set_psprite(pn, PS_WEAPON, ds);
            return;
        }
        if p.cmd.buttons & BT_ATTACK != 0 {
            if !p.attackdown || (p.readyweapon != WP_MISSILE && p.readyweapon != WP_BFG) {
                if self.variant_on && !self.paint_enough(pn) {
                    if !self.players[pn].attackdown {
                        self.players[pn].attackdown = true;
                        self.pstat("noway empty tank");
                        self.start_sound(Origin::Mobj(mo), sfx::NOWAY);
                    }
                } else {
                    self.players[pn].attackdown = true;
                    self.fire_weapon(pn);
                    return;
                }
            }
        } else {
            self.players[pn].attackdown = false;
        }
        let p = &mut self.players[pn];
        let angle = ((128 * self.leveltime) as usize) & FINEMASK;
        p.psprites[position].sx = FRACUNIT + fixed_mul(p.bob, finecosine(angle));
        let angle = angle & (FINEANGLES / 2 - 1);
        p.psprites[position].sy = WEAPONTOP + fixed_mul(p.bob, finesine(angle));
    }

    fn a_refire(&mut self, pn: usize) {
        let p = &self.players[pn];
        if p.cmd.buttons & BT_ATTACK != 0 && p.pendingweapon == WP_NOCHANGE && p.health != 0 {
            if self.variant_on && !self.paint_enough(pn) {
                self.players[pn].refire = 0;
                return;
            }
            self.players[pn].refire += 1;
            self.fire_weapon(pn);
        } else {
            self.players[pn].refire = 0;
            if !self.variant_on {
                self.check_ammo(pn);
            }
        }
    }

    fn a_lower(&mut self, pn: usize, position: usize) {
        let p = &mut self.players[pn];
        p.psprites[position].sy += LOWERSPEED;
        if p.psprites[position].sy < WEAPONBOTTOM {
            return;
        }
        if p.playerstate == PlayerState::Dead {
            p.psprites[position].sy = WEAPONBOTTOM;
            return;
        }
        if p.health == 0 {
            self.set_psprite(pn, PS_WEAPON, 0);
            return;
        }
        p.readyweapon = p.pendingweapon;
        self.bring_up_weapon(pn);
    }

    fn a_raise(&mut self, pn: usize, position: usize) {
        let p = &mut self.players[pn];
        p.psprites[position].sy -= RAISESPEED;
        if p.psprites[position].sy > WEAPONTOP {
            return;
        }
        p.psprites[position].sy = WEAPONTOP;
        let ns = self.weaponinfo[p.readyweapon].readystate;
        self.set_psprite(pn, PS_WEAPON, ns);
    }

    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mobjs[mo as usize].angle;
        self.g.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
        if self.g.linetarget.is_none() {
            an = an.wrapping_add(1 << 26);
            self.g.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            if self.g.linetarget.is_none() {
                an = an.wrapping_sub(2 << 26);
                self.g.bulletslope = self.aim_line_attack(Some(mo), an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool, radius: i32) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_subrandom() << 18) as u32);
        }
        self.g.shot_paint = ShotPaint::PlayerBullet(radius);
        let bs = self.g.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, bs, damage);
    }

    fn use_paint(&mut self, pn: usize, w: usize) {
        if self.variant_on {
            let p = &mut self.players[pn];
            p.ammo[AM_CLIP] = (p.ammo[AM_CLIP] - PAINT_COST[w]).max(0);
        }
    }

    fn melee_paint(&mut self, pn: usize, radius: i32) {
        let mo = self.players[pn].mo.unwrap();
        let (x, y, a) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.angle)
        };
        let tx = x.wrapping_add(40 * cos_a(a));
        let ty = y.wrapping_add(40 * sin_a(a));
        let (px, py) = if self.paint_way_clear(x, y, tx, ty) { (tx, ty) } else { (x, y) };
        self.splat(px, py, radius * FRACUNIT, paint::YOURS, Some(pn));
    }

    fn psprite_action(&mut self, pn: usize, position: usize, action: Action) {
        use Action as A;
        let Some(mo) = self.players[pn].mo else { return };
        let paint = self.variant_on;
        match action {
            A::WeaponReady => self.a_weapon_ready(pn, position),
            A::Refire => self.a_refire(pn),
            A::CheckReload => {
                if !paint {
                    self.check_ammo(pn);
                }
            }
            A::LowerWeapon => self.a_lower(pn, position),
            A::RaiseWeapon => self.a_raise(pn, position),
            A::GunFlash => {
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                let fs = self.weaponinfo[self.players[pn].readyweapon].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
            }
            A::Punch => {
                let mut damage = (self.p_random() % 10 + 1) << 1;
                if self.players[pn].powers[PW_STRENGTH] != 0 {
                    damage *= 10;
                }
                if paint {
                    self.melee_paint(pn, 24);
                }
                let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
                self.line_attack(mo, angle, MELEERANGE, slope, damage);
                if let Some(lt) = self.g.linetarget {
                    self.start_sound(Origin::Mobj(mo), sfx::PUNCH);
                    let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
                    let m = &mut self.mobjs[mo as usize];
                    m.angle = point_to_angle2(m.x, m.y, lx, ly);
                }
            }
            A::Saw => {
                if paint {
                    if self.players[pn].ammo[AM_CLIP] < 1 {
                        return;
                    }
                    self.players[pn].ammo[AM_CLIP] -= 1;
                }
                let damage = 2 * (self.p_random() % 10 + 1);
                if paint {
                    self.melee_paint(pn, 48);
                }
                let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
                self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
                let Some(lt) = self.g.linetarget else {
                    self.start_sound(Origin::Mobj(mo), sfx::SAWFUL);
                    return;
                };
                self.start_sound(Origin::Mobj(mo), sfx::SAWHIT);
                let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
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
                m.flags |= mf::JUST_ATTACKED;
            }
            A::FirePistol | A::FireShotgun | A::FireSuperShotgun => {
                let w = self.players[pn].readyweapon;
                let snd = match action {
                    A::FirePistol => sfx::PISTOL,
                    A::FireShotgun => sfx::SHOTGN,
                    _ => sfx::DSHTGN,
                };
                self.start_sound(Origin::Mobj(mo), snd);
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                if paint {
                    self.use_paint(pn, w);
                } else {
                    let a = self.weaponinfo[w].ammo;
                    if a < 4 {
                        self.players[pn].ammo[a] -= if action == A::FireSuperShotgun { 2 } else { 1 };
                    }
                }
                let fs = self.weaponinfo[w].flashstate;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                match action {
                    A::FirePistol => {
                        let acc = self.players[pn].refire == 0;
                        self.gun_shot(mo, acc, 32);
                    }
                    A::FireShotgun => {
                        for _ in 0..7 {
                            self.gun_shot(mo, false, 24);
                        }
                    }
                    _ => {
                        for _ in 0..20 {
                            let damage = 5 * (self.p_random() % 3 + 1);
                            let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                            let slope = self.g.bulletslope.wrapping_add(self.p_subrandom() << 5);
                            self.g.shot_paint = ShotPaint::PlayerBullet(24);
                            self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                        }
                    }
                }
            }
            A::FireChaingun => {
                let w = self.players[pn].readyweapon;
                if paint {
                    if self.players[pn].ammo[AM_CLIP] < PAINT_COST[w] {
                        return;
                    }
                    self.start_sound(Origin::Mobj(mo), sfx::PISTOL);
                } else {
                    self.start_sound(Origin::Mobj(mo), sfx::PISTOL);
                    let a = self.weaponinfo[w].ammo;
                    if a >= 4 || self.players[pn].ammo[a] == 0 {
                        return;
                    }
                }
                self.set_mobj_state(mo, st::PLAYER_ATTACK_2);
                if paint {
                    self.use_paint(pn, w);
                } else {
                    let a = self.weaponinfo[w].ammo;
                    self.players[pn].ammo[a] -= 1;
                }
                let cur = self.players[pn].psprites[position].state.unwrap_or(st::CHAINGUN_FIRE_1);
                let fs = self.weaponinfo[w].flashstate + cur - st::CHAINGUN_FIRE_1;
                self.set_psprite(pn, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[pn].refire == 0;
                self.gun_shot(mo, acc, 32);
            }
            A::FireRocket => {
                let w = self.players[pn].readyweapon;
                if paint {
                    self.use_paint(pn, w);
                } else {
                    let a = self.weaponinfo[w].ammo;
                    if a < 4 {
                        self.players[pn].ammo[a] -= 1;
                    }
                }
                self.spawn_player_missile(mo, mt::ROCKET);
            }
            A::FirePlasma => {
                let w = self.players[pn].readyweapon;
                if paint {
                    self.use_paint(pn, w);
                } else {
                    let a = self.weaponinfo[w].ammo;
                    if a < 4 {
                        self.players[pn].ammo[a] -= 1;
                    }
                }
                let fs = self.weaponinfo[w].flashstate + (self.p_random() & 1) as usize;
                self.set_psprite(pn, PS_FLASH, fs);
                self.spawn_player_missile(mo, mt::PLASMA_SHOT);
            }
            A::BFGChargeSound => self.start_sound(Origin::Mobj(mo), sfx::BFG),
            A::FireBFG => {
                if paint {
                    self.pstat("storm fired");
                    self.players[pn].storm = 0;
                    self.players[pn].storm_points = 0;
                    self.players[pn].storm_ready_shown = false;
                } else {
                    let a = self.weaponinfo[self.players[pn].readyweapon].ammo;
                    if a < 4 {
                        self.players[pn].ammo[a] -= BFGCELLS;
                    }
                }
                self.spawn_player_missile(mo, mt::BFG_SHOT);
                if paint {
                    let w = self.paint_choose_non_bfg(pn);
                    self.players[pn].pendingweapon = w;
                }
            }
            A::LightOff => self.players[pn].extralight = 0,
            A::Light1 => self.players[pn].extralight = 1,
            A::Light2 => self.players[pn].extralight = 2,
            A::OpenSuperShotgun => self.start_sound(Origin::Mobj(mo), sfx::DBOPN),
            A::LoadSuperShotgun => self.start_sound(Origin::Mobj(mo), sfx::DBLOAD),
            A::CloseSuperShotgun => {
                self.start_sound(Origin::Mobj(mo), sfx::DBCLS);
                self.a_refire(pn);
            }
            _ => {}
        }
    }

    pub fn a_bfg_spray(&mut self, mo: MobjId) {
        let owner = self.mobjs[mo as usize].target;
        let base = self.mobjs[mo as usize].angle;
        for i in 0..40u32 {
            let an = base.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(owner, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.g.linetarget else { continue };
            let (x, y, z, h) = {
                let m = &self.mobjs[lt as usize];
                (m.x, m.y, m.z, m.height)
            };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), mt::BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 {
                damage += (self.p_random() & 7) + 1;
            }
            if self.variant_on {
                let (x, y) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
                self.splat(x, y, 96 * FRACUNIT, paint::YOURS, None);
                self.paint.no_points = true;
            }
            self.damage_mobj(lt, owner, owner, damage);
            self.paint.no_points = false;
        }
    }

    pub fn move_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            if let Some(s) = self.players[pn].psprites[i].state {
                let psp = &mut self.players[pn].psprites[i];
                if psp.tics != -1 {
                    psp.tics -= 1;
                    if psp.tics == 0 {
                        let next = self.states[s].next as usize;
                        self.set_psprite(pn, i, next);
                    }
                }
            }
        }
        let p = &mut self.players[pn];
        p.psprites[PS_FLASH].sx = p.psprites[PS_WEAPON].sx;
        p.psprites[PS_FLASH].sy = p.psprites[PS_WEAPON].sy;
    }

    pub fn setup_psprites(&mut self, pn: usize) {
        for i in 0..2 {
            self.players[pn].psprites[i].state = None;
        }
        self.players[pn].pendingweapon = self.players[pn].readyweapon;
        self.bring_up_weapon(pn);
    }
}
