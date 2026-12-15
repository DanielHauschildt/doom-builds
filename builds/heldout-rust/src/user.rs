// Player thinking (p_user.c)
use crate::defs::*;
use crate::game::*;
use crate::info::*;

pub const INVERSECOLORMAP: i32 = 32;

impl Game {
    pub fn thrust(&mut self, pn: usize, angle: Angle, mv: Fixed) {
        let a = fine(angle);
        let mo = self.players[pn].mo.unwrap();
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    pub fn player_think(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        if self.players[pn].cheats & CF_NOCLIP != 0 { self.mobjs[mo].flags |= MF_NOCLIP; }
        else { self.mobjs[mo].flags &= !MF_NOCLIP; }
        if self.mobjs[mo].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = (0xC800 / 512) as i8;
            c.sidemove = 0;
            self.mobjs[mo].flags &= !MF_JUSTATTACKED;
        }
        if self.players[pn].playerstate == PST_DEAD {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 { self.mobjs[mo].reactiontime -= 1; }
        else { self.move_player(pn); }
        self.calc_height(pn);
        let mo = self.players[pn].mo.unwrap();
        let sec = self.sector_of(mo);
        if self.sectors[sec].special != 0 { self.player_in_special_sector(pn); }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 { self.players[pn].cmd.buttons = 0; }
        let buttons = self.players[pn].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let p = &self.players[pn];
            let mut nw = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.gamemode == GameMode::Commercial && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw as usize] && nw != p.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != GameMode::Shareware {
                    self.players[pn].pendingweapon = nw;
                }
            }
        }
        if buttons & BT_USE != 0 {
            if !self.players[pn].usedown {
                self.use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            self.players[pn].usedown = false;
        }
        self.move_psprites(pn);
        let mo = self.players[pn].mo.unwrap();
        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 { p.powers[PW_STRENGTH] += 1; }
        if p.powers[PW_INVULNERABILITY] != 0 { p.powers[PW_INVULNERABILITY] -= 1; }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 { self.mobjs[mo].flags &= !MF_SHADOW; }
        }
        if p.powers[PW_INFRARED] != 0 { p.powers[PW_INFRARED] -= 1; }
        if p.powers[PW_IRONFEET] != 0 { p.powers[PW_IRONFEET] -= 1; }
        if p.damagecount != 0 { p.damagecount -= 1; }
        if p.bonuscount != 0 { p.bonuscount -= 1; }
        if p.powers[PW_INVULNERABILITY] != 0 {
            let v = p.powers[PW_INVULNERABILITY];
            p.fixedcolormap = if v > 4 * 32 || (v & 8) != 0 { INVERSECOLORMAP } else { 0 };
        } else if p.powers[PW_INFRARED] != 0 {
            let v = p.powers[PW_INFRARED];
            p.fixedcolormap = if v > 4 * 32 || (v & 8) != 0 { 1 } else { 0 };
        } else {
            p.fixedcolormap = 0;
        }
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        if cmd.forwardmove != 0 && self.onground {
            let a = self.mobjs[mo].angle;
            self.thrust(pn, a, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            let a = self.mobjs[mo].angle.wrapping_sub(ANG90);
            self.thrust(pn, a, cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    pub fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceilingz) = (self.mobjs[mo].momx, self.mobjs[mo].momy, self.mobjs[mo].z, self.mobjs[mo].ceilingz);
        let onground = self.onground;
        let leveltime = self.leveltime;
        let p = &mut self.players[pn];
        p.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        p.bob >>= 2;
        if p.bob > MAXBOB { p.bob = MAXBOB; }
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(leveltime) & FINEMASK as i32) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
        if p.playerstate == PST_LIVE {
            p.viewheight += p.deltaviewheight;
            if p.viewheight > VIEWHEIGHT { p.viewheight = VIEWHEIGHT; p.deltaviewheight = 0; }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 { p.deltaviewheight = 1; }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 { p.deltaviewheight = 1; }
            }
        }
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bob);
        if p.viewz > ceilingz - 4 * FRACUNIT { p.viewz = ceilingz - 4 * FRACUNIT; }
    }

    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        {
            let p = &mut self.players[pn];
            if p.viewheight > 6 * FRACUNIT { p.viewheight -= FRACUNIT; }
            if p.viewheight < 6 * FRACUNIT { p.viewheight = 6 * FRACUNIT; }
            p.deltaviewheight = 0;
        }
        let mo = self.players[pn].mo.unwrap();
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        match attacker {
            Some(a) if a != mo => {
                let angle = point_to_angle2(self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[a].x, self.mobjs[a].y);
                let delta = angle.wrapping_sub(self.mobjs[mo].angle);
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
            self.players[pn].playerstate = PST_REBORN;
        }
    }
}
