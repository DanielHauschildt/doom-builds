//! Chapter 05 §13 — OWNER: agent A.
use super::maputl::*;
use super::*;
use crate::level::*;

struct SightState {
    sightzstart: Fixed,
    topslope: Fixed,
    bottomslope: Fixed,
    strace: DivLine,
    t2x: Fixed,
    t2y: Fixed,
}

/// Sight side test (ch05 §13.3): 0 front, 1 back, 2 on the line.
fn divline_side(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
    if node.dx == 0 {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return (node.dy > 0) as i32;
        }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        // original mistake: compares x with the line's y
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return (node.dx < 0) as i32;
        }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
    if right < left {
        return 0;
    }
    if left == right {
        return 2;
    }
    1
}

fn cross_subsector(w: &mut World, num: usize, s: &mut SightState) -> bool {
    let sub = &w.level.subsectors[num];
    let (first, count) = (sub.firstline, sub.numlines);
    for si in first..first + count {
        let seg = &w.level.segs[si];
        let li = seg.linedef;
        if w.level.lines[li].validcount == w.validcount {
            continue;
        }
        w.level.lines[li].validcount = w.validcount;
        let line = &w.level.lines[li];
        let v1 = w.level.vertexes[line.v1];
        let v2 = w.level.vertexes[line.v2];
        let s1 = divline_side(v1.x, v1.y, &s.strace);
        let s2 = divline_side(v2.x, v2.y, &s.strace);
        if s1 == s2 {
            continue;
        }
        let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
        let s1 = divline_side(s.strace.x, s.strace.y, &divl);
        let s2 = divline_side(s.t2x, s.t2y, &divl);
        if s1 == s2 {
            continue;
        }
        if line.flags & ML_TWOSIDED == 0 || line.backsector.is_none() {
            return false;
        }
        let (fs, bs) = match seg.backsector {
            Some(b) if b != DUMMY_SECTOR => (seg.frontsector, b),
            _ => return false,
        };
        let front = &w.level.sectors[fs];
        let back = &w.level.sectors[bs];
        if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
            continue;
        }
        let opentop = front.ceilingheight.min(back.ceilingheight);
        let openbottom = front.floorheight.max(back.floorheight);
        if openbottom >= opentop {
            return false;
        }
        let frac = intercept_vector(&s.strace, &divl);
        if front.floorheight != back.floorheight {
            let slope = fixed_div(openbottom.wrapping_sub(s.sightzstart), frac);
            if slope > s.bottomslope {
                s.bottomslope = slope;
            }
        }
        if front.ceilingheight != back.ceilingheight {
            let slope = fixed_div(opentop.wrapping_sub(s.sightzstart), frac);
            if slope < s.topslope {
                s.topslope = slope;
            }
        }
        if s.topslope <= s.bottomslope {
            return false;
        }
    }
    true
}

fn cross_bsp_node(w: &mut World, bspnum: i32, s: &mut SightState) -> bool {
    if bspnum < 0 {
        return cross_subsector(w, 0, s);
    }
    if bspnum as u16 & NF_SUBSECTOR != 0 {
        return cross_subsector(w, (bspnum as u16 & !NF_SUBSECTOR) as usize, s);
    }
    let node = &w.level.nodes[bspnum as usize];
    let dl = DivLine { x: node.x, y: node.y, dx: node.dx, dy: node.dy };
    let children = node.children;
    let mut side = divline_side(s.strace.x, s.strace.y, &dl);
    if side == 2 {
        side = 0;
    }
    if !cross_bsp_node(w, children[side as usize] as i32, s) {
        return false;
    }
    if side == divline_side(s.t2x, s.t2y, &dl) {
        return true;
    }
    cross_bsp_node(w, children[(side ^ 1) as usize] as i32, s)
}

/// Line of sight from t1 to t2 (with the reject table).
pub fn check_sight(w: &mut World, t1: MobjId, t2: MobjId) -> bool {
    let s1 = mobj_sector(w, t1);
    let s2 = mobj_sector(w, t2);
    let pnum = s1 * w.level.sectors.len() + s2;
    let bytenum = pnum >> 3;
    let bitnum = 1u8 << (pnum & 7);
    if w.level.reject.get(bytenum).copied().unwrap_or(0) & bitnum != 0 {
        return false;
    }
    let a = &w.mobjs[t1];
    let b = &w.mobjs[t2];
    let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
    let topslope = b.z.wrapping_add(b.height).wrapping_sub(sightzstart);
    let bottomslope = b.z.wrapping_sub(sightzstart);
    if w.opts.version == GameVersion::V1_2 {
        return check_sight_12(w, a.x, a.y, b.x, b.y, sightzstart, topslope, bottomslope);
    }
    let mut s = SightState {
        sightzstart,
        topslope,
        bottomslope,
        strace: DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
        t2x: b.x,
        t2y: b.y,
    };
    w.validcount = w.validcount.wrapping_add(1);
    let root = w.level.nodes.len() as i32 - 1;
    cross_bsp_node(w, root, &mut s)
}

/// Sight of version 1.2 (ch16 §16.5.9): through the blocks; sets the last opening.
fn check_sight_12(
    w: &mut World,
    x1: Fixed,
    y1: Fixed,
    x2: Fixed,
    y2: Fixed,
    sightzstart: Fixed,
    mut topslope: Fixed,
    mut bottomslope: Fixed,
) -> bool {
    path_traverse(w, x1, y1, x2, y2, PathMode::Sight12, &mut |w: &mut World, _t: &DivLine, ic: &Intercept| {
        let InterceptKind::Line(li) = ic.kind else { return true };
        line_opening(w, li);
        if w.openrange <= 0 {
            return false;
        }
        let l = &w.level.lines[li];
        let (fdiff, cdiff) = match l.backsector {
            Some(b) => {
                let f = &w.level.sectors[l.frontsector];
                let b = &w.level.sectors[b];
                (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
            }
            None => (true, true),
        };
        if fdiff {
            let slope = fixed_div(w.openbottom.wrapping_sub(sightzstart), ic.frac);
            if slope > bottomslope {
                bottomslope = slope;
            }
        }
        if cdiff {
            let slope = fixed_div(w.opentop.wrapping_sub(sightzstart), ic.frac);
            if slope < topslope {
                topslope = slope;
            }
        }
        topslope > bottomslope
    })
}
