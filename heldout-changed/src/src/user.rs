//! A player's tic (chapter 04 §9, chapter 08 §3.2)
use crate::data::*;
use crate::fatal;
use crate::game::*;

impl Game {
    pub fn player_think(&mut self, p: usize) {
        let m = self.players[p].mo as usize;
        if self.players[p].cheats & CF_NOCLIP != 0 {
            self.mobjs[m].flags |= MF_NOCLIP;
        } else {
            self.mobjs[m].flags &= !MF_NOCLIP;
        }
        if self.mobjs[m].flags & MF_JUSTATTACKED != 0 {
            let c = &mut self.players[p].cmd;
            c.turn = 0;
            c.forward = 100;
            c.side = 0;
            self.mobjs[m].flags &= !MF_JUSTATTACKED;
        }
        if self.players[p].life == Life::Dead {
            self.death_think(p);
            return;
        }
        if self.mobjs[m].reaction != 0 {
            self.mobjs[m].reaction -= 1;
        } else {
            self.move_player(p);
        }
        self.calc_height(p);
        if self.l.sectors[self.mobjs[m].sector].special != 0 {
            self.player_in_special(p);
        }
        if self.players[p].cmd.buttons & BT_SPECIAL != 0 {
            self.players[p].cmd.buttons = 0;
        }
        let b = self.players[p].cmd.buttons;
        if b & BT_CHANGE != 0 {
            let mut w = ((b >> 3) & 7) as i32;
            let d2 = self.doom2();
            let sw = self.edition == Edition::Shareware;
            let pl = &mut self.players[p];
            if w == 0 && pl.owned[7] && !(pl.ready == 7 && pl.powers[PW_STRENGTH] != 0) {
                w = 7;
            }
            if d2 && w == 2 && pl.owned[8] && pl.ready != 8 {
                w = 8;
            }
            if pl.owned[w as usize] && w != pl.ready && !(sw && (w == 5 || w == 6)) {
                pl.pending = w;
            }
        }
        if b & BT_USE != 0 {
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
        if pl.powers[PW_INVUL] != 0 {
            pl.powers[PW_INVUL] -= 1;
        }
        if pl.powers[PW_INVIS] != 0 {
            pl.powers[PW_INVIS] -= 1;
            if pl.powers[PW_INVIS] == 0 {
                self.mobjs[m].flags &= !MF_SHADOW;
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
        let shows = |n: i32| n > 128 || n & 8 != 0;
        pl.fixedcolormap = if pl.powers[PW_INVUL] != 0 {
            if shows(pl.powers[PW_INVUL]) {
                32
            } else {
                0
            }
        } else if pl.powers[PW_INFRARED] != 0 && shows(pl.powers[PW_INFRARED]) {
            1
        } else {
            0
        };
    }

    fn thrust(&mut self, m: usize, an: u32, mv: i32) {
        let mo = &mut self.mobjs[m];
        mo.momx = mo.momx.wrapping_add(fmul(mv, cosa(an)));
        mo.momy = mo.momy.wrapping_add(fmul(mv, sina(an)));
    }
    fn move_player(&mut self, p: usize) {
        let c = self.players[p].cmd;
        let m = self.players[p].mo as usize;
        let mo = &mut self.mobjs[m];
        mo.angle = mo.angle.wrapping_add((c.turn as i32 as u32) << 16);
        self.onground = mo.z <= mo.floorz;
        let an = mo.angle;
        if c.forward != 0 && self.onground {
            self.thrust(m, an, c.forward as i32 * 2048);
        }
        if c.side != 0 && self.onground {
            self.thrust(m, an.wrapping_sub(ANG90), c.side as i32 * 2048);
        }
        if (c.forward != 0 || c.side != 0) && self.mobjs[m].state == 149 {
            self.set_state(m, 150);
        }
    }
    fn calc_height(&mut self, p: usize) {
        let mo = &self.mobjs[self.players[p].mo as usize];
        let pl = &mut self.players[p];
        pl.bob = (fmul(mo.momx, mo.momx).wrapping_add(fmul(mo.momy, mo.momy)) >> 2).min(MAXBOB);
        if pl.cheats & CF_NOMOMENTUM != 0 || !self.onground {
            pl.viewz = mo.z.wrapping_add(pl.viewheight);
            return;
        }
        let a = (409i32.wrapping_mul(self.leveltime) & 8191) as usize;
        let bob = fmul(pl.bob / 2, fsin(a));
        if pl.life == Life::Live {
            pl.viewheight = pl.viewheight.wrapping_add(pl.deltaviewheight);
            if pl.viewheight > 41 * FU {
                pl.viewheight = 41 * FU;
                pl.deltaviewheight = 0;
            }
            if pl.viewheight < 41 * FU / 2 {
                pl.viewheight = 41 * FU / 2;
                if pl.deltaviewheight <= 0 {
                    pl.deltaviewheight = 1;
                }
            }
            if pl.deltaviewheight != 0 {
                pl.deltaviewheight += FU / 4;
                if pl.deltaviewheight == 0 {
                    pl.deltaviewheight = 1;
                }
            }
        }
        pl.viewz = mo.z.wrapping_add(pl.viewheight).wrapping_add(bob);
        if pl.viewz > mo.ceilingz.wrapping_sub(4 * FU) {
            pl.viewz = mo.ceilingz.wrapping_sub(4 * FU);
        }
    }
    fn death_think(&mut self, p: usize) {
        self.move_psprites(p);
        let m = self.players[p].mo as usize;
        let pl = &mut self.players[p];
        if pl.viewheight > 6 * FU {
            pl.viewheight -= FU;
        }
        if pl.viewheight < 6 * FU {
            pl.viewheight = 6 * FU;
        }
        pl.deltaviewheight = 0;
        self.onground = self.mobjs[m].z <= self.mobjs[m].floorz;
        self.calc_height(p);
        let at = self.players[p].attacker;
        if at >= 0 && at != m as i32 {
            const ANG5: u32 = 0x038E_38E3;
            let (a, b) = (&self.mobjs[m], &self.mobjs[at as usize]);
            let an = angle_to(a.x, a.y, b.x, b.y);
            let d = an.wrapping_sub(a.angle);
            let mo = &mut self.mobjs[m];
            if d < ANG5 || d > 0u32.wrapping_sub(ANG5) {
                mo.angle = an;
                let pl = &mut self.players[p];
                if pl.damagecount != 0 {
                    pl.damagecount -= 1;
                }
            } else if d < ANG180 {
                mo.angle = mo.angle.wrapping_add(ANG5);
            } else {
                mo.angle = mo.angle.wrapping_sub(ANG5);
            }
        } else if self.players[p].damagecount != 0 {
            self.players[p].damagecount -= 1;
        }
        if self.players[p].cmd.buttons & BT_USE != 0 {
            self.players[p].life = Life::Reborn;
        }
    }
    fn player_in_special(&mut self, p: usize) {
        let m = self.players[p].mo as usize;
        let s = self.mobjs[m].sector;
        if self.mobjs[m].z != self.l.sectors[s].floor {
            return;
        }
        let hurt = self.leveltime % SLIME_TICS == 0;
        let suit = self.players[p].powers[PW_IRONFEET] != 0;
        match self.l.sectors[s].special {
            5 | 7 => {
                let d = if self.l.sectors[s].special == 5 { 10 } else { 5 };
                if !suit && hurt {
                    self.damage_mobj(m, NONE, NONE, d);
                }
            }
            4 | 16 => {
                if (!suit || self.rnd() < 5) && hurt {
                    self.damage_mobj(m, NONE, NONE, 20);
                }
            }
            9 => {
                self.players[p].secrets += 1;
                self.l.sectors[s].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if hurt {
                    self.damage_mobj(m, NONE, NONE, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            n => fatal(&format!("P_PlayerInSpecialSector: unknown special {n}")),
        }
    }
}
