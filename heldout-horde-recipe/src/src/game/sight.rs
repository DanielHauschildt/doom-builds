//! Sight (chapter 05 §13).
use super::fixed::*;
use super::level::*;
use super::maputl::{intercept_vector, DivLine};
use super::*;

struct SightState {
    strace: DivLine,
    t2x: Fixed,
    t2y: Fixed,
    zstart: Fixed,
    topslope: Fixed,
    bottomslope: Fixed,
}

fn sight_side(x: Fixed, y: Fixed, n: &DivLine) -> i32 {
    if n.dx == 0 {
        if x == n.x {
            return 2;
        }
        if x <= n.x {
            return (n.dy > 0) as i32;
        }
        return (n.dy < 0) as i32;
    }
    if n.dy == 0 {
        if x == n.y {
            return 2;
        }
        if y <= n.y {
            return (n.dx < 0) as i32;
        }
        return (n.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    let left = (n.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(n.dx >> FRACBITS);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

impl Game {
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let (a, b) = (&self.lvl.mobjs[t1], &self.lvl.mobjs[t2]);
        let s1 = self.lvl.subsectors[a.subsector].sector;
        let s2 = self.lvl.subsectors[b.subsector].sector;
        let pnum = s1 * self.lvl.sectors.len() + s2;
        let byte = self.lvl.reject.get(pnum >> 3).copied().unwrap_or(0);
        if byte & (1 << (pnum & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        let zstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut st = SightState {
            strace: DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
            zstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(zstart),
            bottomslope: b.z.wrapping_sub(zstart),
        };
        if self.lvl.nodes.is_empty() {
            return self.cross_subsector(&mut st, 0);
        }
        let root = (self.lvl.nodes.len() - 1) as u16;
        self.cross_bsp_node(&mut st, root)
    }

    fn cross_bsp_node(&mut self, st: &mut SightState, bspnum: u16) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                return self.cross_subsector(st, 0);
            }
            return self.cross_subsector(st, (bspnum & !NF_SUBSECTOR) as usize);
        }
        let n = &self.lvl.nodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let children = n.children;
        let mut side = sight_side(st.strace.x, st.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(st, children[side as usize]) {
            return false;
        }
        if side == sight_side(st.t2x, st.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(st, children[(side ^ 1) as usize])
    }

    fn cross_subsector(&mut self, st: &mut SightState, num: usize) -> bool {
        let Some(sub) = self.lvl.subsectors.get(num) else { return true };
        let (first, count) = (sub.firstline, sub.numlines);
        for si in first..first + count {
            let seg = &self.lvl.segs[si];
            let li = seg.linedef;
            if self.lvl.lines[li].validcount == self.validcount {
                continue;
            }
            self.lvl.lines[li].validcount = self.validcount;
            let line = &self.lvl.lines[li];
            let v1 = self.lvl.vertexes[line.v1];
            let v2 = self.lvl.vertexes[line.v2];
            let s1 = sight_side(v1.x, v1.y, &st.strace);
            let s2 = sight_side(v2.x, v2.y, &st.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = sight_side(st.strace.x, st.strace.y, &divl);
            let s2 = sight_side(st.t2x, st.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.backsector.is_none() || line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let front = &self.lvl.sectors[seg.frontsector];
            let back = match self.lvl.seg_backsector(seg) {
                Some(b) => b,
                None => return false,
            };
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&st.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fdiv(openbottom.wrapping_sub(st.zstart), frac);
                if slope > st.bottomslope {
                    st.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fdiv(opentop.wrapping_sub(st.zstart), frac);
                if slope < st.topslope {
                    st.topslope = slope;
                }
            }
            if st.topslope <= st.bottomslope {
                return false;
            }
        }
        true
    }
}
