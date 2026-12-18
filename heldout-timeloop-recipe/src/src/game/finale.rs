//! Finale logic (chapter 10 §6): text screens, end pictures and the cast. Drawing is in `crate::screen`.
use super::*;
use crate::tables::*;

/// Cast order: (type, text key).
pub const CAST: [(usize, &str); 17] = [
    (MT_ZOMBIEMAN, "cast zombieman"),
    (MT_SHOTGUNGUY, "cast shotgun guy"),
    (MT_CHAINGUNNER, "cast chaingunner"),
    (MT_IMP, "cast imp"),
    (MT_DEMON, "cast demon"),
    (MT_LOSTSOUL, "cast lost soul"),
    (MT_CACODEMON, "cast cacodemon"),
    (MT_HELLKNIGHT, "cast hell knight"),
    (MT_BARON, "cast baron"),
    (MT_ARACHNOTRON, "cast arachnotron"),
    (MT_PAINELEMENTAL, "cast pain elemental"),
    (MT_REVENANT, "cast revenant"),
    (MT_MANCUBUS, "cast mancubus"),
    (MT_ARCHVILE, "cast arch-vile"),
    (MT_SPIDERMASTERMIND, "cast spider mastermind"),
    (MT_CYBERDEMON, "cast cyberdemon"),
    (MT_PLAYER, "cast player"),
];

const S_PLAY_ATK1: i32 = 154;

#[derive(Default, Clone)]
pub struct Finale {
    /// 0 text, 1 end picture, 2 cast
    pub stage: i32,
    pub count: i32,
    pub text: String,
    /// name of the flat behind the text
    pub flat: String,
    pub castnum: usize,
    pub caststate: i32,
    pub casttics: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: bool,
    pub castattacking: bool,
    /// last stage of the bunny scroll's "the end" (§6.2)
    pub laststage: i32,
    /// the next picture begins with a melt
    pub force_wipe: bool,
}

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        // end of a level: palette 0 and the number forgotten (§1.5)
        self.st.st_palette = -1;
        self.st.shown_palette = 0;
        let (bg, key): (&str, String) = if self.mode != Mode::Commercial {
            self.s_start_music("victor", true);
            match self.gameepisode {
                1 => ("BGFLATE1", "finale E1".into()),
                2 => ("BGFLATE2", "finale E2".into()),
                3 => ("BGFLATE3", "finale E3".into()),
                4 => ("BGFLATE4", "finale E4".into()),
                _ => ("", String::new()),
            }
        } else {
            self.s_start_music("read_m", true);
            let pre = match self.mission {
                Mission::Plutonia => "finale Plutonia ",
                Mission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            match self.gamemap {
                6 => ("BGFLAT06", format!("{}MAP06", pre)),
                11 => ("BGFLAT11", format!("{}MAP11", pre)),
                20 => ("BGFLAT20", format!("{}MAP20", pre)),
                30 => ("BGFLAT30", format!("{}MAP30", pre)),
                15 => ("BGFLAT15", format!("{}MAP15", pre)),
                31 => ("BGFLAT31", format!("{}MAP31", pre)),
                _ => ("", String::new()),
            }
        };
        self.fi.flat = self.info.bg.get(bg).cloned().unwrap_or_default();
        self.fi.text = if key.is_empty() { String::new() } else { self.info.text(&key).to_string() };
        self.fi.stage = 0;
        self.fi.count = 0;
    }

    fn f_start_cast(&mut self) {
        self.fi.force_wipe = true;
        self.fi.castnum = 0;
        self.fi.caststate = self.info.mobjinfo[CAST[0].0].seestate;
        self.fi.casttics = self.info.states[self.fi.caststate as usize].tics;
        self.fi.castdeath = false;
        self.fi.stage = 2;
        self.fi.castframes = 0;
        self.fi.castonmelee = false;
        self.fi.castattacking = false;
        self.s_start_music("evil", true);
    }

    fn f_cast_ticker(&mut self) {
        self.fi.casttics -= 1;
        if self.fi.casttics > 0 {
            return;
        }
        let st = self.info.states[self.fi.caststate as usize];
        let mut stop_attack = false;
        if st.tics == -1 || st.next == 0 {
            self.fi.castnum += 1;
            self.fi.castdeath = false;
            if self.fi.castnum >= CAST.len() {
                self.fi.castnum = 0;
            }
            let info = self.info.mobjinfo[CAST[self.fi.castnum].0];
            if info.seesound != 0 {
                self.start_sound(sound::Origin::None, info.seesound);
            }
            self.fi.caststate = info.seestate;
            self.fi.castframes = 0;
        } else if self.fi.caststate == S_PLAY_ATK1 {
            stop_attack = true;
        } else {
            let n = st.next;
            self.fi.caststate = n;
            self.fi.castframes += 1;
            let sfx = match n {
                154 => SFX_DSHTGN,
                185 => SFX_PISTOL,
                218 => SFX_SHOTGN,
                256 => SFX_VILATK,
                336 => SFX_SKESWG,
                338 => SFX_SKEPCH,
                340 => SFX_SKEATK,
                377 | 380 | 383 => SFX_FIRSHT,
                417 | 418 | 419 => SFX_SHOTGN,
                454 => SFX_CLAW,
                486 => SFX_SGTATK,
                505 | 538 | 567 => SFX_FIRSHT,
                590 => SFX_SKLATK,
                616 | 617 => SFX_SHOTGN,
                648 => SFX_PLASMA,
                685 | 687 | 689 => SFX_RLAUNC,
                710 => SFX_SKLATK,
                _ => 0,
            };
            if sfx != 0 {
                self.start_sound(sound::Origin::None, sfx);
            }
        }
        let info = self.info.mobjinfo[CAST[self.fi.castnum].0];
        if !stop_attack {
            if self.fi.castframes == 12 {
                self.fi.castattacking = true;
                self.fi.caststate = if self.fi.castonmelee { info.meleestate } else { info.missilestate };
                self.fi.castonmelee = !self.fi.castonmelee;
                if self.fi.caststate == 0 {
                    self.fi.caststate = if self.fi.castonmelee { info.meleestate } else { info.missilestate };
                }
            }
            if self.fi.castattacking && (self.fi.castframes == 24 || self.fi.caststate == info.seestate) {
                stop_attack = true;
            }
        }
        if stop_attack {
            self.fi.castattacking = false;
            self.fi.castframes = 0;
            self.fi.caststate = info.seestate;
        }
        self.fi.casttics = self.info.states[self.fi.caststate as usize].tics;
        if self.fi.casttics == -1 {
            self.fi.casttics = 15;
        }
    }

    pub fn f_ticker(&mut self) {
        if self.mode == Mode::Commercial && self.fi.count > 50 {
            if self.players.iter().any(|p| p.cmd.buttons != 0) {
                if self.gamemap == 30 {
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.fi.count += 1;
        if self.fi.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.mode == Mode::Commercial {
            return;
        }
        if self.fi.stage == 0 && self.fi.count > self.fi.text.len() as i32 * 3 + 250 {
            self.fi.count = 0;
            self.fi.stage = 1;
            self.fi.force_wipe = true;
            if self.gameepisode == 3 {
                self.s_start_music("bunny", false);
            }
        }
    }
}

impl Game {
    /// Keys during the finale (chapter 10 §6.3).
    pub fn f_responder(&mut self, ev: input::Event) -> bool {
        if self.fi.stage != 2 {
            return false;
        }
        let input::Event::KeyDown(_) = ev else { return false };
        if self.fi.castdeath {
            return true;
        }
        let info = self.info.mobjinfo[CAST[self.fi.castnum].0];
        self.fi.castdeath = true;
        self.fi.caststate = info.deathstate;
        self.fi.casttics = self.info.states[self.fi.caststate as usize].tics;
        self.fi.castframes = 0;
        self.fi.castattacking = false;
        if info.deathsound != 0 {
            self.start_sound(sound::Origin::None, info.deathsound);
        }
        true
    }
}
