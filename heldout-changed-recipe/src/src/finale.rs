// Finale logic (chapter 10 §6). Drawing is in ui.rs.
use crate::game::*;
use crate::tables::{mt, mus, sfx, st};

pub const CAST: [(usize, &str); 17] = [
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

pub struct FinState {
    pub stage: i32, // 0 text, 1 art, 2 cast
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub caststate: i32,
    pub casttics: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: bool,
    pub castattacking: bool,
    pub laststage: i32,
}

impl FinState {
    pub fn new() -> FinState {
        FinState { stage: 0, count: 0, text: String::new(), flat: String::new(), castnum: 0, caststate: 0, casttics: 0, castdeath: false, castframes: 0, castonmelee: false, castattacking: false, laststage: 0 }
    }
}

impl Game {
    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (key, flat, bg): (String, &str, &str) = if self.is_commercial() {
            self.change_music(mus::READ_M, true);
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
            self.change_music(mus::VICTOR, true);
            match self.gameepisode {
                1 => ("finale E1".to_string(), "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2".to_string(), "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3".to_string(), "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4".to_string(), "MFLR8_3", "BGFLATE4"),
                _ => ("finale E1".to_string(), "FLOOR4_8", "BGFLATE1"),
            }
        };
        self.fin.text = self.text(&key);
        self.fin.flat = self.info.bgflats.get(bg).cloned().unwrap_or_else(|| flat.to_string());
        self.fin.stage = 0;
        self.fin.count = 0;
    }

    fn start_cast(&mut self) {
        self.wipegamestate = None;
        self.force_wipe = true;
        self.fin.castnum = 0;
        let info = &self.info.mobjinfo[CAST[0].0];
        self.fin.caststate = info.seestate;
        self.fin.casttics = self.info.states[info.seestate as usize].tics;
        self.fin.castdeath = false;
        self.fin.stage = 2;
        self.fin.castframes = 0;
        self.fin.castonmelee = false;
        self.fin.castattacking = false;
        self.change_music(mus::EVIL, true);
    }

    fn cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let cur = self.info.states[self.fin.caststate as usize];
        let mut stopattack = false;
        if cur.tics == -1 || cur.next == 0 {
            self.fin.castnum += 1;
            self.fin.castdeath = false;
            if self.fin.castnum >= CAST.len() {
                self.fin.castnum = 0;
            }
            let info = self.info.mobjinfo[CAST[self.fin.castnum].0];
            if info.seesound != 0 {
                self.start_sound(SoundOrigin::None, info.seesound);
            }
            self.fin.caststate = info.seestate;
            self.fin.castframes = 0;
        } else if self.fin.caststate == st::PLAYER_ATTACK_1 {
            stopattack = true;
        } else {
            let stn = cur.next;
            self.fin.caststate = stn;
            self.fin.castframes += 1;
            let s = match stn {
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
            if s != 0 {
                self.start_sound(SoundOrigin::None, s);
            }
        }
        let info = self.info.mobjinfo[CAST[self.fin.castnum].0];
        if !stopattack {
            if self.fin.castframes == 12 {
                self.fin.castattacking = true;
                self.fin.caststate = if self.fin.castonmelee { info.meleestate } else { info.missilestate };
                self.fin.castonmelee = !self.fin.castonmelee;
                if self.fin.caststate == 0 {
                    self.fin.caststate = if self.fin.castonmelee { info.meleestate } else { info.missilestate };
                }
            }
            if self.fin.castattacking && (self.fin.castframes == 24 || self.fin.caststate == info.seestate) {
                stopattack = true;
            }
        }
        if stopattack {
            self.fin.castattacking = false;
            self.fin.castframes = 0;
            self.fin.caststate = info.seestate;
        }
        self.fin.casttics = self.info.states[self.fin.caststate as usize].tics;
        if self.fin.casttics == -1 {
            self.fin.casttics = 15;
        }
    }

    /// A key went down during the cast.
    pub fn cast_responder(&mut self) -> bool {
        if self.fin.stage != 2 {
            return false;
        }
        if self.fin.castdeath {
            return true;
        }
        let info = self.info.mobjinfo[CAST[self.fin.castnum].0];
        self.fin.castdeath = true;
        self.fin.caststate = info.deathstate;
        self.fin.casttics = self.info.states[info.deathstate as usize].tics;
        self.fin.castframes = 0;
        self.fin.castattacking = false;
        if info.deathsound != 0 {
            self.start_sound(SoundOrigin::None, info.deathsound);
        }
        true
    }

    pub fn finale_ticker(&mut self) {
        if self.is_commercial() && self.fin.count > 50 {
            let any = (0..4).any(|i| self.players[i].cmd.buttons != 0);
            if any {
                if self.gamemap == 30 {
                    self.start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.fin.count += 1;
        if self.fin.stage == 2 {
            self.cast_ticker();
            return;
        }
        if self.is_commercial() {
            return;
        }
        if self.fin.stage == 0 && self.fin.count > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.wipegamestate = None;
            self.force_wipe = true;
            if self.gameepisode == 3 {
                self.change_music(mus::BUNNY, false);
            }
        }
    }
}
