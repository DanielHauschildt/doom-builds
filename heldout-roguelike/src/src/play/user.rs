//! Player think (chapter 04 §9) and the tic runner (§1).
use crate::level::MobjId;
use super::world::*;
use crate::fixed::*;
use crate::info::{S_PLAY, S_PLAY_RUN1};

const ANG5: u32 = 0x038E38E3;

impl World {
    pub fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let m = self.mom(mo);
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    pub fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = self.mo(mo);
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        if bob > 16 * FRACUNIT {
            bob = 16 * FRACUNIT;
        }
        self.players[p].bob = bob;
        if self.players[p].cheats & CF_NOMOMENTUM != 0 || !self.onground {
            self.players[p].viewz = z.wrapping_add(self.players[p].viewheight);
            return;
        }
        let angle = (409u32.wrapping_mul(self.leveltime as u32) & 8191) as usize;
        let bobo = fixed_mul(self.players[p].bob / 2, finesine(angle));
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
                pl.deltaviewheight += FRACUNIT / 4;
                if pl.deltaviewheight == 0 {
                    pl.deltaviewheight = 1;
                }
            }
        }
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bobo);
        if pl.viewz > ceilingz - 4 * FRACUNIT {
            pl.viewz = ceilingz - 4 * FRACUNIT;
        }
    }

    fn move_player(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let cmd = self.players[p].cmd;
        let a = self.mo(mo).angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.mom(mo).angle = a;
        self.onground = self.mo(mo).z <= self.mo(mo).floorz;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(mo, a, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(mo, a.wrapping_sub(ANG90), cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mo(mo).state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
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
        self.onground = self.mo(mo).z <= self.mo(mo).floorz;
        self.calc_height(p);
        let att = self.players[p].attacker;
        match att {
            Some(a) if a != mo => {
                let (ax, ay) = (self.mo(a).x, self.mo(a).y);
                let angle = point_to_angle2(self.mo(mo).x, self.mo(mo).y, ax, ay);
                let delta = angle.wrapping_sub(self.mo(mo).angle);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mom(mo).angle = angle;
                    if self.players[p].damagecount != 0 {
                        self.players[p].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.mom(mo).angle = self.mo(mo).angle.wrapping_add(ANG5);
                } else {
                    self.mom(mo).angle = self.mo(mo).angle.wrapping_sub(ANG5);
                }
            }
            _ => {
                if self.players[p].damagecount != 0 {
                    self.players[p].damagecount -= 1;
                }
            }
        }
        if self.players[p].cmd.buttons & BT_USE != 0 {
            if self.roguelike && self.deathmatch == 0 {
                if !self.netgame {
                    self.run_end_request = true;
                }
                // cooperative: use does nothing
            } else {
                self.players[p].playerstate = PST_REBORN;
            }
        }
    }

    pub fn player_think(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mom(mo).flags |= MF_NOCLIP;
        } else {
            self.mom(mo).flags &= !MF_NOCLIP;
        }
        if self.mo(mo).flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mom(mo).flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].playerstate == PST_DEAD {
            self.death_think(p);
            return;
        }
        if self.mo(mo).reactiontime != 0 {
            self.mom(mo).reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        let sec = self.mobj_sector(mo);
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        let buttons = self.players[p].cmd.buttons;
        if buttons & BT_CHANGE != 0 {
            let pl = &self.players[p];
            let mut nw = ((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW as usize] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.commercial && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw as usize] && nw != pl.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != crate::info::GameMode::Shareware {
                    self.players[p].pendingweapon = nw;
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
        let mut unshadow = false;
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 {
                unshadow = true;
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
        let showing = |t: i32| t > 4 * 32 || t & 8 != 0;
        pl.fixedcolormap = if pl.powers[PW_INVULNERABILITY] != 0 {
            if showing(pl.powers[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if pl.powers[PW_INFRARED] != 0 {
            if showing(pl.powers[PW_INFRARED]) { 1 } else { 0 }
        } else {
            0
        };
        if unshadow {
            self.mom(mo).flags &= !MF_SHADOW;
        }
    }

    /// One tic of a level (§1.1 steps 1-5).
    pub fn ticker(&mut self) {
        for p in 0..MAXPLAYERS {
            if self.playeringame[p] && self.players[p].mo.is_some() {
                self.player_think(p);
            }
        }
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => {
                    if !self.mobjs[id as usize].removed {
                        self.mobj_thinker(id);
                    }
                }
                Thinker::Mover(id) => {
                    if !self.movers[id as usize].removed {
                        match self.movers[id as usize].kind {
                            MoverKind::Door(_) => self.t_vertical_door(id),
                            MoverKind::Floor(_) => self.t_move_floor(id),
                            MoverKind::Ceiling(_) => self.t_move_ceiling(id),
                            MoverKind::Plat(_) => self.t_plat_raise(id),
                            _ => self.t_light(id),
                        }
                    }
                }
            }
            i += 1;
        }
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
        self.compact_thinkers();
    }
}
