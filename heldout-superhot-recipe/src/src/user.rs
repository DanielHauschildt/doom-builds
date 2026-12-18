// The player's tic (spec chapter 04 §9).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::mobj::VIEWHEIGHT;

pub const MAXBOB: Fixed = 0x100000;
const ANG5: u32 = ANG90 / 18;

impl Game {
    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let m = &mut self.mobjs[mo as usize];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    pub fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap() as usize;
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let leveltime = self.leveltime;
        let onground = self.onground;
        let pl = &mut self.players[p];
        pl.bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy));
        pl.bob >>= 2;
        if pl.bob > MAXBOB {
            pl.bob = MAXBOB;
        }
        if pl.cheats & CF_NOMOMENTUM != 0 || !onground {
            pl.viewz = z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(leveltime) as usize) & FINEMASK;
        let bob = fixed_mul(pl.bob / 2, finesine(angle));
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
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bob);
        if pl.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
            pl.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
        }
    }

    fn move_player(&mut self, p: usize) {
        let cmd = self.players[p].cmd;
        let mo = self.players[p].mo.unwrap();
        {
            let m = &mut self.mobjs[mo as usize];
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
            self.onground = m.z <= m.floorz;
        }
        let angle = self.mobjs[mo as usize].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(mo, angle, (cmd.forwardmove as i32) * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(mo, angle.wrapping_sub(ANG90), (cmd.sidemove as i32) * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo as usize].state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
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
        let mo = self.players[p].mo.unwrap();
        self.onground = self.mobjs[mo as usize].z <= self.mobjs[mo as usize].floorz;
        self.calc_height(p);
        match self.players[p].attacker {
            Some(att) if att != mo => {
                let (ax, ay) = (self.mobjs[att as usize].x, self.mobjs[att as usize].y);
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
        let mo = self.players[p].mo.unwrap();
        let mi = mo as usize;
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mobjs[mi].flags |= MF_NOCLIP;
        } else {
            self.mobjs[mi].flags &= !MF_NOCLIP;
        }
        if self.mobjs[mi].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = (0xc800 / 512) as i8;
            c.sidemove = 0;
            self.mobjs[mi].flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.death_think(p);
            return;
        }
        if self.mobjs[mi].reactiontime != 0 {
            self.mobjs[mi].reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        let sec = self.level.subsectors[self.mobjs[mi].subsector].sector;
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        let cmd = self.players[p].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let pl = &self.players[p];
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW as usize] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.gamemode == GameMode::Commercial && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw as usize] && nw != pl.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != GameMode::Shareware) {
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
                self.mobjs[mi].flags &= !MF_SHADOW;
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
}
