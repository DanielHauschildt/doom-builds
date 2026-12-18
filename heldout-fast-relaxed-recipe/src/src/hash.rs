// A hash of the game state, to compare runs (not part of the game).
use crate::game::Game;

struct H(u64);
impl H {
    #[inline]
    fn add(&mut self, v: i64) {
        self.0 = (self.0 ^ v as u64).wrapping_mul(0x100000001b3).rotate_left(5);
    }
}

impl Game {
    pub fn state_hash(&self) -> u64 {
        let mut h = H(0xcbf29ce484222325);
        h.add(self.rng_game as i64);
        h.add(self.leveltime as i64);
        h.add(self.gamestate as i64);
        for t in &self.thinkers {
            if t.removed {
                continue;
            }
            h.add(t.kind as i64);
            if t.kind == crate::defs::ThinkerKind::Mobj {
                let m = &self.mobjs[t.idx as usize];
                if m.removed {
                    continue;
                }
                for v in [m.x, m.y, m.z, m.angle as i32, m.momx, m.momy, m.momz, m.health, m.state as i32, m.tics, m.flags as i32, m.movedir, m.movecount, m.reactiontime, m.threshold, m.target as i32] {
                    h.add(v as i64);
                }
            }
        }
        for s in &self.sectors {
            h.add(s.floorheight as i64);
            h.add(s.ceilingheight as i64);
            h.add(s.lightlevel as i64);
            h.add(s.special as i64);
        }
        for (i, p) in self.players.iter().enumerate() {
            if !self.playeringame[i] {
                continue;
            }
            for v in [p.health, p.armorpoints, p.readyweapon, p.pendingweapon, p.killcount, p.itemcount, p.secretcount, p.viewz, p.psprites[0].state as i32, p.psprites[0].sy] {
                h.add(v as i64);
            }
            for a in p.ammo {
                h.add(a as i64);
            }
        }
        h.0
    }

}
