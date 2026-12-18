//! A player's tic (chapter 04 §9).

use super::fixed::*;
use super::mobj::*;
use super::pspr::*;
use super::*;

pub const MAXBOB: Fixed = 0x100000;
const ANG5: Angle = ANG90 / 18;

impl Game {
    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let a = fine(angle);
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    pub fn calc_height(&mut self, p: usize) {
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
            pl.viewz = z.wrapping_add(VIEWHEIGHT);
            if pl.viewz > ceilingz - 4 * FRACUNIT {
                pl.viewz = ceilingz - 4 * FRACUNIT;
            }
            pl.viewz = z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = ((FINEANGLES / 20) as i32).wrapping_mul(self.leveltime) as usize & FINEMASK;
        let b = fixed_mul(bob / 2, finesine(angle));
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
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(b);
        if pl.viewz > ceilingz - 4 * FRACUNIT {
            pl.viewz = ceilingz - 4 * FRACUNIT;
        }
    }

    fn move_player(&mut self, p: usize) {
        let cmd = self.players[p].cmd;
        let mo = self.players[p].mo.unwrap();
        self.mobjs[mo].angle = self.mobjs[mo].angle.wrapping_add((cmd.angleturn as i32 as u32) << 16);
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        let angle = self.mobjs[mo].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(mo, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(mo, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY + 1);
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
        let mo = pl.mo.unwrap();
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(p);
        let attacker = self.players[p].attacker;
        match attacker {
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
        if self.players[p].cmd.buttons & BT_USE != 0 {
            self.players[p].playerstate = PlayerState::Reborn;
        }
    }

    pub fn player_think(&mut self, p: usize) {
        let mo = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo].flags |= MF_NOCLIP;
        } else {
            self.mobjs[mo].flags &= !MF_NOCLIP;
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
        let sec = self.mo_sector(mo);
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        let cmd = self.players[p].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let mut newweapon = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            let pl = &self.players[p];
            if newweapon == WP_FIST && pl.weaponowned[WP_CHAINSAW as usize] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                newweapon = WP_CHAINSAW;
            }
            if self.gamemode == GameMode::Commercial && newweapon == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.readyweapon != WP_SUPERSHOTGUN {
                newweapon = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[newweapon as usize] && newweapon != pl.readyweapon {
                if (newweapon != WP_PLASMA && newweapon != WP_BFG) || self.gamemode != GameMode::Shareware {
                    self.players[p].pendingweapon = newweapon;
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
                self.mobjs[mo].flags &= !MF_SHADOW;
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
        if pl.powers[PW_INVULNERABILITY] != 0 {
            if pl.powers[PW_INVULNERABILITY] > 4 * 32 || pl.powers[PW_INVULNERABILITY] & 8 != 0 {
                pl.fixedcolormap = 32;
            } else {
                pl.fixedcolormap = 0;
            }
        } else if pl.powers[PW_INFRARED] != 0 {
            if pl.powers[PW_INFRARED] > 4 * 32 || pl.powers[PW_INFRARED] & 8 != 0 {
                pl.fixedcolormap = 1;
            } else {
                pl.fixedcolormap = 0;
            }
        } else {
            pl.fixedcolormap = 0;
        }
    }
}
