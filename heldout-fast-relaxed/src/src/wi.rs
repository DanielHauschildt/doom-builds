// Intermission and finale state machines (chapter 10 §5, §6).
use crate::game::*;

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420,
    300, 180, 120, 30,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WiState {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer {
    pub ingame: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Default, Debug)]
pub struct Intermission {
    pub state: WiState,
    pub epsd: i32,
    pub last: i32,
    pub next: i32,
    pub didsecret: bool,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
    pub acceleratestage: bool,
    pub bcnt: i32,
    pub cnt: i32,
    pub cnt_pause: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub dofrags: bool,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub snl_pointeron: bool,
    // animation state for the display (display draws)
    pub anim_ctr: [i32; 10],
    pub anim_nexttic: [i32; 10],
}

#[derive(Clone, Default, Debug)]
pub struct Finale {
    pub stage: i32, // 0 text, 1 art screen, 2 cast
    pub count: i32,
    pub text: String,
    pub flat: String,
}

impl Game {
    fn frag_sum(&self, i: usize) -> i32 {
        let w = &self.wi;
        let mut frags = 0;
        for j in 0..MAXPLAYERS {
            if w.plyr[j].ingame && j != i {
                frags += w.plyr[i].frags[j];
            }
        }
        frags - w.plyr[i].frags[i]
    }

    pub fn wi_start(&mut self, partime: i32) {
        let mut w = Intermission::default();
        w.epsd = self.gameepisode - 1;
        w.last = self.gamemap - 1;
        w.next = self.wminfo_next;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.maxkills = if self.totalkills == 0 { 1 } else { self.totalkills };
        w.maxitems = if self.totalitems == 0 { 1 } else { self.totalitems };
        w.maxsecret = if self.totalsecret == 0 { 1 } else { self.totalsecret };
        w.partime = partime;
        w.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer {
                ingame: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        self.wi = w;
        if self.deathmatch != 0 {
            self.wi.state = WiState::StatCount;
            self.wi.dm_state = 1;
            self.wi.cnt_pause = 35;
        } else if self.netgame {
            self.wi.state = WiState::StatCount;
            self.wi.ng_state = 1;
            self.wi.cnt_pause = 35;
            let mut dofrags = if self.dofrags_prev { 1 } else { 0 };
            for i in 0..MAXPLAYERS {
                if !self.wi.plyr[i].ingame {
                    continue;
                }
                dofrags += self.frag_sum(i);
            }
            self.wi.dofrags = dofrags != 0;
            self.dofrags_prev = self.wi.dofrags;
        } else {
            self.wi.state = WiState::StatCount;
            self.wi.sp_state = 1;
            self.wi.cnt_kills[0] = -1;
            self.wi.cnt_items[0] = -1;
            self.wi.cnt_secret[0] = -1;
            self.wi.cnt_time = -1;
            self.wi.cnt_par = -1;
            self.wi.cnt_pause = 35;
        }
        self.wi_init_animated_back();
    }

    fn wi_init_animated_back(&mut self) {
        // display-only animations; their draws use the intermission display sequence
        self.wi_display_anim_setup();
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.state = WiState::ShowNextLoc;
        self.wi.acceleratestage = false;
        self.wi.cnt = 4 * 35;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WiState::NoState;
        self.wi.acceleratestage = false;
        self.wi.cnt = 10;
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        // check for accelerate
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let p = &mut self.players[i];
            if p.cmd.buttons & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.wi.acceleratestage = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if p.cmd.buttons & BT_USE != 0 {
                if !p.usedown {
                    self.wi.acceleratestage = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
        match self.wi.state {
            WiState::StatCount => {
                self.wi_update_animated_back();
                if self.deathmatch != 0 {
                    self.wi_update_dm_stats();
                } else if self.netgame {
                    self.wi_update_ng_stats();
                } else {
                    self.wi_update_stats();
                }
            }
            WiState::ShowNextLoc => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.acceleratestage {
                    self.wi_init_no_state();
                } else {
                    self.wi.snl_pointeron = (self.wi.cnt & 31) < 20;
                }
            }
            WiState::NoState => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_after_wait(&mut self) {
        if self.gamemode == GameMode::Commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    fn wi_update_stats(&mut self) {
        let me = self.wi.pnum;
        let w = &mut self.wi;
        let gk = w.plyr[me].skills * 100 / w.maxkills;
        let gi = w.plyr[me].sitems * 100 / w.maxitems;
        let gs = w.plyr[me].ssecret * 100 / w.maxsecret;
        let gt = w.plyr[me].stime / 35;
        let gp = w.partime / 35;
        if w.acceleratestage && w.sp_state != 10 {
            w.acceleratestage = false;
            w.cnt_kills[0] = gk;
            w.cnt_items[0] = gi;
            w.cnt_secret[0] = gs;
            w.cnt_time = gt;
            if w.epsd < 3 {
                w.cnt_par = gp;
            }
            w.sp_state = 10;
        }
        if w.sp_state == 2 {
            w.cnt_kills[0] += 2;
            if w.cnt_kills[0] >= gk {
                w.cnt_kills[0] = gk;
                w.sp_state += 1;
            }
        } else if w.sp_state == 4 {
            w.cnt_items[0] += 2;
            if w.cnt_items[0] >= gi {
                w.cnt_items[0] = gi;
                w.sp_state += 1;
            }
        } else if w.sp_state == 6 {
            w.cnt_secret[0] += 2;
            if w.cnt_secret[0] >= gs {
                w.cnt_secret[0] = gs;
                w.sp_state += 1;
            }
        } else if w.sp_state == 8 {
            w.cnt_time += 3;
            if w.cnt_time >= gt {
                w.cnt_time = gt;
            }
            w.cnt_par += 3;
            if w.cnt_par >= gp {
                w.cnt_par = gp;
                if w.cnt_time >= gt {
                    w.sp_state += 1;
                }
            }
        } else if w.sp_state == 10 {
            if w.acceleratestage {
                self.wi_after_wait();
            }
        } else if w.sp_state & 1 != 0 {
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.sp_state += 1;
                w.cnt_pause = 35;
            }
        }
    }

    fn wi_update_ng_stats(&mut self) {
        let fs: Vec<i32> = (0..MAXPLAYERS).map(|i| self.frag_sum(i)).collect();
        let w = &mut self.wi;
        if w.acceleratestage && w.ng_state != 10 {
            w.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if !w.plyr[i].ingame {
                    continue;
                }
                w.cnt_kills[i] = w.plyr[i].skills * 100 / w.maxkills;
                w.cnt_items[i] = w.plyr[i].sitems * 100 / w.maxitems;
                w.cnt_secret[i] = w.plyr[i].ssecret * 100 / w.maxsecret;
                if w.dofrags {
                    w.cnt_frags[i] = fs[i];
                }
            }
            w.ng_state = 10;
        }
        if w.ng_state == 2 || w.ng_state == 4 || w.ng_state == 6 {
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !w.plyr[i].ingame {
                    continue;
                }
                let (cnt, goal) = match w.ng_state {
                    2 => (&mut w.cnt_kills[i], w.plyr[i].skills * 100 / w.maxkills),
                    4 => (&mut w.cnt_items[i], w.plyr[i].sitems * 100 / w.maxitems),
                    _ => (&mut w.cnt_secret[i], w.plyr[i].ssecret * 100 / w.maxsecret),
                };
                *cnt += 2;
                if *cnt >= goal {
                    *cnt = goal;
                } else {
                    still = true;
                }
            }
            if !still {
                if w.ng_state == 6 {
                    w.ng_state += 1 + 2 * (!w.dofrags) as i32;
                } else {
                    w.ng_state += 1;
                }
            }
        } else if w.ng_state == 8 {
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !w.plyr[i].ingame {
                    continue;
                }
                w.cnt_frags[i] += 1;
                if w.cnt_frags[i] >= fs[i] {
                    w.cnt_frags[i] = fs[i];
                } else {
                    still = true;
                }
            }
            if !still {
                w.ng_state += 1;
            }
        } else if w.ng_state == 10 {
            if w.acceleratestage {
                self.wi_after_wait();
            }
        } else if w.ng_state & 1 != 0 {
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.ng_state += 1;
                w.cnt_pause = 35;
            }
        }
    }

    fn wi_update_dm_stats(&mut self) {
        let fs: Vec<i32> = (0..MAXPLAYERS).map(|i| self.frag_sum(i)).collect();
        let w = &mut self.wi;
        if w.acceleratestage && w.dm_state != 4 {
            w.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if !w.plyr[i].ingame {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if w.plyr[j].ingame {
                        w.dm_frags[i][j] = w.plyr[i].frags[j];
                    }
                }
                w.dm_totals[i] = fs[i];
            }
            w.dm_state = 4;
        }
        if w.dm_state == 2 {
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !w.plyr[i].ingame {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if w.plyr[j].ingame && w.dm_frags[i][j] != w.plyr[i].frags[j] {
                        if w.plyr[i].frags[j] < 0 {
                            w.dm_frags[i][j] -= 1;
                        } else {
                            w.dm_frags[i][j] += 1;
                        }
                        w.dm_frags[i][j] = w.dm_frags[i][j].clamp(-99, 99);
                        still = true;
                    }
                }
                w.dm_totals[i] = fs[i].clamp(-99, 99);
            }
            if !still {
                w.dm_state += 1;
            }
        } else if w.dm_state == 4 {
            if w.acceleratestage {
                self.wi_after_wait();
            }
        } else if w.dm_state & 1 != 0 {
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.dm_state += 1;
                w.cnt_pause = 35;
            }
        }
    }

    fn wi_display_anim_setup(&mut self) {}
    fn wi_update_animated_back(&mut self) {}

    // ---------------- finale (§6) ----------------
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        let (key, flat) = if self.gamemode == GameMode::Commercial {
            match self.gamemap {
                6 => ("finale MAP06", "BGFLAT06"),
                11 => ("finale MAP11", "BGFLAT11"),
                20 => ("finale MAP20", "BGFLAT20"),
                30 => ("finale MAP30", "BGFLAT30"),
                15 => ("finale MAP15", "BGFLAT15"),
                31 => ("finale MAP31", "BGFLAT31"),
                _ => ("finale MAP06", "BGFLAT06"),
            }
        } else {
            match self.gameepisode {
                1 => ("finale E1", "BGFLATE1"),
                2 => ("finale E2", "BGFLATE2"),
                3 => ("finale E3", "BGFLATE3"),
                4 => ("finale E4", "BGFLATE4"),
                _ => ("finale E1", "BGFLATE1"),
            }
        };
        self.finale = Finale { stage: 0, count: 0, text: self.text(key), flat: self.text(flat) };
    }

    pub fn f_ticker(&mut self) {
        if self.gamemode == GameMode::Commercial && self.finale.count > 50 {
            let any = (0..MAXPLAYERS).any(|i| self.players[i].cmd.buttons != 0);
            if any {
                if self.gamemap == 30 {
                    self.finale.stage = 2;
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.finale.count += 1;
        if self.finale.stage == 2 {
            return;
        }
        if self.gamemode == GameMode::Commercial {
            return;
        }
        if self.finale.stage == 0 && self.finale.count > self.finale.text.len() as i32 * 3 + 250 {
            self.finale.count = 0;
            self.finale.stage = 1;
        }
    }
}
