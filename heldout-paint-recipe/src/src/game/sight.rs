//! Sight (chapter 05 §13).
use super::fixed::*;
use super::level::*;
use super::maputl::*;
use super::*;

fn divline_side(x: Fixed, y: Fixed, node: &Divline) -> i32 {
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
        let ss = &self.level.subsectors[num];
        let (first, count) = (ss.firstline, ss.numlines);
        for si in first..first + count {
            let Some(seg) = self.level.segs.get(si) else { break };
            let li = seg.linedef;
            let line = &self.level.lines[li];
            if line.validcount == self.g.validcount {
                continue;
            }
            let (v1, v2, flags, frontsector, backsector) = (line.v1, line.v2, line.flags, seg.frontsector, line.backsector);
            self.level.lines[li].validcount = self.g.validcount;
            let s1 = divline_side(v1.x, v1.y, &self.g.strace);
            let s2 = divline_side(v2.x, v2.y, &self.g.strace);
            if s1 == s2 {
                continue;
            }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(self.g.strace.x, self.g.strace.y, &divl);
            let s2 = divline_side(self.g.t2x, self.g.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if flags & ML_TWOSIDED == 0 || backsector.is_none() {
                return false;
            }
            let front = &self.level.sectors[frontsector];
            let back = &self.level.sectors[seg.backsector.unwrap_or(backsector.unwrap())];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.g.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.g.sightzstart), frac);
                if slope > self.g.sight_bottomslope {
                    self.g.sight_bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.g.sightzstart), frac);
                if slope < self.g.sight_topslope {
                    self.g.sight_topslope = slope;
                }
            }
            if self.g.sight_topslope <= self.g.sight_bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum & 0x8000 != 0 || bspnum < 0 {
            if bspnum == -1 {
                return self.cross_subsector(0);
            }
            return self.cross_subsector((bspnum & !0x8000) as usize);
        }
        let node = &self.level.nodes[bspnum as usize];
        let dl = Divline { x: node.x, y: node.y, dx: node.dx, dy: node.dy };
        let children = node.children;
        let mut side = divline_side(self.g.strace.x, self.g.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(children[side as usize] as i32) {
            return false;
        }
        if side == divline_side(self.g.t2x, self.g.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(children[(side ^ 1) as usize] as i32)
    }

    /// Can t1 see t2?
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let lv = &self.level;
        let a = &self.mobjs[t1 as usize];
        let b = &self.mobjs[t2 as usize];
        let s1 = lv.subsectors[a.subsector].sector;
        let s2 = lv.subsectors[b.subsector].sector;
        let pnum = s1 * lv.numsectors + s2;
        let byte = pnum >> 3;
        let bit = 1u8 << (pnum & 7);
        let rej = lv.reject.get(byte).copied().unwrap_or(0);
        if rej & bit != 0 {
            return false;
        }
        self.g.validcount += 1;
        self.g.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.g.sight_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.g.sightzstart);
        self.g.sight_bottomslope = b.z.wrapping_sub(self.g.sightzstart);
        self.g.strace = Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.g.t2x = b.x;
        self.g.t2y = b.y;
        let root = self.level.nodes.len() as i32 - 1;
        self.cross_bsp_node(root)
    }
}
