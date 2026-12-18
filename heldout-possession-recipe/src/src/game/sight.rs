//! Sight (chapter 05 §13).
use super::*;
use super::maputl::Divline;

struct SightCtx { sightzstart: Fixed, topslope: Fixed, bottomslope: Fixed, strace: Divline, t2x: Fixed, t2y: Fixed }

/// §13.3 sight side test: 0 front, 1 back, 2 on the line.
fn divline_side(x: Fixed, y: Fixed, node: &Divline) -> i32 {
    if node.dx == 0 {
        if x == node.x { return 2; }
        if x <= node.x { return (node.dy > 0) as i32; }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        if x == node.y { return 2; }
        if y <= node.y { return (node.dx < 0) as i32; }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
    if right < left { return 0; }
    if left == right { return 2; }
    1
}

fn intercept_vector2(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fmul(v1.dy >> 8, v2.dx).wrapping_sub(fmul(v1.dx >> 8, v2.dy));
    if den == 0 { return 0; }
    let num = fmul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fmul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fdiv(num, den)
}

impl Game {
    pub fn check_sight(&mut self, t1: Id, t2: Id) -> bool {
        let a = self.mo(t1).clone();
        let b = self.mo(t2).clone();
        let s1 = self.level.m.subsectors[a.subsector].sector;
        let s2 = self.level.m.subsectors[b.subsector].sector;
        let pnum = s1 * self.level.m.numsectors + s2;
        let byte = pnum >> 3;
        let bit = 1 << (pnum & 7);
        if byte < self.level.m.reject.len() && self.level.m.reject[byte] & bit != 0 { return false; }
        self.g.validcount = self.g.validcount.wrapping_add(1);
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut ctx = SightCtx {
            sightzstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(sightzstart),
            bottomslope: b.z.wrapping_sub(sightzstart),
            strace: Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        if self.level.m.nodes.is_empty() { return self.cross_subsector(0, &mut ctx); }
        let root = self.level.m.nodes.len() - 1;
        self.cross_bsp_node(root as i32, &mut ctx)
    }

    fn cross_bsp_node(&mut self, bspnum: i32, ctx: &mut SightCtx) -> bool {
        if bspnum as u32 & 0x8000 != 0 {
            if bspnum == -1 { return self.cross_subsector(0, ctx); }
            return self.cross_subsector((bspnum & 0x7fff) as usize, ctx);
        }
        let node = &self.level.m.nodes[bspnum as usize];
        let dl = Divline { x: node.x, y: node.y, dx: node.dx, dy: node.dy };
        let children = node.children;
        let mut side = divline_side(ctx.strace.x, ctx.strace.y, &dl);
        if side == 2 { side = 0; }
        if !self.cross_bsp_node(children[side as usize] as i32, ctx) { return false; }
        if side == divline_side(ctx.t2x, ctx.t2y, &dl) { return true; }
        self.cross_bsp_node(children[(side ^ 1) as usize] as i32, ctx)
    }

    fn cross_subsector(&mut self, num: usize, ctx: &mut SightCtx) -> bool {
        let ss = self.level.m.subsectors[num].clone();
        for i in 0..ss.numlines {
            let seg = &self.level.m.segs[ss.firstline + i];
            let li = seg.linedef;
            let line = &self.level.m.lines[li];
            if line.validcount == self.g.validcount { continue; }
            self.level.m.lines[li].validcount = self.g.validcount;
            let line = &self.level.m.lines[li];
            let v1 = self.level.m.vertexes[line.v1];
            let v2 = self.level.m.vertexes[line.v2];
            let s1 = divline_side(v1.x, v1.y, &ctx.strace);
            let s2 = divline_side(v2.x, v2.y, &ctx.strace);
            if s1 == s2 { continue; }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(ctx.strace.x, ctx.strace.y, &divl);
            let s2 = divline_side(ctx.t2x, ctx.t2y, &divl);
            if s1 == s2 { continue; }
            let Some(back) = line.backsector else { return false };
            if line.flags & ML_TWOSIDED == 0 { return false; }
            let front = &self.level.m.sectors[line.frontsector];
            let back = &self.level.m.sectors[back];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop { return false; }
            let frac = intercept_vector2(&ctx.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fdiv(openbottom.wrapping_sub(ctx.sightzstart), frac);
                if slope > ctx.bottomslope { ctx.bottomslope = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fdiv(opentop.wrapping_sub(ctx.sightzstart), frac);
                if slope < ctx.topslope { ctx.topslope = slope; }
            }
            if ctx.topslope <= ctx.bottomslope { return false; }
        }
        true
    }
}
