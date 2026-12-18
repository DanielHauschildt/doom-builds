//! Finale: text, end pictures of Doom 1, cast of Doom II (chapter 10 §6), with the variant's endings.
use super::input::*;
use super::types::*;
use super::*;
use crate::data::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FinaleStage {
    #[default]
    Text,
    ArtScreen,
    Cast,
}

#[derive(Clone, Default)]
pub struct Finale {
    pub stage: FinaleStage,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub casttics: i32,
    pub caststate: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
    pub laststage: i32,
}

pub const CAST_ORDER: [(&str, usize); 17] = [
    ("cast zombieman", MT_ZOMBIEMAN),
    ("cast shotgun guy", MT_SHOTGUN_GUY),
    ("cast chaingunner", MT_CHAINGUNNER),
    ("cast imp", MT_IMP),
    ("cast demon", MT_DEMON),
    ("cast lost soul", MT_LOST_SOUL),
    ("cast cacodemon", MT_CACODEMON),
    ("cast hell knight", MT_HELL_KNIGHT),
    ("cast baron", MT_BARON),
    ("cast arachnotron", MT_ARACHNOTRON),
    ("cast pain elemental", MT_PAIN_ELEMENTAL),
    ("cast revenant", MT_REVENANT),
    ("cast mancubus", MT_MANCUBUS),
    ("cast arch-vile", MT_ARCH_VILE),
    ("cast spider mastermind", MT_SPIDER_MASTERMIND),
    ("cast cyberdemon", MT_CYBERDEMON),
    ("cast player", MT_PLAYER),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (key, flat, bg): (String, &str, &str) = if self.commercial() {
            self.s_change_music_name("read_m", true);
            let prefix = match self.mission {
                Mission::Plutonia => "finale Plutonia ",
                Mission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            let (m, f, b) = match self.gamemap {
                6 => ("MAP06", "SLIME16", "BGFLAT06"),
                11 => ("MAP11", "RROCK14", "BGFLAT11"),
                20 => ("MAP20", "RROCK07", "BGFLAT20"),
                30 => ("MAP30", "RROCK17", "BGFLAT30"),
                15 => ("MAP15", "RROCK13", "BGFLAT15"),
                31 => ("MAP31", "RROCK19", "BGFLAT31"),
                _ => ("MAP06", "SLIME16", "BGFLAT06"),
            };
            (format!("{}{}", prefix, m), f, b)
        } else {
            self.s_change_music_name("victor", true);
            match self.gameepisode {
                2 => ("finale E2".into(), "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3".into(), "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4".into(), "MFLR8_3", "BGFLATE4"),
                _ => ("finale E1".into(), "FLOOR4_8", "BGFLATE1"),
            }
        };
        self.fin.text = self.text(&key);
        self.fin.flat = self.defs.bgflat(bg, flat);
        self.fin.stage = FinaleStage::Text;
        self.fin.count = 0;
    }

    pub fn f_responder(&mut self, ev: Event) -> bool {
        if self.fin.stage == FinaleStage::Cast {
            if let Event::KeyDown(_) = ev {
                if self.fin.castdeath {
                    return true;
                }
                self.fin.castdeath = true;
                let t = CAST_ORDER[self.fin.castnum].1;
                let info = self.defs.mobjinfo[t].clone();
                self.fin.caststate = info.deathstate;
                self.fin.casttics = self.defs.states[info.deathstate as usize].tics;
                self.fin.castframes = 0;
                self.fin.castattacking = false;
                if info.deathsound != 0 {
                    self.start_sound(SoundOrigin::None, info.deathsound);
                }
                return true;
            }
        }
        false
    }

    pub fn f_ticker(&mut self) {
        if self.commercial() && self.fin.count > 50 {
            let any = (0..4).any(|i| self.players[i].cmd.buttons != 0);
            if any {
                if self.gamemap == 30 {
                    if self.variant {
                        // Roguelike §4: the run is complete instead of the cast
                        self.request_end_run(true);
                        return;
                    }
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        // Roguelike §4: end of a Doom 1 episode
        if self.variant && !self.commercial() && self.fin.stage == FinaleStage::Text && self.fin.count > 50 {
            let any = (0..4).any(|i| self.players[i].cmd.buttons != 0);
            if any {
                self.variant_episode_end();
                return;
            }
        }
        self.fin.count += 1;
        if self.fin.stage == FinaleStage::Cast {
            self.f_cast_ticker();
            return;
        }
        if self.commercial() {
            return;
        }
        if self.fin.stage == FinaleStage::Text && self.fin.count > self.fin.text.len() as i32 * 3 + 250 {
            if self.variant {
                self.variant_episode_end();
                return;
            }
            self.fin.count = 0;
            self.fin.stage = FinaleStage::ArtScreen;
            self.wipe_requested = true;
            if self.gameepisode == 3 {
                self.s_change_music_name("bunny", false);
            }
        }
    }

    fn f_start_cast(&mut self) {
        self.wipe_requested = true;
        self.fin.castnum = 0;
        let info = &self.defs.mobjinfo[CAST_ORDER[0].1];
        self.fin.caststate = info.seestate;
        self.fin.casttics = self.defs.states[info.seestate as usize].tics;
        self.fin.castdeath = false;
        self.fin.stage = FinaleStage::Cast;
        self.fin.castframes = 0;
        self.fin.castonmelee = 0;
        self.fin.castattacking = false;
        self.s_change_music_name("evil", true);
    }

    fn f_cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let st = self.defs.states[self.fin.caststate as usize];
        let mut goto_stopattack = false;
        if st.tics == -1 || st.next == 0 {
            // next character
            self.fin.castnum += 1;
            self.fin.castdeath = false;
            if self.fin.castnum >= CAST_ORDER.len() {
                self.fin.castnum = 0;
            }
            let info = self.defs.mobjinfo[CAST_ORDER[self.fin.castnum].1].clone();
            if info.seesound != 0 {
                self.start_sound(SoundOrigin::None, info.seesound);
            }
            self.fin.caststate = info.seestate;
            self.fin.castframes = 0;
        } else {
            if self.fin.caststate == S_PLAYER_ATTACK_1_154 {
                goto_stopattack = true;
            } else {
                self.fin.caststate = st.next;
                self.fin.castframes += 1;
                let sfx = match self.fin.caststate {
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
                    self.start_sound(SoundOrigin::None, sfx);
                }
            }
        }
        let info = self.defs.mobjinfo[CAST_ORDER[self.fin.castnum].1].clone();
        if !goto_stopattack && self.fin.castframes == 12 {
            self.fin.castattacking = true;
            if self.fin.castonmelee != 0 {
                self.fin.caststate = info.meleestate;
            } else {
                self.fin.caststate = info.missilestate;
            }
            self.fin.castonmelee ^= 1;
            if self.fin.caststate == 0 {
                if self.fin.castonmelee != 0 {
                    self.fin.caststate = info.meleestate;
                } else {
                    self.fin.caststate = info.missilestate;
                }
            }
        }
        if goto_stopattack || (self.fin.castattacking && (self.fin.castframes == 24 || self.fin.caststate == info.seestate)) {
            self.fin.castattacking = false;
            self.fin.castframes = 0;
            self.fin.caststate = info.seestate;
        }
        self.fin.casttics = self.defs.states[self.fin.caststate as usize].tics;
        if self.fin.casttics == -1 {
            self.fin.casttics = 15;
        }
    }
}
