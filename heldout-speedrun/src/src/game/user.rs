//! The player's tic (chapter 04 §9).
use super::*;
use crate::game::fixed::*;
use crate::game::tables::*;
use crate::game::mobj::{S_PLAY, S_PLAY_RUN1};

const MAXBOB: Fixed = 16 * FRACUNIT;
const ANG5: Angle = 0x038E38E3;

impl Game {
    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let a = fine(angle);
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    /// P_CalcHeight
    fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        if bob > MAXBOB {
            bob = MAXBOB;
        }
        self.players[pn].bob = bob;
        let onground = self.ms.onground;
        let p = &mut self.players[pn];
        if (p.cheats & CF_NOMOMENTUM) != 0 || !onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = (409i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bob = fixed_mul(p.bob / 2, finesine(angle));
        if p.playerstate == PlayerState::Live {
            p.viewheight = p.viewheight.wrapping_add(p.deltaviewheight);
            if p.viewheight > VIEWHEIGHT {
                p.viewheight = VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < VIEWHEIGHT / 2 {
                p.viewheight = VIEWHEIGHT / 2;
                if p.deltaviewheight <= 0 {
                    p.deltaviewheight = 1;
                }
            }
            if p.deltaviewheight != 0 {
                p.deltaviewheight += FRACUNIT / 4;
                if p.deltaviewheight == 0 {
                    p.deltaviewheight = 1;
                }
            }
        }
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bob);
        if p.viewz > ceilingz - 4 * FRACUNIT {
            p.viewz = ceilingz - 4 * FRACUNIT;
        }
    }

    /// P_MovePlayer
    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        {
            let m = &mut self.mobjs[mo];
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        }
        self.ms.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        if cmd.forwardmove != 0 && self.ms.onground {
            let a = self.mobjs[mo].angle;
            self.thrust(mo, a, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.ms.onground {
            let a = self.mobjs[mo].angle.wrapping_sub(ANG90);
            self.thrust(mo, a, cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == S_PLAY as i32 {
            self.set_mobj_state(mo, S_PLAY_RUN1 as i32);
        }
    }

    /// P_DeathThink
    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
        let mo = self.players[pn].mo.unwrap();
        {
            let p = &mut self.players[pn];
            if p.viewheight > 6 * FRACUNIT {
                p.viewheight -= FRACUNIT;
            }
            if p.viewheight < 6 * FRACUNIT {
                p.viewheight = 6 * FRACUNIT;
            }
            p.deltaviewheight = 0;
        }
        self.ms.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(pn);
        match self.players[pn].attacker {
            Some(att) if att != mo => {
                let (mx, my, ma) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].angle);
                let angle = point_to_angle2(mx, my, self.mobjs[att].x, self.mobjs[att].y);
                let delta = angle.wrapping_sub(ma);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mobjs[mo].angle = angle;
                    if self.players[pn].damagecount != 0 {
                        self.players[pn].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.mobjs[mo].angle = ma.wrapping_add(ANG5);
                } else {
                    self.mobjs[mo].angle = ma.wrapping_sub(ANG5);
                }
            }
            _ => {
                if self.players[pn].damagecount != 0 {
                    self.players[pn].damagecount -= 1;
                }
            }
        }
        if self.players[pn].cmd.buttons & BT_USE != 0 {
            self.players[pn].playerstate = PlayerState::Reborn;
        }
    }

    /// P_PlayerThink
    pub fn player_think(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo].flags |= MF_NO_CLIPPING;
        } else {
            self.mobjs[mo].flags &= !MF_NO_CLIPPING;
        }
        if self.mobjs[mo].flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo].flags &= !MF_JUST_ATTACKED;
        }
        if self.players[pn].playerstate == PlayerState::Dead {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mo].reactiontime != 0 {
            self.mobjs[mo].reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        let sec = self.lvl.subsectors[self.mobjs[mo].subsector].sector;
        if self.lvl.sectors[sec].special != 0 {
            self.player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let cmd = self.players[pn].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let p = &self.players[pn];
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST
                && p.weaponowned[WP_CHAINSAW as usize]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                nw = WP_CHAINSAW;
            }
            if self.mode == GameMode::Commercial
                && nw == WP_SHOTGUN
                && p.weaponowned[WP_SUPERSHOTGUN as usize]
                && p.readyweapon != WP_SUPERSHOTGUN
            {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw as usize] && nw != p.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.mode != GameMode::Shareware {
                    self.players[pn].pendingweapon = nw;
                }
            }
        }
        if cmd.buttons & BT_USE != 0 {
            if !self.players[pn].usedown {
                self.use_lines(pn);
                self.players[pn].usedown = true;
            }
        } else {
            self.players[pn].usedown = false;
        }
        self.move_psprites(pn);
        let p = &mut self.players[pn];
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1;
        }
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.powers[PW_INVULNERABILITY] -= 1;
        }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                self.mobjs[mo].flags &= !MF_SHADOWED;
            }
        }
        if p.powers[PW_INFRARED] != 0 {
            p.powers[PW_INFRARED] -= 1;
        }
        if p.powers[PW_IRONFEET] != 0 {
            p.powers[PW_IRONFEET] -= 1;
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        let showing = |t: i32| t > 4 * 32 || (t & 8) != 0;
        p.fixedcolormap = if p.powers[PW_INVULNERABILITY] != 0 {
            if showing(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if p.powers[PW_INFRARED] != 0 {
            if showing(p.powers[PW_INFRARED]) { 1 } else { 0 }
        } else {
            0
        };
    }
}
