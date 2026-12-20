//! Teleport (chapter 08 §9).
use super::defs::*;
use super::level::MobjId;
use super::fixed::*;
use super::mobj::*;
use super::tables::*;
use super::sound::sfx;
use super::Game;

impl Game {
    /// EV_Teleport: `side` is the side the object came from.
    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lvl.lines[line].tag;
        for i in 0..self.lvl.numsectors {
            if self.lvl.sectors[i].tag != tag {
                continue;
            }
            let mut dest = None;
            for t in self.thinkers.iter() {
                if let Thinker::Mobj(m) = *t {
                    let mo = &self.mobjs[m];
                    if mo.removed || mo.ty != MT_TELEPORTMAN {
                        continue;
                    }
                    if self.lvl.subsectors[mo.subsector].sector != i {
                        continue;
                    }
                    dest = Some(m);
                    break;
                }
            }
            let m = match dest {
                Some(m) => m,
                None => continue,
            };
            let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
            let (mx, my, mangle) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
            if !self.teleport_move(thing, mx, my) {
                return false;
            }
            if self.version != GameVersion::Final {
                self.mobjs[thing].z = self.mobjs[thing].floorz;
            }
            let tz = self.mobjs[thing].z;
            if let Some(p) = self.mobjs[thing].player {
                self.players[p].viewz = tz.wrapping_add(self.players[p].viewheight);
            }
            let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TFOG);
            self.start_sound(Some(fog), sfx("telept"));
            let an = fine(mangle);
            let fog = self.spawn_mobj(
                mx.wrapping_add(20 * finecosine(an)),
                my.wrapping_add(20 * finesine(an)),
                tz,
                MT_TFOG,
            );
            self.start_sound(Some(fog), sfx("telept"));
            if self.mobjs[thing].player.is_some() {
                self.mobjs[thing].reactiontime = 18;
            }
            let t = &mut self.mobjs[thing];
            t.angle = mangle;
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
            return true;
        }
        false
    }
}
