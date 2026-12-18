//! Intermission logic (chapter 10 §5). OWNER: UI-B agent.
use crate::game::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum WiPhase {
    #[default]
    Stats,
    Map,
    End,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct WiAnim {
    /// 0 always, 2 level
    pub level: bool,
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    /// for level animations: the next map (0-based) that shows it
    pub data1: i32,
    pub nexttic: i32,
    /// current picture, -1 = invisible
    pub ctr: i32,
    /// load the pictures of this animation number instead (episode 2, animation 8)
    pub pic_of: usize,
}

#[derive(Debug, Default, Clone)]
pub struct WiState {
    pub phase: WiPhase,
    pub accelerate: bool,
    pub bcnt: i32,
    pub cnt: i32,
    pub cnt_pause: i32,
    pub sp_state: i32,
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

fn anim_table(epsd: i32) -> Vec<WiAnim> {
    let mk = |level: bool, period: i32, n: i32, x: i32, y: i32, data1: i32, pic_of: usize| WiAnim {
        level,
        period,
        nanims: n,
        x,
        y,
        data1,
        nexttic: 0,
        ctr: -1,
        pic_of,
    };
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| mk(false, 11, 3, x, y, 0, i))
            .collect(),
        1 => {
            let mut v: Vec<WiAnim> = (0..7).map(|i| mk(true, 11, 1, 128, 136, i + 1, i as usize)).collect();
            v.push(mk(true, 11, 3, 192, 144, 8, 7));
            v.push(mk(true, 11, 1, 128, 136, 8, 4));
            v
        }
        2 => [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)]
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| mk(false, if i == 5 { 8 } else { 11 }, 3, x, y, 0, i))
            .collect(),
        _ => vec![],
    }
}

impl Game {
    fn wi_has_anims(&self) -> bool {
        !self.is_doom2() && self.wminfo.epsd <= 2
    }

    fn wi_init_animated_back(&mut self) {
        if !self.wi_has_anims() {
            self.ui.wi.anims.clear();
            return;
        }
        let mut anims = anim_table(self.wminfo.epsd);
        let bcnt = self.ui.wi.bcnt;
        for a in anims.iter_mut() {
            a.ctr = -1;
            if a.level {
                a.nexttic = bcnt + 1;
            } else {
                a.nexttic = bcnt + 1 + self.m_random() % a.period;
            }
        }
        self.ui.wi.anims = anims;
    }

    fn wi_update_animated_back(&mut self) {
        if !self.wi_has_anims() {
            return;
        }
        let bcnt = self.ui.wi.bcnt;
        let stats = self.ui.wi.phase == WiPhase::Stats;
        let next = self.wminfo.next;
        for (i, a) in self.ui.wi.anims.iter_mut().enumerate() {
            if bcnt == a.nexttic {
                if !a.level {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = bcnt + a.period;
                } else if !(stats && i == 7) && next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr -= 1;
                    }
                    a.nexttic = bcnt + a.period;
                }
            }
        }
    }

    pub fn wi_start(&mut self) {
        self.st_level_end();
        if self.wminfo.maxkills == 0 {
            self.wminfo.maxkills = 1;
        }
        if self.wminfo.maxitems == 0 {
            self.wminfo.maxitems = 1;
        }
        if self.wminfo.maxsecret == 0 {
            self.wminfo.maxsecret = 1;
        }
        let w = &mut self.ui.wi;
        w.accelerate = false;
        w.cnt = 0;
        w.bcnt = 0;
        w.phase = WiPhase::Stats;
        w.cnt_pause = 35;
        w.sp_state = 1;
        if self.deathmatch != 0 {
            w.dm_frags = [[0; 4]; 4];
            w.dm_totals = [0; 4];
        } else if self.netgame {
            let mut sum = w.dofrags;
            w.cnt_kills = [0; 4];
            w.cnt_items = [0; 4];
            w.cnt_secret = [0; 4];
            w.cnt_frags = [0; 4];
            for i in 0..4 {
                if self.playeringame[i] {
                    sum += self.wi_frag_sum(i);
                }
            }
            self.ui.wi.dofrags = (sum != 0) as i32;
        } else {
            w.cnt_kills[0] = -1;
            w.cnt_items[0] = -1;
            w.cnt_secret[0] = -1;
            w.cnt_time = -1;
            w.cnt_par = -1;
        }
        self.wi_init_animated_back();
    }

    pub fn wi_frag_sum(&self, pn: usize) -> i32 {
        let p = &self.wminfo.plyr[pn];
        let mut f = 0;
        for i in 0..4 {
            if self.playeringame[i] && i != pn {
                f += p.frags[i];
            }
        }
        f - p.frags[pn]
    }

    fn wi_sound(&mut self, name: &str) {
        let n = self.info.sfx_num(name) as i32;
        self.s_start_sound(SndOrigin::None, n);
    }

    fn wi_init_show_next_loc(&mut self) {
        self.ui.wi.phase = WiPhase::Map;
        self.ui.wi.accelerate = false;
        self.ui.wi.cnt = 140;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.ui.wi.phase = WiPhase::End;
        self.ui.wi.accelerate = false;
        self.ui.wi.cnt = 10;
    }

    fn wi_after_stats(&mut self) {
        if self.is_doom2() {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            if self.is_doom2() {
                self.s_change_music("dm2int", true);
            } else {
                self.s_change_music("inter", true);
            }
        }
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
            WiPhase::Stats => {
                if self.deathmatch != 0 {
                    self.wi_update_dm();
                } else if self.netgame {
                    self.wi_update_net();
                } else {
                    self.wi_update_stats();
                }
            }
            WiPhase::Map => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 || self.ui.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.ui.wi.pointeron = (self.ui.wi.cnt & 31) < 20;
                }
            }
            WiPhase::End => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 {
                    self.g_world_done();
                }
            }
        }
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wminfo.pnum;
        let pl = self.wminfo.plyr[me].clone();
        let gk = pl.skills * 100 / self.wminfo.maxkills;
        let gi = pl.sitems * 100 / self.wminfo.maxitems;
        let gs = pl.ssecret * 100 / self.wminfo.maxsecret;
        let gt = pl.stime / 35;
        let gp = self.wminfo.partime / 35;
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 10 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            w.cnt_kills[0] = gk;
            w.cnt_items[0] = gi;
            w.cnt_secret[0] = gs;
            w.cnt_time = gt;
            if self.wminfo.epsd < 3 {
                w.cnt_par = gp;
            }
            w.sp_state = 10;
            self.wi_sound("barexp");
        }
        let tick4 = self.ui.wi.bcnt & 3 == 0;
        match self.ui.wi.sp_state {
            2 | 4 | 6 => {
                let (goal, idx) = match self.ui.wi.sp_state {
                    2 => (gk, 0),
                    4 => (gi, 1),
                    _ => (gs, 2),
                };
                let w = &mut self.ui.wi;
                let v = match idx {
                    0 => &mut w.cnt_kills[0],
                    1 => &mut w.cnt_items[0],
                    _ => &mut w.cnt_secret[0],
                };
                *v += 2;
                let done = *v >= goal;
                if done {
                    *v = goal;
                }
                if tick4 {
                    self.wi_sound("pistol");
                }
                if done {
                    self.wi_sound("barexp");
                    self.ui.wi.sp_state += 1;
                }
            }
            8 => {
                if tick4 {
                    self.wi_sound("pistol");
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
                        self.wi_sound("barexp");
                    }
                }
            }
            10 => {
                if self.ui.wi.accelerate {
                    self.wi_sound("sgcock");
                    self.wi_after_stats();
                }
            }
            s if s & 1 != 0 => {
                self.ui.wi.cnt_pause -= 1;
                if self.ui.wi.cnt_pause == 0 {
                    self.ui.wi.sp_state += 1;
                    self.ui.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn wi_update_net(&mut self) {
        self.wi_update_animated_back();
        let goals: Vec<(i32, i32, i32, i32)> = (0..4)
            .map(|i| {
                let p = &self.wminfo.plyr[i];
                (
                    p.skills * 100 / self.wminfo.maxkills,
                    p.sitems * 100 / self.wminfo.maxitems,
                    p.ssecret * 100 / self.wminfo.maxsecret,
                    self.wi_frag_sum(i),
                )
            })
            .collect();
        let ing = self.playeringame;
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 10 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            for i in 0..4 {
                if !ing[i] {
                    continue;
                }
                w.cnt_kills[i] = goals[i].0;
                w.cnt_items[i] = goals[i].1;
                w.cnt_secret[i] = goals[i].2;
                if w.dofrags != 0 {
                    w.cnt_frags[i] = goals[i].3;
                }
            }
            w.sp_state = 10;
            self.wi_sound("barexp");
        }
        let tick4 = self.ui.wi.bcnt & 3 == 0;
        let st = self.ui.wi.sp_state;
        match st {
            2 | 4 | 6 | 8 => {
                if tick4 {
                    self.wi_sound("pistol");
                }
                let mut still = false;
                let w = &mut self.ui.wi;
                for i in 0..4 {
                    if !ing[i] {
                        continue;
                    }
                    let (v, goal, step) = match st {
                        2 => (&mut w.cnt_kills[i], goals[i].0, 2),
                        4 => (&mut w.cnt_items[i], goals[i].1, 2),
                        6 => (&mut w.cnt_secret[i], goals[i].2, 2),
                        _ => (&mut w.cnt_frags[i], goals[i].3, 1),
                    };
                    *v += step;
                    if *v >= goal {
                        *v = goal;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    if st == 8 {
                        self.ui.wi.sp_state += 1;
                        self.wi_sound("pldeth");
                    } else if st == 6 {
                        self.ui.wi.sp_state += 1 + 2 * (self.ui.wi.dofrags == 0) as i32;
                        self.wi_sound("barexp");
                    } else {
                        self.ui.wi.sp_state += 1;
                        self.wi_sound("barexp");
                    }
                }
            }
            10 => {
                if self.ui.wi.accelerate {
                    self.wi_sound("sgcock");
                    self.wi_after_stats();
                }
            }
            s if s & 1 != 0 => {
                self.ui.wi.cnt_pause -= 1;
                if self.ui.wi.cnt_pause == 0 {
                    self.ui.wi.sp_state += 1;
                    self.ui.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn wi_update_dm(&mut self) {
        self.wi_update_animated_back();
        let ing = self.playeringame;
        let sums: Vec<i32> = (0..4).map(|i| self.wi_frag_sum(i)).collect();
        let frags: Vec<[i32; 4]> = (0..4).map(|i| self.wminfo.plyr[i].frags).collect();
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 4 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            for i in 0..4 {
                if ing[i] {
                    for j in 0..4 {
                        if ing[j] {
                            w.dm_frags[i][j] = frags[i][j];
                        }
                    }
                    w.dm_totals[i] = sums[i];
                }
            }
            w.sp_state = 4;
            self.wi_sound("barexp");
        }
        match self.ui.wi.sp_state {
            2 => {
                if self.ui.wi.bcnt & 3 == 0 {
                    self.wi_sound("pistol");
                }
                let mut still = false;
                let w = &mut self.ui.wi;
                for i in 0..4 {
                    if !ing[i] {
                        continue;
                    }
                    for j in 0..4 {
                        if ing[j] && w.dm_frags[i][j] != frags[i][j] {
                            if frags[i][j] < 0 {
                                w.dm_frags[i][j] -= 1;
                            } else {
                                w.dm_frags[i][j] += 1;
                            }
                            w.dm_frags[i][j] = w.dm_frags[i][j].clamp(-99, 99);
                            still = true;
                        }
                    }
                    w.dm_totals[i] = sums[i].clamp(-99, 99);
                }
                if !still {
                    self.ui.wi.sp_state += 1;
                    self.wi_sound("barexp");
                }
            }
            4 => {
                if self.ui.wi.accelerate {
                    self.wi_sound("slop");
                    self.wi_after_stats();
                }
            }
            s if s & 1 != 0 => {
                self.ui.wi.cnt_pause -= 1;
                if self.ui.wi.cnt_pause == 0 {
                    self.ui.wi.sp_state += 1;
                    self.ui.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }
}
