//! A player's tic (chapter 04 §9) and moving on paint (§1, §5 of the variant).
use super::*;

const ANG5: u32 = ANG90 / 18;

impl Game {
    pub fn player_think(&mut self, n: usize) {
        let m = self.players[n].mo;
        if self.players[n].cheats & CF_NOCLIP != 0 {
            self.mo[m].flags |= MF_NOCLIP;
        } else {
            self.mo[m].flags &= !MF_NOCLIP;
        }
        if self.mo[m].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[n].cmd;
            c.turn = 0;
            c.forward = 100;
            c.side = 0;
            self.mo[m].flags &= !MF_JUSTATTACKED;
        }
        if self.players[n].life == Life::Dead {
            return self.death_think(n);
        }
        self.paint_player(n);
        if self.mo[m].reactiontime != 0 {
            self.mo[m].reactiontime -= 1;
        } else {
            self.move_player(n);
        }
        self.calc_height(n);
        if self.sectors[self.mo[m].sector].special != 0 {
            self.player_in_special_sector(n);
        }
        if self.players[n].cmd.buttons & BT_SPECIAL != 0 {
            self.players[n].cmd.buttons = 0;
        }
        let b = self.players[n].cmd.buttons;
        if b & BT_CHANGE != 0 {
            let mut w = ((b & 0x38) >> 3) as usize;
            let p = &self.players[n];
            if w == WP_FIST && p.owned[WP_CHAINSAW] && !(p.ready == WP_CHAINSAW && p.powers[PW_STRENGTH] != 0) {
                w = WP_CHAINSAW;
            }
            if self.doom2() && w == WP_SHOTGUN && p.owned[WP_SUPERSHOTGUN] && p.ready != WP_SUPERSHOTGUN {
                w = WP_SUPERSHOTGUN;
            }
            if self.has_weapon(n, w) && w != p.ready && (!matches!(w, WP_PLASMA | WP_BFG) || self.edition != Edition::Shareware) {
                self.players[n].pending = w;
            }
        }
        if b & BT_USE != 0 {
            if !self.players[n].usedown {
                self.use_lines(n);
                self.players[n].usedown = true;
            }
        } else {
            self.players[n].usedown = false;
        }
        self.move_psprites(n);
        self.run_down(n);
    }

    /// Does the player own this weapon? The BFG counts only with a full storm meter.
    pub fn has_weapon(&self, n: usize, w: usize) -> bool {
        let p = &self.players[n];
        p.owned[w] && (w != WP_BFG || p.storm >= 100)
    }

    fn run_down(&mut self, n: usize) {
        let p = &mut self.players[n];
        let mo = p.mo;
        if p.powers[PW_STRENGTH] != 0 {
            p.powers[PW_STRENGTH] += 1;
        }
        if p.powers[PW_INVULN] != 0 {
            p.powers[PW_INVULN] -= 1;
        }
        if p.powers[PW_INVIS] != 0 {
            p.powers[PW_INVIS] -= 1;
            if p.powers[PW_INVIS] == 0 {
                self.mo[mo].flags &= !MF_SHADOW;
            }
        }
        if p.powers[PW_VISOR] != 0 {
            p.powers[PW_VISOR] -= 1;
        }
        if p.powers[PW_SUIT] != 0 {
            p.powers[PW_SUIT] -= 1;
        }
        if p.damagecount != 0 {
            p.damagecount -= 1;
        }
        if p.bonuscount != 0 {
            p.bonuscount -= 1;
        }
        let shows = |c: i32| c > 4 * 32 || c & 8 != 0;
        p.fixedcolormap = if p.powers[PW_INVULN] != 0 {
            if shows(p.powers[PW_INVULN]) { 32 } else { 0 }
        } else if p.powers[PW_VISOR] != 0 {
            if shows(p.powers[PW_VISOR]) { 1 } else { 0 }
        } else {
            0
        };
    }

    fn thrust(&mut self, m: usize, an: u32, push: i32) {
        let o = &mut self.mo[m];
        o.momx += fmul(push, cos(an));
        o.momy += fmul(push, sin(an));
    }

    fn move_player(&mut self, n: usize) {
        let m = self.players[n].mo;
        let c = self.players[n].cmd;
        self.mo[m].angle = self.mo[m].angle.wrapping_add(((c.turn as i32) << 16) as u32);
        self.onground = self.mo[m].z <= self.mo[m].floorz;
        let an = self.mo[m].angle;
        if self.onground {
            if c.forward != 0 {
                let p = self.paint_push(n, c.forward as i32 * 2048);
                self.thrust(m, an, p);
            }
            if c.side != 0 {
                let p = self.paint_push(n, c.side as i32 * 2048);
                self.thrust(m, an.wrapping_sub(ANG90), p);
            }
        }
        if (c.forward != 0 || c.side != 0) && self.mo[m].state == st::PLAYER {
            self.set_state(m, st::PLAYER_CHASE_1);
        }
    }

    fn calc_height(&mut self, n: usize) {
        let m = self.players[n].mo;
        let (mx, my, z, cz) = (self.mo[m].momx, self.mo[m].momy, self.mo[m].z, self.mo[m].ceilingz);
        let onground = self.onground;
        let time = self.leveltime;
        let p = &mut self.players[n];
        p.bob = ((fmul(mx, mx) + fmul(my, my)) >> 2).min(0x100000);
        if p.cheats & CF_NOMOMENTUM != 0 || !onground {
            p.viewz = z + p.viewheight;
            return;
        }
        let an = (409i32.wrapping_mul(time) & 8191) as usize;
        let bob = fmul(p.bob / 2, tables::SINE[an]);
        if p.life == Life::Alive {
            p.viewheight += p.deltaviewheight;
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
                p.deltaviewheight += FU / 4;
                if p.deltaviewheight == 0 {
                    p.deltaviewheight = 1;
                }
            }
        }
        p.viewz = (z + p.viewheight + bob).min(cz - 4 * FU);
    }

    /// Nobody dies in this variant, but a saved game could hold a dead player.
    fn death_think(&mut self, n: usize) {
        self.move_psprites(n);
        let m = self.players[n].mo;
        let p = &mut self.players[n];
        if p.viewheight > 6 * FU {
            p.viewheight -= FU;
        }
        p.viewheight = p.viewheight.max(6 * FU);
        p.deltaviewheight = 0;
        self.onground = self.mo[m].z <= self.mo[m].floorz;
        self.calc_height(n);
        let a = self.players[n].attacker;
        if a != NONE && a != m {
            let an = angle_to(self.mo[m].x, self.mo[m].y, self.mo[a].x, self.mo[a].y);
            let d = an.wrapping_sub(self.mo[m].angle);
            if d < ANG5 || d > 0u32.wrapping_sub(ANG5) {
                self.mo[m].angle = an;
                if self.players[n].damagecount != 0 {
                    self.players[n].damagecount -= 1;
                }
            } else if d < ANG180 {
                self.mo[m].angle = self.mo[m].angle.wrapping_add(ANG5);
            } else {
                self.mo[m].angle = self.mo[m].angle.wrapping_sub(ANG5);
            }
        } else if self.players[n].damagecount != 0 {
            self.players[n].damagecount -= 1;
        }
        if self.players[n].cmd.buttons & BT_USE != 0 {
            self.players[n].life = Life::Reborn;
        }
    }
}
