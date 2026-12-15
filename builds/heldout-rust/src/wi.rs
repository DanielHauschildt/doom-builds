// Intermission screen logic (wi_stuff.c), spec ch10 §10.5
use crate::defs::*;
use crate::game::*;
use crate::info::*;

pub const WI_STATCOUNT: i32 = 0;
pub const WI_SHOWNEXTLOC: i32 = 1;
pub const WI_NOSTATE: i32 = 2;

pub const ANIM_ALWAYS: i32 = 0;
pub const ANIM_RANDOM: i32 = 1;
pub const ANIM_LEVEL: i32 = 2;

#[derive(Clone, Default, Debug)]
pub struct WiAnim {
    pub type_: i32,
    pub period: i32,
    pub nanims: i32,
    pub loc: (i32, i32),
    pub data1: i32,
    pub data2: i32,
    pub nexttic: i32,
    pub ctr: i32,
}

#[derive(Clone, Default, Debug)]
pub struct WiState {
    pub wbs: WbStart,
    pub state: i32,
    pub acceleratestage: i32,
    pub cnt: i32,
    pub bcnt: i32,
    pub me: usize,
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
    pub dofrags: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub snl_pointeron: bool,
    pub anims: Vec<WiAnim>,
    pub start_serial: u32,
}

const PERIOD3: i32 = 35 / 3;

pub fn anim_table(epsd: i32) -> Vec<WiAnim> {
    let a = |type_: i32, period: i32, nanims: i32, x: i32, y: i32, data1: i32| WiAnim { type_, period, nanims, loc: (x, y), data1, ..Default::default() };
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter().map(|&(x, y)| a(ANIM_ALWAYS, PERIOD3, 3, x, y, 0)).collect(),
        1 => {
            let mut v: Vec<WiAnim> = (1..=7).map(|d| a(ANIM_LEVEL, PERIOD3, 1, 128, 136, d)).collect();
            v.push(a(ANIM_LEVEL, PERIOD3, 3, 192, 144, 8));
            v.push(a(ANIM_LEVEL, PERIOD3, 1, 128, 136, 8));
            v
        }
        2 => {
            let mut v: Vec<WiAnim> = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32)]
                .iter().map(|&(x, y)| a(ANIM_ALWAYS, PERIOD3, 3, x, y, 0)).collect();
            v.push(a(ANIM_ALWAYS, 35 / 4, 3, 40, 0, 0));
            v
        }
        _ => Vec::new(),
    }
}

impl Game {
    fn wi_sound(&mut self, sfx: i32) { self.start_sound(SoundOrigin::None, sfx); }

    fn wi_has_anims(&self) -> bool {
        self.gamemode != GameMode::Commercial && self.wi.wbs.epsd <= 2
    }

    fn wi_init_animated_back(&mut self) {
        if !self.wi_has_anims() { return; }
        let bcnt = self.wi.bcnt;
        for i in 0..self.wi.anims.len() {
            self.wi.anims[i].ctr = -1;
            let a = self.wi.anims[i].clone();
            let nt = match a.type_ {
                ANIM_ALWAYS => bcnt + 1 + (self.m_random() % a.period),
                ANIM_RANDOM => bcnt + 1 + a.data2 + (self.m_random() % a.data1),
                _ => bcnt + 1,
            };
            self.wi.anims[i].nexttic = nt;
        }
    }

    fn wi_update_animated_back(&mut self) {
        if !self.wi_has_anims() { return; }
        let bcnt = self.wi.bcnt;
        for i in 0..self.wi.anims.len() {
            if bcnt != self.wi.anims[i].nexttic { continue; }
            let a = self.wi.anims[i].clone();
            match a.type_ {
                ANIM_ALWAYS => {
                    let mut c = a.ctr + 1;
                    if c >= a.nanims { c = 0; }
                    self.wi.anims[i].ctr = c;
                    self.wi.anims[i].nexttic = bcnt + a.period;
                }
                ANIM_RANDOM => {
                    let c = a.ctr + 1;
                    if c == a.nanims {
                        self.wi.anims[i].ctr = -1;
                        self.wi.anims[i].nexttic = bcnt + a.data2 + (self.m_random() % a.data1);
                    } else {
                        self.wi.anims[i].ctr = c;
                        self.wi.anims[i].nexttic = bcnt + a.period;
                    }
                }
                _ => {
                    if !(self.wi.state == WI_STATCOUNT && i == 7) && self.wi.wbs.next == a.data1 {
                        let mut c = a.ctr + 1;
                        if c == a.nanims { c -= 1; }
                        self.wi.anims[i].ctr = c;
                        self.wi.anims[i].nexttic = bcnt + a.period;
                    }
                }
            }
        }
    }

    pub fn wi_start(&mut self) {
        self.wi.start_serial = self.wi.start_serial.wrapping_add(1);
        self.wi.wbs = self.wminfo.clone();
        self.wi.acceleratestage = 0;
        self.wi.cnt = 0;
        self.wi.bcnt = 0;
        self.wi.me = self.wi.wbs.pnum;
        if self.wi.wbs.maxkills == 0 { self.wi.wbs.maxkills = 1; }
        if self.wi.wbs.maxitems == 0 { self.wi.wbs.maxitems = 1; }
        if self.wi.wbs.maxsecret == 0 { self.wi.wbs.maxsecret = 1; }
        if self.gamemode != GameMode::Retail && self.wi.wbs.epsd > 2 { self.wi.wbs.epsd -= 3; }
        self.wi.anims = if self.gamemode == GameMode::Commercial { Vec::new() } else { anim_table(self.wi.wbs.epsd) };
        if self.deathmatch != 0 { self.wi_init_deathmatch_stats(); }
        else if self.netgame { self.wi_init_netgame_stats(); }
        else { self.wi_init_stats(); }
    }

    fn wi_init_stats(&mut self) {
        self.wi.state = WI_STATCOUNT;
        self.wi.acceleratestage = 0;
        self.wi.sp_state = 1;
        self.wi.cnt_kills[0] = -1; self.wi.cnt_items[0] = -1; self.wi.cnt_secret[0] = -1;
        self.wi.cnt_time = -1; self.wi.cnt_par = -1;
        self.wi.cnt_pause = 35;
        self.wi_init_animated_back();
    }

    fn wi_targets(&self, i: usize) -> (i32, i32, i32) {
        let w = &self.wi.wbs;
        let p = &w.plyr[i];
        (p.skills * 100 / w.maxkills, p.sitems * 100 / w.maxitems, p.ssecret * 100 / w.maxsecret)
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.wi.me;
        let (k, it, s) = self.wi_targets(me);
        let t = self.wi.wbs.plyr[me].stime / 35;
        let p = self.wi.wbs.partime / 35;
        if self.wi.acceleratestage != 0 && self.wi.sp_state != 10 {
            self.wi.acceleratestage = 0;
            self.wi.cnt_kills[0] = k; self.wi.cnt_items[0] = it; self.wi.cnt_secret[0] = s;
            self.wi.cnt_time = t; self.wi.cnt_par = p;
            self.wi_sound(sfx_barexp);
            self.wi.sp_state = 10;
        }
        match self.wi.sp_state {
            2 | 4 | 6 => {
                let target = match self.wi.sp_state { 2 => k, 4 => it, _ => s };
                let c = match self.wi.sp_state { 2 => &mut self.wi.cnt_kills[0], 4 => &mut self.wi.cnt_items[0], _ => &mut self.wi.cnt_secret[0] };
                *c += 2;
                let done = *c >= target;
                if done { *c = target; }
                if self.wi.bcnt & 3 == 0 { self.wi_sound(sfx_pistol); }
                if done { self.wi_sound(sfx_barexp); self.wi.sp_state += 1; }
            }
            8 => {
                if self.wi.bcnt & 3 == 0 { self.wi_sound(sfx_pistol); }
                self.wi.cnt_time += 3;
                if self.wi.cnt_time >= t { self.wi.cnt_time = t; }
                self.wi.cnt_par += 3;
                if self.wi.cnt_par >= p {
                    self.wi.cnt_par = p;
                    if self.wi.cnt_time >= t { self.wi_sound(sfx_barexp); self.wi.sp_state += 1; }
                }
            }
            10 => {
                if self.wi.acceleratestage != 0 {
                    self.wi_sound(sfx_sgcock);
                    if self.gamemode == GameMode::Commercial { self.wi_init_no_state(); } else { self.wi_init_show_next_loc(); }
                }
            }
            sp if sp & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 { self.wi.sp_state += 1; self.wi.cnt_pause = 35; }
            }
            _ => {}
        }
    }

    fn wi_frag_sum(&self, p: usize) -> i32 {
        let mut frags = 0;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && i != p { frags += self.wi.wbs.plyr[p].frags[i]; }
        }
        frags - self.wi.wbs.plyr[p].frags[p]
    }

    fn wi_init_netgame_stats(&mut self) {
        self.wi.state = WI_STATCOUNT;
        self.wi.acceleratestage = 0;
        self.wi.ng_state = 1;
        self.wi.cnt_pause = 35;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            self.wi.cnt_kills[i] = 0; self.wi.cnt_items[i] = 0; self.wi.cnt_secret[i] = 0; self.wi.cnt_frags[i] = 0;
            self.wi.dofrags += self.wi_frag_sum(i);
        }
        self.wi.dofrags = (self.wi.dofrags != 0) as i32;
        self.wi_init_animated_back();
    }

    fn wi_update_netgame_stats(&mut self) {
        self.wi_update_animated_back();
        if self.wi.acceleratestage != 0 && self.wi.ng_state != 10 {
            self.wi.acceleratestage = 0;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] { continue; }
                let (k, it, s) = self.wi_targets(i);
                self.wi.cnt_kills[i] = k; self.wi.cnt_items[i] = it; self.wi.cnt_secret[i] = s;
                if self.wi.dofrags != 0 { self.wi.cnt_frags[i] = self.wi_frag_sum(i); }
            }
            self.wi_sound(sfx_barexp);
            self.wi.ng_state = 10;
        }
        match self.wi.ng_state {
            2 | 4 | 6 => {
                if self.wi.bcnt & 3 == 0 { self.wi_sound(sfx_pistol); }
                let mut stillticking = false;
                let st = self.wi.ng_state;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] { continue; }
                    let (k, it, s) = self.wi_targets(i);
                    let (c, t) = match st { 2 => (&mut self.wi.cnt_kills[i], k), 4 => (&mut self.wi.cnt_items[i], it), _ => (&mut self.wi.cnt_secret[i], s) };
                    *c += 2;
                    if *c >= t { *c = t; } else { stillticking = true; }
                }
                if !stillticking {
                    self.wi_sound(sfx_barexp);
                    if st == 6 { self.wi.ng_state += 1 + 2 * (self.wi.dofrags == 0) as i32; } else { self.wi.ng_state += 1; }
                }
            }
            8 => {
                if self.wi.bcnt & 3 == 0 { self.wi_sound(sfx_pistol); }
                let mut stillticking = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] { continue; }
                    self.wi.cnt_frags[i] += 1;
                    let fsum = self.wi_frag_sum(i);
                    if self.wi.cnt_frags[i] >= fsum { self.wi.cnt_frags[i] = fsum; } else { stillticking = true; }
                }
                if !stillticking { self.wi_sound(sfx_pldeth); self.wi.ng_state += 1; }
            }
            10 => {
                if self.wi.acceleratestage != 0 {
                    self.wi_sound(sfx_sgcock);
                    if self.gamemode == GameMode::Commercial { self.wi_init_no_state(); } else { self.wi_init_show_next_loc(); }
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 { self.wi.ng_state += 1; self.wi.cnt_pause = 35; }
            }
            _ => {}
        }
    }

    fn wi_init_deathmatch_stats(&mut self) {
        self.wi.state = WI_STATCOUNT;
        self.wi.acceleratestage = 0;
        self.wi.dm_state = 1;
        self.wi.cnt_pause = 35;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                for j in 0..MAXPLAYERS { if self.playeringame[j] { self.wi.dm_frags[i][j] = 0; } }
                self.wi.dm_totals[i] = 0;
            }
        }
        self.wi_init_animated_back();
    }

    fn wi_update_deathmatch_stats(&mut self) {
        self.wi_update_animated_back();
        if self.wi.acceleratestage != 0 && self.wi.dm_state != 4 {
            self.wi.acceleratestage = 0;
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    for j in 0..MAXPLAYERS { if self.playeringame[j] { self.wi.dm_frags[i][j] = self.wi.wbs.plyr[i].frags[j]; } }
                    self.wi.dm_totals[i] = self.wi_frag_sum(i);
                }
            }
            self.wi_sound(sfx_barexp);
            self.wi.dm_state = 4;
        }
        match self.wi.dm_state {
            2 => {
                if self.wi.bcnt & 3 == 0 { self.wi_sound(sfx_pistol); }
                let mut stillticking = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] { continue; }
                    for j in 0..MAXPLAYERS {
                        if self.playeringame[j] && self.wi.dm_frags[i][j] != self.wi.wbs.plyr[i].frags[j] {
                            if self.wi.wbs.plyr[i].frags[j] < 0 { self.wi.dm_frags[i][j] -= 1; } else { self.wi.dm_frags[i][j] += 1; }
                            self.wi.dm_frags[i][j] = self.wi.dm_frags[i][j].clamp(-99, 99);
                            stillticking = true;
                        }
                    }
                    self.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
                }
                if !stillticking { self.wi_sound(sfx_barexp); self.wi.dm_state += 1; }
            }
            4 => {
                if self.wi.acceleratestage != 0 {
                    self.wi_sound(sfx_slop);
                    if self.gamemode == GameMode::Commercial { self.wi_init_no_state(); } else { self.wi_init_show_next_loc(); }
                }
            }
            s if s & 1 != 0 => {
                self.wi.cnt_pause -= 1;
                if self.wi.cnt_pause == 0 { self.wi.dm_state += 1; self.wi.cnt_pause = 35; }
            }
            _ => {}
        }
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.state = WI_SHOWNEXTLOC;
        self.wi.acceleratestage = 0;
        self.wi.cnt = 4 * 35;
        self.wi_init_animated_back();
    }

    fn wi_update_show_next_loc(&mut self) {
        self.wi_update_animated_back();
        self.wi.cnt -= 1;
        if self.wi.cnt == 0 || self.wi.acceleratestage != 0 {
            self.wi_init_no_state();
        } else {
            self.wi.snl_pointeron = (self.wi.cnt & 31) < 20;
        }
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WI_NOSTATE;
        self.wi.acceleratestage = 0;
        self.wi.cnt = 10;
    }

    fn wi_update_no_state(&mut self) {
        self.wi_update_animated_back();
        self.wi.cnt -= 1;
        if self.wi.cnt == 0 {
            self.g_world_done();
        }
    }

    fn wi_check_for_accelerate(&mut self) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            if b & BT_ATTACK != 0 {
                if !self.players[i].attackdown { self.wi.acceleratestage = 1; }
                self.players[i].attackdown = true;
            } else {
                self.players[i].attackdown = false;
            }
            if b & BT_USE != 0 {
                if !self.players[i].usedown { self.wi.acceleratestage = 1; }
                self.players[i].usedown = true;
            } else {
                self.players[i].usedown = false;
            }
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            let m = if self.gamemode == GameMode::Commercial { mus_dm2int } else { mus_inter };
            self.s_change_music(m, true);
        }
        self.wi_check_for_accelerate();
        match self.wi.state {
            WI_STATCOUNT => {
                if self.deathmatch != 0 { self.wi_update_deathmatch_stats(); }
                else if self.netgame { self.wi_update_netgame_stats(); }
                else { self.wi_update_stats(); }
            }
            WI_SHOWNEXTLOC => self.wi_update_show_next_loc(),
            _ => self.wi_update_no_state(),
        }
    }
}
