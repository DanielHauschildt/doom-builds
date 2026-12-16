//! Chapter 04 §9: a player's tic.
use crate::math::*;
use crate::tables::*;
use crate::*;

impl Game {
    pub fn player_tic(&mut self, i: usize) {
        let m = self.players[i].mo;
        if self.players[i].cheats & CF_NOCLIP != 0 {
            self.obj[m].flags |= MF_NO_CLIPPING;
        } else {
            self.obj[m].flags &= !MF_NO_CLIPPING;
        }
        if self.obj[m].flags & MF_JUST_ATTACKED != 0 {
            let c = &mut self.players[i].cmd;
            c.turn = 0;
            c.forward = 100;
            c.side = 0;
            self.obj[m].flags &= !MF_JUST_ATTACKED;
        }
        if self.players[i].life == 1 {
            self.death_think(i);
            return;
        }
        if self.obj[m].reaction != 0 {
            self.obj[m].reaction -= 1;
        } else {
            self.walk(i);
        }
        self.calc_height(i);
        let sec = self.obj[m].sector as usize;
        if self.sectors[sec].special != 0 {
            self.player_in_special_sector(i, sec);
        }
        if self.players[i].cmd.buttons & BT_SPECIAL != 0 {
            self.players[i].cmd.buttons = 0;
        }
        let b = self.players[i].cmd.buttons;
        if b & BT_CHANGE != 0 {
            let mut w = ((b >> 3) & 7) as i32;
            let d2 = self.doom2();
            let share = self.edition == Edition::Shareware;
            let p = &mut self.players[i];
            if w == 0 && p.owned[7] && !(p.weapon == 7 && p.powers[PW_STRENGTH] != 0) {
                w = 7;
            }
            if d2 && w == 2 && p.owned[8] && p.weapon != 8 {
                w = 8;
            }
            if p.owned[w as usize] && w != p.weapon && !((w == 5 || w == 6) && share) {
                p.pending = w;
            }
        }
        if b & BT_USE != 0 {
            if !self.players[i].usedown {
                self.use_lines(i);
                self.players[i].usedown = true;
            }
        } else {
            self.players[i].usedown = false;
        }
        self.move_psprites(i);
        // §9.7
        let p = &mut self.players[i];
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] = p.powers[PW_STRENGTH].wrapping_add(1);
        }
        if p.powers[PW_INVULN] != 0 {
            p.powers[PW_INVULN] -= 1;
        }
        if p.powers[PW_INVIS] != 0 {
            p.powers[PW_INVIS] -= 1;
            if p.powers[PW_INVIS] == 0 {
                self.obj[m].flags &= !MF_SHADOWED;
            }
        }
        for w in [PW_LIGHT, PW_SUIT] {
            if p.powers[w] != 0 {
                p.powers[w] -= 1;
            }
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        let shows = |t: i32| t > 128 || t & 8 != 0;
        p.fixedcolormap = if p.powers[PW_INVULN] != 0 {
            if shows(p.powers[PW_INVULN]) { 32 } else { 0 }
        } else if p.powers[PW_LIGHT] != 0 {
            shows(p.powers[PW_LIGHT]) as i32
        } else {
            0
        };
    }
    fn thrust(&mut self, m: Id, angle: u32, mv: i32) {
        let o = &mut self.obj[m];
        o.momx = o.momx.wrapping_add(fmul(mv, cosine(angle)));
        o.momy = o.momy.wrapping_add(fmul(mv, sine(angle)));
    }
    fn walk(&mut self, i: usize) {
        let c = self.players[i].cmd;
        let m = self.players[i].mo;
        let o = &mut self.obj[m];
        o.angle = o.angle.wrapping_add((c.turn as i32 as u32) << 16);
        let a = o.angle;
        self.tm.onground = o.z <= o.floorz;
        if c.forward != 0 && self.tm.onground {
            self.thrust(m, a, c.forward as i32 * 2048);
        }
        if c.side != 0 && self.tm.onground {
            self.thrust(m, a.wrapping_sub(ANG90), c.side as i32 * 2048);
        }
        if (c.forward != 0 || c.side != 0) && self.obj[m].state == S_PLAYER {
            self.set_state(m, S_PLAYER_CHASE_1);
        }
    }
    fn calc_height(&mut self, i: usize) {
        let lt = self.leveltime;
        let onground = self.tm.onground;
        let p = &mut self.players[i];
        let o = &self.obj[p.mo];
        p.bob = (fmul(o.momx, o.momx).wrapping_add(fmul(o.momy, o.momy)) >> 2).min(16 * U);
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = o.z.wrapping_add(p.viewheight);
            return;
        }
        let bob = fmul(p.bob / 2, SINE[(409i32.wrapping_mul(lt) & 8191) as usize]);
        if p.life == 0 {
            p.viewheight = p.viewheight.wrapping_add(p.deltaview);
            if p.viewheight > 41 * U {
                p.viewheight = 41 * U;
                p.deltaview = 0;
            }
            if p.viewheight < 41 * U / 2 {
                p.viewheight = 41 * U / 2;
                if p.deltaview <= 0 {
                    p.deltaview = 1;
                }
            }
            if p.deltaview != 0 {
                p.deltaview = p.deltaview.wrapping_add(U / 4);
                if p.deltaview == 0 {
                    p.deltaview = 1;
                }
            }
        }
        p.viewz = o.z.wrapping_add(p.viewheight).wrapping_add(bob).min(o.ceilingz.wrapping_sub(4 * U));
    }
    fn death_think(&mut self, i: usize) {
        self.move_psprites(i);
        let p = &mut self.players[i];
        let m = p.mo;
        if p.viewheight > 6 * U {
            p.viewheight -= U;
        }
        if p.viewheight < 6 * U {
            p.viewheight = 6 * U;
        }
        p.deltaview = 0;
        self.tm.onground = self.obj[m].z <= self.obj[m].floorz;
        self.calc_height(i);
        let at = self.players[i].attacker;
        let mut fade = true;
        if at != NIL && at != m && self.obj.valid(at) {
            const A5: u32 = 0x038E_38E3;
            let a = self.obj[at];
            let o = &mut self.obj[m];
            let an = point_to_angle(o.x, o.y, a.x, a.y);
            let d = an.wrapping_sub(o.angle);
            if d < A5 || d > A5.wrapping_neg() {
                o.angle = an;
            } else {
                o.angle = if d < ANG180 { o.angle.wrapping_add(A5) } else { o.angle.wrapping_sub(A5) };
                fade = false;
            }
        }
        let p = &mut self.players[i];
        if fade && p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.cmd.buttons & BT_USE != 0 {
            p.life = 2;
        }
    }
}
