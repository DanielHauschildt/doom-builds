//! One tic of a level (chapter 04 §1).
use super::*;
use crate::game::defs::Thinker;

impl Game {
    /// P_Ticker
    pub fn level_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame
            && self.menu_active()
            && !self.demo.playback
            && self.players[self.consoleplayer].viewz != 1
        {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
        self.sr_after_level_tic();
    }

    /// Every thinker in creation order; ones created during the loop still run.
    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Removed => {}
                Thinker::Mobj(id) => self.mobj_thinker(id),
                _ => self.run_special_thinker(i),
            }
            i += 1;
        }
    }
}
