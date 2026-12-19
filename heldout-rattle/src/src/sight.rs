// Line of sight (chapter 05 §13).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::maputl::*;

/// §13.3 sight side test: 0 front, 1 back, 2 on the line.
fn divline_side(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> i32 {
    if ndx == 0 {
        if x == nx {
            return 2;
        }
        if x <= nx {
            return (ndy > 0) as i32;
        }
        return (ndy < 0) as i32;
    }
    if ndy == 0 {
        if x == ny {
            return 2;
        }
        if y <= ny {
            return (ndx < 0) as i32;
        }
        return (ndx > 0) as i32;
    }
    let dx = x.wrapping_sub(nx);
    let dy = y.wrapping_sub(ny);
    let left = (ndy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(ndx >> FRACBITS);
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
            crate::fatal(&format!("P_CrossSubsector: ss {} with numss = {}", num, self.subsectors.len()));
        }
        let first = self.subsectors[num].firstline as usize;
        let count = self.subsectors[num].numlines as usize;
        let st = self.strace;
        for i in 0..count {
            let seg = self.segs[first + i];
            let li = seg.linedef;
            if self.lines[li].validcount == self.validcount {
                continue;
            }
            self.lines[li].validcount = self.validcount;
            let l = self.lines[li];
            let (v1x, v1y) = self.vertexes[l.v1];
            let (v2x, v2y) = self.vertexes[l.v2];
            let s1 = divline_side(v1x, v1y, st.x, st.y, st.dx, st.dy);
            let s2 = divline_side(v2x, v2y, st.x, st.y, st.dx, st.dy);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1x, y: v1y, dx: v2x.wrapping_sub(v1x), dy: v2y.wrapping_sub(v1y) };
            let s1 = divline_side(st.x, st.y, divl.x, divl.y, divl.dx, divl.dy);
            let s2 = divline_side(self.t2x, self.t2y, divl.x, divl.y, divl.dx, divl.dy);
            if s1 == s2 {
                continue;
            }
            if l.backsector < 0 || l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let front = self.sectors[seg.frontsector as usize];
            let back = self.sectors[seg.backsector as usize];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&st, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.s_bottomslope {
                    self.s_bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.s_topslope {
                    self.s_topslope = slope;
                }
            }
            if self.s_topslope <= self.s_bottomslope {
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
        let n = self.nodes[bspnum as usize];
        let mut side = divline_side(self.strace.x, self.strace.y, n.x, n.y, n.dx, n.dy);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(n.children[side as usize]) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, n.x, n.y, n.dx, n.dy) {
            return true;
        }
        self.cross_bsp_node(n.children[(side ^ 1) as usize])
    }

    pub fn check_sight(&mut self, t1: i32, t2: i32) -> bool {
        let a = &self.mobjs[t1 as usize];
        let b = &self.mobjs[t2 as usize];
        let s1 = a.sector as usize;
        let s2 = b.sector as usize;
        let pnum = s1 * self.numsectors + s2;
        let byte = pnum >> 3;
        let rv = if byte < self.rejectmatrix.len() { self.rejectmatrix[byte] } else { 0 };
        if rv & (1 << (pnum & 7)) != 0 {
            return false;
        }
        self.validcount = self.validcount.wrapping_add(1);
        let a = self.mobjs[t1 as usize];
        let b = self.mobjs[t2 as usize];
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.s_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.s_bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        if self.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        let root = (self.nodes.len() - 1) as u16;
        self.cross_bsp_node(root)
    }
}
