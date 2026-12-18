// The player's tic (chapter 04 §9).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;

const MAXBOB: Fixed = 0x100000;
const ANG5: Angle = ANG90 / 18;

impl G {
    fn thrust(&mut self, pl: usize, angle: Angle, mv: Fixed) {
        let mo = self.players[pl].mo;
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let m = &mut self.mobjs[mo as usize];
        m.momx = m.momx.wrapping_add(fmul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fmul(mv, finesine(a)));
    }

    fn calc_height(&mut self, pl: usize) {
        let mo = self.players[pl].mo;
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo as usize];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let onground = self.onground;
        let lt = self.leveltime;
        let p = &mut self.players[pl];
        p.bob = fmul(momx, momx).wrapping_add(fmul(momy, momy));
        p.bob >>= 2;
        if p.bob > MAXBOB {
            p.bob = MAXBOB;
        }
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = (409i32.wrapping_mul(lt) & 8191) as usize;
        let bob = fmul(p.bob / 2, finesine(angle));
        if p.playerstate == PST_LIVE {
            p.viewheight = p.viewheight.wrapping_add(p.deltaviewheight);
            if p.viewheight > crate::mobj::VIEWHEIGHT {
                p.viewheight = crate::mobj::VIEWHEIGHT;
                p.deltaviewheight = 0;
            }
            if p.viewheight < crate::mobj::VIEWHEIGHT / 2 {
                p.viewheight = crate::mobj::VIEWHEIGHT / 2;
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
        if p.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
            p.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
        }
    }

    fn move_player(&mut self, pl: usize) {
        let cmd = self.players[pl].cmd;
        let mo = self.players[pl].mo;
        {
            let m = &mut self.mobjs[mo as usize];
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
            self.onground = m.z <= m.floorz;
        }
        let angle = self.mobjs[mo as usize].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(pl, angle, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(pl, angle.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo as usize].state == S_PLAYER {
            self.set_mobj_state(mo, S_PLAYER_CHASE_1);
        }
    }

    fn death_think(&mut self, pl: usize) {
        self.move_psprites(pl);
        {
            let p = &mut self.players[pl];
            if p.viewheight > 6 * FRACUNIT {
                p.viewheight -= FRACUNIT;
            }
            if p.viewheight < 6 * FRACUNIT {
                p.viewheight = 6 * FRACUNIT;
            }
            p.deltaviewheight = 0;
        }
        let mo = self.players[pl].mo;
        self.onground = self.mobjs[mo as usize].z <= self.mobjs[mo as usize].floorz;
        self.calc_height(pl);
        let att = self.players[pl].attacker;
        if att != NONE && att != mo {
            let (ax, ay) = (self.mobjs[att as usize].x, self.mobjs[att as usize].y);
            let m = &mut self.mobjs[mo as usize];
            let angle = point_to_angle2(m.x, m.y, ax, ay);
            let delta = angle.wrapping_sub(m.angle);
            if delta < ANG5 || delta > ANG5.wrapping_neg() {
                m.angle = angle;
                let p = &mut self.players[pl];
                if p.damagecount != 0 {
                    p.damagecount -= 1;
                }
            } else if delta < ANG180 {
                m.angle = m.angle.wrapping_add(ANG5);
            } else {
                m.angle = m.angle.wrapping_sub(ANG5);
            }
        } else if self.players[pl].damagecount != 0 {
            self.players[pl].damagecount -= 1;
        }
        if self.players[pl].cmd.buttons & BT_USE != 0 {
            self.players[pl].playerstate = PST_REBORN;
        }
    }

    pub fn player_think(&mut self, pl: usize) {
        let mo = self.players[pl].mo;
        if self.players[pl].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo as usize].flags |= MF_NO_CLIPPING;
        } else {
            self.mobjs[mo as usize].flags &= !MF_NO_CLIPPING;
        }
        if self.mobjs[mo as usize].flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[pl].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo as usize].flags &= !MF_JUST_ATTACKED;
        }
        if self.players[pl].playerstate == PST_DEAD {
            self.death_think(pl);
            return;
        }
        if self.mobjs[mo as usize].reactiontime != 0 {
            self.mobjs[mo as usize].reactiontime -= 1;
        } else {
            self.move_player(pl);
        }
        self.calc_height(pl);
        let sec = self.subsectors[self.mobjs[mo as usize].subsector as usize].sector;
        if self.sectors[sec as usize].special != 0 {
            self.player_in_special_sector(pl);
        }
        if self.players[pl].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pl].cmd.buttons = 0;
        }
        let cmd = self.players[pl].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let p = &mut self.players[pl];
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST
                && p.weaponowned[WP_CHAINSAW as usize]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                nw = WP_CHAINSAW;
            }
            if self.commercial && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw as usize] && nw != p.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != GameMode::Shareware {
                    p.pendingweapon = nw;
                }
            }
        }
        if cmd.buttons & BT_USE != 0 {
            if !self.players[pl].usedown {
                self.use_lines(pl);
                self.players[pl].usedown = true;
            }
        } else {
            self.players[pl].usedown = false;
        }
        self.move_psprites(pl);
        let p = &mut self.players[pl];
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1;
        }
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.powers[PW_INVULNERABILITY] -= 1;
        }
        if p.powers[PW_INVISIBILITY] != 0 {
            p.powers[PW_INVISIBILITY] -= 1;
            if p.powers[PW_INVISIBILITY] == 0 {
                self.mobjs[mo as usize].flags &= !MF_SHADOWED;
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
        let showing = |v: i32| v > 4 * 32 || (v & 8) != 0;
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.fixedcolormap = if showing(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 };
        } else if p.powers[PW_INFRARED] != 0 {
            p.fixedcolormap = if showing(p.powers[PW_INFRARED]) { 1 } else { 0 };
        } else {
            p.fixedcolormap = 0;
        }
    }
}
