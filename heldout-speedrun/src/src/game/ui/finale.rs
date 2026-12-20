//! Finale: story text, end pictures and the cast (chapter 10 §6).
//! Drawing is in `crate::draw::ui::finale`.
use crate::game::event::Event;
use crate::game::sound::sfx;
use crate::game::{Game, GameAction, GameMission, GameMode, GameState};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FinaleStage {
    #[default]
    Text,
    ArtScreen,
    Cast,
}

/// Cast order: mobj type number and text key (chapter 10 §6.3).
pub const CAST_ORDER: [(usize, &str); 17] = [
    (1, "cast zombieman"),
    (2, "cast shotgun guy"),
    (10, "cast chaingunner"),
    (11, "cast imp"),
    (12, "cast demon"),
    (18, "cast lost soul"),
    (14, "cast cacodemon"),
    (17, "cast hell knight"),
    (15, "cast baron"),
    (20, "cast arachnotron"),
    (22, "cast pain elemental"),
    (5, "cast revenant"),
    (8, "cast mancubus"),
    (3, "cast arch-vile"),
    (19, "cast spider mastermind"),
    (21, "cast cyberdemon"),
    (0, "cast player"),
];

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;
const S_PLAY_ATK1: i32 = 154;

#[derive(Clone, Default)]
pub struct Finale {
    pub stage: FinaleStage,
    /// the finale clock
    pub count: i32,
    pub text: String,
    /// flat lump name
    pub flat: String,
    pub castnum: usize,
    pub casttics: i32,
    pub caststate: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
    /// the highest `end` picture shown in the episode 3 scroll
    pub laststage: i32,
    /// sprite lump cache for the cast: (sprite, frame) -> (lump, flipped)
    pub sprite_cache: std::collections::HashMap<(i32, i32), Option<(usize, bool)>>,
}

fn cast_sound(st: i32) -> Option<&'static str> {
    Some(match st {
        154 => "dshtgn",
        185 => "pistol",
        218 => "shotgn",
        256 => "vilatk",
        336 => "skeswg",
        338 => "skepch",
        340 => "skeatk",
        377 | 380 | 383 => "firsht",
        417 | 418 | 419 => "shotgn",
        454 => "claw",
        486 => "sgtatk",
        505 | 538 | 567 => "firsht",
        590 => "sklatk",
        616 | 617 => "shotgn",
        648 => "plasma",
        685 | 687 | 689 => "rlaunc",
        710 => "sklatk",
        _ => return None,
    })
}

impl Game {
    /// Starts the finale (chapter 10 §6.1).
    pub fn f_start(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.ui.am.active = false;

        let (text_key, flat_key) = if self.mode == GameMode::Commercial {
            let prefix = match self.mission {
                GameMission::Plutonia => "finale Plutonia ",
                GameMission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            let m = match self.gamemap {
                6 => Some("MAP06"),
                11 => Some("MAP11"),
                20 => Some("MAP20"),
                30 => Some("MAP30"),
                15 => Some("MAP15"),
                31 => Some("MAP31"),
                _ => None,
            };
            match m {
                Some(m) => (Some(format!("{}{}", prefix, m)), format!("BGFLAT{}", &m[3..])),
                None => (None, "BGFLAT06".to_string()),
            }
        } else {
            match self.gameepisode {
                1..=4 => (Some(format!("finale E{}", self.gameepisode)), format!("BGFLATE{}", self.gameepisode)),
                _ => (None, "BGFLATE1".to_string()),
            }
        };
        let text = text_key.map(|k| self.text(&k)).unwrap_or_default();
        let flat = self.info.bg_flat(&flat_key).to_string();
        if self.mode == GameMode::Commercial {
            self.music_by_name("read_m", true);
        } else {
            self.music_by_name("victor", true);
        }
        let f = &mut self.ui.f;
        f.text = text;
        f.flat = flat;
        f.stage = FinaleStage::Text;
        f.count = 0;
    }

    fn f_start_cast(&mut self) {
        self.ui.wipe_force = true;
        let see = self.info.mobjinfo[CAST_ORDER[0].0].seestate;
        let tics = self.info.states[see as usize].tics;
        let f = &mut self.ui.f;
        f.castnum = 0;
        f.caststate = see;
        f.casttics = tics;
        f.castdeath = false;
        f.stage = FinaleStage::Cast;
        f.castframes = 0;
        f.castonmelee = 0;
        f.castattacking = false;
        self.music_by_name("evil", true);
    }

    fn f_cast_ticker(&mut self) {
        self.ui.f.casttics -= 1;
        if self.ui.f.casttics > 0 {
            return;
        }
        let cur = self.ui.f.caststate;
        let cs = self.info.states[cur as usize];
        let mut goto_stop = false;
        if cs.tics == -1 || cs.next == 0 {
            let f = &mut self.ui.f;
            f.castnum += 1;
            f.castdeath = false;
            if f.castnum >= CAST_ORDER.len() {
                f.castnum = 0;
            }
            let mi = self.info.mobjinfo[CAST_ORDER[f.castnum].0];
            if mi.seesound != 0 {
                self.start_sound(None, mi.seesound);
            }
            self.ui.f.caststate = mi.seestate;
            self.ui.f.castframes = 0;
        } else if cur == S_PLAY_ATK1 {
            goto_stop = true;
        } else {
            let st = cs.next;
            self.ui.f.caststate = st;
            self.ui.f.castframes += 1;
            if let Some(s) = cast_sound(st) {
                self.start_sound(None, sfx(s));
            }
        }
        let mi = self.info.mobjinfo[CAST_ORDER[self.ui.f.castnum].0];
        let f = &mut self.ui.f;
        if !goto_stop && f.castframes == 12 {
            f.castattacking = true;
            f.caststate = if f.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
            f.castonmelee ^= 1;
            if f.caststate == 0 {
                f.caststate = if f.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
            }
        }
        if goto_stop || (f.castattacking && (f.castframes == 24 || f.caststate == mi.seestate)) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = mi.seestate;
        }
        f.casttics = self.info.states[f.caststate as usize].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }

    /// One tic of the finale (chapter 10 §6.1).
    pub fn f_ticker(&mut self) {
        if self.mode == GameMode::Commercial && self.ui.f.count > 50 {
            if self.players.iter().any(|p| p.cmd.buttons != 0) {
                if self.gamemap == 30 {
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.ui.f.count += 1;
        if self.ui.f.stage == FinaleStage::Cast {
            self.f_cast_ticker();
            return;
        }
        if self.mode == GameMode::Commercial {
            return;
        }
        let f = &mut self.ui.f;
        if f.stage == FinaleStage::Text && f.count > f.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            f.count = 0;
            f.stage = FinaleStage::ArtScreen;
            f.laststage = 0;
            self.ui.wipe_force = true;
            if self.gameepisode == 3 {
                self.music_by_name("bunny", false);
            }
        }
    }

    /// Keys during the cast (chapter 10 §6.3).
    pub fn f_responder(&mut self, ev: &Event) -> bool {
        if self.ui.f.stage != FinaleStage::Cast {
            return false;
        }
        if !matches!(ev, Event::KeyDown(_)) {
            return false;
        }
        if self.ui.f.castdeath {
            return true;
        }
        let mi = self.info.mobjinfo[CAST_ORDER[self.ui.f.castnum].0];
        let f = &mut self.ui.f;
        f.castdeath = true;
        f.caststate = mi.deathstate;
        f.casttics = self.info.states[mi.deathstate as usize].tics;
        f.castframes = 0;
        f.castattacking = false;
        if mi.deathsound != 0 {
            self.start_sound(None, mi.deathsound);
        }
        true
    }
}
