// Debug output for self-checks (hidden options -dumptics and -watch).
use crate::defs::*;
use crate::game::*;

fn mix(h: &mut u64, v: i64) {
    *h ^= v as u64;
    *h = h.wrapping_mul(0x100000001b3).rotate_left(5);
}

impl Game {
    /// Hash of everything in the level that isn't a player's body.
    pub fn world_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for t in &self.thinkers {
            match *t {
                Thinker::Mobj(id) => {
                    let m = &self.mobjs[id as usize];
                    if m.player.is_some() {
                        continue;
                    }
                    for v in [m.x as i64, m.y as i64, m.z as i64, m.state as i64, m.tics as i64, m.momx as i64, m.momy as i64, m.momz as i64, m.health as i64, m.angle as i64, id as i64] {
                        mix(&mut h, v);
                    }
                }
                Thinker::Mover(i) => mix(&mut h, 1000000 + i as i64),
                Thinker::Removed => {}
            }
        }
        for s in &self.level.sectors {
            for v in [s.floorheight as i64, s.ceilingheight as i64, s.lightlevel as i64, s.floorpic as i64, s.special as i64] {
                mix(&mut h, v);
            }
        }
        for s in &self.level.sides {
            for v in [s.textureoffset as i64, s.toptexture as i64, s.midtexture as i64, s.bottomtexture as i64] {
                mix(&mut h, v);
            }
        }
        for v in &self.gfx.texturetranslation {
            mix(&mut h, *v as i64);
        }
        for v in &self.gfx.flattranslation {
            mix(&mut h, *v as i64);
        }
        for b in &self.buttonlist {
            mix(&mut h, b.btimer as i64);
        }
        mix(&mut h, self.level_time_count as i64);
        mix(&mut h, self.iquetail as i64);
        h
    }

    pub fn dump_line(&self, watch: &[u32]) -> String {
        let p = &self.players[self.consoleplayer];
        let mut s = format!(
            "gt={} lt={} gs={:?} frozen={} paused={} rnd={} wh={:016x} nthink={} ps={:?} hp={} dmg={} bon={} pw={:?} psp0={}/{} psp1={}/{} sy={} ltc={} map={} csum={} lsum={} nmobj={}",
            self.gametic,
            self.leveltime,
            self.gamestate,
            self.frozen_tic as i32,
            self.paused as i32,
            self.rng.prndindex,
            self.world_hash(),
            self.thinkers.iter().filter(|t| **t != Thinker::Removed).count(),
            p.playerstate,
            p.health,
            p.damagecount,
            p.bonuscount,
            p.powers,
            p.psprites[0].state,
            p.psprites[0].tics,
            p.psprites[1].state,
            p.psprites[1].tics,
            p.psprites[0].sy >> 16,
            self.level_time_count,
            self.gamemap,
            self.level.sectors[..self.level.numsectors.min(self.level.sectors.len())].iter().map(|s| (s.ceilingheight >> 16) as i64).sum::<i64>(),
            self.level.sectors[..self.level.numsectors.min(self.level.sectors.len())].iter().map(|s| s.lightlevel as i64).sum::<i64>(),
            self.mobjs.iter().filter(|m| !m.removed).count(),
        );
        if let Some(mo) = p.mo {
            if (mo as usize) < self.mobjs.len() {
                let m = &self.mobjs[mo as usize];
                s += &format!(" pmo={},{},{},{},{},{},{}", m.x, m.y, m.z, m.angle, m.state, m.tics, m.health);
            }
        }
        for &w in watch {
            if (w as usize) < self.mobjs.len() {
                let m = &self.mobjs[w as usize];
                s += &format!(" w{}={},{},{},{},{},{},{},{}", w, m.typ, m.x, m.y, m.z, m.state, m.tics, m.removed as i32, m.player.is_some() as i32);
            }
        }
        s
    }
}
