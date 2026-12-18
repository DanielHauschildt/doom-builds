// The player's tic (chapter 04 §9) and player bodies (§7).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::math::*;
use crate::tables::{mt, sfx, st};

const MAXBOB: Fixed = 0x100000;
const ANG5: Angle = 0x038E38E3;

impl Game {
    fn thrust(&mut self, pn: usize, angle: Angle, mv: Fixed) {
        let mo = self.players[pn].mo.unwrap() as usize;
        let a = fine(angle);
        let m = &mut self.mobjs[mo];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap() as usize;
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        if bob > MAXBOB {
            bob = MAXBOB;
        }
        self.players[pn].bob = bob;
        if self.players[pn].cheats & CF_NOMOMENTUM != 0 || !self.onground {
            let p = &mut self.players[pn];
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((FINEANGLES as i32 / 20).wrapping_mul(self.leveltime) as usize) & FINEMASK;
        let bobv = fixed_mul(bob / 2, finesine(angle));
        let p = &mut self.players[pn];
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
        p.viewz = z.wrapping_add(p.viewheight).wrapping_add(bobv);
        if p.viewz > ceilingz - 4 * FRACUNIT {
            p.viewz = ceilingz - 4 * FRACUNIT;
        }
    }

    fn move_player(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        let mo = self.players[pn].mo.unwrap() as usize;
        {
            let m = &mut self.mobjs[mo];
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
            self.onground = m.z <= m.floorz;
        }
        let angle = self.mobjs[mo].angle;
        if cmd.forwardmove != 0 && self.onground {
            self.thrust(pn, angle, (cmd.forwardmove as i32) * 2048);
        }
        if cmd.sidemove != 0 && self.onground {
            self.thrust(pn, angle.wrapping_sub(ANG90), (cmd.sidemove as i32) * 2048);
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo].state == st::S_PLAYER as i32 {
            self.set_mobj_state(mo as MobjId, st::S_PLAYER_CHASE_1 as i32);
        }
    }

    fn death_think(&mut self, pn: usize) {
        self.move_psprites(pn);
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
        let mo = self.players[pn].mo.unwrap();
        {
            let m = &self.mobjs[mo as usize];
            self.onground = m.z <= m.floorz;
        }
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        match attacker {
            Some(a) if a != mo => {
                let (mx, my, mangle) = {
                    let m = &self.mobjs[mo as usize];
                    (m.x, m.y, m.angle)
                };
                let (ax, ay) = (self.mobjs[a as usize].x, self.mobjs[a as usize].y);
                let angle = point_to_angle2(mx, my, ax, ay);
                let delta = angle.wrapping_sub(mangle);
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mobjs[mo as usize].angle = angle;
                    if self.players[pn].damagecount != 0 {
                        self.players[pn].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    self.mobjs[mo as usize].angle = mangle.wrapping_add(ANG5);
                } else {
                    self.mobjs[mo as usize].angle = mangle.wrapping_sub(ANG5);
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
        let mo = self.players[pn].mo.unwrap();
        {
            let noclip = self.players[pn].cheats & CF_NOCLIP != 0;
            let m = &mut self.mobjs[mo as usize];
            if noclip {
                m.flags |= MF_NOCLIP;
            } else {
                m.flags &= !MF_NOCLIP;
            }
            if m.flags & MF_JUSTATTACKED != 0 {
                let c = &mut self.players[pn].cmd;
                c.angleturn = 0;
                c.forwardmove = 100;
                c.sidemove = 0;
                m.flags &= !MF_JUSTATTACKED;
            }
        }
        if self.players[pn].playerstate == PlayerState::Dead {
            self.death_think(pn);
            return;
        }
        if self.mobjs[mo as usize].reactiontime != 0 {
            self.mobjs[mo as usize].reactiontime -= 1;
        } else {
            self.move_player(pn);
        }
        self.calc_height(pn);
        let sec = self.mobjs[mo as usize].sector;
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let cmd = self.players[pn].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let mut newweapon = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as i32;
            let p = &self.players[pn];
            if newweapon == WP_FIST
                && p.weaponowned[WP_CHAINSAW as usize]
                && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0)
            {
                newweapon = WP_CHAINSAW;
            }
            if self.is_commercial() && newweapon == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN as usize] && p.readyweapon != WP_SUPERSHOTGUN {
                newweapon = WP_SUPERSHOTGUN;
            }
            if p.weaponowned[newweapon as usize] && newweapon != p.readyweapon {
                if (newweapon != WP_PLASMA && newweapon != WP_BFG) || self.mode != GameMode::Shareware {
                    self.players[pn].pendingweapon = newweapon;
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
                self.mobjs[mo as usize].flags &= !MF_SHADOW;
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
            p.fixedcolormap = if showing(p.powers[PW_INVULNERABILITY]) { INVERSECOLORMAP } else { 0 };
        } else if p.powers[PW_INFRARED] != 0 {
            p.fixedcolormap = if showing(p.powers[PW_INFRARED]) { 1 } else { 0 };
        } else {
            p.fixedcolormap = 0;
        }
    }

    /// starting values (§7.4)
    pub fn player_reborn(&mut self, pn: usize) {
        let old = std::mem::take(&mut self.players[pn]);
        let p = &mut self.players[pn];
        p.frags = old.frags;
        p.killcount = old.killcount;
        p.itemcount = old.itemcount;
        p.secretcount = old.secretcount;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = self.deh_initial_health;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true;
        p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[AM_CLIP] = self.deh_initial_bullets;
        p.maxammo = MAXAMMO;
    }

    /// test of a start (§7.2)
    pub fn check_spot(&mut self, pn: usize, mthing: &MapThing, loading: bool) -> bool {
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        if loading {
            // while loading: free unless a lower-numbered body stands exactly there
            for i in 0..pn {
                if !self.playeringame[i] {
                    continue;
                }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m as usize].x == x && self.mobjs[m as usize].y == y {
                        return false;
                    }
                }
            }
            return true;
        }
        let body = self.players[pn].mo.unwrap();
        if !self.check_position(body, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            if let Some(old) = self.bodyque[self.bodyqueslot % 32] {
                self.remove_mobj(old);
            }
        }
        self.bodyque[self.bodyqueslot % 32] = Some(body);
        self.bodyqueslot += 1;
        let ss = crate::maputl::point_in_subsector(&self.level, x, y);
        let sec = self.level.subsectors[ss].sector;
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
        let idx = mthing.angle as i32 / 45;
        if !(0..8).contains(&idx) {
            crate::fatal(&format!("G_CheckSpot: unexpected angle {}", mthing.angle));
        }
        let (dx, dy) = SHIFT[idx as usize];
        let fz = self.level.sectors[sec].floorheight;
        let mo = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, mt::MT_TELEPORT_FOG);
        let cmo = self.players[self.consoleplayer].viewz;
        if cmo != 1 {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::TELEPT);
        }
        true
    }

    /// deathmatch start (§7.3)
    pub fn deathmatch_spawn_player(&mut self, pn: usize, loading: bool) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = self.p_random() as usize % selections;
            let mut spot = self.deathmatchstarts[i];
            if self.check_spot(pn, &spot, loading) {
                spot.type_ = pn as i16 + 1;
                self.spawn_player(&spot);
                return;
            }
        }
        if self.playerstart_set[pn] {
            let spot = self.playerstarts[pn];
            self.spawn_player(&spot);
        } else if loading {
            crate::fatal("no player start for deathmatch fallback");
        }
    }

    /// network reborn (§7.2); single player reloads the level (chapter 01)
    pub fn net_player_reborn(&mut self, pn: usize) {
        if let Some(m) = self.players[pn].mo {
            self.mobjs[m as usize].player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn, false);
            return;
        }
        let spot = self.playerstarts[pn];
        if self.check_spot(pn, &spot, false) {
            self.spawn_player(&spot);
            return;
        }
        for i in 0..4 {
            let mut spot = self.playerstarts[i];
            if self.check_spot(pn, &spot, false) {
                spot.type_ = pn as i16 + 1;
                self.spawn_player(&spot);
                // the original restores the type afterwards
                return;
            }
        }
        let spot = self.playerstarts[pn];
        self.spawn_player(&spot);
    }
}
