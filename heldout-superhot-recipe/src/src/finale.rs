// Finale: text, end pictures, cast (spec chapter 10 §6).
use crate::data::sfx;
use crate::game::*;
use crate::info::mt;

#[derive(Default)]
pub struct FinState {
    pub stage: i32, // 0 text, 1 end picture, 2 cast
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub cast_num: usize,
    pub cast_tics: i32,
    pub cast_state: i32,
    pub cast_deathstate: bool,
    pub cast_frames: i32,
    pub cast_onmelee: i32,
    pub cast_attacking: bool,
    pub laststage: i32,
}

pub const CAST_ORDER: [(&str, i32); 17] = [
    ("cast zombieman", mt::POSSESSED),
    ("cast shotgun guy", mt::SHOTGUY),
    ("cast chaingunner", mt::CHAINGUY),
    ("cast imp", mt::TROOP),
    ("cast demon", mt::SERGEANT),
    ("cast lost soul", mt::SKULL),
    ("cast cacodemon", mt::HEAD),
    ("cast hell knight", mt::KNIGHT),
    ("cast baron", mt::BRUISER),
    ("cast arachnotron", mt::BABY),
    ("cast pain elemental", mt::PAIN),
    ("cast revenant", mt::UNDEAD),
    ("cast mancubus", mt::FATSO),
    ("cast arch-vile", mt::VILE),
    ("cast spider mastermind", mt::SPIDER),
    ("cast cyberdemon", mt::CYBORG),
    ("cast player", mt::PLAYER),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (key, flat, patchname) = if self.gamemode == GameMode::Commercial {
            self.start_music_name("read_m", true);
            let pre = match self.gamemission {
                GameMission::Plutonia => "finale Plutonia ",
                GameMission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            match self.gamemap {
                6 => (format!("{}MAP06", pre), "SLIME16", "BGFLAT06"),
                11 => (format!("{}MAP11", pre), "RROCK14", "BGFLAT11"),
                20 => (format!("{}MAP20", pre), "RROCK07", "BGFLAT20"),
                30 => (format!("{}MAP30", pre), "RROCK17", "BGFLAT30"),
                15 => (format!("{}MAP15", pre), "RROCK13", "BGFLAT15"),
                31 => (format!("{}MAP31", pre), "RROCK19", "BGFLAT31"),
                _ => (format!("{}MAP06", pre), "SLIME16", "BGFLAT06"),
            }
        } else {
            self.start_music_name("victor", true);
            match self.gameepisode {
                1 => ("finale E1".to_string(), "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2".to_string(), "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3".to_string(), "MFLR8_4", "BGFLATE3"),
                _ => ("finale E4".to_string(), "MFLR8_3", "BGFLATE4"),
            }
        };
        let text = self.text_by_key(&key);
        let flat = self.ui.fin_flat_override(patchname).unwrap_or_else(|| flat.to_string());
        let f = &mut self.ui.fin;
        f.text = text;
        f.flat = flat;
        f.stage = 0;
        f.count = 0;
    }

    pub fn f_ticker(&mut self) {
        if self.gamemode == GameMode::Commercial && self.ui.fin.count > 50 {
            if (0..4).any(|i| self.players[i].cmd.buttons != 0) {
                if self.gamemap == 30 {
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.ui.fin.count += 1;
        if self.ui.fin.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.gamemode == GameMode::Commercial {
            return;
        }
        let len = self.ui.fin.text.len() as i32;
        if self.ui.fin.stage == 0 && self.ui.fin.count > len * 3 + 250 {
            self.ui.fin.count = 0;
            self.ui.fin.stage = 1;
            self.wipe_pending = true;
            if self.gameepisode == 3 {
                self.start_music_name("bunny", false);
            }
        }
    }

    fn f_start_cast(&mut self) {
        self.wipe_pending = true;
        let f = &mut self.ui.fin;
        f.cast_num = 0;
        let typ = CAST_ORDER[0].1;
        f.cast_state = self.mobjinfo[typ as usize].seestate;
        f.cast_tics = self.states[f.cast_state as usize].tics;
        f.cast_deathstate = false;
        f.stage = 2;
        f.cast_frames = 0;
        f.cast_onmelee = 0;
        f.cast_attacking = false;
        self.start_music_name("evil", true);
    }

    fn cast_sound(st: i32) -> i32 {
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

    fn f_cast_ticker(&mut self) {
        self.ui.fin.cast_tics -= 1;
        if self.ui.fin.cast_tics > 0 {
            return;
        }
        let cur = self.ui.fin.cast_state;
        let st = self.states[cur as usize];
        let mut skip_to_end = false;
        if st.tics == -1 || st.next == 0 {
            // next character
            let f = &mut self.ui.fin;
            f.cast_num += 1;
            f.cast_deathstate = false;
            if f.cast_num >= CAST_ORDER.len() {
                f.cast_num = 0;
            }
            let typ = CAST_ORDER[f.cast_num].1 as usize;
            let ss = self.mobjinfo[typ].seesound;
            if ss != 0 {
                self.start_sound(crate::sound::SoundOrigin::None, ss);
            }
            let f = &mut self.ui.fin;
            f.cast_state = self.mobjinfo[typ].seestate;
            f.cast_frames = 0;
        } else {
            if cur == 154 {
                skip_to_end = true;
            } else {
                let f = &mut self.ui.fin;
                f.cast_state = st.next;
                f.cast_frames += 1;
                let s = Self::cast_sound(f.cast_state);
                if s != 0 {
                    self.start_sound(crate::sound::SoundOrigin::None, s);
                }
            }
        }
        let typ = CAST_ORDER[self.ui.fin.cast_num].1 as usize;
        let info = self.mobjinfo[typ];
        if !skip_to_end && self.ui.fin.cast_frames == 12 {
            let f = &mut self.ui.fin;
            f.cast_attacking = true;
            if f.cast_onmelee != 0 {
                f.cast_state = info.meleestate;
            } else {
                f.cast_state = info.missilestate;
            }
            f.cast_onmelee ^= 1;
            if f.cast_state == 0 {
                if f.cast_onmelee != 0 {
                    f.cast_state = info.meleestate;
                } else {
                    f.cast_state = info.missilestate;
                }
            }
        }
        let f = &mut self.ui.fin;
        if f.cast_attacking && (skip_to_end || f.cast_frames == 24 || f.cast_state == info.seestate) {
            f.cast_attacking = false;
            f.cast_frames = 0;
            f.cast_state = info.seestate;
        }
        f.cast_tics = self.states[f.cast_state as usize].tics;
        if f.cast_tics == -1 {
            f.cast_tics = 15;
        }
    }

    /// A key going down during the cast.
    pub fn f_cast_responder(&mut self) -> bool {
        if self.ui.fin.stage != 2 {
            return false;
        }
        if self.ui.fin.cast_deathstate {
            return true;
        }
        let typ = CAST_ORDER[self.ui.fin.cast_num].1 as usize;
        let info = self.mobjinfo[typ];
        let f = &mut self.ui.fin;
        f.cast_deathstate = true;
        f.cast_state = info.deathstate;
        f.cast_tics = self.states[f.cast_state as usize].tics;
        f.cast_frames = 0;
        f.cast_attacking = false;
        if info.deathsound != 0 {
            self.start_sound(crate::sound::SoundOrigin::None, info.deathsound);
        }
        true
    }
}
