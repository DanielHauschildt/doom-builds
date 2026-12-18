//! One tic of a level (chapter 04 §1).
use super::*;

impl Game {
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        let cp = self.consoleplayer;
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[cp].viewz != 1 {
            return;
        }
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
        self.timeloop_after_level_tic();
    }

    fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) => self.mobj_thinker(m),
                Thinker::Mover(m) => self.run_mover(m),
                Thinker::Removed => {}
            }
            i += 1;
        }
        // compact
        if self.thinkers.iter().any(|t| matches!(t, Thinker::Removed)) {
            let old = std::mem::take(&mut self.thinkers);
            for t in old {
                match t {
                    Thinker::Removed => {}
                    Thinker::Mobj(m) => {
                        self.mobjs[m].thinker = self.thinkers.len();
                        self.thinkers.push(t);
                    }
                    Thinker::Mover(m) => {
                        self.movers[m].thinker = self.thinkers.len();
                        self.thinkers.push(t);
                    }
                }
            }
        }
    }
}
