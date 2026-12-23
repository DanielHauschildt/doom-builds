//! Line of sight (P_CheckSight).
use super::map::{intercept_vector, DivLine};
use super::*;

struct Sight {
    zstart: Fixed,
    topslope: Fixed,
    bottomslope: Fixed,
    strace: DivLine,
    t2x: Fixed,
    t2y: Fixed,
}

fn divline_side(x: Fixed, y: Fixed, nx: Fixed, ny: Fixed, ndx: Fixed, ndy: Fixed) -> usize {
    if ndx == 0 {
        if x == nx {
            return 2;
        }
        if x <= nx {
            return (ndy > 0) as usize;
        }
        return (ndy < 0) as usize;
    }
    if ndy == 0 {
        if x == ny {
            return 2;
        }
        if y <= ny {
            return (ndx < 0) as usize;
        }
        return (ndx > 0) as usize;
    }
    let dx = x.wrapping_sub(nx);
    let dy = y.wrapping_sub(ny);
    let left = (ndy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(ndx >> FRACBITS);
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
        let s1 = self.sector_of(t1);
        let s2 = self.sector_of(t2);
        let ns = self.level.sectors.len();
        let pnum = s1 * ns + s2;
        if let Some(b) = self.level.reject.get(pnum >> 3) {
            if b & (1 << (pnum & 7)) != 0 {
                return false;
            }
        }
        self.validcount += 1;
        let a = self.mo(t1);
        let b = self.mo(t2);
        let zstart = a.z + a.height - (a.height >> 2);
        let mut s = Sight {
            zstart,
            topslope: (b.z + b.height) - zstart,
            bottomslope: b.z - zstart,
            strace: DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        if self.level.nodes.is_empty() {
            return self.cross_subsector(0, &mut s);
        }
        self.cross_bsp_node(self.level.nodes.len() - 1, &mut s)
    }

    fn cross_bsp_node(&mut self, num: usize, s: &mut Sight) -> bool {
        if num & NF_SUBSECTOR as usize != 0 {
            return self.cross_subsector(num & !(NF_SUBSECTOR as usize), s);
        }
        let n = self.level.nodes[num];
        let mut side = divline_side(s.strace.x, s.strace.y, n.x, n.y, n.dx, n.dy);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(n.children[side] as usize, s) {
            return false;
        }
        if side == divline_side(s.t2x, s.t2y, n.x, n.y, n.dx, n.dy) {
            return true;
        }
        self.cross_bsp_node(n.children[side ^ 1] as usize, s)
    }

    fn cross_subsector(&mut self, num: usize, s: &mut Sight) -> bool {
        let sub = self.level.subsectors[num];
        for si in sub.firstline..sub.firstline + sub.numlines {
            let seg = self.level.segs[si];
            let li = seg.linedef;
            let line = &mut self.level.lines[li];
            if line.validcount == self.validcount {
                continue;
            }
            line.validcount = self.validcount;
            let (v1, v2) = (line.v1, line.v2);
            let tr = s.strace;
            let s1 = divline_side(v1.x, v1.y, tr.x, tr.y, tr.dx, tr.dy);
            let s2 = divline_side(v2.x, v2.y, tr.x, tr.y, tr.dx, tr.dy);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(tr.x, tr.y, divl.x, divl.y, divl.dx, divl.dy);
            let s2 = divline_side(s.t2x, s.t2y, divl.x, divl.y, divl.dx, divl.dy);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 {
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
                return false;
            }
            let frac = intercept_vector(&s.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom - s.zstart, frac);
                if slope > s.bottomslope {
                    s.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop - s.zstart, frac);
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
}
