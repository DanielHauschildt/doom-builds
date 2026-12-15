//! Intermission and finale logic. Only the tic-exact state machines are implemented (they
//! decide when the next level starts); these screens are not drawn.
use crate::defs::*;
use crate::game::Game;
use crate::info::*;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum WiState {
    #[default]
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Default, Clone, Copy)]
struct WiPlayer {
    ingame: bool,
    skills: i32,
    sitems: i32,
    ssecret: i32,
    stime: i32,
    frags: [i32; 4],
}

#[derive(Default)]
pub struct Intermission {
    /// Map number - 1 of the next level.
    pub next: i32,
    epsd: i32,
    partime: i32,
    maxkills: i32,
    maxitems: i32,
    maxsecret: i32,
    plyr: [WiPlayer; 4],
    state: WiState,
    accelerate: bool,
    bcnt: i32,
    cnt: i32,
    phase: i32,
    cnt_pause: i32,
    cnt_kills: [i32; 4],
    cnt_items: [i32; 4],
    cnt_secret: [i32; 4],
    cnt_frags: [i32; 4],
    cnt_time: i32,
    cnt_par: i32,
    dofrags: bool,
}

#[derive(Default)]
pub struct Finale {
    count: i32,
}

impl Game {
    pub fn start_intermission(&mut self, next: i32, par: i32) {
        let mut wi = Intermission {
            next,
            epsd: self.gameepisode - 1,
            partime: par,
            maxkills: self.totalkills.max(1),
            maxitems: self.totalitems.max(1),
            maxsecret: self.totalsecret.max(1),
            phase: 1,
            cnt_pause: 35,
            ..Default::default()
        };
        for i in 0..4 {
            let p = &self.players[i];
            wi.plyr[i] = WiPlayer {
                ingame: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        if self.deathmatch == 0 && !self.netgame {
            wi.cnt_kills[0] = -1;
            wi.cnt_items[0] = -1;
            wi.cnt_secret[0] = -1;
            wi.cnt_time = -1;
            wi.cnt_par = -1;
        }
        wi.dofrags = (0..4).map(|i| frag_sum(&wi.plyr, i)).sum::<i32>() != 0;
        self.wi = wi;
        self.wi_init_animated_back();
    }

    /// The animated background draws from the cosmetic random number generator.
    fn wi_init_animated_back(&mut self) {
        if !self.res.commercial {
            for _ in 0..[10, 0, 6].get(self.wi.epsd as usize).copied().unwrap_or(0) {
                self.mrandom();
            }
        }
    }

    fn wi_check_for_accelerate(&mut self) {
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = &mut self.players[i];
            if p.cmd.buttons & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.wi.accelerate = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if p.cmd.buttons & BT_USE != 0 {
                if !p.usedown {
                    self.wi.accelerate = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
    }

    fn wi_no_state(&mut self) {
        self.wi.state = WiState::NoState;
        self.wi.accelerate = false;
        self.wi.cnt = 10;
    }

    fn wi_show_next_loc(&mut self) {
        self.wi.state = WiState::ShowNextLoc;
        self.wi.accelerate = false;
        self.wi.cnt = 4 * 35;
        self.wi_init_animated_back();
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        self.wi_check_for_accelerate();
        match self.wi.state {
            WiState::StatCount => {
                let s = if self.deathmatch != 0 {
                    self.wi_deathmatch()
                } else if self.netgame {
                    self.wi_netgame()
                } else {
                    self.wi_single()
                };
                if s != sfx_None {
                    self.sound(Org::None, s);
                }
            }
            WiState::ShowNextLoc => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.accelerate {
                    self.wi_no_state();
                }
            }
            WiState::NoState => {
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_leave_stats(&mut self) -> i32 {
        if self.wi.accelerate {
            if self.res.commercial {
                self.wi_no_state();
            } else {
                self.wi_show_next_loc();
            }
            return sfx_sgcock;
        }
        sfx_None
    }

    fn wi_pause(&mut self) -> i32 {
        self.wi.cnt_pause -= 1;
        if self.wi.cnt_pause == 0 {
            self.wi.phase += 1;
            self.wi.cnt_pause = 35;
        }
        sfx_None
    }

    fn wi_single(&mut self) -> i32 {
        let me = self.consoleplayer;
        let w = &mut self.wi;
        let p = w.plyr[me];
        let (k, i, s) =
            (p.skills * 100 / w.maxkills, p.sitems * 100 / w.maxitems, p.ssecret * 100 / w.maxsecret);
        let (time, par) = (p.stime / 35, w.partime);
        if w.accelerate && w.phase != 10 {
            w.accelerate = false;
            w.cnt_kills[0] = k;
            w.cnt_items[0] = i;
            w.cnt_secret[0] = s;
            w.cnt_time = time;
            w.cnt_par = par;
            w.phase = 10;
            return sfx_barexp;
        }
        let tick = if w.bcnt & 3 == 0 { sfx_pistol } else { sfx_None };
        match w.phase {
            2 | 4 | 6 => {
                let (c, max) = match w.phase {
                    2 => (&mut w.cnt_kills[0], k),
                    4 => (&mut w.cnt_items[0], i),
                    _ => (&mut w.cnt_secret[0], s),
                };
                *c += 2;
                if *c >= max {
                    *c = max;
                    w.phase += 1;
                    return sfx_barexp;
                }
                tick
            }
            8 => {
                w.cnt_time = (w.cnt_time + 3).min(time);
                w.cnt_par += 3;
                if w.cnt_par >= par {
                    w.cnt_par = par;
                    if w.cnt_time >= time {
                        w.phase += 1;
                        return sfx_barexp;
                    }
                }
                tick
            }
            10 => self.wi_leave_stats(),
            _ => self.wi_pause(),
        }
    }

    fn wi_netgame(&mut self) -> i32 {
        let w = &mut self.wi;
        let goal = |w: &Intermission, i: usize, what: i32| match what {
            2 => w.plyr[i].skills * 100 / w.maxkills,
            4 => w.plyr[i].sitems * 100 / w.maxitems,
            6 => w.plyr[i].ssecret * 100 / w.maxsecret,
            _ => frag_sum(&w.plyr, i),
        };
        if w.accelerate && w.phase != 10 {
            w.accelerate = false;
            w.phase = 10;
            return sfx_barexp;
        }
        match w.phase {
            2 | 4 | 6 | 8 => {
                let tick = if w.bcnt & 3 == 0 { sfx_pistol } else { sfx_None };
                let mut still = false;
                for i in 0..4 {
                    if !w.plyr[i].ingame {
                        continue;
                    }
                    let g = goal(w, i, w.phase);
                    let step = if w.phase == 8 { 1 } else { 2 };
                    let c = match w.phase {
                        2 => &mut w.cnt_kills[i],
                        4 => &mut w.cnt_items[i],
                        6 => &mut w.cnt_secret[i],
                        _ => &mut w.cnt_frags[i],
                    };
                    *c += step;
                    if *c >= g {
                        *c = g;
                    } else {
                        still = true;
                    }
                }
                if still {
                    return tick;
                }
                if w.phase == 8 {
                    w.phase += 1;
                    return sfx_pldeth;
                }
                w.phase += if w.phase == 6 && !w.dofrags { 3 } else { 1 };
                sfx_barexp
            }
            10 => self.wi_leave_stats(),
            _ => self.wi_pause(),
        }
    }

    fn wi_deathmatch(&mut self) -> i32 {
        let w = &mut self.wi;
        if w.accelerate && w.phase != 4 {
            w.accelerate = false;
            w.phase = 4;
            return sfx_barexp;
        }
        match w.phase {
            2 => {
                w.cnt_frags[0] += 1;
                let max = w.plyr.iter().flat_map(|p| p.frags).map(i32::abs).max().unwrap_or(0);
                if w.cnt_frags[0] >= max {
                    w.phase += 1;
                    return sfx_barexp;
                }
                if w.bcnt & 3 == 0 { sfx_pistol } else { sfx_None }
            }
            4 => self.wi_leave_stats(),
            _ => self.wi_pause(),
        }
    }

    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.finale = Finale::default();
    }

    pub fn f_ticker(&mut self) {
        // check for skipping; after MAP30 the cast call follows, which never ends
        if self.res.commercial
            && self.finale.count > 50
            && self.gamemap != 30
            && self.players.iter().any(|p| p.cmd.buttons != 0)
        {
            self.gameaction = GameAction::WorldDone;
        }
        self.finale.count += 1;
    }
}

fn frag_sum(p: &[WiPlayer; 4], n: usize) -> i32 {
    (0..4).filter(|&i| i != n && p[i].ingame).map(|i| p[n].frags[i]).sum::<i32>() - p[n].frags[n]
}
