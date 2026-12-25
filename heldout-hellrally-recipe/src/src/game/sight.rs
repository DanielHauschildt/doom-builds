//! Chapter 05 §13: sight.
use super::level::*;
use super::maputil::*;
use super::*;

struct SightCtx {
    sightzstart: Fixed,
    topslope: Fixed,
    bottomslope: Fixed,
    strace: DivLine,
    t2x: Fixed,
    t2y: Fixed,
}

/// §13.3 sight side test: 0 front, 1 back, 2 on the line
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

fn intercept_vector2(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let (s1, s2) = {
            let a = &self.mobjs[t1 as usize];
            let b = &self.mobjs[t2 as usize];
            (self.level.subsectors[a.subsector].sector, self.level.subsectors[b.subsector].sector)
        };
        if self.level.reject_bit(s1, s2) {
            return false;
        }
        self.g.validcount += 1;
        let a = self.mobjs[t1 as usize].clone();
        let b = &self.mobjs[t2 as usize];
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut ctx = SightCtx {
            sightzstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(sightzstart),
            bottomslope: b.z.wrapping_sub(sightzstart),
            strace: DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        if self.level.nodes.is_empty() {
            return self.cross_subsector(0, &mut ctx);
        }
        let root = self.level.nodes.len() - 1;
        self.cross_bsp_node(root as u32, &mut ctx)
    }

    fn cross_subsector(&mut self, num: usize, ctx: &mut SightCtx) -> bool {
        let (first, count) = {
            let s = &self.level.subsectors[num];
            (s.firstline, s.numlines)
        };
        for si in first..first + count {
            let li = self.level.segs[si].linedef;
            if self.level.lines[li].validcount == self.g.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.g.validcount;
            let line = &self.level.lines[li];
            let s1 = divline_side(line.x1, line.y1, &ctx.strace);
            let s2 = divline_side(line.x2, line.y2, &ctx.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: line.x1, y: line.y1, dx: line.dx, dy: line.dy };
            let s1 = divline_side(ctx.strace.x, ctx.strace.y, &divl);
            let s2 = divline_side(ctx.t2x, ctx.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.sidenum[1] == -1 || line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let front = &self.level.sectors[line.frontsector];
            let back = &self.level.sectors[line.backsector.unwrap()];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector2(&ctx.strace, &divl);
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

    fn cross_bsp_node(&mut self, bspnum: u32, ctx: &mut SightCtx) -> bool {
        if bspnum & 0x8000 != 0 {
            if bspnum == 0xFFFF_FFFF {
                return self.cross_subsector(0, ctx);
            }
            return self.cross_subsector((bspnum & 0x7fff) as usize, ctx);
        }
        let bsp = self.level.nodes[bspnum as usize].clone();
        let nd = DivLine { x: bsp.x, y: bsp.y, dx: bsp.dx, dy: bsp.dy };
        let mut side = divline_side(ctx.strace.x, ctx.strace.y, &nd);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(bsp.children[side as usize] as u32, ctx) {
            return false;
        }
        if side == divline_side(ctx.t2x, ctx.t2y, &nd) {
            return true;
        }
        self.cross_bsp_node(bsp.children[(side ^ 1) as usize] as u32, ctx)
    }
}
