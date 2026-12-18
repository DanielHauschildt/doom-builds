//! Sight (chapter 05 §13).

use super::fixed::*;
use super::level::*;
use super::maputl::{intercept_vector, DivLine};
use super::*;

#[derive(Clone, Copy, Default)]
pub struct SightState {
    pub sightzstart: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub strace: DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
}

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

impl Game {
    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.level.subsectors[num].clone();
        let st = self.sight_state;
        let mut s = st;
        for i in 0..ss.numlines {
            let seg = &self.level.segs[ss.firstline + i];
            let li = seg.linedef;
            if self.level.lines[li].validcount == self.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.validcount;
            let line = &self.level.lines[li];
            let v1 = self.level.vertexes[line.v1];
            let v2 = self.level.vertexes[line.v2];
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
                self.sight_state = s;
                return false;
            }
            let front = &self.level.sectors[seg.frontsector];
            let back = &self.level.sectors[seg.backsector.unwrap_or(seg.frontsector)];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                self.sight_state = s;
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
                self.sight_state = s;
                return false;
            }
        }
        self.sight_state = s;
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum == -1 {
            return self.cross_subsector(0);
        }
        let b = bspnum as u16;
        if b & NF_SUBSECTOR != 0 {
            return self.cross_subsector((b & !NF_SUBSECTOR) as usize);
        }
        let n = &self.level.nodes[b as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let children = n.children;
        let st = self.sight_state;
        let mut side = divline_side(st.strace.x, st.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(children[side as usize] as i32) {
            return false;
        }
        if side == divline_side(st.t2x, st.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(children[(side ^ 1) as usize] as i32)
    }

    /// Whether t1 can see t2.
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let s1 = self.mo_sector(t1);
        let s2 = self.mo_sector(t2);
        let pnum = s1 * self.level.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if let Some(&b) = self.level.reject.get(bytenum) {
            if b & bitnum != 0 {
                return false;
            }
        }
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.sight_state = SightState {
            sightzstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(sightzstart),
            bottomslope: b.z.wrapping_sub(sightzstart),
            strace: DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        let root = self.level.nodes.len() as i32 - 1;
        self.cross_bsp_node(root)
    }
}
