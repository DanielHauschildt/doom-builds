//! The player's tic (chapter 04 §9), with VARIANT §2 and §4.
use super::*;
use super::mobj::*;
use crate::data::tables::*;

const MAXBOB: Fixed = 0x100000;
const ANG5: u32 = ANG90 / 18;

impl Game {
    fn thrust(&mut self, mo: Id, angle: Angle, mv: Fixed) {
        let f = fine(angle);
        let m = self.mo_mut(mo);
        m.momx = m.momx.wrapping_add(fmul(mv, finecosine(f)));
        m.momy = m.momy.wrapping_add(fmul(mv, finesine(f)));
    }

    fn move_player(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let cmd = self.players[p].cmd;
        { let m = self.mo_mut(mo); m.angle = m.angle.wrapping_add((cmd.angleturn as i32 as u32) << 16); }
        self.g.onground = self.mo(mo).z <= self.mo(mo).floorz;
        if cmd.forwardmove != 0 && self.g.onground {
            let a = self.mo(mo).angle;
            self.thrust(mo, a, cmd.forwardmove as i32 * 2048);
        }
        if cmd.sidemove != 0 && self.g.onground {
            let a = self.mo(mo).angle.wrapping_sub(ANG90);
            self.thrust(mo, a, cmd.sidemove as i32 * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mo(mo).state == S_PLAY {
            self.set_mobj_state(mo, S_PLAY_RUN1);
        }
    }

    pub fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (mx, my, z, cz) = { let m = self.mo(mo); (m.momx, m.momy, m.z, m.ceilingz) };
        let pl = &mut self.players[p];
        pl.bob = fmul(mx, mx).wrapping_add(fmul(my, my));
        pl.bob >>= 2;
        if pl.bob > MAXBOB { pl.bob = MAXBOB; }
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.g.onground {
            pl.viewz = z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = ((409i32.wrapping_mul(self.leveltime)) & FINEMASK as i32) as usize;
        let bob = fmul(pl.bob / 2, finesine(angle));
        if pl.playerstate == PlayerState::Live {
            pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
            if pl.viewheight > VIEWHEIGHT { pl.viewheight = VIEWHEIGHT; pl.deltaviewheight = 0; }
            if pl.viewheight < VIEWHEIGHT / 2 {
                pl.viewheight = VIEWHEIGHT / 2;
                if pl.deltaviewheight <= 0 { pl.deltaviewheight = 1; }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight += FRACUNIT / 4;
                if pl.deltaviewheight == 0 { pl.deltaviewheight = 1; }
            }
        }
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bob);
        if pl.viewz > cz.wrapping_sub(4 * FRACUNIT) { pl.viewz = cz.wrapping_sub(4 * FRACUNIT); }
    }

    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        {
            let pl = &mut self.players[p];
            if pl.viewheight > 6 * FRACUNIT { pl.viewheight -= FRACUNIT; }
            if pl.viewheight < 6 * FRACUNIT { pl.viewheight = 6 * FRACUNIT; }
            pl.deltaviewheight = 0;
        }
        let mo = self.players[p].mo.unwrap();
        self.g.onground = self.mo(mo).z <= self.mo(mo).floorz;
        self.calc_height(p);
        let att = self.players[p].attacker;
        if let Some(a) = att.filter(|&a| a != mo) {
            let (x, y, ang) = (self.mo(mo).x, self.mo(mo).y, self.mo(mo).angle);
            let angle = point_to_angle2(x, y, self.mo(a).x, self.mo(a).y);
            let delta = angle.wrapping_sub(ang);
            if delta < ANG5 || delta > 0u32.wrapping_sub(ANG5) {
                self.mo_mut(mo).angle = angle;
                if self.players[p].damagecount != 0 { self.players[p].damagecount -= 1; }
            } else if delta < ANG180 {
                self.mo_mut(mo).angle = ang.wrapping_add(ANG5);
            } else {
                self.mo_mut(mo).angle = ang.wrapping_sub(ANG5);
            }
        } else if self.players[p].damagecount != 0 {
            self.players[p].damagecount -= 1;
        }
        if self.players[p].cmd.buttons & BT_USE != 0 {
            self.players[p].playerstate = PlayerState::Reborn;
        }
    }

    fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.level.m.subsectors[self.mo(mo).subsector].sector;
        if self.mo(mo).z != self.level.m.sectors[sec].floorheight { return; }
        let lt = self.leveltime;
        match self.level.m.sectors[sec].special {
            5 => if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 10); },
            7 => if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 5); },
            16 | 4 => {
                if (self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p() < 5) && lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
            }
            9 => { self.players[p].secretcount += 1; self.level.m.sectors[sec].special = 0; }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                if self.players[p].health <= 10 { self.exit_level(); }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    pub fn player_think(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        if self.players[p].cheats & CF_NOCLIP != 0 { self.mo_mut(mo).flags |= MF_NO_CLIPPING; } else { self.mo_mut(mo).flags &= !MF_NO_CLIPPING; }
        if self.mo(mo).flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mo_mut(mo).flags &= !MF_JUST_ATTACKED;
        }
        if self.players[p].playerstate == PlayerState::Dead {
            self.death_think(p);
            return;
        }
        let special = self.players[p].cmd.buttons & BT_SPECIAL != 0;
        // step 4
        if self.players[p].host.is_some() {
            self.host_control(p, special);
        } else if self.mo(mo).reactiontime != 0 {
            self.mo_mut(mo).reactiontime -= 1;
        } else {
            self.move_player(p);
        }
        // step 5
        self.calc_height(p);
        // step 6
        let sec = self.level.m.subsectors[self.mo(mo).subsector].sector;
        if self.level.m.sectors[sec].special != 0 { self.player_in_special_sector(p); }
        // step 7
        if special { self.players[p].cmd.buttons = 0; }
        // step 8
        if self.players[p].host.is_none() {
            let cmd = self.players[p].cmd;
            if cmd.buttons & BT_CHANGE != 0 {
                let pl = &self.players[p];
                let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
                if nw == WP_FIST && pl.weaponowned[WP_CHAINSAW] && !(pl.readyweapon == WP_CHAINSAW && pl.powers[PW_STRENGTH] != 0) { nw = WP_CHAINSAW; }
                if self.gamemode == GameMode::Commercial && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN] && pl.readyweapon != WP_SUPERSHOTGUN { nw = WP_SUPERSHOTGUN; }
                if pl.weaponowned[nw] && nw != pl.readyweapon && ((nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != GameMode::Shareware) {
                    self.players[p].pendingweapon = nw;
                }
            }
        }
        // step 9
        if self.players[p].host.is_none() {
            if self.players[p].cmd.buttons & BT_USE != 0 {
                if !self.players[p].usedown {
                    self.use_lines(mo);
                    self.players[p].usedown = true;
                }
            } else {
                self.players[p].usedown = false;
            }
        }
        // VARIANT §2: the possess button
        if !special {
            if self.players[p].cmd.buttons & BT_POSSESS != 0 {
                if !self.players[p].possessdown {
                    self.players[p].possessdown = true;
                    if self.players[p].host.is_none() { self.try_possess(p); } else { self.end_possession(p); }
                }
            } else {
                self.players[p].possessdown = false;
            }
        }
        // step 10
        if self.players[p].host.is_none() { self.move_psprites(p); }
        // step 11
        let pl = &mut self.players[p];
        if pl.powers[PW_STRENGTH] != 0 { pl.powers[PW_STRENGTH] += 1; }
        if pl.powers[PW_INVULNERABILITY] != 0 { pl.powers[PW_INVULNERABILITY] -= 1; }
        if pl.powers[PW_INVISIBILITY] != 0 {
            pl.powers[PW_INVISIBILITY] -= 1;
            if pl.powers[PW_INVISIBILITY] == 0 { self.level.mobjs[mo].flags &= !MF_SHADOWED; }
        }
        let pl = &mut self.players[p];
        if pl.powers[PW_INFRARED] != 0 { pl.powers[PW_INFRARED] -= 1; }
        if pl.powers[PW_IRONFEET] != 0 { pl.powers[PW_IRONFEET] -= 1; }
        if pl.damagecount != 0 { pl.damagecount -= 1; }
        if pl.bonuscount != 0 { pl.bonuscount -= 1; }
        let inv = pl.powers[PW_INVULNERABILITY];
        let ir = pl.powers[PW_INFRARED];
        pl.fixedcolormap = if inv != 0 {
            if inv > 4 * 32 || inv & 8 != 0 { 32 } else { 0 }
        } else if ir != 0 {
            if ir > 4 * 32 || ir & 8 != 0 { 1 } else { 0 }
        } else { 0 };
    }
}
