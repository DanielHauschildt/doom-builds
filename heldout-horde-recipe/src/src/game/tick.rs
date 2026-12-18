//! One tic of a level (chapter 04 §1, chapter 01 §3.1 "the level").
use super::level::*;
use super::*;

impl Game {
    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.lvl.thinkers.len() {
            match self.lvl.thinkers[i] {
                Thinker::Mobj(id) => {
                    if !self.lvl.mobjs[id].removed {
                        self.mobj_thinker(id);
                    }
                }
                Thinker::Mover(id) => match &self.lvl.movers[id] {
                    None => {}
                    Some(Mover::Ceiling(_)) => self.t_move_ceiling(id),
                    Some(Mover::Door(_)) => self.t_vertical_door(id),
                    Some(Mover::Floor(_)) => self.t_move_floor(id),
                    Some(Mover::Plat(p)) => {
                        if p.status != 3 {
                            self.t_plat_raise(id)
                        }
                    }
                    Some(_) => self.t_light(id),
                },
            }
            i += 1;
        }
        // drop removed entries, keeping the order
        let mobjs = &self.lvl.mobjs;
        let movers = &self.lvl.movers;
        self.lvl.thinkers.retain(|t| match *t {
            Thinker::Mobj(id) => !mobjs[id].removed,
            Thinker::Mover(id) => movers[id].is_some(),
        });
    }

    /// The level part of a tic. Returns without doing anything while it stands still.
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.ui_menu_active() && !self.demo.playback && self.players[self.consoleplayer].viewz != 1 {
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
        self.horde_tick();
        self.leveltime += 1;
    }
}
