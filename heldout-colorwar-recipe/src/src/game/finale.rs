//! Finale (chapter 10 §6): text, end pictures and the cast, as far as time and buttons go.
use super::info::*;
use super::sound::Origin;
use super::*;

#[derive(Clone, Debug, Default)]
pub struct FinaleState {
    /// 0 text, 1 end picture, 2 cast
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    // cast
    pub castnum: usize,
    pub casttics: i32,
    pub caststate: usize,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
    /// last end picture number for which pistol played
    pub laststage: i32,
    pub wipe: bool,
}

pub const CAST_ORDER: [(usize, &str); 17] = [
    (mt::ZOMBIEMAN, "cast zombieman"),
    (mt::SHOTGUN_GUY, "cast shotgun guy"),
    (mt::CHAINGUNNER, "cast heavy weapon dude"),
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

impl Game {
    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (key, flat, music) = if self.commercial {
            let k = match self.gamemap {
                6 => ("finale MAP06", "slime16", "BGFLAT06"),
                11 => ("finale MAP11", "rrock14", "BGFLAT11"),
                20 => ("finale MAP20", "rrock07", "BGFLAT20"),
                30 => ("finale MAP30", "rrock17", "BGFLAT30"),
                15 => ("finale MAP15", "rrock13", "BGFLAT15"),
                31 => ("finale MAP31", "rrock19", "BGFLAT31"),
                _ => ("finale MAP06", "slime16", "BGFLAT06"),
            };
            (k.0, self.texts.get(k.2).cloned().unwrap_or(k.1.to_string()), "read_m")
        } else {
            let k = match self.gameepisode {
                1 => ("finale E1", "floor4_8", "BGFLATE1"),
                2 => ("finale E2", "sflr6_1", "BGFLATE2"),
                3 => ("finale E3", "mflr8_4", "BGFLATE3"),
                4 => ("finale E4", "mflr8_3", "BGFLATE4"),
                _ => ("finale E1", "floor4_8", "BGFLATE1"),
            };
            (k.0, self.texts.get(k.2).cloned().unwrap_or(k.1.to_string()), "victor")
        };
        let n = MUSIC.iter().position(|x| *x == music).unwrap();
        self.change_music(n, true);
        self.finale = FinaleState { text: self.text(key), flat, ..Default::default() };
    }

    pub fn finale_ticker(&mut self) {
        if self.commercial && self.finale.count > 50 {
            if (0..MAXPLAYERS).any(|i| self.players[i].cmd.buttons != 0) {
                if self.gamemap == 30 {
                    self.start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.finale.count += 1;
        if self.finale.stage == 2 {
            self.cast_ticker();
            return;
        }
        if self.commercial {
            return;
        }
        if self.finale.stage == 0 && self.finale.count as usize > self.finale.text.len() * 3 + 250 {
            self.finale.count = 0;
            self.finale.stage = 1;
            self.finale.wipe = true;
            if self.gameepisode == 3 {
                let n = MUSIC.iter().position(|x| *x == "bunny").unwrap();
                self.change_music(n, false);
            }
        }
        if self.finale.stage == 1 && self.gameepisode == 3 {
            let c = self.finale.count;
            if c >= 1180 {
                let n = ((c - 1180) / 5).min(6);
                if n > self.finale.laststage {
                    self.finale.laststage = n;
                    self.start_sound(Origin::None, sfx::PISTOL);
                }
            }
        }
    }

    pub fn start_cast(&mut self) {
        self.finale.wipe = true;
        self.finale.castnum = 0;
        let ty = CAST_ORDER[0].0;
        self.finale.caststate = self.mobjinfo[ty].seestate;
        self.finale.casttics = self.states[self.finale.caststate].tics;
        self.finale.castdeath = false;
        self.finale.stage = 2;
        self.finale.castframes = 0;
        self.finale.castonmelee = 0;
        self.finale.castattacking = false;
        let n = MUSIC.iter().position(|x| *x == "evil").unwrap();
        self.change_music(n, true);
    }

    fn cast_ticker(&mut self) {
        let f = &mut self.finale;
        f.casttics -= 1;
        if f.casttics > 0 {
            return;
        }
        let st = self.states[f.caststate];
        if st.tics == -1 || st.next == 0 {
            f.castnum += 1;
            f.castdeath = false;
            if f.castnum >= CAST_ORDER.len() {
                f.castnum = 0;
            }
            let ty = CAST_ORDER[f.castnum].0;
            let info = self.mobjinfo[ty];
            f.caststate = info.seestate;
            f.castframes = 0;
            if info.seesound != 0 {
                self.start_sound(Origin::None, info.seesound);
            }
        } else {
            if f.caststate == st::PLAYER_ATTACK_1 {
                // stop attack
                f.castattacking = false;
                f.castframes = 0;
                let ty = CAST_ORDER[f.castnum].0;
                f.caststate = self.mobjinfo[ty].seestate;
                f.casttics = self.states[f.caststate].tics;
                if f.casttics == -1 {
                    f.casttics = 15;
                }
                return;
            }
            f.caststate = st.next as usize;
            f.castframes += 1;
            let snd = match f.caststate {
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
                self.start_sound(Origin::None, snd);
            }
        }
        let f = &mut self.finale;
        let ty = CAST_ORDER[f.castnum].0;
        let info = self.mobjinfo[ty];
        if f.castframes == 12 {
            f.castattacking = true;
            if f.castonmelee != 0 {
                f.caststate = info.meleestate;
            } else {
                f.caststate = info.missilestate;
            }
            f.castonmelee ^= 1;
            if f.caststate == 0 {
                if f.castonmelee != 0 {
                    f.caststate = info.meleestate;
                } else {
                    f.caststate = info.missilestate;
                }
            }
        }
        if f.castattacking && (f.castframes == 24 || f.caststate == info.seestate) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        f.casttics = self.states[f.caststate].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }

    /// A key went down during the cast.
    pub fn cast_key(&mut self) -> bool {
        if self.gamestate != GameState::Finale || self.finale.stage != 2 {
            return false;
        }
        if self.finale.castdeath {
            return true;
        }
        let ty = CAST_ORDER[self.finale.castnum].0;
        let info = self.mobjinfo[ty];
        let f = &mut self.finale;
        f.castdeath = true;
        f.caststate = info.deathstate;
        f.casttics = self.states[f.caststate].tics;
        f.castframes = 0;
        f.castattacking = false;
        // paint: the death sounds of monsters are never played
        if info.deathsound != 0 && (!self.variant_on || ty == mt::PLAYER) {
            self.start_sound(Origin::None, info.deathsound);
        }
        true
    }
}
