//! Sight (chapter 05 §13).
use super::maputl::DivLine;
use super::*;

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
        let ss = self.lev.subsectors[num];
        for k in 0..ss.numlines {
            let seg = self.lev.segs[ss.firstline + k];
            let li = seg.linedef;
            if self.lev.lines[li].validcount == self.validcount {
                continue;
            }
            self.lev.lines[li].validcount = self.validcount;
            let l = self.lev.lines[li];
            let s1 = divline_side(l.v1x, l.v1y, &self.strace);
            let s2 = divline_side(l.v2x, l.v2y, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: l.v1x, y: l.v1y, dx: l.v2x.wrapping_sub(l.v1x), dy: l.v2y.wrapping_sub(l.v1y) };
            let s1 = divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if l.flags & ML_TWOSIDED == 0 || l.backsector.is_none() {
                return false;
            }
            let front = &self.lev.sectors[seg.frontsector];
            let back = &self.lev.sectors[seg.backsector.unwrap()];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = maputl::intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: usize) -> bool {
        if bspnum & (NF_SUBSECTOR as usize) != 0 {
            return self.cross_subsector(bspnum & !(NF_SUBSECTOR as usize));
        }
        let n = self.lev.nodes[bspnum];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let mut side = divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(n.children[side as usize] as usize) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(n.children[(side ^ 1) as usize] as usize)
    }

    /// Can t1 see t2?
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let s1 = self.lev.subsectors[self.mobjs[t1].subsector].sector;
        let s2 = self.lev.subsectors[self.mobjs[t2].subsector].sector;
        let pnum = s1 * self.lev.numsectors + s2;
        let bytenum = pnum >> 3;
        let bit = 1u8 << (pnum & 7);
        if bytenum < self.lev.reject.len() && self.lev.reject[bytenum] & bit != 0 {
            return false;
        }
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        if self.lev.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        let root = self.lev.nodes.len() - 1;
        self.cross_bsp_node(root)
    }
}
