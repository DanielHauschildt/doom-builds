//! The player's think (p_user). Movement follows VARIANT §2: absolute north/east and facing.

use super::*;

pub const MAXBOB: Fixed = 0x100000;
const ANG5: Angle = ANG90 / 18;

impl Game {
    /// P_Thrust
    pub fn thrust(&mut self, p: usize, angle: Angle, mv: Fixed) {
        let Some(mo) = self.players[p].mo else { return };
        let an = fine(angle);
        let m = self.mo_mut(mo);
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(an)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(an)));
    }

    /// P_CalcHeight
    pub fn calc_height(&mut self, p: usize) {
        let Some(mo) = self.players[p].mo else { return };
        let m = self.mo(mo).clone();
        let onground = self.onground;
        let leveltime = self.leveltime;
        let pl = &mut self.players[p];
        pl.bob = fixed_mul(m.momx, m.momx).wrapping_add(fixed_mul(m.momy, m.momy));
        pl.bob >>= 2;
        if pl.bob > MAXBOB {
            pl.bob = MAXBOB;
        }
        if pl.cheats & CF_NOMOMENTUM != 0 || !onground {
            pl.viewz = m.z + VIEWHEIGHT;
            if pl.viewz > m.ceilingz - 4 * FRACUNIT {
                pl.viewz = m.ceilingz - 4 * FRACUNIT;
            }
            pl.viewz = m.z + pl.viewheight;
            return;
        }
        let angle = ((FINEANGLES / 20) as i32 * leveltime) as usize & FINEMASK;
        let bob = fixed_mul(pl.bob / 2, finesine(angle));
        if pl.playerstate == PlayerState::Live {
            pl.viewheight += pl.deltaviewheight;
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
        pl.viewz = m.z + pl.viewheight + bob;
        if pl.viewz > m.ceilingz - 4 * FRACUNIT {
            pl.viewz = m.ceilingz - 4 * FRACUNIT;
        }
    }

    /// P_MovePlayer, steps 1 to 4 of VARIANT §2.
    fn move_player(&mut self, p: usize, pull: bool) {
        let Some(mo) = self.players[p].mo else { return };
        let cmd = self.players[p].cmd;
        if !pull {
            self.mo_mut(mo).angle = (cmd.facing as u32) << 16;
        }
        self.onground = self.mo(mo).z <= self.mo(mo).floorz;
        if self.onground {
            if pull {
                let a = self.mo(mo).angle;
                self.thrust(p, a, 100 * 2048);
            } else {
                let m = self.mo_mut(mo);
                m.momx = m.momx.wrapping_add(cmd.east as i32 * 2048);
                m.momy = m.momy.wrapping_add(cmd.north as i32 * 2048);
            }
        }
        if (cmd.north != 0 || cmd.east != 0) && self.mo(mo).state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    /// P_DeathThink
    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let Some(mo) = self.players[p].mo else { return };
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
        self.onground = self.mo(mo).z <= self.mo(mo).floorz;
        self.calc_height(p);
        let attacker = self.players[p].attacker;
        match attacker {
            Some(a) if a != mo => {
                let (m, at) = (self.mo(mo).clone(), self.mo(a).clone());
                let angle = point_to_angle2(m.x, m.y, at.x, at.y);
                let delta = angle.wrapping_sub(m.angle);
                if delta < ANG5 || delta > 0u32.wrapping_sub(ANG5) {
                    self.mo_mut(mo).angle = angle;
                    if self.players[p].damagecount != 0 {
                        self.players[p].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.mo_mut(mo).angle = m.angle.wrapping_add(ANG5);
                } else {
                    self.mo_mut(mo).angle = m.angle.wrapping_sub(ANG5);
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

    /// P_PlayerThink
    pub fn player_think(&mut self, p: usize) {
        let Some(mo) = self.players[p].mo else { return };
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mo_mut(mo).flags |= MF_NOCLIP;
        } else {
            self.mo_mut(mo).flags &= !MF_NOCLIP;
        }
        // the chainsaw's pull
        let mut pull = false;
        if self.mo(mo).flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.north = 0;
            c.east = 0;
            pull = true;
            self.mo_mut(mo).flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.death_think(p);
            return;
        }
        if self.mo(mo).reactiontime != 0 {
            self.mo_mut(mo).reactiontime -= 1;
        } else {
            self.move_player(p, pull);
        }
        self.calc_height(p);
        let sec = self.sector_of(mo);
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        let Some(mo) = self.players[p].mo else { return };
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        let buttons = self.players[p].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let mut newweapon = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
            let pl = &self.players[p];
            if newweapon == WP_FIST && pl.weaponowned[WP_CHAINSAW] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                newweapon = WP_CHAINSAW;
            }
            if self.is_commercial() && newweapon == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN] && pl.readyweapon != WP_SUPERSHOTGUN {
                newweapon = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[newweapon] && newweapon != pl.readyweapon {
                if (newweapon != WP_PLASMA && newweapon != WP_BFG) || self.gamemode != GameMode::Shareware {
                    self.players[p].pendingweapon = newweapon;
                }
            }
        }
        if buttons & BT_USE != 0 {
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
                self.mobjs[mo as usize].flags &= !MF_SHADOW;
            }
        }
        let pl = &mut self.players[p];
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
