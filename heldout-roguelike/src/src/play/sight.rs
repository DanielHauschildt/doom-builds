//! Sight (chapter 05 §13).
use super::maputl::{intercept_vector, Divline};
use super::world::*;
use crate::fixed::*;
use crate::level::*;

fn divline_side(x: Fixed, y: Fixed, n: &Divline) -> i32 {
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

struct SightCtx {
    strace: Divline,
    t2x: Fixed,
    t2y: Fixed,
    sightzstart: Fixed,
    topslope: Fixed,
    bottomslope: Fixed,
}

impl World {
    fn cross_subsector(&mut self, num: usize, c: &mut SightCtx) -> bool {
        let sub = self.level.subsectors[num];
        for i in 0..sub.numlines {
            let seg = self.level.segs[sub.firstline + i];
            let li = seg.linedef;
            if self.level.lines[li].validcount == self.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.validcount;
            let line = self.level.lines[li];
            let s1 = divline_side(line.v1.x, line.v1.y, &c.strace);
            let s2 = divline_side(line.v2.x, line.v2.y, &c.strace);
            if s1 == s2 {
                continue;
            }
            let divl = Divline { x: line.v1.x, y: line.v1.y, dx: line.v2.x.wrapping_sub(line.v1.x), dy: line.v2.y.wrapping_sub(line.v1.y) };
            let s1 = divline_side(c.strace.x, c.strace.y, &divl);
            let s2 = divline_side(c.t2x, c.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let Some(b) = line.backsector else { return false };
            let front = &self.level.sectors[line.frontsector];
            let back = &self.level.sectors[b];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&c.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(c.sightzstart), frac);
                if slope > c.bottomslope {
                    c.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(c.sightzstart), frac);
                if slope < c.topslope {
                    c.topslope = slope;
                }
            }
            if c.topslope <= c.bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32, c: &mut SightCtx) -> bool {
        if bspnum & NF_SUBSECTOR as i32 != 0 {
            if bspnum == -1 {
                return self.cross_subsector(0, c);
            }
            return self.cross_subsector((bspnum & !(NF_SUBSECTOR as i32)) as usize, c);
        }
        let n = self.level.nodes[bspnum as usize];
        let dl = Divline { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let mut side = divline_side(c.strace.x, c.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(n.children[side as usize] as i32, c) {
            return false;
        }
        if side == divline_side(c.t2x, c.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(n.children[(side ^ 1) as usize] as i32, c)
    }

    /// P_CheckSight
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let s1 = self.mobj_sector(t1);
        let s2 = self.mobj_sector(t2);
        let pnum = s1 * self.level.numrealsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if self.level.rejectmatrix.get(bytenum).copied().unwrap_or(0) & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        let a = self.mo(t1).clone();
        let b = self.mo(t2).clone();
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut c = SightCtx {
            strace: Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
            sightzstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(sightzstart),
            bottomslope: b.z.wrapping_sub(sightzstart),
        };
        let root = self.level.nodes.len() as i32 - 1;
        self.cross_bsp_node(root, &mut c)
    }
}
