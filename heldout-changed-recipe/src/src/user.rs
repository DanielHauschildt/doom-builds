// The player (chapter 04 §7, §9).
use crate::fixed::*;
use crate::game::*;
use crate::tables::{mt, sfx, st};

const MAXBOB: Fixed = 12 * FRACUNIT;
const ANG5: Angle = 0x038E38E3;

impl Game {
    fn thrust(&mut self, p: usize, angle: Angle, mv: Fixed) {
        let mo = self.players[p].mo.unwrap();
        let an = fine(angle);
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(an)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(an)));
    }

    fn calc_height(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        let maxbob = if crate::vanilla() { 16 * FRACUNIT } else { MAXBOB };
        if bob > maxbob {
            bob = maxbob;
        }
        self.players[p].bob = bob;
        let pl = &mut self.players[p];
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            pl.viewz = z.wrapping_add(pl.viewheight);
            return;
        }
        let angle = (FINEANGLES as i32 / 20).wrapping_mul(self.leveltime) & FINEMASK as i32;
        let bobv = fixed_mul(pl.bob / 2, finesine(angle as usize));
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
        pl.viewz = z.wrapping_add(pl.viewheight).wrapping_add(bobv);
        if pl.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
            pl.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
        }
    }

    fn move_player(&mut self, p: usize) {
        let cmd = self.players[p].cmd;
        let mo = self.players[p].mo.unwrap();
        let a = self.mobjs[mo].angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        self.mobjs[mo].angle = a;
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(p, a, (cmd.forwardmove as i32) * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(p, a.wrapping_sub(ANG90), (cmd.sidemove as i32) * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == st::PLAYER as i32 {
            self.set_mobj_state(mo, st::PLAYER_CHASE_1 as i32);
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
        self.onground = self.mobjs[mo].z <= self.mobjs[mo].floorz;
        self.calc_height(p);
        match self.players[p].attacker {
            Some(att) if att != mo => {
                let (mx, my, ma) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].angle);
                let angle = point_to_angle2(mx, my, self.mobjs[att].x, self.mobjs[att].y);
                let delta = angle.wrapping_sub(ma);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mobjs[mo].angle = angle;
                    if self.players[p].damagecount != 0 {
                        self.players[p].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.mobjs[mo].angle = ma.wrapping_add(ANG5);
                } else {
                    self.mobjs[mo].angle = ma.wrapping_sub(ANG5);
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
        let mo = self.players[p].mo.unwrap();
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
        let sec = self.mobj_sector(mo);
        if self.lvl.sectors[sec].special != 0 {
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
            if self.is_commercial() && nw == WP_SHOTGUN && pl.weaponowned[WP_SUPERSHOTGUN as usize] && pl.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            if pl.weaponowned[nw as usize] && nw != pl.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != GameMode::Shareware {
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
        let showing = |v: i32| v > 4 * 32 || (v & 8) != 0;
        if pl.powers[PW_INVULNERABILITY] != 0 {
            pl.fixedcolormap = if showing(pl.powers[PW_INVULNERABILITY]) { 32 } else { 0 };
        } else if pl.powers[PW_INFRARED] != 0 {
            pl.fixedcolormap = if showing(pl.powers[PW_INFRARED]) { 1 } else { 0 };
        } else {
            pl.fixedcolormap = 0;
        }
    }

    // ---------- starts (§7.2, §7.3) ----------
    /// G_CheckSpot
    pub fn check_spot(&mut self, p: usize, mthing: MapThing) -> bool {
        let Some(oldmo) = self.players[p].mo else {
            // level being loaded: free unless a lower player's body stands exactly there
            for i in 0..p {
                if !self.playeringame[i] {
                    continue;
                }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == (mthing.x as i32) << FRACBITS && self.mobjs[m].y == (mthing.y as i32) << FRACBITS {
                        return false;
                    }
                }
            }
            return true;
        };
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        if !self.check_position(oldmo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            self.remove_mobj(old);
        }
        if self.bodyque.len() < 32 {
            self.bodyque.push(oldmo);
        } else {
            self.bodyque[self.bodyqueslot % 32] = oldmo;
        }
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fz = self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight;
        const SHIFT: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let (sx, sy) = SHIFT[((mthing.angle as i32 / 45) & 7) as usize];
        let fog = self.spawn_mobj(x.wrapping_add(sx), y.wrapping_add(sy), fz, mt::TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
        }
        true
    }

    /// G_DeathMatchSpawnPlayer. Returns false if no body was created.
    pub fn deathmatch_spawn_player(&mut self, p: usize, loading: bool) -> bool {
        let selections = self.dmatch_starts.len();
        if selections < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.rng.p_random() as usize) % selections;
            let mut spot = self.dmatch_starts[i];
            if self.check_spot(p, spot) {
                spot.type_ = (p + 1) as i16;
                self.spawn_player(spot);
                return true;
            }
        }
        if !self.playerstart_set[p] {
            if loading {
                crate::fatal("No player start for deathmatch fallback");
            }
            return false;
        }
        let s = self.playerstarts[p];
        self.spawn_player(s);
        true
    }

    /// G_DoReborn
    pub fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[p].mo {
            self.mobjs[mo].player = None;
        }
        if self.deathmatch != 0 {
            let had = self.players[p].mo;
            if !self.deathmatch_spawn_player(p, false) {
                // keeps the old body and still waits to be reborn
                if let Some(mo) = had {
                    self.mobjs[mo].player = Some(p);
                }
            }
            return;
        }
        let own = self.playerstarts[p];
        if self.check_spot(p, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..4 {
            let mut s = self.playerstarts[i];
            if self.check_spot(p, s) {
                s.type_ = (p + 1) as i16;
                self.spawn_player(s);
                return;
            }
        }
        self.spawn_player(own);
    }
}
