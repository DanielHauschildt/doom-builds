//! Intermission: logic (10 §5). Drawing is in draw_ui.rs.
use crate::defs::*;
use crate::game::*;
use crate::info::*;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum WiState { #[default] StatCount, ShowNextLoc, NoState }

#[derive(Clone, Copy, Default, Debug)]
pub struct WiAnim { pub always: bool, pub period: i32, pub nanims: i32, pub x: i32, pub y: i32, pub data1: i32, pub ctr: i32, pub nexttic: i32 }

#[derive(Clone, Default, Debug)]
pub struct WiData {
    pub state: WiState,
    pub accelerate: bool,
    pub cnt: i32,
    pub bcnt: i32,
    pub sp_state: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub cnt_pause: i32,
    pub dofrags: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub pointeron: bool,
    pub anims: Vec<WiAnim>,
    pub epsd: i32,
}

pub fn episode_anims(epsd: i32) -> Vec<WiAnim> {
    let a = |always, period, nanims, x, y, data1| WiAnim { always, period, nanims, x, y, data1, ctr: -1, nexttic: 0 };
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter().map(|&(x, y)| a(true, 11, 3, x, y, 0)).collect(),
        1 => {
            let mut v: Vec<WiAnim> = (1..=6).map(|d| a(false, 8, 1, 128, 136, d)).collect();
            v.insert(0, a(false, 8, 1, 128, 136, 1));
            // animations 0..6 have data1 = n+1
            for (i, an) in v.iter_mut().enumerate() { an.data1 = i as i32 + 1; }
            v.push(a(false, 8, 3, 192, 144, 8));
            v.push(a(false, 8, 1, 128, 136, 8));
            v
        }
        2 => vec![
            a(true, 11, 3, 104, 168, 0),
            a(true, 11, 3, 40, 136, 0),
            a(true, 11, 3, 160, 96, 0),
            a(true, 11, 3, 104, 80, 0),
            a(true, 11, 3, 120, 32, 0),
            a(true, 8, 3, 40, 0, 0),
        ],
        _ => vec![],
    }
}

impl Game {
    pub fn wi_start(&mut self) {
        let mut w = WiData::default();
        w.dofrags = self.ui.wi.dofrags;
        w.pointeron = self.ui.wi.pointeron;
        if self.wminfo.maxkills == 0 { self.wminfo.maxkills = 1; }
        if self.wminfo.maxitems == 0 { self.wminfo.maxitems = 1; }
        if self.wminfo.maxsecret == 0 { self.wminfo.maxsecret = 1; }
        w.epsd = self.wminfo.epsd;
        if self.version < GameVersion::Ultimate && w.epsd > 2 { w.epsd -= 3; }
        self.ui.wi = w;
        if self.opts.deathmatch != 0 {
            let wi = &mut self.ui.wi;
            wi.state = WiState::StatCount;
            wi.sp_state = 1;
            wi.cnt_pause = 35;
            wi.dm_frags = [[0; 4]; 4];
            wi.dm_totals = [0; 4];
        } else if self.opts.netgame {
            let wi = &mut self.ui.wi;
            wi.state = WiState::StatCount;
            wi.sp_state = 1;
            wi.cnt_pause = 35;
            let mut sum = wi.dofrags;
            for i in 0..4 {
                if !self.wminfo.plyr[i].in_ { continue; }
                sum += self.frag_sum(i);
            }
            let wi = &mut self.ui.wi;
            wi.cnt_kills = [0; 4];
            wi.cnt_items = [0; 4];
            wi.cnt_secret = [0; 4];
            wi.cnt_frags = [0; 4];
            wi.dofrags = (sum != 0) as i32;
        } else {
            let wi = &mut self.ui.wi;
            wi.state = WiState::StatCount;
            wi.sp_state = 1;
            wi.cnt_kills[0] = -1;
            wi.cnt_items[0] = -1;
            wi.cnt_secret[0] = -1;
            wi.cnt_time = -1;
            wi.cnt_par = -1;
            wi.cnt_pause = 35;
        }
        self.wi_init_animated_back();
    }

    pub fn frag_sum(&self, i: usize) -> i32 {
        let mut frags = 0;
        for j in 0..4 {
            if self.wminfo.plyr[j].in_ && i != j { frags += self.wminfo.plyr[i].frags[j]; }
        }
        frags - self.wminfo.plyr[i].frags[i]
    }

    fn wi_init_animated_back(&mut self) {
        if self.mode == GameMode::Commercial || self.ui.wi.epsd > 2 { self.ui.wi.anims.clear(); return; }
        let mut anims = episode_anims(self.ui.wi.epsd);
        let bcnt = self.ui.wi.bcnt;
        for a in anims.iter_mut() {
            a.ctr = -1;
            if a.always {
                a.nexttic = bcnt + 1 + (self.rng.m_random() % a.period);
            } else {
                a.nexttic = bcnt + 1;
            }
        }
        self.ui.wi.anims = anims;
    }

    fn wi_update_animated_back(&mut self) {
        if self.mode == GameMode::Commercial || self.ui.wi.epsd > 2 { return; }
        let next = self.wminfo.next;
        let wi = &mut self.ui.wi;
        let state = wi.state;
        let bcnt = wi.bcnt;
        for (i, a) in wi.anims.iter_mut().enumerate() {
            if bcnt == a.nexttic {
                if a.always {
                    a.ctr += 1;
                    if a.ctr >= a.nanims { a.ctr = 0; }
                    a.nexttic = bcnt + a.period;
                } else if !(state == WiState::StatCount && i == 7) && next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims { a.ctr -= 1; }
                    a.nexttic = bcnt + a.period;
                }
            }
        }
    }

    fn wi_init_show_next_loc(&mut self) {
        let wi = &mut self.ui.wi;
        wi.state = WiState::ShowNextLoc;
        wi.accelerate = false;
        wi.cnt = 4 * 35;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        let wi = &mut self.ui.wi;
        wi.state = WiState::NoState;
        wi.accelerate = false;
        wi.cnt = 10;
    }

    fn wi_after_stats(&mut self) {
        if self.mode == GameMode::Commercial { self.wi_init_no_state(); } else { self.wi_init_show_next_loc(); }
    }

    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            if self.mode == GameMode::Commercial { self.change_music(MUS_DM2INT, true); } else { self.change_music(MUS_INTER, true); }
        }
        // buttons
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown { self.ui.wi.accelerate = true; }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown { self.ui.wi.accelerate = true; }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
        match self.ui.wi.state {
            WiState::StatCount => {
                if self.opts.deathmatch != 0 { self.wi_update_dm_stats(); }
                else if self.opts.netgame { self.wi_update_net_stats(); }
                else { self.wi_update_stats(); }
            }
            WiState::ShowNextLoc => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 || self.ui.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.ui.wi.pointeron = (self.ui.wi.cnt & 31) < 20;
                }
            }
            WiState::NoState => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wminfo.pnum;
        let pl = self.wminfo.plyr[me].clone();
        let (mk, mi, ms) = (self.wminfo.maxkills, self.wminfo.maxitems, self.wminfo.maxsecret);
        let gk = pl.skills * 100 / mk;
        let gi = pl.sitems * 100 / mi;
        let gs = pl.ssecret * 100 / ms;
        let gt = pl.stime / 35;
        let gp = self.wminfo.partime / 35;
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 10 {
            let wi = &mut self.ui.wi;
            wi.accelerate = false;
            wi.cnt_kills[0] = gk;
            wi.cnt_items[0] = gi;
            wi.cnt_secret[0] = gs;
            wi.cnt_time = gt;
            wi.cnt_par = gp;
            wi.sp_state = 10;
            self.start_sound(SoundOrigin::None, SFX_BAREXP);
        }
        let bcnt = self.ui.wi.bcnt;
        let sp = self.ui.wi.sp_state;
        if sp == 2 || sp == 4 || sp == 6 {
            let goal = if sp == 2 { gk } else if sp == 4 { gi } else { gs };
            let wi = &mut self.ui.wi;
            let c = if sp == 2 { &mut wi.cnt_kills[0] } else if sp == 4 { &mut wi.cnt_items[0] } else { &mut wi.cnt_secret[0] };
            *c += 2;
            let done = *c >= goal;
            if done { *c = goal; }
            if bcnt & 3 == 0 { self.start_sound(SoundOrigin::None, SFX_PISTOL); }
            if done {
                self.start_sound(SoundOrigin::None, SFX_BAREXP);
                self.ui.wi.sp_state += 1;
            }
        } else if sp == 8 {
            if bcnt & 3 == 0 { self.start_sound(SoundOrigin::None, SFX_PISTOL); }
            let wi = &mut self.ui.wi;
            wi.cnt_time += 3;
            if wi.cnt_time >= gt { wi.cnt_time = gt; }
            wi.cnt_par += 3;
            if wi.cnt_par >= gp {
                wi.cnt_par = gp;
                if wi.cnt_time >= gt {
                    wi.sp_state += 1;
                    self.start_sound(SoundOrigin::None, SFX_BAREXP);
                }
            }
        } else if sp == 10 {
            if self.ui.wi.accelerate {
                self.start_sound(SoundOrigin::None, SFX_SGCOCK);
                self.wi_after_stats();
            }
        } else if sp & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.sp_state += 1;
                self.ui.wi.cnt_pause = 35;
            }
        }
    }

    fn wi_update_net_stats(&mut self) {
        self.wi_update_animated_back();
        let (mk, mi, ms) = (self.wminfo.maxkills, self.wminfo.maxitems, self.wminfo.maxsecret);
        let ing: Vec<bool> = (0..4).map(|i| self.wminfo.plyr[i].in_).collect();
        let goals: Vec<[i32; 4]> = (0..4)
            .map(|i| {
                let p = &self.wminfo.plyr[i];
                [p.skills * 100 / mk, p.sitems * 100 / mi, p.ssecret * 100 / ms, self.frag_sum(i)]
            })
            .collect();
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 10 {
            let wi = &mut self.ui.wi;
            wi.accelerate = false;
            for i in 0..4 {
                if !ing[i] { continue; }
                wi.cnt_kills[i] = goals[i][0];
                wi.cnt_items[i] = goals[i][1];
                wi.cnt_secret[i] = goals[i][2];
                if wi.dofrags != 0 { wi.cnt_frags[i] = goals[i][3]; }
            }
            wi.sp_state = 10;
            self.start_sound(SoundOrigin::None, SFX_BAREXP);
        }
        let bcnt = self.ui.wi.bcnt;
        let sp = self.ui.wi.sp_state;
        if sp == 2 || sp == 4 || sp == 6 {
            if bcnt & 3 == 0 { self.start_sound(SoundOrigin::None, SFX_PISTOL); }
            let k = (sp / 2 - 1) as usize;
            let mut still = false;
            let wi = &mut self.ui.wi;
            for i in 0..4 {
                if !ing[i] { continue; }
                let c = match k { 0 => &mut wi.cnt_kills[i], 1 => &mut wi.cnt_items[i], _ => &mut wi.cnt_secret[i] };
                *c += 2;
                if *c >= goals[i][k] { *c = goals[i][k]; } else { still = true; }
            }
            if !still {
                self.start_sound(SoundOrigin::None, SFX_BAREXP);
                let wi = &mut self.ui.wi;
                if sp == 6 { wi.sp_state += 1 + 2 * (wi.dofrags == 0) as i32; } else { wi.sp_state += 1; }
            }
        } else if sp == 8 {
            if bcnt & 3 == 0 { self.start_sound(SoundOrigin::None, SFX_PISTOL); }
            let mut still = false;
            let wi = &mut self.ui.wi;
            for i in 0..4 {
                if !ing[i] { continue; }
                wi.cnt_frags[i] += 1;
                if wi.cnt_frags[i] >= goals[i][3] { wi.cnt_frags[i] = goals[i][3]; } else { still = true; }
            }
            if !still {
                self.start_sound(SoundOrigin::None, SFX_PLDETH);
                self.ui.wi.sp_state += 1;
            }
        } else if sp == 10 {
            if self.ui.wi.accelerate {
                self.start_sound(SoundOrigin::None, SFX_SGCOCK);
                self.wi_after_stats();
            }
        } else if sp & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.sp_state += 1;
                self.ui.wi.cnt_pause = 35;
            }
        }
    }

    fn wi_update_dm_stats(&mut self) {
        self.wi_update_animated_back();
        let ing: Vec<bool> = (0..4).map(|i| self.wminfo.plyr[i].in_).collect();
        let sums: Vec<i32> = (0..4).map(|i| self.frag_sum(i)).collect();
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 4 {
            let wi = &mut self.ui.wi;
            wi.accelerate = false;
            for i in 0..4 {
                if !ing[i] { continue; }
                for j in 0..4 { if ing[j] { wi.dm_frags[i][j] = self.wminfo.plyr[i].frags[j]; } }
                wi.dm_totals[i] = sums[i];
            }
            wi.sp_state = 4;
            self.start_sound(SoundOrigin::None, SFX_BAREXP);
        }
        let bcnt = self.ui.wi.bcnt;
        let sp = self.ui.wi.sp_state;
        if sp == 2 {
            if bcnt & 3 == 0 { self.start_sound(SoundOrigin::None, SFX_PISTOL); }
            let mut still = false;
            let wi = &mut self.ui.wi;
            for i in 0..4 {
                if !ing[i] { continue; }
                for j in 0..4 {
                    let goal = self.wminfo.plyr[i].frags[j];
                    if ing[j] && wi.dm_frags[i][j] != goal {
                        if goal < 0 { wi.dm_frags[i][j] -= 1; } else { wi.dm_frags[i][j] += 1; }
                        wi.dm_frags[i][j] = wi.dm_frags[i][j].clamp(-99, 99);
                        still = true;
                    }
                }
                wi.dm_totals[i] = sums[i].clamp(-99, 99);
            }
            if !still {
                self.start_sound(SoundOrigin::None, SFX_BAREXP);
                self.ui.wi.sp_state += 1;
            }
        } else if sp == 4 {
            if self.ui.wi.accelerate {
                self.start_sound(SoundOrigin::None, SFX_SLOP);
                self.wi_after_stats();
            }
        } else if sp & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.sp_state += 1;
                self.ui.wi.cnt_pause = 35;
            }
        }
    }
}
