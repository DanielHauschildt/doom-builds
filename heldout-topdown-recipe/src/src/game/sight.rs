//! Sight (chapter 05 §13).
use super::fixed::*;
use super::level::*;
use super::{Divline, Game};

struct SightCtx {
    sightzstart: Fixed,
    topslope: Fixed,
    bottomslope: Fixed,
    strace: Divline,
    t2x: Fixed,
    t2y: Fixed,
}

/// Sight side test (§13.3): 0 front, 1 back, 2 on the line.
fn sight_divline_side(x: Fixed, y: Fixed, node: &Divline) -> i32 {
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
        let s1 = self.mo_sector(t1);
        let s2 = self.mo_sector(t2);
        let pnum = s1 * self.map.sectors.len() + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if bytenum < self.map.reject.len() && self.map.reject[bytenum] & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut ctx = SightCtx {
            sightzstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(sightzstart),
            bottomslope: b.z.wrapping_sub(sightzstart),
            strace: Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        if self.map.nodes.is_empty() {
            return self.cross_subsector(0, &mut ctx);
        }
        let root = (self.map.nodes.len() - 1) as u16;
        self.cross_bsp_node(root, &mut ctx)
    }

    fn cross_subsector(&mut self, num: usize, ctx: &mut SightCtx) -> bool {
        let sub = &self.map.subsectors[num];
        let (first, count) = (sub.firstline, sub.numlines);
        for si in first..first + count {
            let seg = &self.map.segs[si];
            let li = seg.linedef;
            if self.map.lines[li].validcount == self.validcount {
                continue;
            }
            self.map.lines[li].validcount = self.validcount;
            let line = &self.map.lines[li];
            let v1 = self.map.vertexes[line.v1];
            let v2 = self.map.vertexes[line.v2];
            let s1 = sight_divline_side(v1.x, v1.y, &ctx.strace);
            let s2 = sight_divline_side(v2.x, v2.y, &ctx.strace);
            if s1 == s2 {
                continue;
            }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = sight_divline_side(ctx.strace.x, ctx.strace.y, &divl);
            let s2 = sight_divline_side(ctx.t2x, ctx.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags as i32 & ML_TWOSIDED == 0 {
                return false;
            }
            let back = match seg.backsector {
                SegBack::Sector(b) => b,
                _ => return false,
            };
            let front = &self.map.sectors[seg.frontsector];
            let back = &self.map.sectors[back];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = super::map::intercept_vector(&ctx.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(ctx.sightzstart), frac);
                if slope > ctx.bottomslope {
                    ctx.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(ctx.sightzstart), frac);
                if slope < ctx.topslope {
                    ctx.topslope = slope;
                }
            }
            if ctx.topslope <= ctx.bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: u16, ctx: &mut SightCtx) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                return self.cross_subsector(0, ctx);
            }
            return self.cross_subsector((bspnum & !NF_SUBSECTOR) as usize, ctx);
        }
        let node = &self.map.nodes[bspnum as usize];
        let dl = Divline { x: node.x, y: node.y, dx: node.dx, dy: node.dy };
        let children = node.children;
        let mut side = sight_divline_side(ctx.strace.x, ctx.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(children[side as usize], ctx) {
            return false;
        }
        if side == sight_divline_side(ctx.t2x, ctx.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(children[(side ^ 1) as usize], ctx)
    }
}
