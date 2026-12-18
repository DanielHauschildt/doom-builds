//! Intermission logic (chapter 10 §5). Drawing is in `crate::screen`.
use super::*;
use crate::tables::*;

#[derive(Default, Clone, Copy, Debug)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

#[derive(Default, Clone, Debug)]
pub struct WbStartStruct {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: i32,
    pub plyr: [WbPlayer; 4],
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WiState {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnimType {
    Always,
    Level,
}

#[derive(Clone, Copy, Debug)]
pub struct WiAnim {
    pub kind: AnimType,
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    pub data1: i32,
    pub ctr: i32,
    pub nexttic: i32,
}

const fn an(kind: AnimType, period: i32, nanims: i32, x: i32, y: i32, data1: i32) -> WiAnim {
    WiAnim { kind, period, nanims, x, y, data1, ctr: -1, nexttic: 0 }
}

use AnimType::*;
pub const ANIMS: [&[WiAnim]; 3] = [
    &[
        an(Always, 11, 3, 224, 104, 0),
        an(Always, 11, 3, 184, 160, 0),
        an(Always, 11, 3, 112, 136, 0),
        an(Always, 11, 3, 72, 112, 0),
        an(Always, 11, 3, 88, 96, 0),
        an(Always, 11, 3, 64, 48, 0),
        an(Always, 11, 3, 192, 40, 0),
        an(Always, 11, 3, 136, 16, 0),
        an(Always, 11, 3, 80, 16, 0),
        an(Always, 11, 3, 64, 24, 0),
    ],
    &[
        an(Level, 11, 1, 128, 136, 1),
        an(Level, 11, 1, 128, 136, 2),
        an(Level, 11, 1, 128, 136, 3),
        an(Level, 11, 1, 128, 136, 4),
        an(Level, 11, 1, 128, 136, 5),
        an(Level, 11, 1, 128, 136, 6),
        an(Level, 11, 1, 128, 136, 7),
        an(Level, 11, 3, 192, 144, 8),
        an(Level, 11, 1, 128, 136, 8),
    ],
    &[
        an(Always, 11, 3, 104, 168, 0),
        an(Always, 11, 3, 40, 136, 0),
        an(Always, 11, 3, 160, 96, 0),
        an(Always, 11, 3, 104, 80, 0),
        an(Always, 11, 3, 120, 32, 0),
        an(Always, 8, 3, 40, 0, 0),
    ],
];

pub const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

#[derive(Default, Clone)]
pub struct Intermission {
    pub state: WiState,
    pub acceleratestage: bool,
    /// intermission clock
    pub bcnt: i32,
    pub cnt: i32,
    pub cnt_pause: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub dofrags: bool,
    /// pointer visible (keeps its value between intermissions)
    pub snl_pointeron: bool,
    pub anims: Vec<WiAnim>,
    pub me: usize,
}

impl Game {
    fn wi_init_animated_back(&mut self) {
        self.wi.anims.clear();
        if self.mode == Mode::Commercial || self.wminfo.epsd > 2 || self.wminfo.epsd < 0 {
            return;
        }
        let list = ANIMS[self.wminfo.epsd as usize];
        for a in list {
            let mut a = *a;
            a.ctr = -1;
            a.nexttic = match a.kind {
                Always => self.wi.bcnt + 1 + self.rng.m_random() % a.period,
                Level => self.wi.bcnt + 1,
            };
            self.wi.anims.push(a);
        }
    }

    fn wi_update_animated_back(&mut self) {
        let bcnt = self.wi.bcnt;
        let state = self.wi.state;
        let next = self.wminfo.next;
        for (i, a) in self.wi.anims.iter_mut().enumerate() {
            if bcnt != a.nexttic {
                continue;
            }
            match a.kind {
                Always => {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = bcnt + a.period;
                }
                Level => {
                    if !(state == WiState::StatCount && i == 7) && next == a.data1 {
                        a.ctr += 1;
                        if a.ctr == a.nanims {
                            a.ctr -= 1;
                        }
                        a.nexttic = bcnt + a.period;
                    }
                }
            }
        }
    }

    pub fn wi_frag_sum(&self, p: usize) -> i32 {
        let mut f = 0;
        for i in 0..4 {
            if self.playeringame[i] && i != p {
                f += self.wminfo.plyr[p].frags[i];
            }
        }
        f - self.wminfo.plyr[p].frags[p]
    }

    pub fn wi_start(&mut self) {
        // the end of a level sets palette 0 and forgets the number (§1.5)
        self.st.st_palette = -1;
        self.st.shown_palette = 0;
        let w = &mut self.wminfo;
        if w.maxkills == 0 {
            w.maxkills = 1;
        }
        if w.maxitems == 0 {
            w.maxitems = 1;
        }
        if w.maxsecret == 0 {
            w.maxsecret = 1;
        }
        self.wi.acceleratestage = false;
        self.wi.cnt = 0;
        self.wi.bcnt = 0;
        self.wi.me = self.wminfo.pnum.clamp(0, 3) as usize;
        self.wi.state = WiState::StatCount;
        self.wi.cnt_pause = 35;
        if self.deathmatch != 0 {
            self.wi.dm_state = 1;
            self.wi.dm_frags = [[0; 4]; 4];
            self.wi.dm_totals = [0; 4];
        } else if self.netgame {
            self.wi.ng_state = 1;
            let mut sum = if self.last_frag_shown { 1 } else { 0 };
            for i in 0..4 {
                if !self.playeringame[i] {
                    continue;
                }
                self.wi.cnt_kills[i] = 0;
                self.wi.cnt_items[i] = 0;
                self.wi.cnt_secret[i] = 0;
                self.wi.cnt_frags[i] = 0;
                sum += self.wi_frag_sum(i);
            }
            self.wi.dofrags = sum != 0;
            self.last_frag_shown = self.wi.dofrags;
        } else {
            self.wi.sp_state = 1;
            self.wi.cnt_kills[0] = -1;
            self.wi.cnt_items[0] = -1;
            self.wi.cnt_secret[0] = -1;
            self.wi.cnt_time = -1;
            self.wi.cnt_par = -1;
        }
        self.wi_init_animated_back();
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.state = WiState::ShowNextLoc;
        self.wi.acceleratestage = false;
        self.wi.cnt = 140;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WiState::NoState;
        self.wi.acceleratestage = false;
        self.wi.cnt = 10;
    }

    fn wi_next_phase(&mut self) {
        if self.mode == Mode::Commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    fn snd0(&mut self, s: i32) {
        self.start_sound(sound::Origin::None, s);
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            if self.mode == Mode::Commercial {
                self.s_start_music("dm2int", true);
            } else {
                self.s_start_music("inter", true);
            }
        }
        // buttons
        for i in 0..4 {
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

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wi.me;
        let pl = self.wminfo.plyr[me];
        let gk = pl.skills * 100 / self.wminfo.maxkills;
        let gi = pl.sitems * 100 / self.wminfo.maxitems;
        let gs = pl.ssecret * 100 / self.wminfo.maxsecret;
        let gt = pl.stime / 35;
        let gp = self.wminfo.partime / 35;
        let w = &mut self.wi;
        if w.acceleratestage && w.sp_state != 10 {
            w.acceleratestage = false;
            w.cnt_kills[0] = gk;
            w.cnt_items[0] = gi;
            w.cnt_secret[0] = gs;
            w.cnt_time = gt;
            w.cnt_par = gp;
            w.sp_state = 10;
            self.snd0(SFX_BAREXP);
        }
        let bc = self.wi.bcnt;
        match self.wi.sp_state {
            2 | 4 | 6 => {
                let (v, g) = match self.wi.sp_state {
                    2 => (&mut self.wi.cnt_kills[0], gk),
                    4 => (&mut self.wi.cnt_items[0], gi),
                    _ => (&mut self.wi.cnt_secret[0], gs),
                };
                *v += 2;
                let done = *v >= g;
                if done {
                    *v = g;
                }
                if bc & 3 == 0 {
                    self.snd0(SFX_PISTOL);
                }
                if done {
                    self.snd0(SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            8 => {
                if bc & 3 == 0 {
                    self.snd0(SFX_PISTOL);
                }
                let w = &mut self.wi;
                w.cnt_time += 3;
                if w.cnt_time >= gt {
                    w.cnt_time = gt;
                }
                w.cnt_par += 3;
                if w.cnt_par >= gp {
                    w.cnt_par = gp;
                    if w.cnt_time >= gt {
                        w.sp_state += 1;
                        self.snd0(SFX_BAREXP);
                    }
                }
            }
            10 => {
                if self.wi.acceleratestage {
                    self.snd0(SFX_SGCOCK);
                    self.wi_next_phase();
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.sp_state += 1;
                    self.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn wi_update_ng_stats(&mut self) {
        self.wi_update_animated_back();
        let wm = self.wminfo.clone();
        let goal = |i: usize, k: usize| -> i32 {
            let p = wm.plyr[i];
            match k {
                0 => p.skills * 100 / wm.maxkills,
                1 => p.sitems * 100 / wm.maxitems,
                _ => p.ssecret * 100 / wm.maxsecret,
            }
        };
        if self.wi.acceleratestage && self.wi.ng_state != 10 {
            self.wi.acceleratestage = false;
            for i in 0..4 {
                if !self.playeringame[i] {
                    continue;
                }
                self.wi.cnt_kills[i] = goal(i, 0);
                self.wi.cnt_items[i] = goal(i, 1);
                self.wi.cnt_secret[i] = goal(i, 2);
                if self.wi.dofrags {
                    self.wi.cnt_frags[i] = self.wi_frag_sum(i);
                }
            }
            self.snd0(SFX_BAREXP);
            self.wi.ng_state = 10;
        }
        let bc = self.wi.bcnt;
        match self.wi.ng_state {
            2 | 4 | 6 => {
                if bc & 3 == 0 {
                    self.snd0(SFX_PISTOL);
                }
                let k = ((self.wi.ng_state - 2) / 2) as usize;
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    let g = goal(i, k);
                    let v = match k {
                        0 => &mut self.wi.cnt_kills[i],
                        1 => &mut self.wi.cnt_items[i],
                        _ => &mut self.wi.cnt_secret[i],
                    };
                    *v += 2;
                    if *v >= g {
                        *v = g;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    self.snd0(SFX_BAREXP);
                    if self.wi.ng_state == 6 {
                        self.wi.ng_state += 1 + 2 * (!self.wi.dofrags) as i32;
                    } else {
                        self.wi.ng_state += 1;
                    }
                }
            }
            8 => {
                if bc & 3 == 0 {
                    self.snd0(SFX_PISTOL);
                }
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    self.wi.cnt_frags[i] += 1;
                    let f = self.wi_frag_sum(i);
                    if self.wi.cnt_frags[i] >= f {
                        self.wi.cnt_frags[i] = f;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    self.snd0(SFX_PLDETH);
                    self.wi.ng_state += 1;
                }
            }
            10 => {
                if self.wi.acceleratestage {
                    self.snd0(SFX_SGCOCK);
                    self.wi_next_phase();
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.ng_state += 1;
                    self.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn wi_update_dm_stats(&mut self) {
        self.wi_update_animated_back();
        if self.wi.acceleratestage && self.wi.dm_state != 4 {
            self.wi.acceleratestage = false;
            for i in 0..4 {
                if !self.playeringame[i] {
                    continue;
                }
                for j in 0..4 {
                    if self.playeringame[j] {
                        self.wi.dm_frags[i][j] = self.wminfo.plyr[i].frags[j];
                    }
                }
                self.wi.dm_totals[i] = self.wi_frag_sum(i);
            }
            self.snd0(SFX_BAREXP);
            self.wi.dm_state = 4;
        }
        match self.wi.dm_state {
            2 => {
                if self.wi.bcnt & 3 == 0 {
                    self.snd0(SFX_PISTOL);
                }
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    for j in 0..4 {
                        if !self.playeringame[j] {
                            continue;
                        }
                        let goal = self.wminfo.plyr[i].frags[j];
                        let v = &mut self.wi.dm_frags[i][j];
                        if *v != goal {
                            if goal < 0 {
                                *v -= 1;
                            } else {
                                *v += 1;
                            }
                            *v = (*v).clamp(-99, 99);
                            still = true;
                        }
                    }
                    self.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
                }
                if !still {
                    self.snd0(SFX_BAREXP);
                    self.wi.dm_state += 1;
                }
            }
            4 => {
                if self.wi.acceleratestage {
                    self.snd0(SFX_SLOP);
                    self.wi_next_phase();
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.dm_state += 1;
                    self.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }
}
