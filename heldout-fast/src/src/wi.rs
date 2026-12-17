// Intermission logic (spec 10 §5)
use crate::game::Game;
use crate::tables::sfx;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum WiPhase { #[default] StatCount, ShowNextLoc, NoState }

#[derive(Clone, Copy, Default)]
pub struct Anim { pub kind: u8, pub period: i32, pub nanims: i32, pub x: i32, pub y: i32, pub data1: i32, pub nexttic: i32, pub ctr: i32 }

#[derive(Clone, Default)]
pub struct WiState {
    pub state: WiPhase,
    pub acceleratestage: bool,
    pub bcnt: i32,
    pub cnt: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub cnt_pause: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dofrags: i32,
    pub snl_pointeron: bool,
    pub anims: Vec<Anim>,
}

const ANIM_ALWAYS: u8 = 0;
const ANIM_LEVEL: u8 = 2;

fn epsd_anims(epsd: i32) -> Vec<Anim> {
    let a = |kind, period, nanims, x, y, data1| Anim { kind, period, nanims, x, y, data1, nexttic: 0, ctr: -1 };
    match epsd {
        0 => vec![
            a(ANIM_ALWAYS, 11, 3, 224, 104, 0), a(ANIM_ALWAYS, 11, 3, 184, 160, 0), a(ANIM_ALWAYS, 11, 3, 112, 136, 0),
            a(ANIM_ALWAYS, 11, 3, 72, 112, 0), a(ANIM_ALWAYS, 11, 3, 88, 96, 0), a(ANIM_ALWAYS, 11, 3, 64, 48, 0),
            a(ANIM_ALWAYS, 11, 3, 192, 40, 0), a(ANIM_ALWAYS, 11, 3, 136, 16, 0), a(ANIM_ALWAYS, 11, 3, 80, 16, 0),
            a(ANIM_ALWAYS, 11, 3, 64, 24, 0),
        ],
        1 => vec![
            a(ANIM_LEVEL, 11, 1, 128, 136, 1), a(ANIM_LEVEL, 11, 1, 128, 136, 2), a(ANIM_LEVEL, 11, 1, 128, 136, 3),
            a(ANIM_LEVEL, 11, 1, 128, 136, 4), a(ANIM_LEVEL, 11, 1, 128, 136, 5), a(ANIM_LEVEL, 11, 1, 128, 136, 6),
            a(ANIM_LEVEL, 11, 1, 128, 136, 7), a(ANIM_LEVEL, 11, 3, 192, 144, 8), a(ANIM_LEVEL, 11, 1, 128, 136, 8),
        ],
        2 => vec![
            a(ANIM_ALWAYS, 11, 3, 104, 168, 0), a(ANIM_ALWAYS, 11, 3, 40, 136, 0), a(ANIM_ALWAYS, 11, 3, 160, 96, 0),
            a(ANIM_ALWAYS, 11, 3, 104, 80, 0), a(ANIM_ALWAYS, 11, 3, 120, 32, 0), a(ANIM_ALWAYS, 8, 3, 40, 0, 0),
        ],
        _ => vec![],
    }
}

impl Game {
    fn wi_init_animated_back(&mut self) {
        if self.commercial || self.wminfo.epsd > 2 { self.wi.anims.clear(); return; }
        self.wi.anims = epsd_anims(self.wminfo.epsd);
        for i in 0..self.wi.anims.len() {
            let a = self.wi.anims[i];
            let nt = if a.kind == ANIM_ALWAYS { self.wi.bcnt + 1 + (self.m_random() % a.period) } else { self.wi.bcnt + 1 };
            self.wi.anims[i].ctr = -1;
            self.wi.anims[i].nexttic = nt;
        }
    }

    fn wi_update_animated_back(&mut self) {
        if self.commercial || self.wminfo.epsd > 2 { return; }
        let bcnt = self.wi.bcnt;
        let state = self.wi.state;
        let next = self.wminfo.next;
        for (i, a) in self.wi.anims.iter_mut().enumerate() {
            if bcnt == a.nexttic {
                if a.kind == ANIM_ALWAYS {
                    a.ctr += 1;
                    if a.ctr >= a.nanims { a.ctr = 0; }
                    a.nexttic = bcnt + a.period;
                } else if !(state == WiPhase::StatCount && i == 7) && next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims { a.ctr -= 1; }
                    a.nexttic = bcnt + a.period;
                }
            }
        }
    }

    pub fn wi_start(&mut self) {
        self.wi.acceleratestage = false;
        self.wi.cnt = 0;
        self.wi.bcnt = 0;
        if self.wminfo.maxkills == 0 { self.wminfo.maxkills = 1; }
        if self.wminfo.maxitems == 0 { self.wminfo.maxitems = 1; }
        if self.wminfo.maxsecret == 0 { self.wminfo.maxsecret = 1; }
        self.wi.state = WiPhase::StatCount;
        if self.deathmatch != 0 {
            self.wi.ng_state = 1; // deathmatch stats approximated by netgame flow
            self.wi.cnt_pause = 35;
            self.wi_init_animated_back();
        } else if self.netgame {
            self.wi.ng_state = 1;
            self.wi.cnt_pause = 35;
            for i in 0..4 {
                if !self.playeringame[i] { continue; }
                self.wi.cnt_kills[i] = 0; self.wi.cnt_items[i] = 0; self.wi.cnt_secret[i] = 0; self.wi.cnt_frags[i] = 0;
                self.wi.dofrags += self.wi_frag_sum(i);
            }
            self.wi.dofrags = (self.wi.dofrags != 0) as i32;
            self.wi_init_animated_back();
        } else {
            self.wi.sp_state = 1;
            self.wi.cnt_kills[0] = -1; self.wi.cnt_items[0] = -1; self.wi.cnt_secret[0] = -1;
            self.wi.cnt_time = -1; self.wi.cnt_par = -1;
            self.wi.cnt_pause = 35;
            self.wi_init_animated_back();
        }
    }

    pub fn wi_frag_sum(&self, pn: usize) -> i32 {
        let mut f = 0;
        for i in 0..4 {
            if self.playeringame[i] && i != pn { f += self.wminfo.plyr[pn].frags[i]; }
        }
        f - self.wminfo.plyr[pn].frags[pn]
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & crate::defs::BT_ATTACK != 0 {
                if !p.attackdown { self.wi.acceleratestage = true; }
                p.attackdown = true;
            } else { p.attackdown = false; }
            if b & crate::defs::BT_USE != 0 {
                if !p.usedown { self.wi.acceleratestage = true; }
                p.usedown = true;
            } else { p.usedown = false; }
        }
        match self.wi.state {
            WiPhase::StatCount => {
                if self.netgame || self.deathmatch != 0 { self.wi_update_netgame_stats(); } else { self.wi_update_stats(); }
            }
            WiPhase::ShowNextLoc => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.acceleratestage { self.wi_init_no_state(); }
                else { self.wi.snl_pointeron = (self.wi.cnt & 31) < 20; }
            }
            WiPhase::NoState => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 { self.world_done(); }
            }
        }
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WiPhase::NoState;
        self.wi.acceleratestage = false;
        self.wi.cnt = 10;
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.state = WiPhase::ShowNextLoc;
        self.wi.acceleratestage = false;
        self.wi.cnt = 4 * 35;
        self.wi_init_animated_back();
    }

    fn wi_after_stats(&mut self) {
        self.start_sound_global(sfx::SGCOCK);
        if self.commercial { self.wi_init_no_state(); } else { self.wi_init_show_next_loc(); }
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wminfo.pnum;
        let pl = &self.wminfo.plyr[me];
        let gk = pl.skills * 100 / self.wminfo.maxkills;
        let gi = pl.sitems * 100 / self.wminfo.maxitems;
        let gs = pl.ssecret * 100 / self.wminfo.maxsecret;
        let gt = pl.stime / 35;
        let gp = self.wminfo.partime / 35;
        let w = &mut self.wi;
        if w.acceleratestage && w.sp_state != 10 {
            w.acceleratestage = false;
            w.cnt_kills[0] = gk; w.cnt_items[0] = gi; w.cnt_secret[0] = gs;
            w.cnt_time = gt; w.cnt_par = gp;
            w.sp_state = 10;
            self.start_sound_global(sfx::BAREXP);
        }
        let bc = self.wi.bcnt;
        match self.wi.sp_state {
            2 | 4 | 6 => {
                let (cnt, goal) = match self.wi.sp_state { 2 => (&mut self.wi.cnt_kills[0], gk), 4 => (&mut self.wi.cnt_items[0], gi), _ => (&mut self.wi.cnt_secret[0], gs) };
                *cnt += 2;
                let done = *cnt >= goal;
                if done { *cnt = goal; }
                if bc & 3 == 0 { self.start_sound_global(sfx::PISTOL); }
                if done { self.start_sound_global(sfx::BAREXP); self.wi.sp_state += 1; }
            }
            8 => {
                if bc & 3 == 0 { self.start_sound_global(sfx::PISTOL); }
                let w = &mut self.wi;
                w.cnt_time += 3;
                if w.cnt_time >= gt { w.cnt_time = gt; }
                w.cnt_par += 3;
                if w.cnt_par >= gp {
                    w.cnt_par = gp;
                    if w.cnt_time >= gt {
                        w.sp_state += 1;
                        self.start_sound_global(sfx::BAREXP);
                    }
                }
            }
            10 => { if self.wi.acceleratestage { self.wi_after_stats(); } }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 { self.wi.sp_state += 1; self.wi.cnt_pause = 35; }
            }
            _ => {}
        }
    }

    fn wi_update_netgame_stats(&mut self) {
        self.wi_update_animated_back();
        let mut goals = [[0i32; 4]; 4];
        for i in 0..4 {
            let pl = &self.wminfo.plyr[i];
            goals[i] = [pl.skills * 100 / self.wminfo.maxkills, pl.sitems * 100 / self.wminfo.maxitems, pl.ssecret * 100 / self.wminfo.maxsecret, 0];
        }
        let fsum: Vec<i32> = (0..4).map(|i| self.wi_frag_sum(i)).collect();
        if self.wi.acceleratestage && self.wi.ng_state != 10 {
            self.wi.acceleratestage = false;
            for i in 0..4 {
                if !self.playeringame[i] { continue; }
                self.wi.cnt_kills[i] = goals[i][0];
                self.wi.cnt_items[i] = goals[i][1];
                self.wi.cnt_secret[i] = goals[i][2];
                if self.wi.dofrags != 0 { self.wi.cnt_frags[i] = fsum[i]; }
            }
            self.start_sound_global(sfx::BAREXP);
            self.wi.ng_state = 10;
        }
        let bc = self.wi.bcnt;
        match self.wi.ng_state {
            2 | 4 | 6 => {
                if bc & 3 == 0 { self.start_sound_global(sfx::PISTOL); }
                let k = (self.wi.ng_state / 2 - 1) as usize;
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] { continue; }
                    let c = match k { 0 => &mut self.wi.cnt_kills[i], 1 => &mut self.wi.cnt_items[i], _ => &mut self.wi.cnt_secret[i] };
                    *c += 2;
                    if *c >= goals[i][k] { *c = goals[i][k]; } else { still = true; }
                }
                if !still {
                    self.start_sound_global(sfx::BAREXP);
                    if k == 2 { self.wi.ng_state += 1 + 2 * (self.wi.dofrags == 0) as i32; } else { self.wi.ng_state += 1; }
                }
            }
            8 => {
                if bc & 3 == 0 { self.start_sound_global(sfx::PISTOL); }
                let mut still = false;
                for i in 0..4 {
                    if !self.playeringame[i] { continue; }
                    self.wi.cnt_frags[i] += 1;
                    if self.wi.cnt_frags[i] >= fsum[i] { self.wi.cnt_frags[i] = fsum[i]; } else { still = true; }
                }
                if !still { self.start_sound_global(sfx::PLDETH); self.wi.ng_state += 1; }
            }
            10 => { if self.wi.acceleratestage { self.wi_after_stats(); } }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 { self.wi.ng_state += 1; self.wi.cnt_pause = 35; }
            }
            _ => {}
        }
    }
}
