//! Weapon pictures and player attacks (chapter 07 §1-§3).
use crate::fixed::*;
use crate::game::mobj::*;
use crate::game::pmap::*;
use crate::game::types::*;
use crate::game::Game;
use crate::tables::*;

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const S_SAW: i32 = 67;
const S_CHAIN1: i32 = 52;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, mut stnum: i32) {
        let mut guard = 0;
        loop {
            if stnum == 0 { self.players[p].psprites[pos].state = None; break; }
            let st = self.info.states[stnum as usize];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = Some(stnum); psp.tics = st.tics;
                if st.misc1 != 0 { psp.sx = st.misc1 << FRACBITS; psp.sy = st.misc2 << FRACBITS; }
            }
            if st.action != Action::None {
                self.psprite_action(p, pos, st.action);
                if self.players[p].psprites[pos].state.is_none() { break; }
            }
            let cur = self.players[p].psprites[pos].state.unwrap();
            stnum = self.info.states[cur as usize].next;
            if self.players[p].psprites[pos].tics != 0 { break; }
            guard += 1;
            if guard > 100000 { crate::fatal("P_SetPsprite: endless state cycle"); }
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        if self.players[p].pendingweapon == WP_NOCHANGE { self.players[p].pendingweapon = self.players[p].readyweapon; }
        if self.players[p].pendingweapon == WP_CHAINSAW { let mo = self.players[p].mo; self.start_sound(mo, SFX_SAWUP); }
        let newstate = self.info.weapons[self.players[p].pendingweapon as usize].upstate;
        self.players[p].pendingweapon = WP_NOCHANGE;
        self.players[p].psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let pl = &self.players[p];
        let ammo = self.info.weapons[pl.readyweapon as usize].ammo;
        let count = if pl.readyweapon == WP_BFG { 40 } else if pl.readyweapon == WP_SUPERSHOTGUN { 2 } else { 1 };
        if ammo == AM_NOAMMO || (ammo >= 0 && ammo < 4 && pl.ammo[ammo as usize] >= count) { return true; }
        let shareware = self.edition == crate::game::Edition::Shareware;
        let commercial = self.commercial();
        let pl = &mut self.players[p];
        let o = pl.weaponowned; let a = pl.ammo;
        pl.pendingweapon = if o[WP_PLASMA as usize] && a[AM_CELL] > 0 && !shareware { WP_PLASMA }
            else if o[WP_SUPERSHOTGUN as usize] && a[AM_SHELL] > 2 && commercial { WP_SUPERSHOTGUN }
            else if o[WP_CHAINGUN as usize] && a[AM_CLIP] > 0 { WP_CHAINGUN }
            else if o[WP_SHOTGUN as usize] && a[AM_SHELL] > 0 { WP_SHOTGUN }
            else if a[AM_CLIP] > 0 { WP_PISTOL }
            else if o[WP_CHAINSAW as usize] { WP_CHAINSAW }
            else if o[WP_MISSILE as usize] && a[AM_MISL] > 0 { WP_MISSILE }
            else if o[WP_BFG as usize] && a[AM_CELL] > 40 && !shareware { WP_BFG }
            else { WP_FIST };
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) { return; }
        let mo = self.players[p].mo.unwrap();
        self.set_mobj_state(mo, S_PLAY_ATK1);
        let ns = self.info.weapons[self.players[p].readyweapon as usize].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let a = self.info.weapons[self.players[p].readyweapon as usize].ammo;
        if (0..4).contains(&a) { self.players[p].ammo[a as usize] -= n; }
    }

    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mo(mo).angle;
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

    fn gun_shot(&mut self, mo: MobjId, accurate: bool) {
        let damage = 5 * (self.rng.p() % 3 + 1);
        let mut angle = self.mo(mo).angle;
        if !accurate { angle = angle.wrapping_add(self.rng.spread(18) as u32); }
        let s = self.g.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    pub fn psprite_action(&mut self, p: usize, pos: usize, action: Action) {
        use Action::*;
        let Some(mo) = self.players[p].mo else { return };
        match action {
            WeaponReady => {
                let st = self.mo(mo).state;
                if st == S_PLAY_ATK1 || st == S_PLAY_ATK2 { self.set_mobj_state(mo, S_PLAY); }
                if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == Some(S_SAW) {
                    self.start_sound(Some(mo), SFX_SAWIDL);
                }
                if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
                    let ds = self.info.weapons[self.players[p].readyweapon as usize].downstate;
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
                } else { self.players[p].attackdown = false; }
                let lt = self.lvl().leveltime;
                let bob = self.players[p].bob;
                let mut angle = (128i32.wrapping_mul(lt) as usize) & FINEMASK;
                let psp = &mut self.players[p].psprites[pos];
                psp.sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
                angle &= FINEANGLES / 2 - 1;
                psp.sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
            }
            Refire => {
                let pl = &self.players[p];
                if pl.cmd.buttons & BT_ATTACK != 0 && pl.pendingweapon == WP_NOCHANGE && pl.health != 0 {
                    self.players[p].refire += 1;
                    self.fire_weapon(p);
                } else {
                    self.players[p].refire = 0;
                    self.check_ammo(p);
                }
            }
            CheckReload => { self.check_ammo(p); }
            LowerWeapon => {
                self.players[p].psprites[pos].sy += 6 * FRACUNIT;
                if self.players[p].psprites[pos].sy < WEAPONBOTTOM { return; }
                if self.players[p].playerstate == PST_DEAD { self.players[p].psprites[pos].sy = WEAPONBOTTOM; return; }
                if self.players[p].health == 0 { self.set_psprite(p, PS_WEAPON, 0); return; }
                self.players[p].readyweapon = self.players[p].pendingweapon;
                self.bring_up_weapon(p);
            }
            RaiseWeapon => {
                self.players[p].psprites[pos].sy -= 6 * FRACUNIT;
                if self.players[p].psprites[pos].sy > WEAPONTOP { return; }
                self.players[p].psprites[pos].sy = WEAPONTOP;
                let rs = self.info.weapons[self.players[p].readyweapon as usize].readystate;
                self.set_psprite(p, PS_WEAPON, rs);
            }
            GunFlash => {
                self.set_mobj_state(mo, S_PLAY_ATK2);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            Punch => {
                let mut damage = (self.rng.p() % 10 + 1) << 1;
                if self.players[p].powers[PW_STRENGTH] != 0 { damage *= 10; }
                let angle = self.mo(mo).angle.wrapping_add(self.rng.spread(18) as u32);
                let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE);
                self.line_attack(mo, angle, MELEERANGE, slope, damage);
                if let Some(lt) = self.g.linetarget {
                    self.start_sound(Some(mo), SFX_PUNCH);
                    let (tx, ty) = { let m = self.mo(lt); (m.x, m.y) };
                    let (mx, my) = { let m = self.mo(mo); (m.x, m.y) };
                    self.mo_mut(mo).angle = point_to_angle2(mx, my, tx, ty);
                }
            }
            Saw => {
                let damage = 2 * (self.rng.p() % 10 + 1);
                let angle = self.mo(mo).angle.wrapping_add(self.rng.spread(18) as u32);
                let slope = self.aim_line_attack(Some(mo), angle, MELEERANGE + 1);
                self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
                let Some(lt) = self.g.linetarget else { self.start_sound(Some(mo), SFX_SAWFUL); return };
                self.start_sound(Some(mo), SFX_SAWHIT);
                let (tx, ty) = { let m = self.mo(lt); (m.x, m.y) };
                let m = self.mo_mut(mo);
                let angle = point_to_angle2(m.x, m.y, tx, ty);
                let d = angle.wrapping_sub(m.angle);
                if d > ANG180 {
                    if d < (ANG90 / 20).wrapping_neg() { m.angle = angle.wrapping_add(ANG90 / 21); } else { m.angle = m.angle.wrapping_sub(ANG90 / 20); }
                } else if d > ANG90 / 20 { m.angle = angle.wrapping_sub(ANG90 / 21); } else { m.angle = m.angle.wrapping_add(ANG90 / 20); }
                m.flags |= MF_JUST_ATTACKED;
            }
            FireRocket => { self.use_ammo(p, 1); self.spawn_player_missile(mo, MT_ROCKET); }
            FireBfg => { self.use_ammo(p, 40); self.spawn_player_missile(mo, MT_BFG_SHOT); }
            FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate + (self.rng.p() & 1);
                self.set_psprite(p, PS_FLASH, fs);
                self.spawn_player_missile(mo, MT_PLASMA_SHOT);
            }
            FirePistol => {
                self.start_sound(Some(mo), SFX_PISTOL);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            FireShotgun => {
                self.start_sound(Some(mo), SFX_SHOTGN);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..7 { self.gun_shot(mo, false); }
            }
            FireSuperShotgun => {
                self.start_sound(Some(mo), SFX_DSHTGN);
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 2);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.rng.p() % 3 + 1);
                    let angle = self.mo(mo).angle.wrapping_add(self.rng.spread(19) as u32);
                    let slope = self.g.bulletslope.wrapping_add(self.rng.spread(5));
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            FireChaingun => {
                self.start_sound(Some(mo), SFX_PISTOL);
                let a = self.info.weapons[self.players[p].readyweapon as usize].ammo;
                if (0..4).contains(&a) && self.players[p].ammo[a as usize] == 0 { return; }
                self.set_mobj_state(mo, S_PLAY_ATK2);
                self.use_ammo(p, 1);
                let cur = self.players[p].psprites[pos].state.unwrap_or(S_CHAIN1);
                let fs = self.info.weapons[self.players[p].readyweapon as usize].flashstate + cur - S_CHAIN1;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            OpenSuperShotgun => self.start_sound(Some(mo), SFX_DBOPN),
            LoadSuperShotgun => self.start_sound(Some(mo), SFX_DBLOAD),
            CloseSuperShotgun => { self.start_sound(Some(mo), SFX_DBCLS); self.psprite_action(p, pos, Refire); }
            BfgChargeSound => self.start_sound(Some(mo), SFX_BFG),
            _ => {}
        }
    }

    /// BFG rays (07 §3.7) – an object action.
    pub fn a_bfg_spray(&mut self, mo: MobjId) {
        let shooter = self.mo(mo).target;
        let ang = self.mo(mo).angle;
        for i in 0..40u32 {
            let an = ang.wrapping_sub(ANG90 / 2).wrapping_add((ANG90 / 40).wrapping_mul(i));
            self.aim_line_attack(shooter, an, 16 * 64 * FRACUNIT);
            let Some(lt) = self.g.linetarget else { continue };
            let (x, y, z, h) = { let m = self.mo(lt); (m.x, m.y, m.z, m.height) };
            self.spawn_mobj(x, y, z.wrapping_add(h >> 2), MT_BFG_HIT);
            let mut damage = 0;
            for _ in 0..15 { damage += (self.rng.p() & 7) + 1; }
            self.damage_mobj(lt, shooter, shooter, damage);
        }
    }

    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 { self.players[p].psprites[i].state = None; }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }

    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            if let Some(st) = self.players[p].psprites[i].state {
                let t = self.players[p].psprites[i].tics;
                if t != -1 {
                    self.players[p].psprites[i].tics = t - 1;
                    if t - 1 == 0 {
                        let next = self.info.states[st as usize].next;
                        self.set_psprite(p, i, next);
                    }
                }
            }
        }
        let (sx, sy) = (self.players[p].psprites[0].sx, self.players[p].psprites[0].sy);
        self.players[p].psprites[1].sx = sx; self.players[p].psprites[1].sy = sy;
    }
}
