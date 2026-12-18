//! Intermission logic (chapter 10 §5). Drawing is in the draw module.
use super::flow::WbStartStruct;
use super::types::*;
use super::*;
use crate::data::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WiState {
    #[default]
    Stats,
    ShowNext,
    NoState,
}

#[derive(Clone, Copy, Default)]
pub struct WiAnim {
    pub ctr: i32,
    pub nexttic: i32,
    pub visible: bool,
}

#[derive(Clone, Default)]
pub struct Inter {
    pub wminfo: WbStartStruct,
    pub state: WiState,
    pub cnt: i32,
    pub bcnt: i32,
    pub acceleratestage: bool,
    pub sp_state: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub cnt_pause: i32,
    pub dofrags: bool,
    pub ng_state: i32,
    pub dm_state: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub snl_pointeron: bool,
    pub anims: Vec<WiAnim>,
    pub frags_shown_before: bool,
}

/// Episode animations: (pictures, period, place)
pub fn anim_defs(epsd: i32) -> Vec<(i32, i32, (i32, i32))> {
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter()
            .map(|&p| (3, 11, p))
            .collect(),
        1 => {
            let mut v: Vec<_> = (0..7).map(|_| (1, 0, (128, 136))).collect();
            v.push((3, 11, (192, 144)));
            v.push((1, 0, (128, 136)));
            v
        }
        2 => vec![(3, 11, (104, 168)), (3, 11, (40, 136)), (3, 11, (160, 96)), (3, 11, (104, 80)), (3, 11, (120, 32)), (3, 8, (40, 0))],
        _ => Vec::new(),
    }
}

impl Game {
    fn wi_init_animated_back(&mut self) {
        let epsd = self.wi.wminfo.epsd;
        if self.commercial() || epsd > 2 {
            self.wi.anims.clear();
            return;
        }
        let defs = anim_defs(epsd);
        self.wi.anims = vec![WiAnim::default(); defs.len()];
        for (i, d) in defs.iter().enumerate() {
            self.wi.anims[i].ctr = -1;
            if epsd == 1 {
                self.wi.anims[i].nexttic = self.wi.bcnt + 1;
            } else {
                let r = self.m_random();
                self.wi.anims[i].nexttic = self.wi.bcnt + 1 + (r % d.1);
            }
        }
    }

    fn wi_update_animated_back(&mut self) {
        if self.commercial() || self.wi.wminfo.epsd > 2 {
            return;
        }
        let epsd = self.wi.wminfo.epsd;
        let defs = anim_defs(epsd);
        for i in 0..self.wi.anims.len() {
            let (pics, period, _) = defs[i];
            let bcnt = self.wi.bcnt;
            let a = &mut self.wi.anims[i];
            if bcnt != a.nexttic {
                continue;
            }
            if epsd != 1 {
                a.ctr += 1;
                if a.ctr >= pics {
                    a.ctr = 0;
                }
                a.nexttic = bcnt + period;
            } else {
                let next = self.wi.wminfo.next;
                let state = self.wi.state;
                let a = &mut self.wi.anims[i];
                if i < 7 {
                    if next == i as i32 + 1 {
                        a.ctr += 1;
                        if a.ctr == pics {
                            a.ctr -= 1;
                        }
                        a.nexttic = bcnt + 1;
                    }
                } else if i == 7 {
                    if !(state == WiState::Stats) && next == 8 {
                        a.ctr += 1;
                        if a.ctr == pics {
                            a.ctr -= 1;
                        }
                        a.nexttic = bcnt + period;
                    }
                } else if next == 8 {
                    a.ctr += 1;
                    if a.ctr == pics {
                        a.ctr -= 1;
                    }
                    a.nexttic = bcnt + 1;
                }
            }
        }
    }

    pub fn wi_start(&mut self) {
        self.wi.acceleratestage = false;
        self.wi.cnt = 0;
        self.wi.bcnt = 0;
        self.wi.state = WiState::Stats;
        let w = self.wi.wminfo.clone();
        if self.deathmatch != 0 {
            self.wi.dm_state = 1;
            self.wi.cnt_pause = 35;
            self.wi.dm_frags = [[0; 4]; 4];
            self.wi.dm_totals = [0; 4];
        } else if self.netgame {
            self.wi.ng_state = 1;
            self.wi.cnt_pause = 35;
            self.wi.cnt_kills = [0; 4];
            self.wi.cnt_items = [0; 4];
            self.wi.cnt_secret = [0; 4];
            self.wi.cnt_frags = [0; 4];
            let mut s = 0;
            for i in 0..4 {
                if w.plyr[i].in_ {
                    s += self.frag_sum(i);
                }
            }
            if self.wi.frags_shown_before {
                s += 1;
            }
            self.wi.dofrags = s != 0;
            self.wi.frags_shown_before = self.wi.dofrags;
        } else {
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

    pub fn frag_sum(&self, p: usize) -> i32 {
        let w = &self.wi.wminfo;
        let mut s = 0;
        for i in 0..4 {
            if w.plyr[i].in_ && i != p {
                s += w.plyr[p].frags[i];
            }
        }
        s - w.plyr[p].frags[p]
    }

    fn wi_check_for_accelerate(&mut self) {
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.wi.acceleratestage = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown {
                    self.wi.acceleratestage = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
    }

    fn wi_sound(&mut self, s: i32) {
        self.start_sound(SoundOrigin::None, s);
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WiState::NoState;
        self.wi.acceleratestage = false;
        self.wi.cnt = 10;
    }

    fn wi_init_show_next(&mut self) {
        self.wi.state = WiState::ShowNext;
        self.wi.acceleratestage = false;
        self.wi.cnt = 140;
        self.wi_init_animated_back();
    }

    fn wi_end_stats(&mut self) {
        if self.commercial() {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next();
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            let m = if self.commercial() { "dm2int" } else { "inter" };
            self.s_change_music_name(m, true);
        }
        self.wi_check_for_accelerate();
        match self.wi.state {
            WiState::Stats => {
                self.wi_update_animated_back();
                if self.deathmatch != 0 {
                    self.wi_update_dm_stats();
                } else if self.netgame {
                    self.wi_update_netgame_stats();
                } else {
                    self.wi_update_stats();
                }
            }
            WiState::ShowNext => {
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
        let w = self.wi.wminfo.clone();
        let pl = w.plyr[w.pnum];
        let goal = |v: i32, max: i32| v * 100 / if max == 0 { 1 } else { max };
        let (gk, gi, gs) = (goal(pl.skills, w.maxkills), goal(pl.sitems, w.maxitems), goal(pl.ssecret, w.maxsecret));
        let (gt, gp) = (pl.stime / 35, w.partime / 35);
        if self.wi.acceleratestage && self.wi.sp_state != 10 {
            self.wi.acceleratestage = false;
            self.wi.cnt_kills[0] = gk;
            self.wi.cnt_items[0] = gi;
            self.wi.cnt_secret[0] = gs;
            self.wi.cnt_time = gt;
            self.wi.cnt_par = gp;
            self.wi_sound(SFX_BAREXP);
            self.wi.sp_state = 10;
        }
        let bc = self.wi.bcnt;
        match self.wi.sp_state {
            2 => {
                self.wi.cnt_kills[0] += 2;
                if bc & 3 == 0 {
                    self.wi_sound(SFX_PISTOL);
                }
                if self.wi.cnt_kills[0] >= gk {
                    self.wi.cnt_kills[0] = gk;
                    self.wi_sound(SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            4 => {
                self.wi.cnt_items[0] += 2;
                if bc & 3 == 0 {
                    self.wi_sound(SFX_PISTOL);
                }
                if self.wi.cnt_items[0] >= gi {
                    self.wi.cnt_items[0] = gi;
                    self.wi_sound(SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            6 => {
                self.wi.cnt_secret[0] += 2;
                if bc & 3 == 0 {
                    self.wi_sound(SFX_PISTOL);
                }
                if self.wi.cnt_secret[0] >= gs {
                    self.wi.cnt_secret[0] = gs;
                    self.wi_sound(SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            8 => {
                if bc & 3 == 0 {
                    self.wi_sound(SFX_PISTOL);
                }
                self.wi.cnt_time += 3;
                if self.wi.cnt_time >= gt {
                    self.wi.cnt_time = gt;
                }
                self.wi.cnt_par += 3;
                if self.wi.cnt_par >= gp {
                    self.wi.cnt_par = gp;
                    if self.wi.cnt_time >= gt {
                        self.wi_sound(SFX_BAREXP);
                        self.wi.sp_state += 1;
                    }
                }
            }
            10 => {
                if self.wi.acceleratestage {
                    self.wi_sound(SFX_SGCOCK);
                    self.wi_end_stats();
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

    fn wi_update_netgame_stats(&mut self) {
        let w = self.wi.wminfo.clone();
        let goal = |v: i32, max: i32| v * 100 / if max == 0 { 1 } else { max };
        let ins: Vec<usize> = (0..4).filter(|&i| w.plyr[i].in_).collect();
        if self.wi.acceleratestage && self.wi.ng_state != 10 {
            self.wi.acceleratestage = false;
            for &i in &ins {
                self.wi.cnt_kills[i] = goal(w.plyr[i].skills, w.maxkills);
                self.wi.cnt_items[i] = goal(w.plyr[i].sitems, w.maxitems);
                self.wi.cnt_secret[i] = goal(w.plyr[i].ssecret, w.maxsecret);
                if self.wi.dofrags {
                    self.wi.cnt_frags[i] = self.frag_sum(i);
                }
            }
            self.wi_sound(SFX_BAREXP);
            self.wi.ng_state = 10;
        }
        let bc = self.wi.bcnt;
        match self.wi.ng_state {
            2 | 4 | 6 => {
                if bc & 3 == 0 {
                    self.wi_sound(SFX_PISTOL);
                }
                let mut stillticking = false;
                for &i in &ins {
                    let (cnt, g) = match self.wi.ng_state {
                        2 => (&mut self.wi.cnt_kills[i], goal(w.plyr[i].skills, w.maxkills)),
                        4 => (&mut self.wi.cnt_items[i], goal(w.plyr[i].sitems, w.maxitems)),
                        _ => (&mut self.wi.cnt_secret[i], goal(w.plyr[i].ssecret, w.maxsecret)),
                    };
                    *cnt += 2;
                    if *cnt >= g {
                        *cnt = g;
                    } else {
                        stillticking = true;
                    }
                }
                if !stillticking {
                    self.wi_sound(SFX_BAREXP);
                    self.wi.ng_state += if self.wi.ng_state == 6 && !self.wi.dofrags { 3 } else { 1 };
                    if self.wi.ng_state == 9 {
                        self.wi.ng_state = 9;
                    }
                }
            }
            8 => {
                if bc & 3 == 0 {
                    self.wi_sound(SFX_PISTOL);
                }
                let mut stillticking = false;
                for &i in &ins {
                    self.wi.cnt_frags[i] += 1;
                    let fsum = self.frag_sum(i);
                    if self.wi.cnt_frags[i] >= fsum {
                        self.wi.cnt_frags[i] = fsum;
                    } else {
                        stillticking = true;
                    }
                }
                if !stillticking {
                    self.wi_sound(SFX_PLDETH);
                    self.wi.ng_state += 1;
                }
            }
            10 => {
                if self.wi.acceleratestage {
                    self.wi_sound(SFX_SGCOCK);
                    self.wi_end_stats();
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
        let w = self.wi.wminfo.clone();
        let ins: Vec<usize> = (0..4).filter(|&i| w.plyr[i].in_).collect();
        if self.wi.acceleratestage && self.wi.dm_state != 4 {
            self.wi.acceleratestage = false;
            for &i in &ins {
                for &j in &ins {
                    self.wi.dm_frags[i][j] = w.plyr[i].frags[j];
                }
                self.wi.dm_totals[i] = self.frag_sum(i);
            }
            self.wi_sound(SFX_BAREXP);
            self.wi.dm_state = 4;
        }
        match self.wi.dm_state {
            2 => {
                if self.wi.bcnt & 3 == 0 {
                    self.wi_sound(SFX_PISTOL);
                }
                let mut stillticking = false;
                for &i in &ins {
                    for &j in &ins {
                        let g = w.plyr[i].frags[j];
                        let f = &mut self.wi.dm_frags[i][j];
                        if *f != g {
                            if g < 0 {
                                *f -= 1;
                            } else {
                                *f += 1;
                            }
                            *f = (*f).clamp(-99, 99);
                            stillticking = true;
                        }
                    }
                    self.wi.dm_totals[i] = self.frag_sum(i).clamp(-99, 99);
                }
                if !stillticking {
                    self.wi_sound(SFX_BAREXP);
                    self.wi.dm_state += 1;
                }
            }
            4 => {
                if self.wi.acceleratestage {
                    self.wi_sound(SFX_SLOP);
                    if self.commercial() {
                        self.wi_init_no_state();
                    } else {
                        self.wi_init_show_next();
                    }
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
