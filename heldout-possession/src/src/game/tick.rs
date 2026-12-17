//! One tic of a level (ch04 §1.1, ch01 §3.1 "the level"). OWNER: integrator.
use super::*;

/// Steps 3–7 of "the level" in ch01 §3.1 (the caller handles pause/menu).
pub fn run_level_tic(w: &mut World) {
    // 1. players
    for p in 0..MAXPLAYERS {
        if w.playeringame[p] {
            user::player_think(w, p);
        }
    }
    // 2. objects and movers in order of creation (new ones appended take their turn this tic)
    let mut i = 0;
    while i < w.thinkers.len() {
        match w.thinkers[i] {
            Thinker::Mobj(id) => {
                if !w.mobjs[id].removed {
                    mobj::mobj_thinker(w, id);
                }
            }
            Thinker::Removed => {}
            _ => spec::run_mover(w, i),
        }
        i += 1;
    }
    // 3. level timer, animations, scrolling walls, switches
    spec::update_specials(w);
    // 4. items may come back (deathmatch mode 2)
    if w.opts.deathmatch == 2 {
        mobj::respawn_specials(w);
    }
    // 5.
    w.leveltime += 1;
}
