// Sight (chapter 05 §13).
use crate::fixed::*;
use crate::game::*;

/// Sight side test (§13.3): 0 front, 1 back, 2 on the line.
fn sight_side(x: Fixed, y: Fixed, lx: Fixed, ly: Fixed, ldx: Fixed, ldy: Fixed) -> i32 {
    if ldx == 0 {
        if x == lx {
            return 2;
        }
        if x <= lx {
            return (ldy > 0) as i32;
        }
        return (ldy < 0) as i32;
    }
    if ldy == 0 {
        if x == ly {
            return 2;
        }
        if y <= ly {
            return (ldx < 0) as i32;
        }
        return (ldx > 0) as i32;
    }
    let dx = x.wrapping_sub(lx);
    let dy = y.wrapping_sub(ly);
    let left = (ldy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(ldx >> FRACBITS);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

impl Game {
    pub fn reject_byte(&self, n: usize) -> u8 {
        if n < self.lvl.reject.len() {
            self.lvl.reject[n]
        } else if n - self.lvl.reject.len() < 16 {
            self.lvl.reject_pad[n - self.lvl.reject.len()]
        } else {
            0
        }
    }

    fn sight_cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.lvl.subsectors[num];
        let (sx, sy, sdx, sdy) = self.strace;
        for k in 0..ss.numlines {
            let seg = self.lvl.segs[ss.firstline + k];
            let li = seg.linedef;
            if self.lvl.lines[li].validcount == self.validcount {
                continue;
            }
            self.lvl.lines[li].validcount = self.validcount;
            let line = self.lvl.lines[li];
            let s1 = sight_side(line.v1.x, line.v1.y, sx, sy, sdx, sdy);
            let s2 = sight_side(line.v2.x, line.v2.y, sx, sy, sdx, sdy);
            if s1 == s2 {
                continue;
            }
            let s1 = sight_side(sx, sy, line.v1.x, line.v1.y, line.dx, line.dy);
            let s2 = sight_side(self.t2x, self.t2y, line.v1.x, line.v1.y, line.dx, line.dy);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 || line.backsector.is_none() {
                return false;
            }
            let front = &self.lvl.sectors[seg.frontsector];
            let back = &self.lvl.sectors[seg.backsector.unwrap_or(line.backsector.unwrap())];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = crate::maputl::intercept_vector(
                &crate::maputl::DivLine { x: sx, y: sy, dx: sdx, dy: sdy },
                &crate::maputl::DivLine { x: line.v1.x, y: line.v1.y, dx: line.dx, dy: line.dy },
            );
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.st_bottomslope {
                    self.st_bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.st_topslope {
                    self.st_topslope = slope;
                }
            }
            if self.st_topslope <= self.st_bottomslope {
                return false;
            }
        }
        true
    }

    fn sight_cross_bsp(&mut self, bspnum: u16) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                return self.sight_cross_subsector(0);
            }
            return self.sight_cross_subsector((bspnum & !NF_SUBSECTOR) as usize);
        }
        let n = self.lvl.nodes[bspnum as usize];
        let mut side = sight_side(self.strace.0, self.strace.1, n.x, n.y, n.dx, n.dy);
        if side == 2 {
            side = 0;
        }
        if !self.sight_cross_bsp(n.children[side as usize]) {
            return false;
        }
        if side == sight_side(self.t2x, self.t2y, n.x, n.y, n.dx, n.dy) {
            return true;
        }
        self.sight_cross_bsp(n.children[(side ^ 1) as usize])
    }

    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let s1 = self.mobj_sector(t1);
        let s2 = self.mobj_sector(t2);
        let pnum = s1 * self.lvl.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if self.reject_byte(bytenum) & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.st_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.st_bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = (a.x, a.y, b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y));
        self.t2x = b.x;
        self.t2y = b.y;
        if self.lvl.nodes.is_empty() {
            return self.sight_cross_subsector(0);
        }
        self.sight_cross_bsp((self.lvl.nodes.len() - 1) as u16)
    }
}
