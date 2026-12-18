//! One tic of a level (chapter 04 §1).

use super::*;

impl Game {
    /// Whether the level runs in this tic (chapter 01 §3.1, "The level" steps 1-2).
    pub fn level_would_run(&self) -> bool {
        if self.paused {
            return false;
        }
        if !self.netgame && self.menuactive && !self.gl.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return false;
        }
        true
    }

    /// The level's own work: players, thinkers, specials, clock.
    pub fn p_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) => self.mobj_thinker(m),
                Thinker::Mover(id) => self.run_mover(id),
                Thinker::Removed => {}
            }
            i += 1;
        }
        self.compact_thinkers();
    }

    pub fn compact_thinkers(&mut self) {
        if !self.thinkers.iter().any(|t| *t == Thinker::Removed) {
            return;
        }
        let old = std::mem::take(&mut self.thinkers);
        for t in old {
            match t {
                Thinker::Removed => {}
                Thinker::Mobj(m) => {
                    self.mobjs[m].thinker = self.thinkers.len();
                    self.thinkers.push(t);
                }
                Thinker::Mover(id) => {
                    self.thinkers.push(t);
                    let _ = id;
                }
            }
        }
        // recycle mover slots that no thinker uses any more
        self.free_movers.clear();
        let mut used = vec![false; self.movers.len()];
        for t in &self.thinkers {
            if let Thinker::Mover(id) = *t {
                used[id] = true;
            }
        }
        for (id, u) in used.iter().enumerate() {
            if !*u {
                self.movers[id] = None;
                self.free_movers.push(id);
            }
        }
    }
}
