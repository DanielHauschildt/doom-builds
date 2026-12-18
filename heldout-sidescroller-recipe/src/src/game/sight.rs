//! Sight (chapter 05 §13).
use super::*;
use super::maputl::intercept_vector;

fn divline_side(x: Fixed, y: Fixed, n: &Divline) -> i32 {
    if n.dx == 0 {
        if x == n.x { return 2; }
        return if x <= n.x { (n.dy > 0) as i32 } else { (n.dy < 0) as i32 };
    }
    if n.dy == 0 {
        if x == n.y { return 2; }
        return if y <= n.y { (n.dx < 0) as i32 } else { (n.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    let left = (n.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(n.dx >> FRACBITS);
    if right < left { 0 } else if left == right { 2 } else { 1 }
}

impl Game {
    pub fn check_sight(&mut self, t1: Mid, t2: Mid) -> bool {
        let s1 = self.sector_of(t1);
        let s2 = self.sector_of(t2);
        let ns = self.lv.sectors.len();
        let pnum = s1 * ns + s2;
        let byte = pnum >> 3;
        if byte < self.lv.rejectmatrix.len() && self.lv.rejectmatrix[byte] & (1 << (pnum & 7)) != 0 {
            return false;
        }
        self.m.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        self.m.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.m.st_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.m.sightzstart);
        self.m.st_bottomslope = b.z.wrapping_sub(self.m.sightzstart);
        self.m.strace = Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.m.t2x = b.x;
        self.m.t2y = b.y;
        if self.lv.nodes.is_empty() { return self.cross_subsector(0); }
        self.cross_bsp_node(self.lv.nodes.len() - 1)
    }

    fn cross_bsp_node(&mut self, n: usize) -> bool {
        let node = &self.lv.nodes[n];
        let nd = Divline { x: node.x, y: node.y, dx: node.dx, dy: node.dy };
        let children = node.children;
        let mut side = divline_side(self.m.strace.x, self.m.strace.y, &nd);
        if side == 2 { side = 0; }
        let c = children[side as usize];
        let ok = if c & 0x8000 != 0 { self.cross_subsector((c & 0x7fff) as usize) } else { self.cross_bsp_node(c as usize) };
        if !ok { return false; }
        if side == divline_side(self.m.t2x, self.m.t2y, &nd) { return true; }
        let c = children[(side ^ 1) as usize];
        if c & 0x8000 != 0 { self.cross_subsector((c & 0x7fff) as usize) } else { self.cross_bsp_node(c as usize) }
    }

    fn cross_subsector(&mut self, num: usize) -> bool {
        let (first, count) = match self.lv.subsectors.get(num) { Some(s) => (s.firstline, s.numlines), None => return true };
        let vc = self.m.validcount;
        for si in first..first + count {
            let seg = match self.lv.segs.get(si) { Some(s) => s, None => break };
            let li = seg.linedef;
            let line = &self.lv.lines[li];
            if line.validcount == vc { continue; }
            let (v1, v2) = (line.v1, line.v2);
            let flags = line.flags;
            let (fs, bs) = (seg.frontsector, seg.backsector);
            self.lv.lines[li].validcount = vc;
            let s1 = divline_side(v1.x, v1.y, &self.m.strace);
            let s2 = divline_side(v2.x, v2.y, &self.m.strace);
            if s1 == s2 { continue; }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(self.m.strace.x, self.m.strace.y, &divl);
            let s2 = divline_side(self.m.t2x, self.m.t2y, &divl);
            if s1 == s2 { continue; }
            if flags & ML_TWOSIDED == 0 { return false; }
            let b = match bs { Some(b) if b != usize::MAX => b, _ => return false };
            let front = &self.lv.sectors[fs];
            let back = &self.lv.sectors[b];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&self.m.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fdiv(openbottom.wrapping_sub(self.m.sightzstart), frac);
                if slope > self.m.st_bottomslope { self.m.st_bottomslope = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fdiv(opentop.wrapping_sub(self.m.sightzstart), frac);
                if slope < self.m.st_topslope { self.m.st_topslope = slope; }
            }
            if self.m.st_topslope <= self.m.st_bottomslope { return false; }
        }
        true
    }
}
