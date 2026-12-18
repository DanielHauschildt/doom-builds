//! The Roguelike variant (VARIANT.md): seeds, the shuffle, one life, run numbers and the summary.
use super::types::*;
use super::*;

#[derive(Clone, Default)]
pub struct Run {
    /// seed of the current run
    pub seed: u32,
    /// seed of the first run of a recording
    pub first_seed: u32,
    /// the run sequence (§2.1)
    pub seq: u32,
    pub start_episode: i32,
    pub maps_cleared: i32,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub total_kills: i32,
    pub total_items: i32,
    pub total_secrets: i32,
    pub time: i64,
    pub map_reached: (i32, i32),
    pub cheated: bool,
    pub complete: bool,
    pub summary_clock: i32,
    /// a run has been started since the program started
    pub started: bool,
    // values for a deferred new game
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub d_seed: u32,
    pub d_keep_cheat: bool,
}

pub fn next_seed(seed: u32) -> u32 {
    if seed >= 999_999_999 {
        0
    } else {
        seed + 1
    }
}

/// Parses a seed given with -seed: 1 to 9 decimal digits.
pub fn parse_seed(s: &str) -> Option<u32> {
    if s.is_empty() || s.len() > 9 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

// groups: (thing number, weight, kind of availability)
const NOT_DOOM1: u8 = 1;
const NOT_SHAREWARE: u8 = 2;

pub const GROUPS: [&[(i16, i32, u8)]; 14] = [
    &[(3004, 3, 0), (9, 3, 0), (3001, 3, 0), (65, 2, NOT_DOOM1), (3006, 1, 0)],
    &[(3002, 1, 0), (58, 1, 0)],
    &[(3005, 3, NOT_SHAREWARE), (71, 1, NOT_DOOM1)],
    &[(66, 2, NOT_DOOM1), (69, 3, NOT_DOOM1), (3003, 2, 0), (64, 1, NOT_DOOM1)],
    &[(67, 1, NOT_DOOM1), (68, 1, NOT_DOOM1)],
    &[(2011, 1, 0), (2012, 1, 0)],
    &[(2014, 1, 0), (2015, 1, 0)],
    &[(2018, 3, 0), (2019, 1, 0)],
    &[(2007, 1, 0), (2008, 1, 0), (2010, 1, 0), (2047, 1, NOT_SHAREWARE)],
    &[(2048, 1, 0), (2049, 1, 0), (2046, 1, 0), (17, 1, NOT_SHAREWARE)],
    &[(2005, 1, 0), (2001, 3, 0), (82, 2, NOT_DOOM1), (2002, 2, 0)],
    &[(2003, 3, 0), (2004, 2, NOT_SHAREWARE), (2006, 1, NOT_SHAREWARE)],
    &[(2023, 1, 0), (2024, 1, 0), (2026, 1, 0), (2045, 1, 0)],
    &[(2013, 2, 0), (83, 1, NOT_DOOM1), (2022, 1, 0)],
];

impl Game {
    /// One pick of the run sequence (§2.1).
    pub fn run_pick(&mut self) -> u32 {
        self.run.seq = self.run.seq.wrapping_mul(1103515245).wrapping_add(12345);
        (self.run.seq >> 16) % 32768
    }

    pub fn is_boss_map(&self) -> bool {
        if self.commercial() {
            self.gamemap == 7
        } else {
            self.gamemap == 8 || (self.gameepisode == 4 && self.gamemap == 6)
        }
    }

    fn available(&self, flags: u8) -> bool {
        if flags & NOT_DOOM1 != 0 && !self.commercial() {
            return false;
        }
        if flags & (NOT_SHAREWARE | NOT_DOOM1) != 0 && self.edition == Edition::Shareware {
            return false;
        }
        true
    }

    /// §2.2: called after step 5 of placing a thing. Returns the new thing number.
    pub fn shuffle_thing(&mut self, num: i32) -> Option<i32> {
        let gi = GROUPS.iter().position(|g| g.iter().any(|m| m.0 as i32 == num))?;
        if gi < 5 && self.is_boss_map() {
            return None;
        }
        let pick = self.run_pick() as i32;
        let members: Vec<(i16, i32)> = GROUPS[gi].iter().filter(|m| self.available(m.2)).map(|m| (m.0, m.1)).collect();
        let sum: i32 = members.iter().map(|m| m.1).sum();
        if sum == 0 {
            return None;
        }
        let mut r = pick % sum;
        for (n, w) in members {
            if w > r {
                return Some(n as i32);
            }
            r -= w;
        }
        None
    }

    /// Sets up the numbers of a new run.
    pub fn start_run_stats(&mut self, seed: u32, keep_cheat: bool, _episode: i32) {
        let cheated = keep_cheat && self.run.cheated;
        let first = self.run.first_seed;
        let d = (self.run.d_skill, self.run.d_episode, self.run.d_map, self.run.d_seed, self.run.d_keep_cheat);
        let started = self.run.started;
        self.run = Run::default();
        self.run.first_seed = first;
        self.run.started = started;
        (self.run.d_skill, self.run.d_episode, self.run.d_map, self.run.d_seed, self.run.d_keep_cheat) = d;
        self.run.seed = seed;
        self.run.cheated = cheated;
        self.run.started = true;
    }

    /// §5: adds the numbers of the current level.
    pub fn run_add_level(&mut self, cleared: bool) {
        let p = &self.players[self.consoleplayer];
        if cleared {
            self.run.maps_cleared += 1;
        }
        self.run.kills += p.killcount;
        self.run.items += p.itemcount;
        self.run.secrets += p.secretcount;
        self.run.total_kills += self.totalkills;
        self.run.total_items += self.totalitems;
        self.run.total_secrets += self.totalsecret;
        self.run.time += self.leveltime as i64;
    }

    pub fn mark_cheat(&mut self) {
        if self.variant {
            self.run.cheated = true;
        }
    }

    /// The end of the run becomes the pending change.
    pub fn request_end_run(&mut self, complete: bool) {
        self.gameaction = GameAction::EndRun(complete);
    }

    pub fn do_end_run(&mut self, complete: bool) {
        if !complete {
            self.run_add_level(false);
        }
        self.run.complete = complete;
        if self.automapactive {
            self.am_stop();
        }
        self.gamestate = GameState::Summary;
        self.wipe_requested = true;
        let m = if self.commercial() { "dm2int" } else { "inter" };
        self.s_change_music_name(m, true);
        self.run.summary_clock = 0;
        self.gameaction = GameAction::Nothing;
    }

    pub fn summary_ticker(&mut self) {
        self.run.summary_clock += 1;
        let mut hurry = false;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            let pl = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !pl.attackdown {
                    hurry = true;
                }
                pl.attackdown = true;
            } else {
                pl.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !pl.usedown {
                    hurry = true;
                }
                pl.usedown = true;
            } else {
                pl.usedown = false;
            }
        }
        if hurry && self.run.summary_clock > 70 {
            self.gameaction = GameAction::NextRun;
        }
    }

    pub fn do_next_run(&mut self) {
        self.gameaction = GameAction::Nothing;
        let seed = next_seed(self.run.seed);
        let ep = if self.commercial() { 1 } else { self.run.start_episode.max(1) };
        let skill = self.gameskill;
        self.start_run_stats(seed, false, ep);
        // A playback goes on through the next run (§7); init_new would end it.
        let (pb, ug) = (self.demoplayback, self.usergame);
        self.init_new(skill, ep, 1);
        if pb {
            self.demoplayback = true;
            self.usergame = ug;
        }
        self.run.start_episode = ep;
    }

    /// The seed the menu suggests (§1).
    pub fn suggested_seed(&self) -> u32 {
        if self.run.started {
            next_seed(self.run.seed)
        } else {
            self.run.first_seed
        }
    }

    /// Variant §4: a Doom 1 finale text ends.
    pub fn variant_episode_end(&mut self) {
        let episodes = match self.edition {
            Edition::Shareware => 1,
            Edition::Registered => 3,
            _ => 4,
        };
        if self.gameepisode < episodes {
            self.gameepisode += 1;
            self.wminfo_next = 0;
            self.gameaction = GameAction::WorldDone;
        } else {
            self.request_end_run(true);
        }
    }

    pub fn summary_lines(&self) -> Vec<(i32, String, String)> {
        let r = &self.run;
        let reached = if self.commercial() {
            format!("MAP{:02}", r.map_reached.1)
        } else {
            format!("E{}M{}", r.map_reached.0, r.map_reached.1)
        };
        let secs = r.time / 35;
        let time = format!("{}:{:02}:{:02}", secs / 3600, (secs / 60) % 60, secs % 60);
        vec![
            (44, "seed".into(), r.seed.to_string()),
            (56, "reached".into(), reached),
            (68, "maps cleared".into(), r.maps_cleared.to_string()),
            (80, "kills".into(), format!("{} / {}", r.kills, r.total_kills)),
            (92, "items".into(), format!("{} / {}", r.items, r.total_items)),
            (104, "secrets".into(), format!("{} / {}", r.secrets, r.total_secrets)),
            (116, "time".into(), time),
        ]
    }
}
