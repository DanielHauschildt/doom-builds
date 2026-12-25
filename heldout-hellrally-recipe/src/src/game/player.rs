//! Chapter 04 §9: a player's tic, with the racer tic of kart §3.3 in place of walking.
use super::*;


impl Game {
    /// Chapter 04 §7.4
    pub fn player_reborn(&mut self, p: usize) {
        let frags = self.players[p].frags;
        let (k, i, s) = (self.players[p].killcount, self.players[p].itemcount, self.players[p].secretcount);
        let mut pl = Player::default();
        pl.frags = frags;
        pl.killcount = k;
        pl.itemcount = i;
        pl.secretcount = s;
        pl.usedown = true;
        pl.attackdown = true;
        pl.playerstate = PlayerState::Live;
        pl.health = self.flow.start_health;
        pl.readyweapon = 1;
        pl.pendingweapon = 1;
        pl.weaponowned[0] = true;
        pl.weaponowned[1] = true;
        pl.ammo[0] = self.flow.start_bullets;
        pl.maxammo = [200, 50, 300, 50];
        self.players[p] = pl;
    }

    fn calc_height(&mut self, p: usize) {
        let mo = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        let (momx, momy, z, ceil) = {
            let m = &self.mobjs[mo as usize];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        if bob > 16 * FRACUNIT {
            bob = 16 * FRACUNIT;
        }
        self.players[p].bob = bob;
        if !self.flow.onground {
            self.players[p].viewz = z.wrapping_add(self.players[p].viewheight);
            return;
        }
        let pl = &mut self.players[p];
        pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
        if pl.viewheight > mobj::VIEWHEIGHT {
            pl.viewheight = mobj::VIEWHEIGHT;
            pl.deltaviewheight = 0;
        }
        if pl.viewheight < mobj::VIEWHEIGHT / 2 {
            pl.viewheight = mobj::VIEWHEIGHT / 2;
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
        let angle = ((8192 / 20) * self.leveltime as i64 as i32) as u32 as usize & 8191;
        let b = fixed_mul(bob / 2, finesine(angle));
        let mut vz = z.wrapping_add(pl.viewheight).wrapping_add(b);
        if vz > ceil - 4 * FRACUNIT {
            vz = ceil - 4 * FRACUNIT;
        }
        pl.viewz = vz;
    }

    /// Chapter 04 §9.2 with kart §3.3
    pub fn player_think(&mut self, p: usize) {
        let mo = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo as usize].flags |= mf::NO_CLIPPING;
        } else {
            self.mobjs[mo as usize].flags &= !mf::NO_CLIPPING;
        }
        if self.mobjs[mo as usize].flags & mf::JUST_ATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo as usize].flags &= !mf::JUST_ATTACKED;
        }
        let r = self.mobjs[mo as usize].racer;
        // step 4 replaced by the racer's tic
        if let Some(r) = r {
            let cmd = if self.kart.racers[r].finished { self.finished_player_cmd(r) } else { self.players[p].cmd };
            self.racer_tic(r, cmd);
        }
        {
            let m = &self.mobjs[mo as usize];
            self.flow.onground = m.z <= m.floorz;
        }
        self.calc_height(p);
        let sec = self.level.subsectors[self.mobjs[mo as usize].subsector].sector;
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(p);
        }
        let finished = r.map(|r| self.kart.racers[r].finished).unwrap_or(false);
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        // use
        if self.players[p].cmd.buttons & BT_USE != 0 && !finished {
            if !self.players[p].usedown {
                self.use_lines(p);
                self.players[p].usedown = true;
            }
        } else {
            self.players[p].usedown = false;
        }
        // powers and flashes
        let pl = &mut self.players[p];
        if pl.powers[PW_STRENGTH] != 0 {
            pl.powers[PW_STRENGTH] += 1;
        }
        for k in [PW_INVULNERABILITY, PW_INVISIBILITY, PW_INFRARED, PW_IRONFEET] {
            if pl.powers[k] != 0 {
                pl.powers[k] -= 1;
                if k == PW_INVISIBILITY && pl.powers[k] == 0 {
                    self.mobjs[mo as usize].flags &= !mf::SHADOWED;
                }
            }
        }
        if pl.damagecount != 0 {
            pl.damagecount -= 1;
        }
        if pl.bonuscount != 0 {
            pl.bonuscount -= 1;
        }
        let showing = |t: i32| t > 128 || t & 8 != 0;
        pl.fixedcolormap = if pl.powers[PW_INVULNERABILITY] != 0 {
            if showing(pl.powers[PW_INVULNERABILITY]) { 32 } else { 0 }
        } else if pl.powers[PW_INFRARED] != 0 {
            if showing(pl.powers[PW_INFRARED]) { 1 } else { 0 }
        } else {
            0
        };
    }
}
