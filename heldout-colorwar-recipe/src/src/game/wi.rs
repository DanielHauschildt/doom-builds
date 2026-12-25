//! The intermission's counting (chapter 10 §5), as far as it decides time and buttons.
//! Drawing is elsewhere; it reads this state.
use super::info::*;
use super::sound::Origin;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WiPhase {
    #[default]
    Stats,
    ShowNext,
    NoState,
}

#[derive(Clone, Debug, Default)]
pub struct WiState {
    pub phase: WiPhase,
    pub bcnt: i32,
    pub cnt: i32,
    pub accelerate: bool,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub cnt_pause: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_painted: i32,
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub dofrags: bool,
    pub snl_pointeron: bool,
    /// whether frags were shown at the last cooperative intermission (original mistake)
    pub dofrags_sticky: i32,
    pub kind: WiKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WiKind {
    #[default]
    Single,
    Coop,
    Deathmatch,
}

impl Game {
    pub fn frag_sum(&self, i: usize) -> i32 {
        let mut f = 0;
        for j in 0..MAXPLAYERS {
            if self.playeringame[j] && j != i {
                f += self.wminfo.plyr[i].frags[j];
            }
        }
        f - self.wminfo.plyr[i].frags[i]
    }

    pub fn wi_start(&mut self) {
        let sticky = self.wi.dofrags_sticky;
        self.wi = WiState { dofrags_sticky: sticky, ..Default::default() };
        if self.wminfo.maxkills == 0 {
            self.wminfo.maxkills = 1;
        }
        if self.wminfo.maxitems == 0 {
            self.wminfo.maxitems = 1;
        }
        if self.wminfo.maxsecret == 0 {
            self.wminfo.maxsecret = 1;
        }
        self.wi.accelerate = false;
        self.wi.cnt = 0;
        self.wi.bcnt = 0;
        if self.deathmatch != 0 {
            self.wi.kind = WiKind::Deathmatch;
            self.wi.dm_state = 1;
            self.wi.cnt_pause = 35;
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.wi.dm_frags[i] = [0; 4];
                    self.wi.dm_totals[i] = 0;
                }
            }
        } else if self.netgame {
            self.wi.kind = WiKind::Coop;
            self.wi.ng_state = 1;
            self.wi.cnt_pause = 35;
            let mut dofrags = self.wi.dofrags_sticky;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                self.wi.cnt_kills[i] = 0;
                self.wi.cnt_items[i] = 0;
                self.wi.cnt_secret[i] = 0;
                self.wi.cnt_frags[i] = 0;
                dofrags += self.frag_sum(i);
            }
            self.wi.dofrags = dofrags != 0;
            self.wi.dofrags_sticky = self.wi.dofrags as i32;
        } else {
            self.wi.kind = WiKind::Single;
            self.wi.sp_state = 1;
            self.wi.cnt_kills[0] = -1;
            self.wi.cnt_items[0] = -1;
            self.wi.cnt_secret[0] = -1;
            self.wi.cnt_painted = -1;
            self.wi.cnt_time = -1;
            self.wi.cnt_par = -1;
            self.wi.cnt_pause = 35;
        }
    }

    fn wi_sound(&mut self, s: usize) {
        self.start_sound(Origin::None, s);
    }

    fn wi_check_accelerate(&mut self) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_ATTACK != 0 {
                if !self.players[i].attackdown {
                    self.wi.accelerate = true;
                }
                self.players[i].attackdown = true;
            } else {
                self.players[i].attackdown = false;
            }
            if b & BT_USE != 0 {
                if !self.players[i].usedown {
                    self.wi.accelerate = true;
                }
                self.players[i].usedown = true;
            } else {
                self.players[i].usedown = false;
            }
        }
    }

    fn wi_init_show_next(&mut self) {
        self.wi.phase = WiPhase::ShowNext;
        self.wi.accelerate = false;
        self.wi.cnt = 4 * 35;
    }
    fn wi_init_no_state(&mut self) {
        self.wi.phase = WiPhase::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }
    fn wi_after_stats(&mut self) {
        if self.commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next();
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            let m = if self.commercial { "dm2int" } else { "inter" };
            let n = MUSIC.iter().position(|x| *x == m).unwrap();
            self.change_music(n, true);
        }
        self.wi_check_accelerate();
        match self.wi.phase {
            WiPhase::Stats => match self.wi.kind {
                WiKind::Single => self.wi_update_stats(),
                WiKind::Coop => self.wi_update_netgame(),
                WiKind::Deathmatch => self.wi_update_dm(),
            },
            WiPhase::ShowNext => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.wi.snl_pointeron = (self.wi.cnt & 31) < 20;
                }
            }
            WiPhase::NoState => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn pct(&self, v: i32, max: i32) -> i32 {
        v * 100 / max
    }

    fn wi_update_stats(&mut self) {
        let me = self.wminfo.pnum;
        let paint = self.variant_on;
        let wait_state = if paint { 12 } else { 10 };
        let gk = self.pct(self.wminfo.plyr[me].skills, self.wminfo.maxkills);
        let gi = self.pct(self.wminfo.plyr[me].sitems, self.wminfo.maxitems);
        let gs = self.pct(self.wminfo.plyr[me].ssecret, self.wminfo.maxsecret);
        let gp = self.wminfo.painted;
        let gt = self.wminfo.plyr[me].stime / 35;
        let gpar = self.wminfo.partime / 35;
        if self.wi.accelerate && self.wi.sp_state != wait_state {
            self.wi.accelerate = false;
            self.wi.cnt_kills[0] = gk;
            self.wi.cnt_items[0] = gi;
            self.wi.cnt_secret[0] = gs;
            self.wi.cnt_painted = gp;
            self.wi.cnt_time = gt;
            self.wi.cnt_par = gpar;
            self.wi_sound(sfx::BAREXP);
            self.wi.sp_state = wait_state;
        }
        let st = self.wi.sp_state;
        let pct_step = |g: &mut Game, which: usize, goal: i32| {
            let v = match which {
                0 => &mut g.wi.cnt_kills[0],
                1 => &mut g.wi.cnt_items[0],
                2 => &mut g.wi.cnt_secret[0],
                _ => &mut g.wi.cnt_painted,
            };
            *v += 2;
            let reached = *v >= goal;
            if reached {
                *v = goal;
            }
            if g.wi.bcnt & 3 == 0 {
                g.wi_sound(sfx::PISTOL);
            }
            if reached {
                g.wi_sound(sfx::BAREXP);
                g.wi.sp_state += 1;
            }
        };
        let time_state = if paint { 10 } else { 8 };
        if st == 2 {
            pct_step(self, 0, gk);
        } else if st == 4 {
            pct_step(self, 1, gi);
        } else if st == 6 {
            pct_step(self, 2, gs);
        } else if paint && st == 8 {
            pct_step(self, 3, gp);
        } else if st == time_state {
            if self.wi.bcnt & 3 == 0 {
                self.wi_sound(sfx::PISTOL);
            }
            self.wi.cnt_time += 3;
            if self.wi.cnt_time >= gt {
                self.wi.cnt_time = gt;
            }
            self.wi.cnt_par += 3;
            if self.wi.cnt_par >= gpar {
                self.wi.cnt_par = gpar;
                if self.wi.cnt_time >= gt {
                    self.wi_sound(sfx::BAREXP);
                    self.wi.sp_state += 1;
                }
            }
        } else if st == wait_state {
            if self.wi.accelerate {
                self.wi_sound(sfx::SGCOCK);
                self.wi_after_stats();
            }
        } else if st & 1 != 0 {
            self.wi.cnt_pause -= 1;
            if self.wi.cnt_pause == 0 {
                self.wi.sp_state += 1;
                self.wi.cnt_pause = 35;
            }
        }
    }

    fn wi_update_netgame(&mut self) {
        let goals = |g: &Game, i: usize| {
            (
                g.pct(g.wminfo.plyr[i].skills, g.wminfo.maxkills),
                g.pct(g.wminfo.plyr[i].sitems, g.wminfo.maxitems),
                g.pct(g.wminfo.plyr[i].ssecret, g.wminfo.maxsecret),
            )
        };
        if self.wi.accelerate && self.wi.ng_state != 10 {
            self.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let (k, it, s) = goals(self, i);
                self.wi.cnt_kills[i] = k;
                self.wi.cnt_items[i] = it;
                self.wi.cnt_secret[i] = s;
                if self.wi.dofrags {
                    self.wi.cnt_frags[i] = self.frag_sum(i);
                }
            }
            self.wi_sound(sfx::BAREXP);
            self.wi.ng_state = 10;
        }
        let st = self.wi.ng_state;
        if st == 2 || st == 4 || st == 6 {
            if self.wi.bcnt & 3 == 0 {
                self.wi_sound(sfx::PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let (k, it, s) = goals(self, i);
                let (v, goal) = match st {
                    2 => (&mut self.wi.cnt_kills[i], k),
                    4 => (&mut self.wi.cnt_items[i], it),
                    _ => (&mut self.wi.cnt_secret[i], s),
                };
                *v += 2;
                if *v >= goal {
                    *v = goal;
                } else {
                    still = true;
                }
            }
            if !still {
                self.wi_sound(sfx::BAREXP);
                if st == 6 {
                    self.wi.ng_state += 1 + 2 * (!self.wi.dofrags) as i32;
                } else {
                    self.wi.ng_state += 1;
                }
            }
        } else if st == 8 {
            if self.wi.bcnt & 3 == 0 {
                self.wi_sound(sfx::PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                self.wi.cnt_frags[i] += 1;
                let fsum = self.frag_sum(i);
                if self.wi.cnt_frags[i] >= fsum {
                    self.wi.cnt_frags[i] = fsum;
                } else {
                    still = true;
                }
            }
            if !still {
                self.wi_sound(sfx::PLDETH);
                self.wi.ng_state += 1;
            }
        } else if st == 10 {
            if self.wi.accelerate {
                self.wi_sound(sfx::SGCOCK);
                self.wi_after_stats();
            }
        } else if st & 1 != 0 {
            self.wi.cnt_pause -= 1;
            if self.wi.cnt_pause == 0 {
                self.wi.ng_state += 1;
                self.wi.cnt_pause = 35;
            }
        }
    }

    fn wi_update_dm(&mut self) {
        if self.wi.accelerate && self.wi.dm_state != 4 {
            self.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    for j in 0..MAXPLAYERS {
                        if self.playeringame[j] {
                            self.wi.dm_frags[i][j] = self.wminfo.plyr[i].frags[j];
                        }
                    }
                    self.wi.dm_totals[i] = self.frag_sum(i);
                }
            }
            self.wi_sound(sfx::BAREXP);
            self.wi.dm_state = 4;
        }
        let st = self.wi.dm_state;
        if st == 2 {
            if self.wi.bcnt & 3 == 0 {
                self.wi_sound(sfx::PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] && self.wi.dm_frags[i][j] != self.wminfo.plyr[i].frags[j] {
                        if self.wminfo.plyr[i].frags[j] < 0 {
                            self.wi.dm_frags[i][j] -= 1;
                        } else {
                            self.wi.dm_frags[i][j] += 1;
                        }
                        self.wi.dm_frags[i][j] = self.wi.dm_frags[i][j].clamp(-99, 99);
                        still = true;
                    }
                }
                self.wi.dm_totals[i] = self.frag_sum(i).clamp(-99, 99);
            }
            if !still {
                self.wi_sound(sfx::BAREXP);
                self.wi.dm_state += 1;
            }
        } else if st == 4 {
            if self.wi.accelerate {
                self.wi_sound(sfx::SLOP);
                self.wi_after_stats();
            }
        } else if st & 1 != 0 {
            self.wi.cnt_pause -= 1;
            if self.wi.cnt_pause == 0 {
                self.wi.dm_state += 1;
                self.wi.cnt_pause = 35;
            }
        }
    }
}
