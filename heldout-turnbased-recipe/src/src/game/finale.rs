//! Finale logic: story text, end pictures, cast (chapter 10 §6). Drawing is in the ui part.

use super::data::Action;
use super::mobj::*;
use super::*;

pub const TEXTSPEED: i32 = 3;
pub const TEXTWAIT: i32 = 250;

pub const CAST_ORDER: [(usize, &str); 17] = [
    (mt::ZOMBIEMAN, "cast zombieman"),
    (mt::SHOTGUN_GUY, "cast shotgun guy"),
    (mt::CHAINGUNNER, "cast chaingunner"),
    (mt::IMP, "cast imp"),
    (mt::DEMON, "cast demon"),
    (mt::LOST_SOUL, "cast lost soul"),
    (mt::CACODEMON, "cast cacodemon"),
    (mt::HELL_KNIGHT, "cast hell knight"),
    (mt::BARON, "cast baron"),
    (mt::ARACHNOTRON, "cast arachnotron"),
    (mt::PAIN_ELEMENTAL, "cast pain elemental"),
    (mt::REVENANT, "cast revenant"),
    (mt::MANCUBUS, "cast mancubus"),
    (mt::ARCH_VILE, "cast arch-vile"),
    (mt::SPIDER_MASTERMIND, "cast spider mastermind"),
    (mt::CYBERDEMON, "cast cyberdemon"),
    (mt::PLAYER, "cast player"),
];

#[derive(Clone, Debug, Default)]
pub struct FinaleState {
    /// 0 text, 1 end picture, 2 cast
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub casttics: i32,
    pub caststate: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: bool,
    pub castattacking: bool,
    /// For the episode 3 end picture: the last "end" frame shown (display only).
    pub laststage: i32,
}

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automap_close_request = true;
        let (textkey, flatkey, default_flat): (String, &str, &str) = if self.gamemode != GameMode::Commercial {
            self.music_by_name("victor", true);
            match self.gameepisode {
                1 => ("finale E1".into(), "BGFLATE1", "FLOOR4_8"),
                2 => ("finale E2".into(), "BGFLATE2", "SFLR6_1"),
                3 => ("finale E3".into(), "BGFLATE3", "MFLR8_4"),
                4 => ("finale E4".into(), "BGFLATE4", "MFLR8_3"),
                _ => ("".into(), "", ""),
            }
        } else {
            self.music_by_name("read_m", true);
            let prefix = match self.gamemission {
                GameMission::Plutonia => "finale Plutonia ",
                GameMission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            let (m, fk, fl) = match self.gamemap {
                6 => ("MAP06", "BGFLAT06", "SLIME16"),
                11 => ("MAP11", "BGFLAT11", "RROCK14"),
                20 => ("MAP20", "BGFLAT20", "RROCK07"),
                30 => ("MAP30", "BGFLAT30", "RROCK17"),
                15 => ("MAP15", "BGFLAT15", "RROCK13"),
                31 => ("MAP31", "BGFLAT31", "RROCK19"),
                _ => ("", "", ""),
            };
            (if m.is_empty() { String::new() } else { format!("{}{}", prefix, m) }, fk, fl)
        };
        self.finale = FinaleState::default();
        self.finale.text = if textkey.is_empty() { String::new() } else { self.text(&textkey) };
        self.finale.flat = self.info.bg_names.get(flatkey).cloned().unwrap_or_else(|| default_flat.to_string());
    }

    fn f_start_cast(&mut self) {
        self.wipe_request = true;
        self.finale.castnum = 0;
        let info = self.info.mobjinfo[CAST_ORDER[0].0];
        self.finale.caststate = info.seestate;
        self.finale.casttics = self.info.states[info.seestate as usize].tics;
        self.finale.castdeath = false;
        self.finale.stage = 2;
        self.finale.castframes = 0;
        self.finale.castonmelee = false;
        self.finale.castattacking = false;
        self.music_by_name("evil", true);
    }

    fn f_cast_ticker(&mut self) {
        let f = &mut self.finale;
        f.casttics -= 1;
        if f.casttics > 0 {
            return;
        }
        let cur = self.info.states[f.caststate as usize];
        let mut stopattack = false;
        if cur.tics == -1 || cur.next == 0 {
            f.castnum += 1;
            f.castdeath = false;
            if f.castnum >= CAST_ORDER.len() {
                f.castnum = 0;
            }
            let info = self.info.mobjinfo[CAST_ORDER[f.castnum].0];
            f.caststate = info.seestate;
            f.castframes = 0;
            if info.seesound != 0 {
                self.start_sound(SoundOrigin::None, info.seesound);
            }
        } else if f.caststate == super::pspr::S_PLAY_ATK1 {
            stopattack = true;
        } else {
            let st = cur.next;
            f.caststate = st;
            f.castframes += 1;
            let snd = match st {
                154 => sfx::DSHTGN,
                185 => sfx::PISTOL,
                218 => sfx::SHOTGN,
                256 => sfx::VILATK,
                336 => sfx::SKESWG,
                338 => sfx::SKEPCH,
                340 => sfx::SKEATK,
                377 | 380 | 383 => sfx::FIRSHT,
                417 | 418 | 419 => sfx::SHOTGN,
                454 => sfx::CLAW,
                486 => sfx::SGTATK,
                505 | 538 | 567 => sfx::FIRSHT,
                590 => sfx::SKLATK,
                616 | 617 => sfx::SHOTGN,
                648 => sfx::PLASMA,
                685 | 687 | 689 => sfx::RLAUNC,
                710 => sfx::SKLATK,
                _ => 0,
            };
            if snd != 0 {
                self.start_sound(SoundOrigin::None, snd);
            }
        }
        let f = &mut self.finale;
        let info = self.info.mobjinfo[CAST_ORDER[f.castnum].0];
        if !stopattack {
            if f.castframes == 12 {
                f.castattacking = true;
                f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                f.castonmelee = !f.castonmelee;
                if f.caststate == 0 {
                    f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                }
            }
        }
        if stopattack || (f.castattacking && (f.castframes == 24 || f.caststate == info.seestate)) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        f.casttics = self.info.states[f.caststate as usize].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }

    /// A key going down during the cast.
    pub fn f_cast_responder(&mut self) -> bool {
        if self.finale.stage != 2 {
            return false;
        }
        if self.finale.castdeath {
            return true;
        }
        let info = self.info.mobjinfo[CAST_ORDER[self.finale.castnum].0];
        self.finale.castdeath = true;
        self.finale.caststate = info.deathstate;
        self.finale.casttics = self.info.states[info.deathstate as usize].tics;
        self.finale.castframes = 0;
        self.finale.castattacking = false;
        if info.deathsound != 0 {
            self.start_sound(SoundOrigin::None, info.deathsound);
        }
        true
    }

    pub fn f_ticker(&mut self) {
        if self.gamemode == GameMode::Commercial && self.finale.count > 50 {
            // the wait button of the variant has no effect here (VARIANT §3.2)
            let pressed = |b: u8| if b & BT_SPECIAL != 0 { b != 0 } else { b & !BT_WAIT != 0 };
            if (0..MAXPLAYERS).any(|i| pressed(self.players[i].cmd.buttons)) {
                if self.gamemap == 30 {
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.finale.count += 1;
        if self.finale.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.gamemode == GameMode::Commercial {
            return;
        }
        if self.finale.stage == 0 && self.finale.count > self.finale.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            self.finale.count = 0;
            self.finale.stage = 1;
            self.wipe_request = true;
            if self.gameepisode == 3 {
                self.music_by_name("bunny", false);
            }
        }
    }
}

#[allow(dead_code)]
fn _unused(_: Action) {}
