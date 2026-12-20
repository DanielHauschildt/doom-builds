//! Running the thinkers of a tic (p_tick).

use super::*;

impl Game {
    /// P_RunThinkers: in the order they were made; ones made during the tic run in the same tic.
    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match &self.thinkers[i] {
                Thinker::Removed => {}
                Thinker::Mobj(id) => {
                    let id = *id;
                    self.mobj_thinker(id);
                }
                _ => self.run_special_thinker(i),
            }
            i += 1;
        }
    }

    /// P_Ticker
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        // pause if in the menu and at least one tic has been run (single player)
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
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
    }
}
