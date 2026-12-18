//! Intermission logic (chapter 10 §5). Drawing is in the ui part.

use super::*;

const TICRATE: i32 = 35;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WiPhase {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WiAnim {
    pub level: bool,
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    pub data1: i32,
    pub ctr: i32,
    pub nexttic: i32,
}

#[derive(Clone, Debug, Default)]
pub struct WiState {
    pub phase: WiPhase,
    pub accelerate: bool,
    pub bcnt: i32,
    pub cnt: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub cnt_pause: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub dofrags: i32,
    pub snl_pointeron: bool,
    pub anims: Vec<WiAnim>,
    pub me: usize,
}

fn anims_for(epsd: i32) -> Vec<WiAnim> {
    let a = |level, period, nanims, x, y, data1| WiAnim { level, period, nanims, x, y, data1, ctr: -1, nexttic: 0 };
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter()
            .map(|&(x, y)| a(false, TICRATE / 3, 3, x, y, 0))
            .collect(),
        1 => {
            let mut v: Vec<WiAnim> = (0..7).map(|n| a(true, TICRATE / 3, 1, 128, 136, n + 1)).collect();
            v.push(a(true, TICRATE / 3, 3, 192, 144, 8));
            v.push(a(true, TICRATE / 3, 1, 128, 136, 8));
            v
        }
        2 => {
            let pos = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)];
            pos.iter().enumerate().map(|(i, &(x, y))| a(false, if i == 5 { TICRATE / 4 } else { TICRATE / 3 }, 3, x, y, 0)).collect()
        }
        _ => Vec::new(),
    }
}

impl Game {
    fn wi_init_animated_back(&mut self) {
        if self.gamemode == GameMode::Commercial || self.wminfo.epsd > 2 {
            return;
        }
        let bcnt = self.wi.bcnt;
        for i in 0..self.wi.anims.len() {
            let mut a = self.wi.anims[i];
            a.ctr = -1;
            if !a.level {
                a.nexttic = bcnt + 1 + (self.rng.m_random() % a.period);
            } else {
                a.nexttic = bcnt + 1;
            }
            self.wi.anims[i] = a;
        }
    }

    fn wi_update_animated_back(&mut self) {
        if self.gamemode == GameMode::Commercial || self.wminfo.epsd > 2 {
            return;
        }
        let bcnt = self.wi.bcnt;
        let statcount = self.wi.phase == WiPhase::StatCount;
        for i in 0..self.wi.anims.len() {
            let mut a = self.wi.anims[i];
            if bcnt == a.nexttic {
                if !a.level {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = bcnt + a.period;
                } else if !(statcount && i == 7) && self.wminfo.next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr -= 1;
                    }
                    a.nexttic = bcnt + a.period;
                }
            }
            self.wi.anims[i] = a;
        }
    }

    /// WI_Start.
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
        let dofrags = self.wi.dofrags;
        let pointer = self.wi.snl_pointeron;
        self.wi = WiState::default();
        self.wi.dofrags = dofrags;
        self.wi.snl_pointeron = pointer;
        self.wi.me = self.wminfo.pnum;
        self.wi.anims = if self.gamemode == GameMode::Commercial { Vec::new() } else { anims_for(self.wminfo.epsd) };
        if self.deathmatch != 0 {
            self.wi_init_dm();
        } else if self.netgame {
            self.wi_init_ng();
        } else {
            self.wi_init_stats();
        }
    }

    fn wi_init_stats(&mut self) {
        let w = &mut self.wi;
        w.phase = WiPhase::StatCount;
        w.accelerate = false;
        w.sp_state = 1;
        w.cnt_kills[0] = -1;
        w.cnt_items[0] = -1;
        w.cnt_secret[0] = -1;
        w.cnt_time = -1;
        w.cnt_par = -1;
        w.cnt_pause = TICRATE;
        self.wi_init_animated_back();
    }

    fn frag_sum(&self, i: usize) -> i32 {
        let mut f = 0;
        for j in 0..MAXPLAYERS {
            if self.playeringame[j] && j != i {
                f += self.wminfo.plyr[i].frags[j];
            }
        }
        f - self.wminfo.plyr[i].frags[i]
    }

    fn wi_init_ng(&mut self) {
        self.wi.phase = WiPhase::StatCount;
        self.wi.accelerate = false;
        self.wi.ng_state = 1;
        self.wi.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            self.wi.cnt_kills[i] = 0;
            self.wi.cnt_items[i] = 0;
            self.wi.cnt_secret[i] = 0;
            self.wi.cnt_frags[i] = 0;
            self.wi.dofrags += self.frag_sum(i);
        }
        self.wi.dofrags = (self.wi.dofrags != 0) as i32;
        self.wi_init_animated_back();
    }

    fn wi_init_dm(&mut self) {
        self.wi.phase = WiPhase::StatCount;
        self.wi.accelerate = false;
        self.wi.dm_state = 1;
        self.wi.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] {
                        self.wi.dm_frags[i][j] = 0;
                    }
                }
                self.wi.dm_totals[i] = 0;
            }
        }
        self.wi_init_animated_back();
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.phase = WiPhase::ShowNextLoc;
        self.wi.accelerate = false;
        self.wi.cnt = 4 * TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.wi.phase = WiPhase::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }

    fn wi_after_stats(&mut self) {
        if self.gamemode == GameMode::Commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    fn wi_sound(&mut self, s: i32) {
        self.start_sound(SoundOrigin::None, s);
    }

    fn pct(v: i32, total: i32) -> i32 {
        v.wrapping_mul(100) / total
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wi.me;
        let p = self.wminfo.plyr[me].clone();
        let (mk, mi, ms) = (self.wminfo.maxkills, self.wminfo.maxitems, self.wminfo.maxsecret);
        let partime = self.wminfo.partime;
        if self.wi.accelerate && self.wi.sp_state != 10 {
            self.wi.accelerate = false;
            self.wi.cnt_kills[0] = Self::pct(p.skills, mk);
            self.wi.cnt_items[0] = Self::pct(p.sitems, mi);
            self.wi.cnt_secret[0] = Self::pct(p.ssecret, ms);
            self.wi.cnt_time = p.stime / TICRATE;
            if partime != -1 {
                self.wi.cnt_par = partime / TICRATE;
            }
            self.wi_sound(sfx::BAREXP);
            self.wi.sp_state = 10;
        }
        let bcnt = self.wi.bcnt;
        match self.wi.sp_state {
            2 | 4 | 6 => {
                let (cnt, goal) = match self.wi.sp_state {
                    2 => (&mut self.wi.cnt_kills[0], Self::pct(p.skills, mk)),
                    4 => (&mut self.wi.cnt_items[0], Self::pct(p.sitems, mi)),
                    _ => (&mut self.wi.cnt_secret[0], Self::pct(p.ssecret, ms)),
                };
                *cnt += 2;
                let reached = *cnt >= goal;
                if reached {
                    *cnt = goal;
                }
                if bcnt & 3 == 0 {
                    self.wi_sound(sfx::PISTOL);
                }
                if reached {
                    self.wi_sound(sfx::BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            8 => {
                if bcnt & 3 == 0 {
                    self.wi_sound(sfx::PISTOL);
                }
                self.wi.cnt_time += 3;
                if self.wi.cnt_time >= p.stime / TICRATE {
                    self.wi.cnt_time = p.stime / TICRATE;
                }
                self.wi.cnt_par += 3;
                if self.wi.cnt_par >= partime / TICRATE {
                    self.wi.cnt_par = partime / TICRATE;
                    if self.wi.cnt_time >= p.stime / TICRATE {
                        self.wi_sound(sfx::BAREXP);
                        self.wi.sp_state += 1;
                    }
                }
            }
            10 => {
                if self.wi.accelerate {
                    self.wi_sound(sfx::SGCOCK);
                    self.wi_after_stats();
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.sp_state += 1;
                    self.wi.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn wi_update_ng(&mut self) {
        self.wi_update_animated_back();
        let (mk, mi, ms) = (self.wminfo.maxkills, self.wminfo.maxitems, self.wminfo.maxsecret);
        if self.wi.accelerate && self.wi.ng_state != 10 {
            self.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let p = &self.wminfo.plyr[i];
                self.wi.cnt_kills[i] = Self::pct(p.skills, mk);
                self.wi.cnt_items[i] = Self::pct(p.sitems, mi);
                self.wi.cnt_secret[i] = Self::pct(p.ssecret, ms);
                if self.wi.dofrags != 0 {
                    self.wi.cnt_frags[i] = self.frag_sum(i);
                }
            }
            self.wi_sound(sfx::BAREXP);
            self.wi.ng_state = 10;
        }
        let bcnt = self.wi.bcnt;
        match self.wi.ng_state {
            2 | 4 | 6 => {
                if bcnt & 3 == 0 {
                    self.wi_sound(sfx::PISTOL);
                }
                let mut still = false;
                let st = self.wi.ng_state;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    let p = self.wminfo.plyr[i].clone();
                    let (cnt, goal) = match st {
                        2 => (&mut self.wi.cnt_kills[i], Self::pct(p.skills, mk)),
                        4 => (&mut self.wi.cnt_items[i], Self::pct(p.sitems, mi)),
                        _ => (&mut self.wi.cnt_secret[i], Self::pct(p.ssecret, ms)),
                    };
                    *cnt += 2;
                    if *cnt >= goal {
                        *cnt = goal;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    self.wi_sound(sfx::BAREXP);
                    if st == 6 {
                        self.wi.ng_state += 1 + 2 * (self.wi.dofrags == 0) as i32;
                    } else {
                        self.wi.ng_state += 1;
                    }
                }
            }
            8 => {
                if bcnt & 3 == 0 {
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
            }
            10 => {
                if self.wi.accelerate {
                    self.wi_sound(sfx::SGCOCK);
                    self.wi_after_stats();
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.ng_state += 1;
                    self.wi.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn wi_update_dm(&mut self) {
        self.wi_update_animated_back();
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
        let bcnt = self.wi.bcnt;
        match self.wi.dm_state {
            2 => {
                if bcnt & 3 == 0 {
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
            }
            4 => {
                if self.wi.accelerate {
                    self.wi_sound(sfx::SLOP);
                    self.wi_after_stats();
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 {
                    self.wi.dm_state += 1;
                    self.wi.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn wi_check_for_accelerate(&mut self) {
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

    /// WI_Ticker.
    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            if self.gamemode == GameMode::Commercial {
                self.music_by_name("dm2int", true);
            } else {
                self.music_by_name("inter", true);
            }
        }
        self.wi_check_for_accelerate();
        match self.wi.phase {
            WiPhase::StatCount => {
                if self.deathmatch != 0 {
                    self.wi_update_dm();
                } else if self.netgame {
                    self.wi_update_ng();
                } else {
                    self.wi_update_stats();
                }
            }
            WiPhase::ShowNextLoc => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.wi.snl_pointeron = (self.wi.cnt & 31) < 20;
                }
            }
            WiPhase::NoState => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }
}
