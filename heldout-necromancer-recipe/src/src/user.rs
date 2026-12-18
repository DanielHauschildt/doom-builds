//! The player's tic (chapter 04 §9).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

const MAXBOB: Fixed = 0x100000;

impl Game {
    fn thrust(&mut self, mo: usize, angle: Angle, mv: Fixed) {
        let fi = fineidx(angle);
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(fi)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(fi)));
    }

    pub fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (momx, momy, z, ceilingz) = { let m = &self.mobjs[mo]; (m.momx, m.momy, m.z, m.ceilingz) };
        let pl = &mut self.players[p];
        pl.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        pl.bob >>= 2;
        if pl.bob > MAXBOB { pl.bob = MAXBOB; }
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            pl.viewz = z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(self.leveltime) as usize) & FINEMASK;
        let bob = fixed_mul(pl.bob / 2, finesine(angle));
        if pl.playerstate == PlayerState::Live {
            pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
            if pl.viewheight > VIEWHEIGHT {
                pl.viewheight = VIEWHEIGHT;
                pl.deltaviewheight = 0;
            }
            if pl.viewheight < VIEWHEIGHT / 2 {
                pl.viewheight = VIEWHEIGHT / 2;
                if pl.deltaviewheight <= 0 { pl.deltaviewheight = 1; }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight += FRACUNIT / 4;
                if pl.deltaviewheight == 0 { pl.deltaviewheight = 1; }
            }
        }
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bob);
        if pl.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) { pl.viewz = ceilingz.wrapping_sub(4 * FRACUNIT); }
    }

    fn move_player(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let cmd = self.players[p].cmd;
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        if cmd.forwardmove != 0 && self.onground {
            let a = self.mobjs[mo].angle;
            self.thrust(mo, a, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            let a = self.mobjs[mo].angle.wrapping_sub(ANG90);
            self.thrust(mo, a, cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let mo = self.players[p].mo.unwrap();
        {
            let pl = &mut self.players[p];
            if pl.viewheight > 6 * FRACUNIT { pl.viewheight -= FRACUNIT; }
            if pl.viewheight < 6 * FRACUNIT { pl.viewheight = 6 * FRACUNIT; }
            pl.deltaviewheight = 0;
        }
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(p);
        let att = self.players[p].attacker;
        if let Some(a) = att.filter(|&a| a != mo) {
            let (mx, my) = (self.mobjs[mo].x, self.mobjs[mo].y);
            let (ax, ay) = (self.mobjs[a].x, self.mobjs[a].y);
            let angle = point_to_angle2(mx, my, ax, ay);
            let delta = angle.wrapping_sub(self.mobjs[mo].angle);
            const ANG5: u32 = ANG90 / 18;
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                self.mobjs[mo].angle = angle;
                if self.players[p].damagecount != 0 { self.players[p].damagecount -= 1; }
            } else if delta < ANG180 {
                self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(ANG5);
            } else {
                self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_sub(ANG5);
            }
        } else if self.players[p].damagecount != 0 {
            self.players[p].damagecount -= 1;
        }
        if self.players[p].cmd.buttons & BT_USE != 0 {
            self.players[p].playerstate = PlayerState::Reborn;
        }
    }

    /// P_PlayerThink
    pub fn player_think(&mut self, p: usize) {
        let Some(mo) = self.players[p].mo else { return; };
        if self.players[p].cheats & CF_NOCLIP != 0 { self.mobjs[mo].flags |= MF_NOCLIP; } else { self.mobjs[mo].flags &= !MF_NOCLIP; }
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.death_think(p);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        let sec = self.mo_sector(mo);
        if self.level.sectors[sec].special != 0 { self.player_in_special_sector(p); }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 { self.players[p].cmd.buttons = 0; }
        let cmd = self.players[p].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
            let pl = &self.players[p];
            if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.gamemode == GameMode::Commercial && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw] && nw != pl.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != GameMode::Shareware {
                    self.players[p].pendingweapon = nw;
                }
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
        if pl.powers[PW_STRENGTH] != 0 { pl.powers[PW_STRENGTH] += 1; }
        if pl.powers[PW_INVULNERABILITY] != 0 { pl.powers[PW_INVULNERABILITY] -= 1; }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 {
                if let Some(m) = pl.mo { self.mobjs[m].flags &= !MF_SHADOW; }
            }
        }
        if pl.powers[PW_INFRARED] != 0 { pl.powers[PW_INFRARED] -= 1; }
        if pl.powers[PW_IRONFEET] != 0 { pl.powers[PW_IRONFEET] -= 1; }
        if pl.damagecount != 0 { pl.damagecount -= 1; }
        if pl.bonuscount != 0 { pl.bonuscount -= 1; }
        let inv = pl.powers[PW_INVULNERABILITY];
        let ir = pl.powers[PW_INFRARED];
        pl.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 { 32 } else { 0 }
        } else if ir != 0 {
            if ir > 4 * 32 || ir & 8 != 0 { 1 } else { 0 }
        } else { 0 };
    }
}
