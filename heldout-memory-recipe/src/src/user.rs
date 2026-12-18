// p_user.c and p_tick.c
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

pub const MAXBOB: Fixed = 0x100000;
pub const ANG5: Angle = ANG90 / 18;
pub const INVERSECOLORMAP: i32 = 32;

impl Game {
    fn p_thrust(&mut self, pn: usize, angle: Angle, mv: Fixed) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let mo = self.players[pn].mo.unwrap();
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    pub fn p_calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceilingz) = { let m = &self.mobjs[mo]; (m.momx, m.momy, m.z, m.ceilingz) };
        let lt = self.leveltime;
        let onground = self.onground;
        let p = &mut self.players[pn];
        p.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        p.bob >>= 2;
        if p.bob > MAXBOB { p.bob = MAXBOB; }
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = z + VIEWHEIGHT;
            if p.viewz > ceilingz - 4 * FRACUNIT { p.viewz = ceilingz - 4 * FRACUNIT; }
            p.viewz = z + p.viewheight;
            return;
        }
        let angle = ((FINEANGLES / 20) as i32 * lt) as usize & FINEMASK;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
        if p.playerstate == PlayerState::Live {
            p.viewheight += p.deltaviewheight;
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 { p.deltaviewheight = 1; }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 { p.deltaviewheight = 1; }
            }
        }
        p.viewz = z + p.viewheight + bob;
        if p.viewz > ceilingz - 4 * FRACUNIT { p.viewz = ceilingz - 4 * FRACUNIT; }
    }

    fn p_move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        if cmd.forwardmove != 0 && self.onground {
            let a = self.mobjs[mo].angle;
            self.p_thrust(pn, a, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            let a = self.mobjs[mo].angle.wrapping_sub(ANG90);
            self.p_thrust(pn, a, cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAY {
            self.p_set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    fn p_death_think(&mut self, pn: usize) {
        self.p_move_psprites(pn);
        let mo = self.players[pn].mo.unwrap();
        {
            let p = &mut self.players[pn];
            if p.viewheight > 6 * FRACUNIT { p.viewheight -= FRACUNIT; }
            if p.viewheight < 6 * FRACUNIT { p.viewheight = 6 * FRACUNIT; }
            p.deltaviewheight = 0;
        }
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.p_calc_height(pn);
        let attacker = self.players[pn].attacker;
        match attacker {
            Some(a) if a != mo => {
                let (ax, ay) = (self.mobjs[a].x, self.mobjs[a].y);
                let m = &self.mobjs[mo];
                let angle = point_to_angle2(m.x, m.y, ax, ay);
                let delta = angle.wrapping_sub(m.angle);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mobjs[mo].angle = angle;
                    if self.players[pn].damagecount != 0 { self.players[pn].damagecount -= 1; }
                } else if delta < ANG180 {
                    self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(ANG5);
                } else {
                    self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_sub(ANG5);
                }
            }
            _ => {
                if self.players[pn].damagecount != 0 { self.players[pn].damagecount -= 1; }
            }
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 {
            self.players[pn].playerstate = PlayerState::Reborn;
        }
    }

    pub fn p_player_think(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo].flags |= MF_NOCLIP;
        } else {
            self.mobjs[mo].flags &= !MF_NOCLIP;
        }
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = (0xc800 / 512) as i8;
            c.sidemove = 0;
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PlayerState::Dead {
            self.p_death_think(pn);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.p_move_player(pn);
        }
        self.p_calc_height(pn);
        let sec = self.lv.subsectors[self.mobjs[mo].subsector].sector;
        if self.lv.sectors[sec].special != 0 {
            self.p_player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let cmd = self.players[pn].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let p = &self.players[pn];
            let mut newweapon = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
            if newweapon == WP_FIST && p.weaponowned[WP_CHAINSAW] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                newweapon = WP_CHAINSAW;
            }
            if self.commercial() && newweapon == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN] && p.readyweapon != WP_SUPERSHOTGUN {
                newweapon = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[newweapon] && newweapon != p.readyweapon {
                if (newweapon != WP_PLASMA && newweapon != WP_BFG) || self.gamemode != GameMode::Shareware {
                    self.players[pn].pendingweapon = newweapon;
                }
            }
        }
        if cmd.buttons & BT_USE != 0 {
            if !self.players[pn].usedown {
                self.p_use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            self.players[pn].usedown = false;
        }
        self.p_move_psprites(pn);
        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 { p.powers[PW_STRENGTH] += 1; }
        if p.powers[PW_INVULNERABILITY] != 0 { p.powers[PW_INVULNERABILITY] -= 1; }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                self.mobjs[mo].flags &= !MF_SHADOW;
            }
        }
        if p.powers[PW_INFRARED] != 0 { p.powers[PW_INFRARED] -= 1; }
        if p.powers[PW_IRONFEET] != 0 { p.powers[PW_IRONFEET] -= 1; }
        if p.damagecount != 0 { p.damagecount -= 1; }
        if p.bonuscount != 0 { p.bonuscount -= 1; }
        if p.powers[PW_INVULNERABILITY] != 0 {
            if p.powers[PW_INVULNERABILITY] > 4 * 32 || (p.powers[PW_INVULNERABILITY] & 8) != 0 {
                p.fixedcolormap = INVERSECOLORMAP;
            } else {
                p.fixedcolormap = 0;
            }
        } else if p.powers[PW_INFRARED] != 0 {
            if p.powers[PW_INFRARED] > 4 * 32 || (p.powers[PW_INFRARED] & 8) != 0 {
                p.fixedcolormap = 1;
            } else {
                p.fixedcolormap = 0;
            }
        } else {
            p.fixedcolormap = 0;
        }
    }

    pub fn p_run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Removed => {}
                Thinker::Mobj(m) => self.p_mobj_thinker(m),
                Thinker::Ceiling(c) => { if c.active { self.t_move_ceiling(i); } }
                Thinker::Door(_) => self.t_vertical_door(i),
                Thinker::Floor(_) => self.t_move_floor(i),
                Thinker::Plat(p) => { if p.active { self.t_plat_raise(i); } }
                Thinker::Flash(_) => self.t_light_flash(i),
                Thinker::Strobe(_) => self.t_strobe_flash(i),
                Thinker::Glow(_) => self.t_glow(i),
                Thinker::Fire(_) => self.t_fire_flicker(i),
            }
            i += 1;
        }
    }

    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.p_player_think(i);
            }
        }
        self.p_run_thinkers();
        self.p_update_specials();
        self.p_respawn_specials();
        self.leveltime += 1;
    }
}
