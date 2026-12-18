//! The player's tic (chapter 04 §9).
use super::*;
use crate::tables::*;

const MAXBOB: Fixed = 0x100000;
const ANG5: u32 = ANG90 / 18;

impl Game {
    fn thrust(&mut self, mo: usize, angle: Angle, mv: Fixed) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        bob >>= 2;
        if bob > MAXBOB {
            bob = MAXBOB;
        }
        self.players[p].bob = bob;
        let pl = &mut self.players[p];
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            pl.viewz = z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = (409i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bobv = fixed_mul(pl.bob / 2, finesine(angle));
        if pl.playerstate == PlayerState::Live {
            pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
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
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bobv);
        if pl.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
            pl.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
        }
    }

    fn move_player(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let cmd = self.players[p].cmd;
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add((cmd.angleturn as i32 as u32) << 16);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        let angle = self.mobjs[mo].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(mo, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(mo, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAYER {
            self.set_mobj_state(mo, S_PLAYERCHASE1);
        }
    }

    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let mo = self.players[p].mo.unwrap();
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
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(p);
        match self.players[p].attacker {
            Some(a) if a != mo => {
                let angle = point_to_angle2(self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[a].x, self.mobjs[a].y);
                let delta = angle.wrapping_sub(self.mobjs[mo].angle);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mobjs[mo].angle = angle;
                    if self.players[p].damagecount != 0 {
                        self.players[p].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(ANG5);
                } else {
                    self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_sub(ANG5);
                }
            }
            _ => {
                if self.players[p].damagecount != 0 {
                    self.players[p].damagecount -= 1;
                }
            }
        }
        // variant §3.3: a dead ghost never waits to be reborn
        if self.players[p].cmd.buttons & BT_USE != 0 && !self.is_ghost(p) {
            self.players[p].playerstate = PlayerState::Reborn;
        }
    }

    pub fn player_think(&mut self, p: usize) {
        self.timeloop_player_cmd(p);
        let Some(mo) = self.players[p].mo else { return };
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo].flags |= MF_NOCLIPPING;
        } else {
            self.mobjs[mo].flags &= !MF_NOCLIPPING;
        }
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
        let sec = self.lev.subsectors[self.mobjs[mo].subsector].sector;
        if self.lev.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        let cmd = self.players[p].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            let pl = &self.players[p];
            if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW as usize] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.mode == Mode::Commercial && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw as usize] && nw != pl.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.mode != Mode::Shareware {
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
        if pl.powers[PW_STRENGTH] != 0 {
            pl.powers[PW_STRENGTH] += 1;
        }
        if pl.powers[PW_INVULNERABILITY] != 0 {
            pl.powers[PW_INVULNERABILITY] -= 1;
        }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 {
                self.mobjs[mo].flags &= !MF_SHADOWED;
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
            if inv > 4 * 32 || inv & 8 != 0 { 32 } else { 0 }
        } else if ir != 0 {
            if ir > 4 * 32 || ir & 8 != 0 { 1 } else { 0 }
        } else {
            0
        };
    }
}
