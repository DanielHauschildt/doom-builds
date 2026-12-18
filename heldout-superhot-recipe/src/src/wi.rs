// Intermission (spec chapter 10 §5): counting logic; drawing is in draw_wi.
use crate::data::sfx;
use crate::defs::*;
use crate::game::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WiPhase {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WiAnim {
    pub always: bool,
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    pub data1: i32,
    pub ctr: i32,
    pub nexttic: i32,
}

#[derive(Default)]
pub struct WiState {
    pub wbs: WbStart,
    pub phase: WiPhase,
    pub accelerate: bool,
    pub cnt: i32,
    pub bcnt: i32,
    pub me: usize,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub cnt_pause: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dofrags: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub pointeron: bool,
    pub anims: Vec<WiAnim>,
}

const EP1: [(i32, i32); 10] = [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)];
const EP3: [(i32, i32); 6] = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)];

fn anims_for(epsd: i32) -> Vec<WiAnim> {
    let mut v = Vec::new();
    match epsd {
        0 => {
            for (x, y) in EP1 {
                v.push(WiAnim { always: true, period: 11, nanims: 3, x, y, ..Default::default() });
            }
        }
        1 => {
            for n in 0..7 {
                v.push(WiAnim { always: false, period: 11, nanims: 1, x: 128, y: 136, data1: n + 1, ..Default::default() });
            }
            v.push(WiAnim { always: false, period: 11, nanims: 3, x: 192, y: 144, data1: 8, ..Default::default() });
            v.push(WiAnim { always: false, period: 11, nanims: 1, x: 128, y: 136, data1: 8, ..Default::default() });
        }
        2 => {
            for (i, (x, y)) in EP3.iter().enumerate() {
                v.push(WiAnim { always: true, period: if i == 5 { 8 } else { 11 }, nanims: 3, x: *x, y: *y, ..Default::default() });
            }
        }
        _ => {}
    }
    v
}

impl Game {
    pub fn wi_start(&mut self, mut wbs: WbStart) {
        if wbs.maxkills == 0 {
            wbs.maxkills = 1;
        }
        if wbs.maxitems == 0 {
            wbs.maxitems = 1;
        }
        if wbs.maxsecret == 0 {
            wbs.maxsecret = 1;
        }
        if self.gamemode != GameMode::Retail && wbs.epsd > 2 {
            wbs.epsd -= 3;
        }
        let w = &mut self.ui.wi;
        w.wbs = wbs;
        w.accelerate = false;
        w.cnt = 0;
        w.bcnt = 0;
        w.me = wbs.pnum;
        w.anims = anims_for(wbs.epsd);
        if self.deathmatch != 0 {
            let w = &mut self.ui.wi;
            w.phase = WiPhase::StatCount;
            w.dm_state = 1;
            w.cnt_pause = 35;
            w.dm_frags = [[0; 4]; 4];
            w.dm_totals = [0; 4];
            self.wi_init_animated_back();
        } else if self.netgame {
            let w = &mut self.ui.wi;
            w.phase = WiPhase::StatCount;
            w.ng_state = 1;
            w.cnt_pause = 35;
            for i in 0..4 {
                if !self.playeringame[i] {
                    continue;
                }
                w.cnt_kills[i] = 0;
                w.cnt_items[i] = 0;
                w.cnt_secret[i] = 0;
                w.cnt_frags[i] = 0;
                w.dofrags += frag_sum(&w.wbs, &self.playeringame, i);
            }
            w.dofrags = (w.dofrags != 0) as i32;
            self.wi_init_animated_back();
        } else {
            let w = &mut self.ui.wi;
            w.phase = WiPhase::StatCount;
            w.sp_state = 1;
            w.cnt_kills[0] = -1;
            w.cnt_items[0] = -1;
            w.cnt_secret[0] = -1;
            w.cnt_time = -1;
            w.cnt_par = -1;
            w.cnt_pause = 35;
            self.wi_init_animated_back();
        }
    }

    fn wi_init_animated_back(&mut self) {
        if self.gamemode == GameMode::Commercial || self.ui.wi.wbs.epsd > 2 {
            return;
        }
        let bcnt = self.ui.wi.bcnt;
        for i in 0..self.ui.wi.anims.len() {
            let a = self.ui.wi.anims[i];
            let nexttic = if a.always { bcnt + 1 + (self.rng.m_random() % a.period) } else { bcnt + 1 };
            let aa = &mut self.ui.wi.anims[i];
            aa.ctr = -1;
            aa.nexttic = nexttic;
        }
    }

    fn wi_update_animated_back(&mut self) {
        if self.gamemode == GameMode::Commercial || self.ui.wi.wbs.epsd > 2 {
            return;
        }
        let w = &mut self.ui.wi;
        for i in 0..w.anims.len() {
            let a = &mut w.anims[i];
            if w.bcnt == a.nexttic {
                if a.always {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = w.bcnt + a.period;
                } else if !(w.phase == WiPhase::StatCount && i == 7) && w.wbs.next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr -= 1;
                    }
                    a.nexttic = w.bcnt + a.period;
                }
            }
        }
    }

    fn wi_init_show_next_loc(&mut self) {
        self.ui.wi.phase = WiPhase::ShowNextLoc;
        self.ui.wi.accelerate = false;
        self.ui.wi.cnt = 4 * 35;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.ui.wi.phase = WiPhase::NoState;
        self.ui.wi.accelerate = false;
        self.ui.wi.cnt = 10;
    }

    fn snd0(&mut self, s: i32) {
        self.start_sound(crate::sound::SoundOrigin::None, s);
    }

    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            if self.gamemode == GameMode::Commercial {
                self.start_music_name("dm2int", true);
            } else {
                self.start_music_name("inter", true);
            }
        }
        // check for accelerate
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.ui.wi.accelerate = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown {
                    self.ui.wi.accelerate = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
        match self.ui.wi.phase {
            WiPhase::StatCount => {
                if self.deathmatch != 0 {
                    self.wi_update_dm_stats();
                } else if self.netgame {
                    self.wi_update_ng_stats();
                } else {
                    self.wi_update_stats();
                }
            }
            WiPhase::ShowNextLoc => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 || self.ui.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.ui.wi.pointeron = (self.ui.wi.cnt & 31) < 20;
                }
            }
            WiPhase::NoState => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_next_after_stats(&mut self) {
        if self.gamemode == GameMode::Commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let w = &self.ui.wi;
        let me = w.me;
        let pl = w.wbs.plyr[me];
        let gk = pl.skills * 100 / w.wbs.maxkills;
        let gi = pl.sitems * 100 / w.wbs.maxitems;
        let gs = pl.ssecret * 100 / w.wbs.maxsecret;
        let gt = pl.stime / 35;
        let gp = w.wbs.partime / 35;
        if w.accelerate && w.sp_state != 10 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            w.cnt_kills[0] = gk;
            w.cnt_items[0] = gi;
            w.cnt_secret[0] = gs;
            w.cnt_time = gt;
            if w.wbs.epsd < 3 {
                w.cnt_par = gp;
            }
            w.sp_state = 10;
            self.snd0(sfx::BAREXP);
        }
        let bcnt = self.ui.wi.bcnt;
        let st = self.ui.wi.sp_state;
        if st == 2 || st == 4 || st == 6 {
            let (c, goal) = match st {
                2 => (&mut self.ui.wi.cnt_kills[0], gk),
                4 => (&mut self.ui.wi.cnt_items[0], gi),
                _ => (&mut self.ui.wi.cnt_secret[0], gs),
            };
            *c += 2;
            let done = *c >= goal;
            if done {
                *c = goal;
            }
            if bcnt & 3 == 0 {
                self.snd0(sfx::PISTOL);
            }
            if done {
                self.snd0(sfx::BAREXP);
                self.ui.wi.sp_state += 1;
            }
        } else if st == 8 {
            if bcnt & 3 == 0 {
                self.snd0(sfx::PISTOL);
            }
            let w = &mut self.ui.wi;
            w.cnt_time += 3;
            if w.cnt_time >= gt {
                w.cnt_time = gt;
            }
            w.cnt_par += 3;
            if w.cnt_par >= gp {
                w.cnt_par = gp;
                if w.cnt_time >= gt {
                    w.sp_state += 1;
                    self.snd0(sfx::BAREXP);
                }
            }
        } else if st == 10 {
            if self.ui.wi.accelerate {
                self.snd0(sfx::SGCOCK);
                self.wi_next_after_stats();
            }
        } else if st & 1 != 0 {
            let w = &mut self.ui.wi;
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.sp_state += 1;
                w.cnt_pause = 35;
            }
        }
    }

    fn wi_update_ng_stats(&mut self) {
        self.wi_update_animated_back();
        let pig = self.playeringame;
        if self.ui.wi.accelerate && self.ui.wi.ng_state != 10 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                let p = w.wbs.plyr[i];
                w.cnt_kills[i] = p.skills * 100 / w.wbs.maxkills;
                w.cnt_items[i] = p.sitems * 100 / w.wbs.maxitems;
                w.cnt_secret[i] = p.ssecret * 100 / w.wbs.maxsecret;
                if w.dofrags != 0 {
                    w.cnt_frags[i] = frag_sum(&w.wbs, &pig, i);
                }
            }
            w.ng_state = 10;
            self.snd0(sfx::BAREXP);
        }
        let bcnt = self.ui.wi.bcnt;
        let st = self.ui.wi.ng_state;
        if st == 2 || st == 4 || st == 6 {
            if bcnt & 3 == 0 {
                self.snd0(sfx::PISTOL);
            }
            let w = &mut self.ui.wi;
            let mut still = false;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                let p = w.wbs.plyr[i];
                let (c, goal) = match st {
                    2 => (&mut w.cnt_kills[i], p.skills * 100 / w.wbs.maxkills),
                    4 => (&mut w.cnt_items[i], p.sitems * 100 / w.wbs.maxitems),
                    _ => (&mut w.cnt_secret[i], p.ssecret * 100 / w.wbs.maxsecret),
                };
                *c += 2;
                if *c >= goal {
                    *c = goal;
                } else {
                    still = true;
                }
            }
            if !still {
                let dofrags = self.ui.wi.dofrags;
                self.snd0(sfx::BAREXP);
                self.ui.wi.ng_state += if st == 6 { 1 + 2 * (dofrags == 0) as i32 } else { 1 };
            }
        } else if st == 8 {
            if bcnt & 3 == 0 {
                self.snd0(sfx::PISTOL);
            }
            let w = &mut self.ui.wi;
            let mut still = false;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                w.cnt_frags[i] += 1;
                let fs = frag_sum(&w.wbs, &pig, i);
                if w.cnt_frags[i] >= fs {
                    w.cnt_frags[i] = fs;
                } else {
                    still = true;
                }
            }
            if !still {
                self.snd0(sfx::PLDETH);
                self.ui.wi.ng_state += 1;
            }
        } else if st == 10 {
            if self.ui.wi.accelerate {
                self.snd0(sfx::SGCOCK);
                self.wi_next_after_stats();
            }
        } else if st & 1 != 0 {
            let w = &mut self.ui.wi;
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.ng_state += 1;
                w.cnt_pause = 35;
            }
        }
    }

    fn wi_update_dm_stats(&mut self) {
        self.wi_update_animated_back();
        let pig = self.playeringame;
        if self.ui.wi.accelerate && self.ui.wi.dm_state != 4 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                for j in 0..4 {
                    if pig[j] {
                        w.dm_frags[i][j] = w.wbs.plyr[i].frags[j];
                    }
                }
                w.dm_totals[i] = frag_sum(&w.wbs, &pig, i);
            }
            w.dm_state = 4;
            self.snd0(sfx::BAREXP);
        }
        let bcnt = self.ui.wi.bcnt;
        let st = self.ui.wi.dm_state;
        if st == 2 {
            if bcnt & 3 == 0 {
                self.snd0(sfx::PISTOL);
            }
            let w = &mut self.ui.wi;
            let mut still = false;
            for i in 0..4 {
                if !pig[i] {
                    continue;
                }
                for j in 0..4 {
                    if pig[j] && w.dm_frags[i][j] != w.wbs.plyr[i].frags[j] {
                        if w.wbs.plyr[i].frags[j] < 0 {
                            w.dm_frags[i][j] -= 1;
                        } else {
                            w.dm_frags[i][j] += 1;
                        }
                        w.dm_frags[i][j] = w.dm_frags[i][j].clamp(-99, 99);
                        still = true;
                    }
                }
                w.dm_totals[i] = frag_sum(&w.wbs, &pig, i).clamp(-99, 99);
            }
            if !still {
                self.snd0(sfx::BAREXP);
                self.ui.wi.dm_state += 1;
            }
        } else if st == 4 {
            if self.ui.wi.accelerate {
                self.snd0(sfx::SLOP);
                self.wi_next_after_stats();
            }
        } else if st & 1 != 0 {
            let w = &mut self.ui.wi;
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.dm_state += 1;
                w.cnt_pause = 35;
            }
        }
    }
}

pub fn frag_sum(wbs: &WbStart, pig: &[bool; 4], p: usize) -> i32 {
    let mut f = 0;
    for i in 0..4 {
        if pig[i] && i != p {
            f += wbs.plyr[p].frags[i];
        }
    }
    f - wbs.plyr[p].frags[p]
}
