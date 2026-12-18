//! Intermission (chapter 10 §5). Drawing is in render/ui.rs.
use super::data::{mus, sfx};
use super::defs::*;
use super::sound::Origin;
use super::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WiState {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WiAnim {
    pub ctr: i32,
    pub nexttic: i32,
}

/// One animation of chapter 10 §5.7: (x, y, number of pictures, period, level or 0 for "always").
pub fn anim_table(epsd: i32) -> &'static [(i32, i32, i32, i32, i32)] {
    const E1: [(i32, i32, i32, i32, i32); 10] = [
        (224, 104, 3, 11, 0),
        (184, 160, 3, 11, 0),
        (112, 136, 3, 11, 0),
        (72, 112, 3, 11, 0),
        (88, 96, 3, 11, 0),
        (64, 48, 3, 11, 0),
        (192, 40, 3, 11, 0),
        (136, 16, 3, 11, 0),
        (80, 16, 3, 11, 0),
        (64, 24, 3, 11, 0),
    ];
    const E2: [(i32, i32, i32, i32, i32); 9] = [
        (128, 136, 1, 11, 1),
        (128, 136, 1, 11, 2),
        (128, 136, 1, 11, 3),
        (128, 136, 1, 11, 4),
        (128, 136, 1, 11, 5),
        (128, 136, 1, 11, 6),
        (128, 136, 1, 11, 7),
        (192, 144, 3, 11, 8),
        (128, 136, 1, 11, 8),
    ];
    const E3: [(i32, i32, i32, i32, i32); 6] = [
        (104, 168, 3, 11, 0),
        (40, 136, 3, 11, 0),
        (160, 96, 3, 11, 0),
        (104, 80, 3, 11, 0),
        (120, 32, 3, 11, 0),
        (40, 0, 3, 8, 0),
    ];
    match epsd {
        0 => &E1,
        1 => &E2,
        2 => &E3,
        _ => &[],
    }
}

/// Places of the maps on the episode maps (chapter 10 §5.7).
pub const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

#[derive(Clone, Debug, Default)]
pub struct Intermission {
    pub state: WiState,
    pub accelerate: bool,
    pub me: usize,
    /// countdown of map and end phase
    pub cnt: i32,
    /// intermission clock
    pub bcnt: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub cnt_pause: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    /// kept over intermissions (an original mistake)
    pub dofrags: i32,
    pub pointer_on: bool,
    pub anims: Vec<WiAnim>,
}

impl Game {
    /// The episode used for pictures (0..2 have maps).
    pub fn wi_epsd(&self) -> i32 {
        if self.gamemode == GameMode::Commercial {
            3
        } else {
            self.wminfo.epsd
        }
    }

    pub fn wi_frag_sum(&self, i: usize) -> i32 {
        let p = &self.wminfo.plyr[i];
        let mut f = 0;
        for j in 0..MAXPLAYERS {
            if self.playeringame[j] && j != i {
                f += p.frags[j];
            }
        }
        f - p.frags[i]
    }

    fn wi_sound(&mut self, s: usize) {
        self.start_sound(Origin::None, s);
    }

    pub fn wi_start(&mut self) {
        self.stbar.st_palette.set(-1);
        self.stbar.shown_palette.set(0);
        let wi = &mut self.wi;
        wi.accelerate = false;
        wi.cnt = 0;
        wi.bcnt = 0;
        wi.me = self.wminfo.pnum;
        if self.wminfo.maxkills == 0 {
            self.wminfo.maxkills = 1;
        }
        if self.wminfo.maxitems == 0 {
            self.wminfo.maxitems = 1;
        }
        if self.wminfo.maxsecret == 0 {
            self.wminfo.maxsecret = 1;
        }
        if self.deathmatch != 0 {
            self.wi.state = WiState::StatCount;
            self.wi.dm_state = 1;
            self.wi.cnt_pause = 35;
            self.wi.dm_frags = [[0; 4]; 4];
            self.wi.dm_totals = [0; 4];
        } else if self.netgame {
            self.wi.state = WiState::StatCount;
            self.wi.ng_state = 1;
            self.wi.cnt_pause = 35;
            let mut sum = self.wi.dofrags;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                self.wi.cnt_kills[i] = 0;
                self.wi.cnt_items[i] = 0;
                self.wi.cnt_secret[i] = 0;
                self.wi.cnt_frags[i] = 0;
                sum += self.wi_frag_sum(i);
            }
            self.wi.dofrags = (sum != 0) as i32;
        } else {
            let wi = &mut self.wi;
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

    fn wi_init_animated_back(&mut self) {
        let epsd = self.wi_epsd();
        let table = anim_table(epsd);
        self.wi.anims = vec![WiAnim { ctr: -1, nexttic: 0 }; table.len()];
        for (i, a) in table.iter().enumerate() {
            let next = if a.4 == 0 { self.wi.bcnt + 1 + self.rng.m_random() % a.3 } else { self.wi.bcnt + 1 };
            self.wi.anims[i].nexttic = next;
        }
    }

    fn wi_update_animated_back(&mut self) {
        let epsd = self.wi_epsd();
        let table = anim_table(epsd);
        let bcnt = self.wi.bcnt;
        for (i, a) in table.iter().enumerate() {
            let an = &mut self.wi.anims[i];
            if bcnt == an.nexttic {
                if a.4 == 0 {
                    an.ctr += 1;
                    if an.ctr >= a.2 {
                        an.ctr = 0;
                    }
                    an.nexttic = bcnt + a.3;
                } else if !(self.wi.state == WiState::StatCount && i == 7) && self.wminfo.next + 1 == a.4 {
                    an.ctr += 1;
                    if an.ctr == a.2 {
                        an.ctr -= 1;
                    }
                    an.nexttic = bcnt + a.3;
                }
            }
        }
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.state = WiState::ShowNextLoc;
        self.wi.accelerate = false;
        self.wi.cnt = 140;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WiState::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
        self.wi.pointer_on = true;
    }

    fn wi_after_stats(&mut self) {
        if self.gamemode == GameMode::Commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            let m = if self.gamemode == GameMode::Commercial { mus::DM2INT } else { mus::INTER };
            self.change_music(m, true);
        }
        // buttons
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.wi.accelerate = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown {
                    self.wi.accelerate = true;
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
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.wi.pointer_on = (self.wi.cnt & 31) < 20;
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
        let pl = self.wminfo.plyr[me].clone();
        let gk = pl.skills * 100 / self.wminfo.maxkills;
        let gi = pl.sitems * 100 / self.wminfo.maxitems;
        let gs = pl.ssecret * 100 / self.wminfo.maxsecret;
        let gt = pl.stime / 35;
        let gp = self.wminfo.partime / 35;
        if self.wi.accelerate && self.wi.sp_state != 10 {
            self.wi.accelerate = false;
            self.wi.cnt_kills[0] = gk;
            self.wi.cnt_items[0] = gi;
            self.wi.cnt_secret[0] = gs;
            self.wi.cnt_time = gt;
            self.wi.cnt_par = gp;
            self.wi_sound(sfx::BAREXP);
            self.wi.sp_state = 10;
        }
        let pistol = self.wi.bcnt & 3 == 0;
        match self.wi.sp_state {
            2 | 4 | 6 => {
                let (v, goal) = match self.wi.sp_state {
                    2 => (&mut self.wi.cnt_kills[0], gk),
                    4 => (&mut self.wi.cnt_items[0], gi),
                    _ => (&mut self.wi.cnt_secret[0], gs),
                };
                *v += 2;
                let done = *v >= goal;
                if done {
                    *v = goal;
                }
                if pistol {
                    self.wi_sound(sfx::PISTOL);
                }
                if done {
                    self.wi_sound(sfx::BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            8 => {
                if pistol {
                    self.wi_sound(sfx::PISTOL);
                }
                self.wi.cnt_time += 3;
                if self.wi.cnt_time >= gt {
                    self.wi.cnt_time = gt;
                }
                self.wi.cnt_par += 3;
                if self.wi.cnt_par >= gp {
                    self.wi.cnt_par = gp;
                    if self.wi.cnt_time >= gt {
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
                    self.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn wi_update_ng_stats(&mut self) {
        self.wi_update_animated_back();
        let mk = self.wminfo.maxkills;
        let mi = self.wminfo.maxitems;
        let ms = self.wminfo.maxsecret;
        if self.wi.accelerate && self.wi.ng_state != 10 {
            self.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let p = self.wminfo.plyr[i].clone();
                self.wi.cnt_kills[i] = p.skills * 100 / mk;
                self.wi.cnt_items[i] = p.sitems * 100 / mi;
                self.wi.cnt_secret[i] = p.ssecret * 100 / ms;
                if self.wi.dofrags != 0 {
                    self.wi.cnt_frags[i] = self.wi_frag_sum(i);
                }
            }
            self.wi_sound(sfx::BAREXP);
            self.wi.ng_state = 10;
        }
        let pistol = self.wi.bcnt & 3 == 0;
        match self.wi.ng_state {
            2 | 4 | 6 => {
                if pistol {
                    self.wi_sound(sfx::PISTOL);
                }
                let st = self.wi.ng_state;
                let mut ticking = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    let p = &self.wminfo.plyr[i];
                    let (v, goal) = match st {
                        2 => (&mut self.wi.cnt_kills[i], p.skills * 100 / mk),
                        4 => (&mut self.wi.cnt_items[i], p.sitems * 100 / mi),
                        _ => (&mut self.wi.cnt_secret[i], p.ssecret * 100 / ms),
                    };
                    *v += 2;
                    if *v >= goal {
                        *v = goal;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
                    self.wi_sound(sfx::BAREXP);
                    if st == 6 {
                        self.wi.ng_state += 1 + 2 * (self.wi.dofrags == 0) as i32;
                    } else {
                        self.wi.ng_state += 1;
                    }
                }
            }
            8 => {
                if pistol {
                    self.wi_sound(sfx::PISTOL);
                }
                let mut ticking = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    self.wi.cnt_frags[i] += 1;
                    let f = self.wi_frag_sum(i);
                    if self.wi.cnt_frags[i] >= f {
                        self.wi.cnt_frags[i] = f;
                    } else {
                        ticking = true;
                    }
                }
                if !ticking {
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
                    self.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn wi_update_dm_stats(&mut self) {
        self.wi_update_animated_back();
        if self.wi.accelerate && self.wi.dm_state != 4 {
            self.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] {
                        self.wi.dm_frags[i][j] = self.wminfo.plyr[i].frags[j];
                    }
                }
                self.wi.dm_totals[i] = self.wi_frag_sum(i);
            }
            self.wi_sound(sfx::BAREXP);
            self.wi.dm_state = 4;
        }
        match self.wi.dm_state {
            2 => {
                if self.wi.bcnt & 3 == 0 {
                    self.wi_sound(sfx::PISTOL);
                }
                let mut ticking = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    for j in 0..MAXPLAYERS {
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
                            ticking = true;
                        }
                    }
                    self.wi.dm_totals[i] = self.wi_frag_sum(i).clamp(-99, 99);
                }
                if !ticking {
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
                    self.wi.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }
}
