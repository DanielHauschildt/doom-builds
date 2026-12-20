//! Line of sight (p_sight).

use super::maputl::intercept_vector;
use super::*;

fn divline_side(x: Fixed, y: Fixed, dx_: Fixed, dy_: Fixed, nx: Fixed, ny: Fixed) -> i32 {
    if dx_ == 0 {
        if x == nx {
            return 2;
        }
        if x <= nx {
            return (dy_ > 0) as i32;
        }
        return (dy_ < 0) as i32;
    }
    if dy_ == 0 {
        // the original compares x with the y of the node here
        if x == ny {
            return 2;
        }
        if y <= ny {
            return (dx_ < 0) as i32;
        }
        return (dx_ > 0) as i32;
    }
    let dx = x.wrapping_sub(nx);
    let dy = y.wrapping_sub(ny);
    let left = (dy_ >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(dx_ >> FRACBITS);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

impl Game {
    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.level.subsectors[num];
        for i in 0..ss.numlines {
            let seg = self.level.segs[ss.firstline + i];
            let li = seg.linedef;
            if self.level.lines[li].validcount == self.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.validcount;
            let line = &self.level.lines[li];
            let v1 = self.level.vertexes[line.v1];
            let v2 = self.level.vertexes[line.v2];
            let st = self.strace;
            let s1 = divline_side(v1.x, v1.y, st.dx, st.dy, st.x, st.y);
            let s2 = divline_side(v2.x, v2.y, st.dx, st.dy, st.x, st.y);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x - v1.x, dy: v2.y - v1.y };
            let s1 = divline_side(st.x, st.y, divl.dx, divl.dy, divl.x, divl.y);
            let s2 = divline_side(self.t2x, self.t2y, divl.dx, divl.dy, divl.x, divl.y);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let Some(back) = seg.backsector else { return false };
            let front = &self.level.sectors[seg.frontsector];
            let back = &self.level.sectors[back];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&st, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom - self.sightzstart, frac);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop - self.sightzstart, frac);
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

    fn cross_bsp_node(&mut self, bspnum: u16) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                return self.cross_subsector(0);
            }
            return self.cross_subsector((bspnum & !NF_SUBSECTOR) as usize);
        }
        let bsp = self.level.nodes[bspnum as usize];
        let st = self.strace;
        let mut side = divline_side(st.x, st.y, bsp.dx, bsp.dy, bsp.x, bsp.y);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(bsp.children[side as usize]) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, bsp.dx, bsp.dy, bsp.x, bsp.y) {
            return true;
        }
        self.cross_bsp_node(bsp.children[(side ^ 1) as usize])
    }

    /// P_CheckSight
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let s1 = self.sector_of(t1);
        let s2 = self.sector_of(t2);
        let pnum = s1 * self.level.sectors.len() + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1 << (pnum & 7);
        if let Some(&b) = self.level.reject.get(bytenum) {
            if b & bitnum != 0 {
                return false;
            }
        }
        self.validcount += 1;
        let a = self.mo(t1).clone();
        let b = self.mo(t2).clone();
        self.sightzstart = a.z + a.height - (a.height >> 2);
        self.topslope = (b.z + b.height) - self.sightzstart;
        self.bottomslope = b.z - self.sightzstart;
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        if self.level.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        let root = (self.level.nodes.len() - 1) as u16;
        self.cross_bsp_node(root)
    }
}
