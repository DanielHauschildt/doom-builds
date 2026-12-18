//! Finale (chapter 10 §6). Drawing is in render/ui.rs.
use super::data::{mt, mus, sfx};
use super::defs::*;
use super::sound::Origin;
use super::{Event, Game};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FinaleStage {
    #[default]
    Text,
    ArtScreen,
    Cast,
}

#[derive(Clone, Debug, Default)]
pub struct Finale {
    pub count: i32,
    pub stage: FinaleStage,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub caststate: usize,
    pub casttics: i32,
    pub castframes: i32,
    pub castonmelee: bool,
    pub castattacking: bool,
    pub castdeath: bool,
    pub laststage: i32,
}

/// Cast order: thing kind and text key.
pub const CAST: [(usize, &str); 17] = [
    (mt::ZOMBIEMAN, "CC_ZOMBIE"),
    (mt::SHOTGUN_GUY, "CC_SHOTGUN"),
    (mt::CHAINGUNNER, "CC_HEAVY"),
    (mt::IMP, "CC_IMP"),
    (mt::DEMON, "CC_DEMON"),
    (mt::LOST_SOUL, "CC_LOST"),
    (mt::CACODEMON, "CC_CACO"),
    (mt::HELL_KNIGHT, "CC_HELL"),
    (mt::BARON, "CC_BARON"),
    (mt::ARACHNOTRON, "CC_ARACH"),
    (mt::PAIN_ELEMENTAL, "CC_PAIN"),
    (mt::REVENANT, "CC_REVEN"),
    (mt::MANCUBUS, "CC_MANCU"),
    (mt::ARCH_VILE, "CC_ARCH"),
    (mt::SPIDER_MASTERMIND, "CC_SPIDER"),
    (mt::CYBERDEMON, "CC_CYBER"),
    (mt::PLAYER, "CC_HERO"),
];

const S_PLAY_ATK1: usize = 154;

fn cast_sound(st: usize) -> usize {
    match st {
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
    }
}

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        if self.am.active {
            self.am_stop();
        }
        self.am.active = false;
        let (key, flat, bg) = if self.gamemode == GameMode::Commercial {
            let prefix = match self.gamemission {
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
            match self.gameepisode {
                2 => ("finale E2".to_string(), "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3".to_string(), "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4".to_string(), "MFLR8_3", "BGFLATE4"),
                _ => ("finale E1".to_string(), "FLOOR4_8", "BGFLATE1"),
            }
        };
        self.fin.text = self.text(&key);
        self.fin.flat = self.texts.map.get(bg).cloned().unwrap_or_else(|| flat.to_string());
        self.fin.stage = FinaleStage::Text;
        self.fin.count = 0;
        let m = if self.gamemode == GameMode::Commercial { mus::READ_M } else { mus::VICTOR };
        self.change_music(m, true);
    }

    fn f_start_cast(&mut self) {
        self.wipe_requested = true;
        self.fin.castnum = 0;
        self.fin.caststate = self.mobjinfo[CAST[0].0].seestate as usize;
        self.fin.casttics = self.states[self.fin.caststate].tics;
        self.fin.castdeath = false;
        self.fin.stage = FinaleStage::Cast;
        self.fin.castframes = 0;
        self.fin.castonmelee = false;
        self.fin.castattacking = false;
        self.change_music(mus::EVIL, true);
    }

    fn f_cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let cur = self.states[self.fin.caststate];
        let mut stop_attack = false;
        if cur.tics == -1 || cur.next == 0 {
            self.fin.castnum += 1;
            self.fin.castdeath = false;
            if self.fin.castnum >= CAST.len() {
                self.fin.castnum = 0;
            }
            let info = self.mobjinfo[CAST[self.fin.castnum].0];
            if info.seesound != 0 {
                self.start_sound(Origin::None, info.seesound as usize);
            }
            self.fin.caststate = info.seestate as usize;
            self.fin.castframes = 0;
        } else if self.fin.caststate == S_PLAY_ATK1 {
            stop_attack = true;
        } else {
            let st = cur.next as usize;
            self.fin.caststate = st;
            self.fin.castframes += 1;
            let s = cast_sound(st);
            if s != 0 {
                self.start_sound(Origin::None, s);
            }
        }
        let info = self.mobjinfo[CAST[self.fin.castnum].0];
        if !stop_attack {
            if self.fin.castframes == 12 {
                self.fin.castattacking = true;
                self.fin.caststate =
                    if self.fin.castonmelee { info.meleestate as usize } else { info.missilestate as usize };
                self.fin.castonmelee = !self.fin.castonmelee;
                if self.fin.caststate == 0 {
                    self.fin.caststate =
                        if self.fin.castonmelee { info.meleestate as usize } else { info.missilestate as usize };
                }
            }
            if self.fin.castattacking
                && (self.fin.castframes == 24 || self.fin.caststate == info.seestate as usize)
            {
                stop_attack = true;
            }
        }
        if stop_attack {
            self.fin.castattacking = false;
            self.fin.castframes = 0;
            self.fin.caststate = info.seestate as usize;
        }
        self.fin.casttics = self.states[self.fin.caststate].tics;
        if self.fin.casttics == -1 {
            self.fin.casttics = 15;
        }
    }

    pub fn f_ticker(&mut self) {
        if self.gamemode == GameMode::Commercial && self.fin.count > 50 {
            if (0..MAXPLAYERS).any(|i| self.players[i].cmd.buttons != 0) {
                if self.gamemap == 30 {
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.fin.count += 1;
        if self.fin.stage == FinaleStage::Cast {
            self.f_cast_ticker();
            return;
        }
        if self.gamemode == GameMode::Commercial {
            return;
        }
        if self.fin.stage == FinaleStage::Text && self.fin.count > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = FinaleStage::ArtScreen;
            self.wipe_requested = true;
            if self.gameepisode == 3 {
                self.change_music(mus::BUNNY, false);
            }
        }
        if self.fin.stage == FinaleStage::ArtScreen && self.gameepisode == 3 {
            if self.fin.count < 1180 {
                self.fin.laststage = 0;
            } else {
                let stage = ((self.fin.count - 1180) / 5).min(6);
                if stage > self.fin.laststage {
                    self.start_sound(Origin::None, sfx::PISTOL);
                    self.fin.laststage = stage;
                }
            }
        }
    }

    pub fn f_responder(&mut self, ev: Event) -> bool {
        if self.fin.stage != FinaleStage::Cast {
            return false;
        }
        if !matches!(ev, Event::KeyDown(_)) {
            return false;
        }
        if self.fin.castdeath {
            return true;
        }
        let info = self.mobjinfo[CAST[self.fin.castnum].0];
        self.fin.castdeath = true;
        self.fin.caststate = info.deathstate as usize;
        self.fin.casttics = self.states[self.fin.caststate].tics;
        self.fin.castframes = 0;
        self.fin.castattacking = false;
        if info.deathsound != 0 {
            self.start_sound(Origin::None, info.deathsound as usize);
        }
        true
    }
}
