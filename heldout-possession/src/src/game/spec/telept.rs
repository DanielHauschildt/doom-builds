//! Teleports (ch08 §9).
use super::*;

/// Teleport `thing` by line `line`, crossed from `side`. Returns whether it moved.
pub fn ev_teleport(w: &mut World, line: usize, side: i32, thing: MobjId) -> bool {
    if w.mobjs[thing].flags & crate::info::MF_MISSILE != 0 {
        return false;
    }
    if side == 1 {
        return false;
    }
    let tag = w.level.lines[line].tag;
    for i in 0..w.level.sectors.len() {
        if w.level.sectors[i].tag != tag {
            continue;
        }
        let mut dest = None;
        for t in w.thinkers.iter() {
            if let Thinker::Mobj(id) = *t {
                let m = &w.mobjs[id];
                if m.removed || m.typ != MT_TELEPORT_DESTINATION {
                    continue;
                }
                if w.level.subsectors[m.subsector].sector != i {
                    continue;
                }
                dest = Some(id);
                break;
            }
        }
        let Some(m) = dest else { continue };
        let (oldx, oldy, oldz) = (w.mobjs[thing].x, w.mobjs[thing].y, w.mobjs[thing].z);
        let (mx, my, mangle) = (w.mobjs[m].x, w.mobjs[m].y, w.mobjs[m].angle);
        if !map::teleport_move(w, thing, mx, my) {
            return false;
        }
        if w.opts.version != GameVersion::Final {
            w.mobjs[thing].z = w.mobjs[thing].floorz;
        }
        if let Some(p) = w.mobjs[thing].player {
            w.players[p].viewz = w.mobjs[thing].z.wrapping_add(w.players[p].viewheight);
        }
        let fog = mobj::spawn_mobj(w, oldx, oldy, oldz, MT_TELEPORT_FOG);
        w.start_sound(Some(fog), SFX_TELEPT);
        let an = fine(mangle);
        let fx = mx.wrapping_add(20i32.wrapping_mul(finecosine(an)));
        let fy = my.wrapping_add(20i32.wrapping_mul(finesine(an)));
        let z = w.mobjs[thing].z;
        let fog = mobj::spawn_mobj(w, fx, fy, z, MT_TELEPORT_FOG);
        w.start_sound(Some(fog), SFX_TELEPT);
        let mo = &mut w.mobjs[thing];
        if mo.player.is_some() {
            mo.reactiontime = 18;
        }
        mo.angle = mangle;
        mo.momx = 0;
        mo.momy = 0;
        mo.momz = 0;
        return true;
    }
    false
}
