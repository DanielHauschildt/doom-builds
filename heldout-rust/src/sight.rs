// Line of sight (spec ch. 05 p_sight.c)
use crate::defs::*;
use crate::game::*;
use crate::maputl::intercept_vector;

fn divline_side(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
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

impl Game {
    fn cross_subsector(&mut self, num: usize) -> bool {
        let (first, count) = (self.subsectors[num].firstline, self.subsectors[num].numlines);
        for i in first..first + count {
            let seg = &self.segs[i];
            let li = seg.linedef;
            if self.lines[li].validcount == self.validcount { continue; }
            self.lines[li].validcount = self.validcount;
            let line = &self.lines[li];
            let (v1x, v1y) = self.vertexes[line.v1];
            let (v2x, v2y) = self.vertexes[line.v2];
            let s1 = divline_side(v1x, v1y, &self.strace);
            let s2 = divline_side(v2x, v2y, &self.strace);
            if s1 == s2 { continue; }
            let divl = DivLine { x: v1x, y: v1y, dx: v2x.wrapping_sub(v1x), dy: v2y.wrapping_sub(v1y) };
            let s1 = divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 { continue; }
            if line.flags & ML_TWOSIDED == 0 { return false; }
            let front = &self.sectors[seg.frontsector];
            let back = match seg.backsector { Some(b) => &self.sectors[b], None => return false };
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&self.strace, &divl);
            let (ff, bf, fc, bc) = (front.floorheight, back.floorheight, front.ceilingheight, back.ceilingheight);
            if ff != bf {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.bottomslope { self.bottomslope = slope; }
            }
            if fc != bc {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.topslope { self.topslope = slope; }
            }
            if self.topslope <= self.bottomslope { return false; }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum & 0x8000 != 0 || bspnum == -1 {
            if bspnum == -1 { return self.cross_subsector(0); }
            return self.cross_subsector((bspnum & !0x8000) as usize);
        }
        let n = &self.nodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let children = n.children;
        let mut side = divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 { side = 0; }
        if !self.cross_bsp_node(children[side as usize] as i32) { return false; }
        if side == divline_side(self.t2x, self.t2y, &dl) { return true; }
        self.cross_bsp_node(children[(side ^ 1) as usize] as i32)
    }

    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let s1 = self.sector_of(t1);
        let s2 = self.sector_of(t2);
        let pnum = s1 * self.sectors.len() + s2;
        let bytenum = pnum >> 3;
        let rej = if bytenum < self.rejectmatrix.len() { self.rejectmatrix[bytenum] } else { 0 };
        if rej & (1 << (pnum & 7)) != 0 { return false; }
        self.validcount += 1;
        let (a, b) = (&self.mobjs[t1], &self.mobjs[t2]);
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x; self.t2y = b.y;
        let root = self.nodes.len() as i32 - 1;
        self.cross_bsp_node(root)
    }
}
