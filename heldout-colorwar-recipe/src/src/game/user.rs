//! The player's tic (chapter 04 §9) with the paint rules of §1 (giving up) and §5.
use super::fixed::*;
use super::info::*;
use super::mobj::*;
use super::paint;
use super::*;

pub const MAXBOB: Fixed = 0x100000;

impl Game {
    fn thrust(&mut self, mo: MobjId, angle: Angle, mv: Fixed) {
        let a = fine(angle);
        let m = &mut self.mobjs[mo as usize];
        m.momx = m.momx.wrapping_add(fixed_mul(mv, finecosine(a)));
        m.momy = m.momy.wrapping_add(fixed_mul(mv, finesine(a)));
    }

    pub fn calc_height(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let (momx, momy, z, ceilingz) = {
            let m = &self.mobjs[mo as usize];
            (m.momx, m.momy, m.z, m.ceilingz)
        };
        let mut bob = fixed_mul(momx, momx).wrapping_add(fixed_mul(momy, momy)) >> 2;
        if bob > MAXBOB {
            bob = MAXBOB;
        }
        self.players[pn].bob = bob;
        let p = &mut self.players[pn];
        if p.cheats & CF_NOMOMENTUM != 0 || !self.g.onground {
            p.viewz = z.wrapping_add(VIEWHEIGHT);
            if p.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
                p.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
            }
            p.viewz = z.wrapping_add(p.viewheight);
            return;
        }
        let angle = ((FINEANGLES / 20) as i32).wrapping_mul(self.leveltime) as usize & FINEMASK;
        let b = fixed_mul(bob / 2, finesine(angle));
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
        if p.viewz > ceilingz.wrapping_sub(4 * FRACUNIT) {
            p.viewz = ceilingz.wrapping_sub(4 * FRACUNIT);
        }
    }

    fn move_player(&mut self, pn: usize, push_num: i32, push_den_shift: u32) {
        let mo = self.players[pn].mo.unwrap();
        let cmd = self.players[pn].cmd;
        {
            let m = &mut self.mobjs[mo as usize];
            m.angle = m.angle.wrapping_add(((cmd.angleturn as i32) << 16) as u32);
        }
        let (z, floorz, angle) = {
            let m = &self.mobjs[mo as usize];
            (m.z, m.floorz, m.angle)
        };
        self.g.onground = z <= floorz;
        let scale = |v: i32| -> i32 { (v.wrapping_mul(push_num)) >> push_den_shift };
        if cmd.forwardmove != 0 && self.g.onground {
            self.thrust(mo, angle, scale(cmd.forwardmove as i32 * 2048));
        }
        if cmd.sidemove != 0 && self.g.onground {
            self.thrust(mo, angle.wrapping_sub(ANG90), scale(cmd.sidemove as i32 * 2048));
        }
        if (cmd.forwardmove != 0 || cmd.sidemove != 0) && self.mobjs[mo as usize].state == st::PLAYER {
            self.set_mobj_state(mo, st::PLAYER_CHASE_1);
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
        let (z, floorz) = (self.mobjs[mo as usize].z, self.mobjs[mo as usize].floorz);
        self.g.onground = z <= floorz;
        self.calc_height(pn);
        let attacker = self.players[pn].attacker;
        match attacker {
            Some(a) if a != mo => {
                let (ax, ay) = (self.mobjs[a as usize].x, self.mobjs[a as usize].y);
                let m = &self.mobjs[mo as usize];
                let angle = point_to_angle2(m.x, m.y, ax, ay);
                let delta = angle.wrapping_sub(m.angle);
                const ANG5: u32 = ANG90 / 18;
                if delta < ANG5 || delta > ANG5.wrapping_neg() {
                    self.mobjs[mo as usize].angle = angle;
                    if self.players[pn].damagecount != 0 {
                        self.players[pn].damagecount -= 1;
                    }
                } else if delta < ANG180 {
                    let m = &mut self.mobjs[mo as usize];
                    m.angle = m.angle.wrapping_add(ANG5);
                } else {
                    let m = &mut self.mobjs[mo as usize];
                    m.angle = m.angle.wrapping_sub(ANG5);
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
        if self.players[pn].cheats & CF_NOCLIP != 0 {
            self.mobjs[mo as usize].flags |= mf::NO_CLIPPING;
        } else {
            self.mobjs[mo as usize].flags &= !mf::NO_CLIPPING;
        }
        if self.mobjs[mo as usize].flags & mf::JUST_ATTACKED != 0 {
            let c = &mut self.players[pn].cmd;
            c.angleturn = 0;
            c.forwardmove = 100;
            c.sidemove = 0;
            self.mobjs[mo as usize].flags &= !mf::JUST_ATTACKED;
        }
        if self.players[pn].playerstate == PlayerState::Dead {
            self.death_think(pn);
            return;
        }
        let mut push = (1, 0u32);
        if self.variant_on {
            push = self.paint_player_tic(pn, mo);
        }
        if self.mobjs[mo as usize].reactiontime != 0 {
            self.mobjs[mo as usize].reactiontime -= 1;
        } else {
            self.move_player(pn, push.0, push.1);
        }
        self.calc_height(pn);
        let sec = self.mobjs[mo as usize].sector(&self.level);
        if self.level.sectors[sec].special != 0 {
            self.player_in_special_sector(pn);
        }
        if self.players[pn].cmd.buttons & BT_SPECIAL != 0 {
            self.players[pn].cmd.buttons = 0;
        }
        let cmd = self.players[pn].cmd;
        if cmd.buttons & BT_CHANGE != 0 {
            let p = &self.players[pn];
            let mut nw = ((cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT) as usize;
            if nw == WP_FIST && p.weaponowned[WP_CHAINSAW] && !(p.readyweapon == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                nw = WP_CHAINSAW;
            }
            if self.commercial && nw == WP_SHOTGUN && p.weaponowned[WP_SUPERSHOTGUN] && p.readyweapon != WP_SUPERSHOTGUN {
                nw = WP_SUPERSHOTGUN;
            }
            let mut owned = p.weaponowned[nw];
            if self.variant_on && nw == WP_BFG && p.storm < 100 {
                owned = false;
            }
            if owned && nw != p.readyweapon {
                if (nw != WP_PLASMA && nw != WP_BFG) || self.gamemode != GameMode::Shareware {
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
                self.mobjs[mo as usize].flags &= !mf::SHADOWED;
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

    /// Giving up (§1) and the list of §5. Returns the push factor (numerator, shift).
    fn paint_player_tic(&mut self, pn: usize, mo: MobjId) -> (i32, u32) {
        let cmd = self.players[pn].cmd;
        let special = cmd.buttons & BT_SPECIAL != 0;
        // giving up
        if !self.netgame {
            if !special && cmd.buttons & BT_USE != 0 && cmd.buttons & BT_DIVE != 0 {
                self.players[pn].giveup += 1;
                if self.players[pn].giveup >= 70 {
                    self.pstat("give up");
                    self.players[pn].giveup = 0;
                    self.players[pn].playerstate = PlayerState::Reborn;
                }
            } else {
                self.players[pn].giveup = 0;
            }
        }
        // 1. protection
        if self.players[pn].protection != 0 {
            self.players[pn].protection -= 1;
        }
        // 2. the square
        let (x, y, z, floorz) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.z, m.floorz)
        };
        let square = if z > floorz { paint::BARE } else { self.paint_square_at(x, y) };
        // 3. diving
        let diving = !special && cmd.buttons & BT_DIVE != 0 && square == paint::YOURS;
        self.players[pn].diving = diving;
        if diving {
            self.pstat("dive tic");
            self.players[pn].cmd.buttons &= !BT_ATTACK;
            self.players[pn].dive_tics += 1;
        } else {
            self.players[pn].dive_tics = 0;
        }
        // 4. theirs / healing
        let suit = self.players[pn].powers[PW_IRONFEET] != 0;
        if square == paint::THEIRS && !suit && self.leveltime % 16 == 0 && self.players[pn].health > 50 {
            self.pstat("theirs damage");
            self.players[pn].health -= 1;
            self.mobjs[mo as usize].health -= 1;
        }
        if diving && self.leveltime % 8 == 0 && self.players[pn].health < 100 {
            self.pstat("dive heal");
            self.players[pn].health += 1;
            self.mobjs[mo as usize].health += 1;
        }
        // 5. the tank
        {
            let p = &mut self.players[pn];
            let max = p.maxammo[AM_CLIP];
            if self.leveltime % 16 == 0 {
                p.ammo[AM_CLIP] = (p.ammo[AM_CLIP] + 1).min(max);
            }
            if diving {
                p.ammo[AM_CLIP] = (p.ammo[AM_CLIP] + 2).min(max);
            }
        }
        match square {
            paint::YOURS if diving => {
                self.pstat("push yours diving");
                (7, 2)
            }
            paint::YOURS => (5, 2),
            paint::THEIRS if !suit => {
                self.pstat("push theirs");
                (1, 1)
            }
            _ => (1, 0),
        }
    }
}
