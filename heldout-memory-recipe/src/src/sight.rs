// p_sight.c (v1.9 BSP-based line of sight)
use crate::defs::*;
use crate::game::*;
use crate::maputl::intercept_vector;
use crate::tables::*;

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
    fn p_cross_subsector(&mut self, num: usize) -> bool {
        let sub = self.lv.subsectors[num];
        for i in 0..sub.numlines {
            let seg = self.lv.segs[sub.firstline + i];
            let li = seg.linedef;
            if self.lv.lines[li].validcount == self.validcount { continue; }
            self.lv.lines[li].validcount = self.validcount;
            let line = self.lv.lines[li];
            let s1 = divline_side(line.v1.x, line.v1.y, &self.strace);
            let s2 = divline_side(line.v2.x, line.v2.y, &self.strace);
            if s1 == s2 { continue; }
            let divl = DivLine { x: line.v1.x, y: line.v1.y, dx: line.v2.x.wrapping_sub(line.v1.x), dy: line.v2.y.wrapping_sub(line.v1.y) };
            let s1 = divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 { continue; }
            if line.flags & ML_TWOSIDED == 0 { return false; }
            let Some(bs) = seg.backsector else { return false };
            let front = &self.lv.sectors[seg.frontsector];
            let back = &self.lv.sectors[bs];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.st_bottomslope { self.st_bottomslope = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.st_topslope { self.st_topslope = slope; }
            }
            if self.st_topslope <= self.st_bottomslope { return false; }
        }
        true
    }

    fn p_cross_bsp_node(&mut self, bspnum: u16) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                return self.p_cross_subsector(0);
            }
            return self.p_cross_subsector((bspnum & !NF_SUBSECTOR) as usize);
        }
        let bsp = self.lv.nodes[bspnum as usize];
        let dl = DivLine { x: bsp.x, y: bsp.y, dx: bsp.dx, dy: bsp.dy };
        let mut side = divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 { side = 0; }
        if !self.p_cross_bsp_node(bsp.children[side as usize]) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        self.p_cross_bsp_node(bsp.children[(side ^ 1) as usize])
    }

    pub fn p_check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let s1 = self.lv.subsectors[self.mobjs[t1].subsector].sector;
        let s2 = self.lv.subsectors[self.mobjs[t2].subsector].sector;
        let pnum = s1 * self.lv.sectors.len() + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if let Some(&b) = self.lv.reject.get(bytenum) {
            if b & bitnum != 0 {
                self.sightcounts[0] += 1;
                return false;
            }
        }
        self.sightcounts[1] += 1;
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        self.sightzstart = a.z + a.height - (a.height >> 2);
        self.st_topslope = (b.z + b.height) - self.sightzstart;
        self.st_bottomslope = b.z - self.sightzstart;
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        let n = self.lv.nodes.len();
        if n == 0 {
            return self.p_cross_subsector(0);
        }
        self.p_cross_bsp_node((n - 1) as u16)
    }
}
