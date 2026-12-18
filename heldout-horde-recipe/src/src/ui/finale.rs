//! Finale: text screens, end pictures, cast (chapter 10 §6). OWNER: UI-B agent.
use super::Event;
use crate::game::info::mt;
use crate::game::*;

#[derive(Debug, Default, Clone)]
pub struct FinState {
    /// 0 text, 1 end picture (Doom 1), 2 cast
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    // cast
    pub castnum: usize,
    pub caststate: i32,
    pub casttics: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
    /// last `end` picture shown in the bunny scroll
    pub laststage: i32,
}

pub const CAST: [(usize, &str); 17] = [
    (mt::POSSESSED, "cast zombieman"),
    (mt::SHOTGUY, "cast shotgun guy"),
    (mt::CHAINGUY, "cast chaingunner"),
    (mt::TROOP, "cast imp"),
    (mt::SERGEANT, "cast demon"),
    (mt::SKULL, "cast lost soul"),
    (mt::HEAD, "cast cacodemon"),
    (mt::KNIGHT, "cast hell knight"),
    (mt::BRUISER, "cast baron"),
    (mt::BABY, "cast arachnotron"),
    (mt::PAIN, "cast pain elemental"),
    (mt::UNDEAD, "cast revenant"),
    (mt::FATSO, "cast mancubus"),
    (mt::VILE, "cast arch-vile"),
    (mt::SPIDER, "cast spider mastermind"),
    (mt::CYBORG, "cast cyberdemon"),
    (mt::PLAYER, "cast player"),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.am_close_quiet();
        self.st_level_end();
        let (key, flat, patch): (String, &str, &str) = if self.is_doom2() {
            self.s_change_music("read_m", true);
            let prefix = match self.kind {
                GameKind::Plutonia => "finale Plutonia ",
                GameKind::Tnt => "finale TNT ",
                _ => "finale ",
            };
            let (m, flat) = match self.gamemap {
                6 => ("MAP06", "SLIME16"),
                11 => ("MAP11", "RROCK14"),
                20 => ("MAP20", "RROCK07"),
                30 => ("MAP30", "RROCK17"),
                15 => ("MAP15", "RROCK13"),
                31 => ("MAP31", "RROCK19"),
                _ => ("", ""),
            };
            let patch = match self.gamemap {
                6 => "BGFLAT06",
                11 => "BGFLAT11",
                20 => "BGFLAT20",
                30 => "BGFLAT30",
                15 => "BGFLAT15",
                31 => "BGFLAT31",
                _ => "",
            };
            (if m.is_empty() { String::new() } else { format!("{}{}", prefix, m) }, flat, patch)
        } else {
            self.s_change_music("victor", true);
            match self.gameepisode {
                1 => ("finale E1".into(), "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2".into(), "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3".into(), "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4".into(), "MFLR8_3", "BGFLATE4"),
                _ => (String::new(), "", ""),
            }
        };
        let text = if key.is_empty() || !self.info.texts.contains_key(&key) { String::new() } else { self.text(&key) };
        let flat = self.info.bg_flats.get(patch).cloned().unwrap_or_else(|| flat.to_string());
        let f = &mut self.ui.fin;
        f.text = text;
        f.flat = flat;
        f.stage = 0;
        f.count = 0;
    }

    fn f_sound(&mut self, sfx: i32) {
        if sfx > 0 {
            self.s_start_sound(SndOrigin::None, sfx);
        }
    }

    fn f_start_cast(&mut self) {
        self.wipe_pending = true;
        let f = &mut self.ui.fin;
        f.castnum = 0;
        f.caststate = self.info.mobjinfo[CAST[0].0].seestate;
        f.casttics = self.info.states[f.caststate as usize].tics;
        f.castdeath = false;
        f.stage = 2;
        f.castframes = 0;
        f.castonmelee = 0;
        f.castattacking = false;
        self.s_change_music("evil", true);
    }

    pub fn f_ticker(&mut self) {
        if self.is_doom2() && self.ui.fin.count > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.gamemap == 30 {
                self.f_start_cast();
            } else {
                // the text is finished: going to the next level is pending (chapter 01 §6.4)
                self.gameaction = GameAction::WorldDone;
            }
        }
        self.ui.fin.count += 1;
        if self.ui.fin.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.is_doom2() {
            return;
        }
        if self.ui.fin.stage == 0 && self.ui.fin.count > self.ui.fin.text.len() as i32 * 3 + 250 {
            self.ui.fin.count = 0;
            self.ui.fin.stage = 1;
            self.wipe_pending = true;
            if self.gameepisode == 3 {
                self.s_change_music("bunny", false);
            }
        }
    }

    fn f_cast_ticker(&mut self) {
        self.ui.fin.casttics -= 1;
        if self.ui.fin.casttics > 0 {
            return;
        }
        let cur = self.ui.fin.caststate as usize;
        let mut stopattack = false;
        if self.info.states[cur].tics == -1 || self.info.states[cur].next == 0 {
            let f = &mut self.ui.fin;
            f.castnum = (f.castnum + 1) % CAST.len();
            f.castdeath = false;
            let mi = &self.info.mobjinfo[CAST[f.castnum].0];
            let (see, ss) = (mi.seesound, mi.seestate);
            f.caststate = ss;
            f.castframes = 0;
            self.f_sound(see);
        } else if cur == 154 {
            stopattack = true;
        } else {
            let st = self.info.states[cur].next;
            self.ui.fin.caststate = st;
            self.ui.fin.castframes += 1;
            let snd = match st {
                154 => "dshtgn",
                185 => "pistol",
                218 => "shotgn",
                256 => "vilatk",
                336 => "skeswg",
                338 => "skepch",
                340 => "skeatk",
                377 | 380 | 383 => "firsht",
                417..=419 => "shotgn",
                454 => "claw",
                486 => "sgtatk",
                505 | 538 | 567 => "firsht",
                590 => "sklatk",
                616 | 617 => "shotgn",
                648 => "plasma",
                685 | 687 | 689 => "rlaunc",
                710 => "sklatk",
                _ => "",
            };
            if !snd.is_empty() {
                let n = self.info.sfx_num(snd) as i32;
                self.f_sound(n);
            }
        }
        let mi = self.info.mobjinfo[CAST[self.ui.fin.castnum].0].clone();
        let f = &mut self.ui.fin;
        if !stopattack {
            if f.castframes == 12 {
                f.castattacking = true;
                f.caststate = if f.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
                f.castonmelee ^= 1;
                if f.caststate == 0 {
                    f.caststate = if f.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
                }
            }
        }
        if stopattack || (f.castattacking && (f.castframes == 24 || f.caststate == mi.seestate)) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = mi.seestate;
        }
        f.casttics = self.info.states[f.caststate as usize].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }
}

/// Finale keys; true if used.
pub fn f_responder(g: &mut Game, ev: &Event) -> bool {
    if g.ui.fin.stage != 2 {
        return false;
    }
    if !matches!(ev, Event::KeyDown { .. }) {
        return false;
    }
    if g.ui.fin.castdeath {
        return true;
    }
    let mi = &g.info.mobjinfo[CAST[g.ui.fin.castnum].0];
    let (ds, snd) = (mi.deathstate, mi.deathsound);
    let f = &mut g.ui.fin;
    f.castdeath = true;
    f.caststate = ds;
    f.casttics = g.info.states[ds as usize].tics;
    f.castframes = 0;
    f.castattacking = false;
    g.f_sound(snd);
    true
}
