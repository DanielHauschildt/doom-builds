//! Intermission (chapter 10 §5). Drawing is in `crate::draw::ui::wi`.
use crate::game::defs::*;
use crate::game::sound::sfx;
use crate::game::{Game, GameMode, GameVersion};

#[derive(Clone, Copy, Debug, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

/// What the intermission is given (chapter 01 §6.2 step 6).
#[derive(Clone, Copy, Debug, Default)]
pub struct WbStartStruct {
    /// episode, from 0
    pub epsd: i32,
    pub didsecret: bool,
    /// completed and next map, from 0
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WiState {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimKind {
    Always,
    Level,
}

#[derive(Clone, Copy, Debug)]
pub struct WiAnim {
    pub kind: AnimKind,
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    /// for `Level`: the next map (from 0) that shows it
    pub data1: i32,
    /// shown picture, -1 invisible
    pub ctr: i32,
    pub nexttic: i32,
}

const TICRATE: i32 = 35;

/// The animations of an episode (from 0), chapter 10 §5.7.
pub fn anim_defs(epsd: i32) -> Vec<WiAnim> {
    let a = |kind, period, nanims, x, y, data1| WiAnim { kind, period, nanims, x, y, data1, ctr: -1, nexttic: 0 };
    use AnimKind::*;
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter()
            .map(|&(x, y)| a(Always, TICRATE / 3, 3, x, y, 0))
            .collect(),
        1 => {
            let mut v: Vec<WiAnim> = (1..=7).map(|d| a(Level, TICRATE / 3, 1, 128, 136, d)).collect();
            v.push(a(Level, TICRATE / 3, 3, 192, 144, 8));
            v.push(a(Level, TICRATE / 3, 1, 128, 136, 8));
            v
        }
        2 => vec![
            a(Always, TICRATE / 3, 3, 104, 168, 0),
            a(Always, TICRATE / 3, 3, 40, 136, 0),
            a(Always, TICRATE / 3, 3, 160, 96, 0),
            a(Always, TICRATE / 3, 3, 104, 80, 0),
            a(Always, TICRATE / 3, 3, 120, 32, 0),
            a(Always, TICRATE / 4, 3, 40, 0, 0),
        ],
        _ => Vec::new(),
    }
}

#[derive(Clone, Default)]
pub struct Intermission {
    pub wbs: WbStartStruct,
    pub state: WiState,
    pub acceleratestage: bool,
    pub me: usize,
    /// the intermission clock
    pub bcnt: i32,
    /// countdown of the map and end phases
    pub cnt: i32,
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
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    /// kept from intermission to intermission (§5.5, an original mistake)
    pub dofrags: i32,
    /// kept from intermission to intermission (§5.7)
    pub snl_pointeron: bool,
    pub anims: Vec<WiAnim>,
}

impl Game {
    fn wi_frag_sum(&self, i: usize) -> i32 {
        let wi = &self.ui.wi;
        let mut f = 0;
        for j in 0..MAXPLAYERS {
            if self.playeringame[j] && j != i {
                f += wi.wbs.plyr[i].frags[j];
            }
        }
        f - wi.wbs.plyr[i].frags[i]
    }

    fn wi_init_animated_back(&mut self) {
        let epsd = self.ui.wi.wbs.epsd;
        if self.mode == GameMode::Commercial || epsd > 2 {
            self.ui.wi.anims.clear();
            return;
        }
        let mut anims = anim_defs(epsd);
        let bcnt = self.ui.wi.bcnt;
        for a in anims.iter_mut() {
            a.ctr = -1;
            match a.kind {
                AnimKind::Always => a.nexttic = bcnt + 1 + (self.rng.m_random() % a.period),
                AnimKind::Level => a.nexttic = bcnt + 1,
            }
        }
        self.ui.wi.anims = anims;
    }

    fn wi_update_animated_back(&mut self) {
        let wi = &mut self.ui.wi;
        if self.mode == GameMode::Commercial || wi.wbs.epsd > 2 {
            return;
        }
        let bcnt = wi.bcnt;
        let state = wi.state;
        let next = wi.wbs.next;
        for (i, a) in wi.anims.iter_mut().enumerate() {
            if bcnt == a.nexttic {
                match a.kind {
                    AnimKind::Always => {
                        a.ctr += 1;
                        if a.ctr >= a.nanims {
                            a.ctr = 0;
                        }
                        a.nexttic = bcnt + a.period;
                    }
                    AnimKind::Level => {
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
    }

    /// Starts the intermission from `self.wminfo` (chapter 10 §5).
    pub fn wi_start(&mut self) {
        let mut wbs = self.wminfo;
        if wbs.maxkills == 0 {
            wbs.maxkills = 1;
        }
        if wbs.maxitems == 0 {
            wbs.maxitems = 1;
        }
        if wbs.maxsecret == 0 {
            wbs.maxsecret = 1;
        }
        if self.version < GameVersion::Ultimate && wbs.epsd > 2 {
            wbs.epsd -= 3;
        }
        {
            let wi = &mut self.ui.wi;
            wi.wbs = wbs;
            wi.acceleratestage = false;
            wi.cnt = 0;
            wi.bcnt = 0;
            wi.me = wbs.pnum;
        }
        if self.deathmatch != 0 {
            self.wi_init_deathmatch_stats();
        } else if self.netgame {
            self.wi_init_netgame_stats();
        } else {
            self.wi_init_stats();
        }
    }

    fn wi_init_stats(&mut self) {
        let wi = &mut self.ui.wi;
        wi.state = WiState::StatCount;
        wi.acceleratestage = false;
        wi.sp_state = 1;
        wi.cnt_kills[0] = -1;
        wi.cnt_items[0] = -1;
        wi.cnt_secret[0] = -1;
        wi.cnt_time = -1;
        wi.cnt_par = -1;
        wi.cnt_pause = TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_netgame_stats(&mut self) {
        {
            let wi = &mut self.ui.wi;
            wi.state = WiState::StatCount;
            wi.acceleratestage = false;
            wi.ng_state = 1;
            wi.cnt_pause = TICRATE;
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let fs = self.wi_frag_sum(i);
            let wi = &mut self.ui.wi;
            wi.cnt_kills[i] = 0;
            wi.cnt_items[i] = 0;
            wi.cnt_secret[i] = 0;
            wi.cnt_frags[i] = 0;
            wi.dofrags += fs;
        }
        let wi = &mut self.ui.wi;
        wi.dofrags = (wi.dofrags != 0) as i32;
        self.wi_init_animated_back();
    }

    fn wi_init_deathmatch_stats(&mut self) {
        let wi = &mut self.ui.wi;
        wi.state = WiState::StatCount;
        wi.acceleratestage = false;
        wi.dm_state = 1;
        wi.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] {
                        wi.dm_frags[i][j] = 0;
                    }
                }
                wi.dm_totals[i] = 0;
            }
        }
        self.wi_init_animated_back();
    }

    fn wi_init_show_next_loc(&mut self) {
        let wi = &mut self.ui.wi;
        wi.state = WiState::ShowNextLoc;
        wi.acceleratestage = false;
        wi.cnt = 4 * TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        let wi = &mut self.ui.wi;
        wi.state = WiState::NoState;
        wi.acceleratestage = false;
        wi.cnt = 10;
    }

    fn wi_after_stats(&mut self) {
        if self.mode == GameMode::Commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    fn wi_pistol(&mut self) {
        if self.ui.wi.bcnt & 3 == 0 {
            self.start_sound(None, sfx("pistol"));
        }
    }

    fn wi_update_stats(&mut self) {
        self.wi_update_animated_back();
        let me = self.ui.wi.me;
        let w = self.ui.wi.wbs;
        let p = w.plyr[me];
        let gk = p.skills * 100 / w.maxkills;
        let gi = p.sitems * 100 / w.maxitems;
        let gs = p.ssecret * 100 / w.maxsecret;
        let gt = p.stime / TICRATE;
        let gp = w.partime / TICRATE;
        if self.ui.wi.acceleratestage && self.ui.wi.sp_state != 10 {
            let wi = &mut self.ui.wi;
            wi.acceleratestage = false;
            wi.cnt_kills[0] = gk;
            wi.cnt_items[0] = gi;
            wi.cnt_secret[0] = gs;
            wi.cnt_time = gt;
            wi.cnt_par = gp;
            wi.sp_state = 10;
            self.start_sound(None, sfx("barexp"));
        }
        let st = self.ui.wi.sp_state;
        match st {
            2 | 4 | 6 => {
                let goal = [gk, gi, gs][(st / 2 - 1) as usize];
                let wi = &mut self.ui.wi;
                let c = match st {
                    2 => &mut wi.cnt_kills[0],
                    4 => &mut wi.cnt_items[0],
                    _ => &mut wi.cnt_secret[0],
                };
                *c += 2;
                self.wi_pistol();
                let wi = &mut self.ui.wi;
                let c = match st {
                    2 => &mut wi.cnt_kills[0],
                    4 => &mut wi.cnt_items[0],
                    _ => &mut wi.cnt_secret[0],
                };
                if *c >= goal {
                    *c = goal;
                    wi.sp_state += 1;
                    self.start_sound(None, sfx("barexp"));
                }
            }
            8 => {
                self.wi_pistol();
                let wi = &mut self.ui.wi;
                wi.cnt_time += 3;
                if wi.cnt_time >= gt {
                    wi.cnt_time = gt;
                }
                wi.cnt_par += 3;
                if wi.cnt_par >= gp {
                    wi.cnt_par = gp;
                    if wi.cnt_time >= gt {
                        wi.sp_state += 1;
                        self.start_sound(None, sfx("barexp"));
                    }
                }
            }
            10 => {
                if self.ui.wi.acceleratestage {
                    self.start_sound(None, sfx("sgcock"));
                    self.wi_after_stats();
                }
            }
            _ => {
                if st & 1 != 0 {
                    let wi = &mut self.ui.wi;
                    wi.cnt_pause -= 1;
                    if wi.cnt_pause == 0 {
                        wi.sp_state += 1;
                        wi.cnt_pause = TICRATE;
                    }
                }
            }
        }
    }

    fn wi_update_netgame_stats(&mut self) {
        self.wi_update_animated_back();
        let w = self.ui.wi.wbs;
        let fsum: Vec<i32> = (0..MAXPLAYERS).map(|i| self.wi_frag_sum(i)).collect();
        let ing = self.playeringame;
        if self.ui.wi.acceleratestage && self.ui.wi.ng_state != 10 {
            let wi = &mut self.ui.wi;
            wi.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if !ing[i] {
                    continue;
                }
                wi.cnt_kills[i] = w.plyr[i].skills * 100 / w.maxkills;
                wi.cnt_items[i] = w.plyr[i].sitems * 100 / w.maxitems;
                wi.cnt_secret[i] = w.plyr[i].ssecret * 100 / w.maxsecret;
                if wi.dofrags != 0 {
                    wi.cnt_frags[i] = fsum[i];
                }
            }
            wi.ng_state = 10;
            self.start_sound(None, sfx("barexp"));
        }
        let st = self.ui.wi.ng_state;
        match st {
            2 | 4 | 6 => {
                self.wi_pistol();
                let mut still = false;
                let wi = &mut self.ui.wi;
                for i in 0..MAXPLAYERS {
                    if !ing[i] {
                        continue;
                    }
                    let (c, goal) = match st {
                        2 => (&mut wi.cnt_kills[i], w.plyr[i].skills * 100 / w.maxkills),
                        4 => (&mut wi.cnt_items[i], w.plyr[i].sitems * 100 / w.maxitems),
                        _ => (&mut wi.cnt_secret[i], w.plyr[i].ssecret * 100 / w.maxsecret),
                    };
                    *c += 2;
                    if *c >= goal {
                        *c = goal;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    if st == 6 {
                        wi.ng_state += 1 + 2 * (wi.dofrags == 0) as i32;
                    } else {
                        wi.ng_state += 1;
                    }
                    self.start_sound(None, sfx("barexp"));
                }
            }
            8 => {
                self.wi_pistol();
                let mut still = false;
                let wi = &mut self.ui.wi;
                for i in 0..MAXPLAYERS {
                    if !ing[i] {
                        continue;
                    }
                    wi.cnt_frags[i] += 1;
                    if wi.cnt_frags[i] >= fsum[i] {
                        wi.cnt_frags[i] = fsum[i];
                    } else {
                        still = true;
                    }
                }
                if !still {
                    wi.ng_state += 1;
                    self.start_sound(None, sfx("pldeth"));
                }
            }
            10 => {
                if self.ui.wi.acceleratestage {
                    self.start_sound(None, sfx("sgcock"));
                    self.wi_after_stats();
                }
            }
            _ => {
                if st & 1 != 0 {
                    let wi = &mut self.ui.wi;
                    wi.cnt_pause -= 1;
                    if wi.cnt_pause == 0 {
                        wi.ng_state += 1;
                        wi.cnt_pause = TICRATE;
                    }
                }
            }
        }
    }

    fn wi_update_deathmatch_stats(&mut self) {
        self.wi_update_animated_back();
        let w = self.ui.wi.wbs;
        let fsum: Vec<i32> = (0..MAXPLAYERS).map(|i| self.wi_frag_sum(i)).collect();
        let ing = self.playeringame;
        if self.ui.wi.acceleratestage && self.ui.wi.dm_state != 4 {
            let wi = &mut self.ui.wi;
            wi.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if ing[i] {
                    for j in 0..MAXPLAYERS {
                        if ing[j] {
                            wi.dm_frags[i][j] = w.plyr[i].frags[j];
                        }
                    }
                    wi.dm_totals[i] = fsum[i];
                }
            }
            wi.dm_state = 4;
            self.start_sound(None, sfx("barexp"));
        }
        let st = self.ui.wi.dm_state;
        if st == 2 {
            self.wi_pistol();
            let mut still = false;
            let wi = &mut self.ui.wi;
            for i in 0..MAXPLAYERS {
                if !ing[i] {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if ing[j] && wi.dm_frags[i][j] != w.plyr[i].frags[j] {
                        if w.plyr[i].frags[j] < 0 {
                            wi.dm_frags[i][j] -= 1;
                        } else {
                            wi.dm_frags[i][j] += 1;
                        }
                        wi.dm_frags[i][j] = wi.dm_frags[i][j].clamp(-99, 99);
                        still = true;
                    }
                }
                wi.dm_totals[i] = fsum[i].clamp(-99, 99);
            }
            if !still {
                wi.dm_state += 1;
                self.start_sound(None, sfx("barexp"));
            }
        } else if st == 4 {
            if self.ui.wi.acceleratestage {
                self.start_sound(None, sfx("slop"));
                self.wi_after_stats();
            }
        } else if st & 1 != 0 {
            let wi = &mut self.ui.wi;
            wi.cnt_pause -= 1;
            if wi.cnt_pause == 0 {
                wi.dm_state += 1;
                wi.cnt_pause = TICRATE;
            }
        }
    }

    fn wi_check_for_accelerate(&mut self) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let p = &mut self.players[i];
            let b = p.cmd.buttons;
            let mut hurry = false;
            if b & BT_ATTACK != 0 {
                if !p.attackdown {
                    hurry = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown {
                    hurry = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
            if hurry {
                self.ui.wi.acceleratestage = true;
            }
        }
    }

    /// One tic of the intermission (chapter 10 §5.2).
    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            if self.mode == GameMode::Commercial {
                self.music_by_name("dm2int", true);
            } else {
                self.music_by_name("inter", true);
            }
        }
        self.wi_check_for_accelerate();
        match self.ui.wi.state {
            WiState::StatCount => {
                if self.deathmatch != 0 {
                    self.wi_update_deathmatch_stats();
                } else if self.netgame {
                    self.wi_update_netgame_stats();
                } else {
                    self.wi_update_stats();
                }
            }
            WiState::ShowNextLoc => {
                self.wi_update_animated_back();
                let wi = &mut self.ui.wi;
                wi.cnt -= 1;
                if wi.cnt == 0 || wi.acceleratestage {
                    self.wi_init_no_state();
                } else {
                    wi.snl_pointeron = (wi.cnt & 31) < 20;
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
}
