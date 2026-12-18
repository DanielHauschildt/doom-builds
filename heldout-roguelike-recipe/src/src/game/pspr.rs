//! Weapon pictures and player attacks (chapter 07 §1 to §3) and the player's tic (chapter 04 §9).
use super::types::*;
use super::Game;
use crate::data::*;
use crate::fixed::*;
use crate::level::*;

pub const WEAPONBOTTOM: Fixed = 128 * FRACUNIT;
pub const WEAPONTOP: Fixed = 32 * FRACUNIT;
const MELEERANGE: Fixed = 64 * FRACUNIT;
const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
const MAXBOB: Fixed = 16 * FRACUNIT;
const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
const ANG5: u32 = ANG90 / 18;

impl Game {
    pub fn set_psprite(&mut self, p: usize, pos: usize, mut stnum: i32) {
        let mut guard = 0;
        loop {
            if stnum == 0 {
                self.players[p].psprites[pos].state = 0;
                break;
            }
            let st = self.defs.states[stnum as usize];
            {
                let psp = &mut self.players[p].psprites[pos];
                psp.state = stnum;
                psp.tics = st.tics;
                if st.misc1 != 0 {
                    psp.sx = st.misc1 << FRACBITS;
                    psp.sy = st.misc2 << FRACBITS;
                }
            }
            if st.action != Action::None {
                self.psp_action(st.action, p, pos);
                if self.players[p].psprites[pos].state == 0 {
                    break;
                }
            }
            let cur = self.players[p].psprites[pos].state;
            stnum = self.defs.states[cur as usize].next;
            if self.players[p].psprites[pos].tics != 0 {
                break;
            }
            guard += 1;
            if guard > 100000 {
                crate::fatal("endless chain of weapon states");
            }
        }
    }

    pub fn bring_up_weapon(&mut self, p: usize) {
        let pl = &mut self.players[p];
        if pl.pendingweapon == WP_NOCHANGE {
            pl.pendingweapon = pl.readyweapon;
        }
        let pw = pl.pendingweapon;
        if pw == WP_CHAINSAW {
            let mo = pl.mo;
            self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWUP);
        }
        let newstate = self.defs.weapons[pw].upstate;
        let pl = &mut self.players[p];
        pl.pendingweapon = WP_NOCHANGE;
        pl.psprites[PS_WEAPON].sy = WEAPONBOTTOM;
        self.set_psprite(p, PS_WEAPON, newstate);
    }

    pub fn check_ammo(&mut self, p: usize) -> bool {
        let shareware = self.edition == super::Edition::Shareware;
        let commercial = self.commercial();
        let pl = &mut self.players[p];
        let ammo = self.defs.weapons[pl.readyweapon].ammo;
        let count = if pl.readyweapon == WP_BFG {
            40
        } else if pl.readyweapon == WP_SUPERSHOTGUN {
            2
        } else {
            1
        };
        if !(0..4).contains(&ammo) || pl.ammo[ammo as usize] >= count {
            return true;
        }
        loop {
            pl.pendingweapon = if pl.weaponowned[WP_PLASMA] && pl.ammo[AM_CELL] != 0 && !shareware {
                WP_PLASMA
            } else if pl.weaponowned[WP_SUPERSHOTGUN] && pl.ammo[AM_SHELL] > 2 && commercial {
                WP_SUPERSHOTGUN
            } else if pl.weaponowned[WP_CHAINGUN] && pl.ammo[AM_CLIP] != 0 {
                WP_CHAINGUN
            } else if pl.weaponowned[WP_SHOTGUN] && pl.ammo[AM_SHELL] != 0 {
                WP_SHOTGUN
            } else if pl.ammo[AM_CLIP] != 0 {
                WP_PISTOL
            } else if pl.weaponowned[WP_CHAINSAW] {
                WP_CHAINSAW
            } else if pl.weaponowned[WP_MISSILE] && pl.ammo[AM_MISL] != 0 {
                WP_MISSILE
            } else if pl.weaponowned[WP_BFG] && pl.ammo[AM_CELL] > 40 && !shareware {
                WP_BFG
            } else {
                WP_FIST
            };
            if pl.pendingweapon != WP_NOCHANGE {
                break;
            }
        }
        let ds = self.defs.weapons[self.players[p].readyweapon].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
        false
    }

    fn fire_weapon(&mut self, p: usize) {
        if !self.check_ammo(p) {
            return;
        }
        let mo = self.players[p].mo;
        self.set_mobj_state(mo, S_PLAYER_ATTACK_1_154);
        let ns = self.defs.weapons[self.players[p].readyweapon].atkstate;
        self.set_psprite(p, PS_WEAPON, ns);
        self.noise_alert(mo, mo);
    }

    pub fn drop_weapon(&mut self, p: usize) {
        let ds = self.defs.weapons[self.players[p].readyweapon].downstate;
        self.set_psprite(p, PS_WEAPON, ds);
    }

    pub fn setup_psprites(&mut self, p: usize) {
        for i in 0..2 {
            self.players[p].psprites[i].state = 0;
        }
        self.players[p].pendingweapon = self.players[p].readyweapon;
        self.bring_up_weapon(p);
    }

    pub fn move_psprites(&mut self, p: usize) {
        for i in 0..2 {
            let psp = self.players[p].psprites[i];
            if psp.state != 0 && psp.tics != -1 {
                self.players[p].psprites[i].tics -= 1;
                if self.players[p].psprites[i].tics == 0 {
                    let cur = self.players[p].psprites[i].state;
                    let next = self.defs.states[cur as usize].next;
                    self.set_psprite(p, i, next);
                }
            }
        }
        let w = self.players[p].psprites[PS_WEAPON];
        self.players[p].psprites[PS_FLASH].sx = w.sx;
        self.players[p].psprites[PS_FLASH].sy = w.sy;
    }

    fn bullet_slope(&mut self, mo: MobjId) {
        let mut an = self.mobjs[mo as usize].angle;
        self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
        if self.linetarget == NOMOBJ {
            an = an.wrapping_add(1 << 26);
            self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            if self.linetarget == NOMOBJ {
                an = an.wrapping_sub(2 << 26);
                self.bulletslope = self.aim_line_attack(mo, an, 16 * 64 * FRACUNIT);
            }
        }
    }

    fn gun_shot(&mut self, mo: MobjId, accurate: bool) {
        let damage = 5 * (self.p_random() % 3 + 1);
        let mut angle = self.mobjs[mo as usize].angle;
        if !accurate {
            angle = angle.wrapping_add((self.p_subrandom() << 18) as u32);
        }
        let s = self.bulletslope;
        self.line_attack(mo, angle, MISSILERANGE, s, damage);
    }

    fn use_ammo(&mut self, p: usize, n: i32) {
        let a = self.defs.weapons[self.players[p].readyweapon].ammo;
        if (0..4).contains(&a) {
            self.players[p].ammo[a as usize] -= n;
        }
    }

    fn psp_action(&mut self, action: Action, p: usize, pos: usize) {
        use Action::*;
        let mo = self.players[p].mo;
        match action {
            WeaponReady => {
                let st = self.mobjs[mo as usize].state;
                if st == S_PLAYER_ATTACK_1_154 || st == S_PLAYER_ATTACK_2_155 {
                    self.set_mobj_state(mo, S_PLAYER_149);
                }
                if self.players[p].readyweapon == WP_CHAINSAW && self.players[p].psprites[pos].state == S_CHAINSAW_READY_67 {
                    self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWIDL);
                }
                if self.players[p].pendingweapon != WP_NOCHANGE || self.players[p].health == 0 {
                    let ds = self.defs.weapons[self.players[p].readyweapon].downstate;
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
                let bob = self.players[p].bob;
                let mut angle = ((128i32.wrapping_mul(self.leveltime)) & 8191) as usize;
                let sx = FRACUNIT + fixed_mul(bob, finecosine(angle));
                angle &= 4095;
                let sy = WEAPONTOP + fixed_mul(bob, finesine(angle));
                let psp = &mut self.players[p].psprites[pos];
                psp.sx = sx;
                psp.sy = sy;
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
            CheckReload => {
                self.check_ammo(p);
            }
            LowerWeapon => {
                self.players[p].psprites[pos].sy += 6 * FRACUNIT;
                if self.players[p].psprites[pos].sy < WEAPONBOTTOM {
                    return;
                }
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
            RaiseWeapon => {
                self.players[p].psprites[pos].sy -= 6 * FRACUNIT;
                if self.players[p].psprites[pos].sy > WEAPONTOP {
                    return;
                }
                self.players[p].psprites[pos].sy = WEAPONTOP;
                let rs = self.defs.weapons[self.players[p].readyweapon].readystate;
                self.set_psprite(p, PS_WEAPON, rs);
            }
            GunFlash => {
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2_155);
                let fs = self.defs.weapons[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
            }
            Punch => {
                let mut damage = (self.p_random() % 10 + 1) << 1;
                if self.players[p].powers[PW_STRENGTH] != 0 {
                    damage *= 10;
                }
                let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE);
                self.line_attack(mo, angle, MELEERANGE, slope, damage);
                let lt = self.linetarget;
                if lt != NOMOBJ {
                    self.start_sound(SoundOrigin::Mobj(mo), SFX_PUNCH);
                    let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
                    let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
                    self.mobjs[mo as usize].angle = point_to_angle2(x, y, lx, ly);
                }
            }
            Saw => {
                let damage = 2 * (self.p_random() % 10 + 1);
                let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 18) as u32);
                let slope = self.aim_line_attack(mo, angle, MELEERANGE + 1);
                self.line_attack(mo, angle, MELEERANGE + 1, slope, damage);
                let lt = self.linetarget;
                if lt == NOMOBJ {
                    self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWFUL);
                    return;
                }
                self.start_sound(SoundOrigin::Mobj(mo), SFX_SAWHIT);
                let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
                let (lx, ly) = (self.mobjs[lt as usize].x, self.mobjs[lt as usize].y);
                let angle = point_to_angle2(x, y, lx, ly);
                let m = &mut self.mobjs[mo as usize];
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
            FireRocket => {
                self.use_ammo(p, 1);
                self.spawn_player_missile(mo, MT_ROCKET);
            }
            FireBFG => {
                self.use_ammo(p, 40);
                self.spawn_player_missile(mo, MT_BFG_SHOT);
            }
            FirePlasma => {
                self.use_ammo(p, 1);
                let fs = self.defs.weapons[self.players[p].readyweapon].flashstate;
                let r = self.p_random() & 1;
                self.set_psprite(p, PS_FLASH, fs + r);
                self.spawn_player_missile(mo, MT_PLASMA_SHOT);
            }
            FirePistol => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_PISTOL);
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2_155);
                self.use_ammo(p, 1);
                let fs = self.defs.weapons[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            FireShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_SHOTGN);
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2_155);
                self.use_ammo(p, 1);
                let fs = self.defs.weapons[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..7 {
                    self.gun_shot(mo, false);
                }
            }
            FireSuperShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_DSHTGN);
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2_155);
                self.use_ammo(p, 2);
                let fs = self.defs.weapons[self.players[p].readyweapon].flashstate;
                self.set_psprite(p, PS_FLASH, fs);
                self.bullet_slope(mo);
                for _ in 0..20 {
                    let damage = 5 * (self.p_random() % 3 + 1);
                    let angle = self.mobjs[mo as usize].angle.wrapping_add((self.p_subrandom() << 19) as u32);
                    let slope = self.bulletslope.wrapping_add(self.p_subrandom() << 5);
                    self.line_attack(mo, angle, MISSILERANGE, slope, damage);
                }
            }
            FireChaingun => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_PISTOL);
                let a = self.defs.weapons[self.players[p].readyweapon].ammo;
                if (0..4).contains(&a) && self.players[p].ammo[a as usize] == 0 {
                    return;
                }
                self.set_mobj_state(mo, S_PLAYER_ATTACK_2_155);
                self.use_ammo(p, 1);
                let fs = self.defs.weapons[self.players[p].readyweapon].flashstate;
                let cur = self.players[p].psprites[pos].state;
                self.set_psprite(p, PS_FLASH, fs + cur - S_CHAINGUN_FIRE_1_52);
                self.bullet_slope(mo);
                let acc = self.players[p].refire == 0;
                self.gun_shot(mo, acc);
            }
            OpenSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), SFX_DBOPN),
            LoadSuperShotgun => self.start_sound(SoundOrigin::Mobj(mo), SFX_DBLOAD),
            CloseSuperShotgun => {
                self.start_sound(SoundOrigin::Mobj(mo), SFX_DBCLS);
                self.psp_action(Refire, p, pos);
            }
            LightOff => self.players[p].extralight = 0,
            Light1 => self.players[p].extralight = 1,
            Light2 => self.players[p].extralight = 2,
            BFGChargeSound => self.start_sound(SoundOrigin::Mobj(mo), SFX_BFG),
            _ => {}
        }
    }

    // ---------- the player's tic ----------

    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let m = &mut self.mobjs[mo as usize];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, cos_ang(angle)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, sin_ang(angle)));
    }

    fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo;
        let m = self.mobjs[mo as usize].clone();
        let pl = &mut self.players[p];
        pl.bob = fixed_mul(m.momx, m.momx).wrapping_add(fixed_mul(m.momy, m.momy));
        pl.bob >>= 2;
        if pl.bob > MAXBOB {
            pl.bob = MAXBOB;
        }
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            pl.viewz = m.z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = (409i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bob = fixed_mul(pl.bob / 2, finesine(angle));
        if pl.playerstate == PlayerState::Live {
            pl.viewheight += pl.deltaviewheight;
            if pl.viewheight > VIEWHEIGHT {
                pl.viewheight = VIEWHEIGHT;
                pl.deltaviewheight = 0;
            }
            if pl.viewheight < VIEWHEIGHT / 2 {
                pl.viewheight = VIEWHEIGHT / 2;
                if pl.deltaviewheight <= 0 {
                    pl.deltaviewheight = 1;
                }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight += FRACUNIT / 4;
                if pl.deltaviewheight == 0 {
                    pl.deltaviewheight = 1;
                }
            }
        }
        pl.viewz = m.z.wrapping_add(pl.viewheight).wrapping_add(bob);
        if pl.viewz > m.ceilingz - 4 * FRACUNIT {
            pl.viewz = m.ceilingz - 4 * FRACUNIT;
        }
    }

    fn move_player(&mut self, p: usize) {
        let mo = self.players[p].mo;
        let cmd = self.players[p].cmd;
        {
            let m = &mut self.mobjs[mo as usize];
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        }
        let m = &self.mobjs[mo as usize];
        self.onground = m.z <= m.floorz;
        let angle = m.angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(mo, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(mo, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo as usize].state == S_PLAYER_149 {
            self.set_mobj_state(mo, 150);
        }
    }

    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        {
            let pl = &mut self.players[p];
            if pl.viewheight > 6 * FRACUNIT {
                pl.viewheight -= FRACUNIT;
            }
            if pl.viewheight < 6 * FRACUNIT {
                pl.viewheight = 6 * FRACUNIT;
            }
            pl.deltaviewheight = 0;
        }
        let mo = self.players[p].mo;
        self.onground = self.mobjs[mo as usize].z <= self.mobjs[mo as usize].floorz;
        self.calc_height(p);
        let attacker = self.players[p].attacker;
        if attacker != NOMOBJ && attacker != mo {
            let (ax, ay) = (self.mobjs[attacker as usize].x, self.mobjs[attacker as usize].y);
            let m = &mut self.mobjs[mo as usize];
            let angle = point_to_angle2(m.x, m.y, ax, ay);
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                m.angle = angle;
                if self.players[p].damagecount != 0 {
                    self.players[p].damagecount -= 1;
                }
            } else if delta < ANG180 {
                m.angle = m.angle.wrapping_add(ANG5);
            } else {
                m.angle = m.angle.wrapping_sub(ANG5);
            }
        } else if self.players[p].damagecount != 0 {
            self.players[p].damagecount -= 1;
        }
        if self.players[p].cmd.buttons & BT_USE != 0 {
            if self.variant {
                if !self.netgame {
                    // Roguelike §3: the end of the run becomes the pending change.
                    self.request_end_run(false);
                }
                // in a cooperative network game use does nothing
            } else {
                self.players[p].playerstate = PlayerState::Reborn;
            }
        }
    }

    pub fn player_think(&mut self, p: usize) {
        let mo = self.players[p].mo;
        {
            let noclip = self.players[p].cheats & CF_NOCLIP != 0;
            let m = &mut self.mobjs[mo as usize];
            if noclip {
                m.flags |= MF_NO_CLIPPING;
            } else {
                m.flags &= !MF_NO_CLIPPING;
            }
        }
        if self.mobjs[mo as usize].flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo as usize].flags &= !MF_JUST_ATTACKED;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.death_think(p);
            return;
        }
        if self.mobjs[mo as usize].reactiontime != 0 {
            self.mobjs[mo as usize].reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        let sec = self.level.subsectors[self.mobjs[mo as usize].subsector].sector;
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        let cmd = self.players[p].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let pl = &self.players[p];
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
            if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.commercial() && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw] && nw != pl.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || self.edition != super::Edition::Shareware) {
                self.players[p].pendingweapon = nw;
            }
        }
        if cmd.buttons & BT_USE != 0 {
            if !self.players[p].usedown {
                self.use_lines(p);
                self.players[p].usedown = true;
            }
        } else {
            self.players[p].usedown = false;
        }
        self.move_psprites(p);
        let pl = &mut self.players[p];
        if pl.powers[PW_STRENGTH] != 0 {
            pl.powers[PW_STRENGTH] += 1;
        }
        if pl.powers[PW_INVULNERABILITY] != 0 {
            pl.powers[PW_INVULNERABILITY] -= 1;
        }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 {
                self.mobjs[mo as usize].flags &= !MF_SHADOWED;
            }
        }
        if pl.powers[PW_INFRARED] != 0 {
            pl.powers[PW_INFRARED] -= 1;
        }
        if pl.powers[PW_IRONFEET] != 0 {
            pl.powers[PW_IRONFEET] -= 1;
        }
        if pl.damagecount != 0 {
            pl.damagecount -= 1;
        }
        if pl.bonuscount != 0 {
            pl.bonuscount -= 1;
        }
        let inv = pl.powers[PW_INVULNERABILITY];
        let ir = pl.powers[PW_INFRARED];
        pl.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 {
                32
            } else {
                0
            }
        } else if ir != 0 {
            if ir > 4 * 32 || ir & 8 != 0 {
                1
            } else {
                0
            }
        } else {
            0
        };
    }

    fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo;
        let sec = self.level.subsectors[self.mobjs[mo as usize].subsector].sector;
        if self.mobjs[mo as usize].z != self.level.sectors[sec].floorheight {
            return;
        }
        let special = self.level.sectors[sec].special;
        let iron = self.players[p].powers[PW_IRONFEET] != 0;
        match special {
            5 => {
                if !iron && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, NOMOBJ, NOMOBJ, 10);
                }
            }
            7 => {
                if !iron && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, NOMOBJ, NOMOBJ, 5);
                }
            }
            16 | 4 => {
                if (!iron || self.p_random() < 5) && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, NOMOBJ, NOMOBJ, 20);
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.level.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, NOMOBJ, NOMOBJ, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            _ => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }
}
