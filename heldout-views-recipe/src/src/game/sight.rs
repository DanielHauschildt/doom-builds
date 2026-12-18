//! Sight (chapter 05 §13).
use super::*;

/// sight side test (§13.3): 0 front, 1 back, 2 on the line
pub fn divline_side(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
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
        if num >= self.subsectors.len() {
            return true;
        }
        let sub = self.subsectors[num].clone();
        for s in sub.firstline..sub.firstline + sub.numlines {
            let seg = &self.segs[s];
            let li = seg.linedef;
            if self.lines[li].validcount == self.m.validcount {
                continue;
            }
            self.lines[li].validcount = self.m.validcount;
            let line = &self.lines[li];
            let v1 = self.vertexes[line.v1];
            let v2 = self.vertexes[line.v2];
            let s1 = divline_side(v1.x, v1.y, &self.m.strace);
            let s2 = divline_side(v2.x, v2.y, &self.m.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(self.m.strace.x, self.m.strace.y, &divl);
            let s2 = divline_side(self.m.t2x, self.m.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.backsector.is_none() {
                return false;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let front = &self.sectors[seg.frontsector];
            let back = &self.sectors[seg.backsector.unwrap_or(seg.frontsector)];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop {
                return false;
            }
            let frac = super::maputl::intercept_vector(&self.m.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.m.sightzstart), frac);
                if slope > self.m.s_bottomslope {
                    self.m.s_bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.m.sightzstart), frac);
                if slope < self.m.s_topslope {
                    self.m.s_topslope = slope;
                }
            }
            if self.m.s_topslope <= self.m.s_bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum < 0 || (bspnum as u32) & NF_SUBSECTOR as u32 != 0 {
            if bspnum == -1 {
                return self.cross_subsector(0);
            }
            return self.cross_subsector((bspnum as u32 & !(NF_SUBSECTOR as u32)) as usize);
        }
        let n = &self.nodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let children = n.children;
        let mut side = divline_side(self.m.strace.x, self.m.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(children[side as usize] as i32) {
            return false;
        }
        if side == divline_side(self.m.t2x, self.m.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(children[(side ^ 1) as usize] as i32)
    }

    /// P_CheckSight
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let a = &self.mobjs[t1 as usize];
        let b = &self.mobjs[t2 as usize];
        let s1 = self.subsectors[a.subsector].sector;
        let s2 = self.subsectors[b.subsector].sector;
        let pnum = s1 * self.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if bytenum < self.rejectmatrix.len() && self.rejectmatrix[bytenum] & bitnum != 0 {
            self.m.sightcounts[0] += 1;
            return false;
        }
        self.m.sightcounts[1] += 1;
        self.m.validcount = self.m.validcount.wrapping_add(1);
        self.m.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.m.s_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.m.sightzstart);
        self.m.s_bottomslope = b.z.wrapping_sub(self.m.sightzstart);
        self.m.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.m.t2x = b.x;
        self.m.t2y = b.y;
        let root = self.nodes.len() as i32 - 1;
        self.cross_bsp_node(root)
    }
}
