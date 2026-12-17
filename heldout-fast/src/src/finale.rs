// Finale logic (spec 10 §6)
use crate::defs::*;
use crate::game::Game;

#[derive(Clone, Default)]
pub struct FinaleState { pub stage: i32, pub count: i32, pub text: String, pub flat: String }

impl Game {
    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.automapactive = false;
        let (tkey, flat, bgkey) = if self.commercial {
            match self.gamemap {
                6 => ("finale MAP06", "SLIME16", "BGFLAT06"),
                11 => ("finale MAP11", "RROCK14", "BGFLAT11"),
                20 => ("finale MAP20", "RROCK07", "BGFLAT20"),
                30 => ("finale MAP30", "RROCK17", "BGFLAT30"),
                15 => ("finale MAP15", "RROCK13", "BGFLAT15"),
                31 => ("finale MAP31", "RROCK19", "BGFLAT31"),
                _ => ("finale MAP06", "SLIME16", "BGFLAT06"),
            }
        } else {
            match self.gameepisode {
                1 => ("finale E1", "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2", "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3", "MFLR8_4", "BGFLATE3"),
                _ => ("finale E4", "MFLR8_3", "BGFLATE4"),
            }
        };
        self.fin.text = self.text(tkey);
        self.fin.flat = self.texts.get_or(bgkey, flat);
        self.fin.stage = 0;
        self.fin.count = 0;
    }

    pub fn f_ticker(&mut self) {
        if self.commercial && self.fin.count > 50 {
            let any = (0..4).any(|i| self.players[i].cmd.buttons != 0);
            if any {
                if self.gamemap == 30 { self.fin.stage = 2; self.fin.count = 0; }
                else { self.gameaction = GameAction::WorldDone; }
            }
        }
        self.fin.count += 1;
        if self.fin.stage == 2 { return; }
        if self.commercial { return; }
        if self.fin.stage == 0 && self.fin.count > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.wipe_pending = true;
        }
    }
}
