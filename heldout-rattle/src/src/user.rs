// The player's tic (chapter 04 §9).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::mobj::*;
use crate::tables::*;

pub const MAXBOB: i32 = 0x100000;
pub const ANG5: u32 = ANG90 / 18;

impl Game {
    fn thrust(&mut self, p: usize, angle: u32, mv: i32) {
        let mo = self.players[p].mo as usize;
        let fa = fine_of(angle);
        self.mobjs[mo].momx = self.mobjs[mo].momx.wrapping_add(fixed_mul(mv, finecosine(fa)));
        self.mobjs[mo].momy = self.mobjs[mo].momy.wrapping_add(fixed_mul(mv, finesine(fa)));
    }

    fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo as usize;
        let (momx, momy) = (self.mobjs[mo].momx, self.mobjs[mo].momy);
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        bob >>= 2;
        if bob > MAXBOB {
            bob = MAXBOB;
        }
        self.players[p].bob = bob;
        let z = self.mobjs[mo].z;
        let ceil = self.mobjs[mo].ceilingz;
        if self.players[p].cheats & CF_NOMOMENTUM != 0 || !self.onground {
            self.players[p].viewz = z.wrapping_add(self.players[p].viewheight);
            return;
        }
        let angle = (self.leveltime.wrapping_mul(409) as usize) & FINEMASK;
        let b = fixed_mul(self.players[p].bob / 2, finesine(angle));
        let pl = &mut self.players[p];
        if pl.playerstate == PST_LIVE {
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
                pl.deltaviewheight = pl.deltaviewheight.wrapping_add(FRACUNIT / 4);
                if pl.deltaviewheight == 0 {
                    pl.deltaviewheight = 1;
                }
            }
        }
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(b);
        if pl.viewz > ceil.wrapping_sub(4 * FRACUNIT) {
            pl.viewz = ceil.wrapping_sub(4 * FRACUNIT);
        }
    }

    fn move_player(&mut self, p: usize) {
        let cmd = self.players[p].cmd;
        let mo = self.players[p].mo as usize;
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        let ang = self.mobjs[mo].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(p, ang, (cmd.forwardmove as i32) * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(p, ang.wrapping_sub(ANG90), (cmd.sidemove as i32) * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAYER {
            self.set_mobj_state(mo as i32, S_PLAYER_CHASE_1);
        }
    }

    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let pl = &mut self.players[p];
        if pl.viewheight > 6 * FRACUNIT {
            pl.viewheight -= FRACUNIT;
        }
        if pl.viewheight < 6 * FRACUNIT {
            pl.viewheight = 6 * FRACUNIT;
        }
        pl.deltaviewheight = 0;
        let mo = self.players[p].mo as usize;
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(p);
        let att = self.players[p].attacker;
        if att >= 0 && att != mo as i32 {
            let a = self.mobjs[att as usize];
            let m = self.mobjs[mo];
            let angle = point_to_angle2(m.x, m.y, a.x, a.y);
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                self.mobjs[mo].angle = angle;
                if self.players[p].damagecount != 0 {
                    self.players[p].damagecount -= 1;
                }
            } else if delta < ANG180 {
                self.mobjs[mo].angle = m.angle.wrapping_add(ANG5);
            } else {
                self.mobjs[mo].angle = m.angle.wrapping_sub(ANG5);
            }
        } else if self.players[p].damagecount != 0 {
            self.players[p].damagecount -= 1;
        }
        if self.players[p].cmd.buttons & BT_USE != 0 {
            self.players[p].playerstate = PST_REBORN;
        }
    }

    pub fn player_think(&mut self, p: usize) {
        let mo = self.players[p].mo as usize;
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo].flags |= MF_NO_CLIPPING;
        } else {
            self.mobjs[mo].flags &= !MF_NO_CLIPPING;
        }
        if self.mobjs[mo].flags & MF_JUST_ATTACKED != 0 {
            self.players[p].cmd.angleturn = 0;
            self.players[p].cmd.forwardmove = 100;
            self.players[p].cmd.sidemove = 0;
            self.mobjs[mo].flags &= !MF_JUST_ATTACKED;
        }
        if self.players[p].playerstate == PST_DEAD {
            self.death_think(p);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        let sec = self.mobjs[mo].sector as usize;
        if self.sectors[sec].special != 0 {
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
            if self.gamemode == COMMERCIAL && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw as usize] && nw != pl.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != SHAREWARE {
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
        let mo = self.players[p].mo as usize;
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
        let inf = pl.powers[PW_INFRARED];
        pl.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 { 32 } else { 0 }
        } else if inf != 0 {
            if inf > 4 * 32 || inf & 8 != 0 { 1 } else { 0 }
        } else {
            0
        };
    }
}
