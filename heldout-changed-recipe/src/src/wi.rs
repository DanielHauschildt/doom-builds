// Intermission logic (chapter 10 §5). Drawing is in ui.rs.
use crate::game::*;
use crate::tables::{mus, sfx};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WiStage { StatCount, ShowNextLoc, NoState }

#[derive(Clone, Copy, Default)]
pub struct WiAnim { pub ctr: i32, pub nexttic: i32 }

pub struct WiState {
    pub stage: WiStage,
    pub bcnt: i32,
    pub accelerate: bool,
    pub cnt: i32,
    pub cnt_pause: i32,
    pub sp_state: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dofrags: bool,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub pointeron: bool,
    pub anims: Vec<WiAnim>,
    pub mode: i32, // 0 single, 1 coop, 2 deathmatch
}

impl WiState {
    pub fn new() -> WiState {
        WiState {
            stage: WiStage::NoState,
            bcnt: 0,
            accelerate: false,
            cnt: 0,
            cnt_pause: 0,
            sp_state: 0,
            cnt_kills: [0; 4],
            cnt_items: [0; 4],
            cnt_secret: [0; 4],
            cnt_frags: [0; 4],
            cnt_time: 0,
            cnt_par: 0,
            dofrags: false,
            dm_frags: [[0; 4]; 4],
            dm_totals: [0; 4],
            pointeron: false,
            anims: vec![],
            mode: 0,
        }
    }
}

/// (frames, period, x, y, kind 0 always / 1 level, data1)
pub fn anim_table(epsd: i32) -> Vec<(i32, i32, i32, i32, i32, i32)> {
    match epsd {
        0 => vec![(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .into_iter()
            .map(|(x, y)| (3, 11, x, y, 0, 0))
            .collect(),
        1 => {
            let mut v: Vec<_> = (1..=7).map(|d| (1, 11, 128, 136, 1, d)).collect();
            v.push((3, 11, 192, 144, 1, 8));
            v.push((1, 11, 128, 136, 1, 8));
            v
        }
        2 => vec![(104, 168, 11), (40, 136, 11), (160, 96, 11), (104, 80, 11), (120, 32, 11), (40, 0, 8)]
            .into_iter()
            .map(|(x, y, p)| (3, p, x, y, 0, 0))
            .collect(),
        _ => vec![],
    }
}

const TICRATE: i32 = 35;

impl Game {
    fn wi_init_animated_back(&mut self) {
        let epsd = self.wminfo.epsd;
        if self.is_commercial() || epsd > 2 {
            self.wi.anims.clear();
            return;
        }
        let t = anim_table(epsd);
        self.wi.anims = vec![WiAnim::default(); t.len()];
        for (i, a) in t.iter().enumerate() {
            self.wi.anims[i].ctr = -1;
            if a.4 == 0 {
                let r = self.rng.m_random();
                self.wi.anims[i].nexttic = self.wi.bcnt + 1 + (r % a.1);
            } else {
                self.wi.anims[i].nexttic = self.wi.bcnt + 1;
            }
        }
    }

    fn wi_update_animated_back(&mut self) {
        let epsd = self.wminfo.epsd;
        if self.is_commercial() || epsd > 2 {
            return;
        }
        let t = anim_table(epsd);
        for (i, a) in t.iter().enumerate() {
            if i >= self.wi.anims.len() {
                break;
            }
            if self.wi.bcnt == self.wi.anims[i].nexttic {
                let an = &mut self.wi.anims[i];
                if a.4 == 0 {
                    an.ctr += 1;
                    if an.ctr >= a.0 {
                        an.ctr = 0;
                    }
                    an.nexttic = self.wi.bcnt + a.1;
                } else {
                    if !(self.wi.stage == WiStage::StatCount && i == 7) && self.wminfo.next == a.5 {
                        an.ctr += 1;
                        if an.ctr == a.0 {
                            an.ctr -= 1;
                        }
                        an.nexttic = self.wi.bcnt + a.1;
                    }
                }
            }
        }
    }

    pub fn wi_start(&mut self) {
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
        self.wi.bcnt = 0;
        self.wi.accelerate = false;
        self.wi.stage = WiStage::StatCount;
        self.wi.cnt_pause = TICRATE;
        if self.deathmatch != 0 {
            self.wi.mode = 2;
            self.wi.sp_state = 1;
            self.wi.dm_frags = [[0; 4]; 4];
            self.wi.dm_totals = [0; 4];
        } else if self.netgame {
            self.wi.mode = 1;
            self.wi.sp_state = 1;
            let mut sum = if self.wi.dofrags { 1 } else { 0 };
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
        } else {
            self.wi.mode = 0;
            self.wi.sp_state = 1;
            self.wi.cnt_kills = [-1; 4];
            self.wi.cnt_items = [-1; 4];
            self.wi.cnt_secret = [-1; 4];
            self.wi.cnt_time = -1;
            self.wi.cnt_par = -1;
        }
        self.wi_init_animated_back();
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

    fn wi_init_show_next_loc(&mut self) {
        self.wi.stage = WiStage::ShowNextLoc;
        self.wi.accelerate = false;
        self.wi.cnt = 4 * TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.wi.stage = WiStage::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }

    fn wi_after_stats(&mut self) {
        if self.is_commercial() {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    fn snd0(&mut self, s: i32) { self.start_sound(SoundOrigin::None, s); }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wminfo.pnum;
        let pl = self.wminfo.plyr[me];
        let w = self.wminfo;
        let gk = pl.skills * 100 / w.maxkills;
        let gi = pl.sitems * 100 / w.maxitems;
        let gs = pl.ssecret * 100 / w.maxsecret;
        let gt = pl.stime / TICRATE;
        let gp = w.partime / TICRATE;
        let s = &mut self.wi;
        if s.accelerate && s.sp_state != 10 {
            s.accelerate = false;
            s.cnt_kills[0] = gk;
            s.cnt_items[0] = gi;
            s.cnt_secret[0] = gs;
            s.cnt_time = gt;
            s.cnt_par = gp;
            s.sp_state = 10;
            self.snd0(sfx::BAREXP);
            return;
        }
        let bc = s.bcnt & 3 == 0;
        match s.sp_state {
            2 | 4 | 6 => {
                let (c, g) = match s.sp_state {
                    2 => (&mut s.cnt_kills[0], gk),
                    4 => (&mut s.cnt_items[0], gi),
                    _ => (&mut s.cnt_secret[0], gs),
                };
                *c += 2;
                let done = *c >= g;
                if done {
                    *c = g;
                    s.sp_state += 1;
                }
                if bc {
                    self.snd0(sfx::PISTOL);
                }
                if done {
                    self.snd0(sfx::BAREXP);
                }
            }
            8 => {
                if bc {
                    self.snd0(sfx::PISTOL);
                }
                let s = &mut self.wi;
                s.cnt_time += 3;
                if s.cnt_time >= gt {
                    s.cnt_time = gt;
                }
                s.cnt_par += 3;
                if s.cnt_par >= gp {
                    s.cnt_par = gp;
                    if s.cnt_time >= gt {
                        s.sp_state += 1;
                        self.snd0(sfx::BAREXP);
                    }
                }
            }
            10 => {
                if s.accelerate {
                    self.snd0(sfx::SGCOCK);
                    self.wi_after_stats();
                }
            }
            st if st & 1 != 0 => {
                s.cnt_pause -= 1;
                if s.cnt_pause == 0 {
                    s.sp_state += 1;
                    s.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn wi_update_netgame_stats(&mut self) {
        self.wi_update_animated_back();
        let w = self.wminfo;
        let goal = |i: usize, k: i32| -> i32 {
            match k {
                0 => w.plyr[i].skills * 100 / w.maxkills,
                1 => w.plyr[i].sitems * 100 / w.maxitems,
                _ => w.plyr[i].ssecret * 100 / w.maxsecret,
            }
        };
        if self.wi.accelerate && self.wi.sp_state != 10 {
            self.wi.accelerate = false;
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
            self.snd0(sfx::BAREXP);
            self.wi.sp_state = 10;
            return;
        }
        let bc = self.wi.bcnt & 3 == 0;
        match self.wi.sp_state {
            2 | 4 | 6 => {
                if bc {
                    self.snd0(sfx::PISTOL);
                }
                let k = (self.wi.sp_state / 2 - 1) as i32;
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    let g = goal(i, k);
                    let c = match k {
                        0 => &mut self.wi.cnt_kills[i],
                        1 => &mut self.wi.cnt_items[i],
                        _ => &mut self.wi.cnt_secret[i],
                    };
                    *c += 2;
                    if *c >= g {
                        *c = g;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    self.snd0(sfx::BAREXP);
                    if self.wi.sp_state == 6 {
                        self.wi.sp_state += 1 + 2 * (!self.wi.dofrags) as i32;
                    } else {
                        self.wi.sp_state += 1;
                    }
                }
            }
            8 => {
                if bc {
                    self.snd0(sfx::PISTOL);
                }
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    self.wi.cnt_frags[i] += 1;
                    let fs = self.wi_frag_sum(i);
                    if self.wi.cnt_frags[i] >= fs {
                        self.wi.cnt_frags[i] = fs;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    self.snd0(sfx::PLDETH);
                    self.wi.sp_state += 1;
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.snd0(sfx::SGCOCK);
                    self.wi_after_stats();
                }
            }
            st if st & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.sp_state += 1;
                    self.wi.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn wi_update_deathmatch_stats(&mut self) {
        self.wi_update_animated_back();
        if self.wi.accelerate && self.wi.sp_state != 4 {
            self.wi.accelerate = false;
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
            self.snd0(sfx::BAREXP);
            self.wi.sp_state = 4;
            return;
        }
        match self.wi.sp_state {
            2 => {
                if self.wi.bcnt & 3 == 0 {
                    self.snd0(sfx::PISTOL);
                }
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] {
                        continue;
                    }
                    for j in 0..4 {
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
                    self.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
                }
                if !still {
                    self.snd0(sfx::BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            4 => {
                if self.wi.accelerate {
                    self.snd0(sfx::SLOP);
                    self.wi_after_stats();
                }
            }
            st if st & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.sp_state += 1;
                    self.wi.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            if self.is_commercial() {
                self.change_music(mus::DM2INT, true);
            } else {
                self.change_music(mus::INTER, true);
            }
        }
        for i in 0..4 {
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
        match self.wi.stage {
            WiStage::StatCount => match self.wi.mode {
                2 => self.wi_update_deathmatch_stats(),
                1 => self.wi_update_netgame_stats(),
                _ => self.wi_update_stats(),
            },
            WiStage::ShowNextLoc => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.wi.pointeron = (self.wi.cnt & 31) < 20;
                }
            }
            WiStage::NoState => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }
}
