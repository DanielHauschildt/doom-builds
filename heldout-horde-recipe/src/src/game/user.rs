//! The player's tic (chapter 04 §9).
use super::fixed::*;
use super::info::mf;
use super::*;

const VIEWHEIGHT: Fixed = 41 * FRACUNIT;

impl Game {
    fn thrust(&mut self, pn: usize, angle: Angle, mv: Fixed) {
        let mo = self.players[pn].mo.unwrap();
        let a = fine(angle);
        let m = &mut self.lvl.mobjs[mo];
        m.momx = m.momx.wrapping_add(fmul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fmul(mv, finesine(a)));
    }

    pub fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceil) = {
            let m = &self.lvl.mobjs[mo];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fmul(momx, momx).wrapping_add(fmul(momy, momy)) >> 2;
        if bob > 16 * FRACUNIT {
            bob = 16 * FRACUNIT;
        }
        self.players[pn].bob = bob;
        let p = &mut self.players[pn];
        if p.cheats & CF_NOMOMENTUM != 0 || !self.tm.onground {
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = (409i32.wrapping_mul(self.leveltime) as usize) & FINEMASK;
        let b = fmul(bob / 2, finesine(angle));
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
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(b);
        if p.viewz > ceil - 4 * FRACUNIT {
            p.viewz = ceil - 4 * FRACUNIT;
        }
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap();
        let ang = self.lvl.mobjs[mo].angle.wrapping_add((cmd.angleturn as i32 as u32) << 16);
        self.lvl.mobjs[mo].angle = ang;
        let m = &self.lvl.mobjs[mo];
        self.tm.onground = m.z <= m.floorz;
        if cmd.forwardmove != 0 && self.tm.onground {
            self.thrust(pn, ang, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.tm.onground {
            self.thrust(pn, ang.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.lvl.mobjs[mo].state == 149 {
            self.set_mobj_state(mo, 150);
        }
    }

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
        let m = &self.lvl.mobjs[mo];
        self.tm.onground = m.z <= m.floorz;
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        match attacker {
            Some(a) if a != mo => {
                let (ax, ay) = (self.lvl.mobjs[a].x, self.lvl.mobjs[a].y);
                let m = &self.lvl.mobjs[mo];
                let angle = point_to_angle2(m.x, m.y, ax, ay);
                let delta = angle.wrapping_sub(m.angle);
                const SMALL: u32 = 0x038E38E3;
                if delta < SMALL || delta > SMALL.wrapping_neg() {
                    self.lvl.mobjs[mo].angle = angle;
                    if self.players[pn].damagecount != 0 {
                        self.players[pn].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.lvl.mobjs[mo].angle = self.lvl.mobjs[mo].angle.wrapping_add(SMALL);
                } else {
                    self.lvl.mobjs[mo].angle = self.lvl.mobjs[mo].angle.wrapping_sub(SMALL);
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

    pub fn player_think(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.lvl.mobjs[mo].flags |= mf::NOCLIP;
        } else {
            self.lvl.mobjs[mo].flags &= !mf::NOCLIP;
        }
        if self.lvl.mobjs[mo].flags & mf::JUSTATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.lvl.mobjs[mo].flags &= !mf::JUSTATTACKED;
        }
        if self.players[pn].playerstate == PlayerState::Dead {
            self.death_think(pn);
            return;
        }
        if self.lvl.mobjs[mo].reactiontime != 0 {
            self.lvl.mobjs[mo].reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        let sec = self.lvl.subsectors[self.lvl.mobjs[mo].subsector].sector;
        if self.lvl.sectors[sec].special != 0 {
            self.player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let cmd = self.players[pn].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            let p = &self.players[pn];
            if nw == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.is_doom2() && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[nw as usize] && nw != p.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.edition != Edition::Shareware {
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
                self.lvl.mobjs[mo].flags &= !mf::SHADOW;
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
        let showing = |t: i32| t > 4 * 32 || t & 8 != 0;
        if p.powers[PW_INVULNERABILITY] != 0 {
            p.fixedcolormap = if showing(p.powers[PW_INVULNERABILITY]) { 32 } else { 0 };
        } else if p.powers[PW_INFRARED] != 0 {
            p.fixedcolormap = if showing(p.powers[PW_INFRARED]) { 1 } else { 0 };
        } else {
            p.fixedcolormap = 0;
        }
    }
}
