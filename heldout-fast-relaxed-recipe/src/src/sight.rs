// Sight (chapter 05 §13).
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::map::{intercept_vector, DivLine};

/// Sight side test (chapter 05 §13.3): 0 front, 1 back, 2 on the line.
#[inline]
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
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let _prof = crate::prof::Scope::new(4);
        let (s1, s2) = {
            let a = &self.mobjs[t1 as usize];
            let b = &self.mobjs[t2 as usize];
            (self.subsectors[a.subsector].sector, self.subsectors[b.subsector].sector)
        };
        let pnum = s1 * self.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if bytenum < self.rejectmatrix.len() && self.rejectmatrix[bytenum] & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        let a = &self.mobjs[t1 as usize];
        let b = &self.mobjs[t2 as usize];
        self.sight_zstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.sight_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sight_zstart);
        self.sight_bottomslope = b.z.wrapping_sub(self.sight_zstart);
        let strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        let (t2x, t2y) = (b.x, b.y);
        if self.nodes.is_empty() {
            return self.cross_subsector(0, &strace, t2x, t2y);
        }
        self.cross_bsp_node(self.nodes.len() - 1, &strace, t2x, t2y)
    }

    fn cross_bsp_node(&mut self, bspnum: usize, strace: &DivLine, t2x: Fixed, t2y: Fixed) -> bool {
        if bspnum & 0x8000 != 0 {
            return self.cross_subsector(bspnum & 0x7fff, strace, t2x, t2y);
        }
        let n = self.nodes[bspnum];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let mut side = divline_side(strace.x, strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(n.children[side as usize] as usize, strace, t2x, t2y) {
            return false;
        }
        if side == divline_side(t2x, t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(n.children[(side ^ 1) as usize] as usize, strace, t2x, t2y)
    }

    fn cross_subsector(&mut self, num: usize, strace: &DivLine, t2x: Fixed, t2y: Fixed) -> bool {
        let sub = self.subsectors[num];
        for i in 0..sub.numlines {
            let seg = self.segs[sub.firstline + i];
            let li = seg.linedef;
            if self.line_valid[li] == self.validcount {
                continue;
            }
            self.line_valid[li] = self.validcount;
            let line = &self.lines[li];
            let v1 = self.vertexes[line.v1];
            let v2 = self.vertexes[line.v2];
            let s1 = divline_side(v1.x, v1.y, strace);
            let s2 = divline_side(v2.x, v2.y, strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(strace.x, strace.y, &divl);
            let s2 = divline_side(t2x, t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 || line.backsector.is_none() {
                return false;
            }
            let Some(bs) = seg.backsector else { return false };
            let front = &self.sectors[seg.frontsector];
            let back = &self.sectors[bs];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sight_zstart), frac);
                if slope > self.sight_bottomslope {
                    self.sight_bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sight_zstart), frac);
                if slope < self.sight_topslope {
                    self.sight_topslope = slope;
                }
            }
            if self.sight_topslope <= self.sight_bottomslope {
                return false;
            }
        }
        true
    }
}
