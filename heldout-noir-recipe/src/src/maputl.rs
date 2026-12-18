// Map utilities: sides, openings, links, block iterators, traces, sight (chapter 05).
use crate::defs::*;
use crate::game::Game;
use crate::math::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub isaline: bool,
    pub line: usize,
    pub thing: MobjId,
}

pub fn point_on_line_side(l: &Level, x: Fixed, y: Fixed, line: usize) -> i32 {
    let ld = &l.lines[line];
    let v1 = l.vertexes[ld.v1];
    if ld.dx == 0 {
        if x <= v1.x {
            return (ld.dy > 0) as i32;
        }
        return (ld.dy < 0) as i32;
    }
    if ld.dy == 0 {
        if y <= v1.y {
            return (ld.dx < 0) as i32;
        }
        return (ld.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fixed_mul(ld.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, ld.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &Divline) -> i32 {
    if line.dx == 0 {
        if x <= line.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32 & 0x8000_0000) != 0 {
        if ((line.dy ^ dx) as u32 & 0x8000_0000) != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as usize;
        }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as usize;
        }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32 & 0x8000_0000) != 0 {
        if ((node.dy ^ dx) as u32 & 0x8000_0000) != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

pub fn point_in_subsector(l: &Level, x: Fixed, y: Fixed) -> usize {
    if l.nodes.is_empty() {
        return 0;
    }
    let mut nodenum = (l.nodes.len() - 1) as u16;
    while nodenum & NF_SUBSECTOR == 0 {
        let node = &l.nodes[nodenum as usize];
        let side = point_on_node_side(x, y, node);
        nodenum = node.children[side];
    }
    (nodenum & !NF_SUBSECTOR) as usize
}

pub fn intercept_vector(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

pub fn make_divline(l: &Level, line: usize) -> Divline {
    let ld = &l.lines[line];
    let v1 = l.vertexes[ld.v1];
    Divline { x: v1.x, y: v1.y, dx: ld.dx, dy: ld.dy }
}

/// Sight side test (§13.3): 0 front, 1 back, 2 on the line.
fn divline_side_sight(x: Fixed, y: Fixed, node: &Divline) -> i32 {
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

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

impl Game {
    pub fn line_opening(&mut self, line: usize) {
        let ld = &self.level.lines[line];
        if ld.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.level.sectors[ld.frontsector];
        let back = &self.level.sectors[ld.backsector.unwrap()];
        self.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mobjs[id as usize].clone_links();
        if m.flags & MF_NOSECTOR == 0 {
            if m.snext != -1 {
                self.mobjs[m.snext as usize].sprev = m.sprev;
            }
            if m.sprev != -1 {
                self.mobjs[m.sprev as usize].snext = m.snext;
            } else {
                let sec = self.level.subsectors[m.subsector].sector;
                self.level.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if m.bnext != -1 {
                self.mobjs[m.bnext as usize].bprev = m.bprev;
            }
            if m.bprev != -1 {
                self.mobjs[m.bprev as usize].bnext = m.bnext;
            } else {
                let blockx = m.x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
                let blocky = m.y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
                if blockx >= 0 && blockx < self.level.bmapwidth && blocky >= 0 && blocky < self.level.bmapheight {
                    let idx = (blocky.wrapping_mul(self.level.bmapwidth).wrapping_add(blockx)) as usize;
                    if idx < self.level.blocklinks.len() {
                        self.level.blocklinks[idx] = m.bnext;
                    }
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.flags)
        };
        let ss = point_in_subsector(&self.level, x, y);
        let sec = self.level.subsectors[ss].sector;
        {
            let m = &mut self.mobjs[id as usize];
            m.subsector = ss;
            m.sector = sec;
        }
        if flags & MF_NOSECTOR == 0 {
            let head = self.level.sectors[sec].thinglist;
            self.mobjs[id as usize].sprev = -1;
            self.mobjs[id as usize].snext = head;
            if head != -1 {
                self.mobjs[head as usize].sprev = id as i32;
            }
            self.level.sectors[sec].thinglist = id as i32;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let blockx = x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
            let blocky = y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
            let mut linked = false;
            if blockx >= 0 && blockx < self.level.bmapwidth && blocky >= 0 && blocky < self.level.bmapheight {
                let idx = (blocky.wrapping_mul(self.level.bmapwidth).wrapping_add(blockx)) as usize;
                if idx < self.level.blocklinks.len() {
                    let head = self.level.blocklinks[idx];
                    self.mobjs[id as usize].bprev = -1;
                    self.mobjs[id as usize].bnext = head;
                    if head != -1 {
                        self.mobjs[head as usize].bprev = id as i32;
                    }
                    self.level.blocklinks[idx] = id as i32;
                    linked = true;
                }
            }
            if !linked {
                self.mobjs[id as usize].bnext = -1;
                self.mobjs[id as usize].bprev = -1;
            }
        }
    }

    pub fn block_lines_iterator<F: FnMut(&mut Game, usize) -> bool>(&mut self, x: i32, y: i32, f: &mut F) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let cell = (y.wrapping_mul(self.level.bmapwidth).wrapping_add(x)) as usize;
        if 4 + cell >= self.level.blockmap.len() {
            return true;
        }
        let mut p = self.level.blockmap[4 + cell] as u16 as usize;
        loop {
            if p >= self.level.blockmap.len() {
                return true;
            }
            let ln = self.level.blockmap[p];
            if ln == -1 {
                break;
            }
            p += 1;
            let ln = ln as u16 as usize;
            if ln >= self.level.lines.len() {
                continue;
            }
            if self.level.lines[ln].validcount == self.validcount {
                continue;
            }
            self.level.lines[ln].validcount = self.validcount;
            if !f(self, ln) {
                return false;
            }
        }
        true
    }

    pub fn block_things_iterator<F: FnMut(&mut Game, MobjId) -> bool>(&mut self, x: i32, y: i32, f: &mut F) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let idx = (y.wrapping_mul(self.level.bmapwidth).wrapping_add(x)) as usize;
        if idx >= self.level.blocklinks.len() {
            return true;
        }
        let mut m = self.level.blocklinks[idx];
        while m != -1 {
            if !f(self, m as MobjId) {
                return false;
            }
            m = self.mobjs[m as usize].bnext;
        }
        true
    }

    fn add_intercept(&mut self, ic: Intercept) {
        self.intercepts.push(ic);
        let n = self.intercepts.len();
        if n <= 130 {
            return;
        }
        let kind = if ic.isaline { 1 } else { 0 };
        let frac = ic.frac;
        let low = (frac & 0xffff) as i16;
        let high = ((frac >> 16) & 0xffff) as i16;
        match n {
            131 => self.openbottom = kind,
            143 => self.bulletslope = kind,
            145 => {
                self.playerstarts[0].angle = low;
                self.playerstarts[0].type_ = high;
                self.playerstarts[0].options = kind as i16;
                self.playerstarts[1].x = 0;
            }
            146 => {
                self.playerstarts[1].type_ = low;
                self.playerstarts[1].options = high;
                self.playerstarts[2].x = kind as i16;
                self.playerstarts[2].y = 0;
            }
            147 => {
                self.playerstarts[2].options = low;
                self.playerstarts[3].x = high;
                self.playerstarts[3].y = kind as i16;
                self.playerstarts[3].angle = 0;
            }
            148 => self.level.bmapwidth = kind,
            149 => {
                self.level.bmaporgx = frac;
                self.level.bmaporgy = kind;
            }
            150 => self.level.bmapheight = frac,
            _ => {}
        }
    }

    fn add_line_intercepts(&mut self, ld: usize) -> bool {
        let t = self.trace;
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            let l = &self.level.lines[ld];
            let v1 = self.level.vertexes[l.v1];
            let v2 = self.level.vertexes[l.v2];
            s1 = point_on_divline_side(v1.x, v1.y, &t);
            s2 = point_on_divline_side(v2.x, v2.y, &t);
        } else {
            s1 = point_on_line_side(&self.level, t.x, t.y, ld);
            s2 = point_on_line_side(&self.level, t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = make_divline(&self.level, ld);
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(Intercept { frac, isaline: true, line: ld, thing: 0 });
        true
    }

    fn add_thing_intercepts(&mut self, th: MobjId) -> bool {
        let t = self.trace;
        let m = &self.mobjs[th as usize];
        let tracepositive = (t.dx ^ t.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = m.x.wrapping_sub(m.radius);
            y1 = m.y.wrapping_add(m.radius);
            x2 = m.x.wrapping_add(m.radius);
            y2 = m.y.wrapping_sub(m.radius);
        } else {
            x1 = m.x.wrapping_sub(m.radius);
            y1 = m.y.wrapping_sub(m.radius);
            x2 = m.x.wrapping_add(m.radius);
            y2 = m.y.wrapping_add(m.radius);
        }
        let s1 = point_on_divline_side(x1, y1, &t);
        let s2 = point_on_divline_side(x2, y2, &t);
        if s1 == s2 {
            return true;
        }
        let dl = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(Intercept { frac, isaline: false, line: 0, thing: th });
        true
    }

    /// Path traverse. `trav` returns false to stop.
    pub fn path_traverse<F: FnMut(&mut Game, &Intercept) -> bool>(&mut self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, flags: i32, trav: &mut F) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        let mut x1 = x1;
        let mut y1 = y1;
        let mut x2 = x2;
        let mut y2 = y2;
        if (x1.wrapping_sub(self.level.bmaporgx) & ((128 << 16) - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.level.bmaporgy) & ((128 << 16) - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.level.bmaporgx);
        y1 = y1.wrapping_sub(self.level.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.level.bmaporgx);
        y2 = y2.wrapping_sub(self.level.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mapystep);
        let mut partial;
        let ystep;
        let xstep;
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial, ystep));
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_iterator(mapx, mapy, &mut |g: &mut Game, ld| g.add_line_intercepts(ld)) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, &mut |g: &mut Game, t| g.add_thing_intercepts(t)) {
                    return false;
                }
            }
            if mapx == xt2 && mapy == yt2 {
                break;
            }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        // traverse intercepts
        let count = self.intercepts.len();
        for _ in 0..count {
            let mut dist = i32::MAX;
            let mut best = 0usize;
            for (i, ic) in self.intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = i;
                }
            }
            if dist > FRACUNIT {
                return true;
            }
            let ic = self.intercepts[best];
            if !trav(self, &ic) {
                return false;
            }
            self.intercepts[best].frac = i32::MAX;
        }
        true
    }

    // ---------------- sight ----------------
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let (s1, s2) = (self.mobjs[t1 as usize].sector, self.mobjs[t2 as usize].sector);
        let pnum = s1 * self.level.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        let rb = if bytenum < self.level.reject.len() { self.level.reject[bytenum] } else { 0 };
        if rb & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        let a = &self.mobjs[t1 as usize];
        let b = &self.mobjs[t2 as usize];
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.st_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.st_bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.st2x = b.x;
        self.st2y = b.y;
        let n = self.level.nodes.len() as i32 - 1;
        self.cross_bsp_node(n)
    }

    fn cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum == -1 {
            return self.cross_subsector(0);
        }
        if bspnum as u16 & NF_SUBSECTOR != 0 {
            return self.cross_subsector((bspnum as u16 & !NF_SUBSECTOR) as usize);
        }
        let bsp = self.level.nodes[bspnum as usize];
        let dl = Divline { x: bsp.x, y: bsp.y, dx: bsp.dx, dy: bsp.dy };
        let mut side = divline_side_sight(self.strace.x, self.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(bsp.children[side as usize] as i32) {
            return false;
        }
        if side == divline_side_sight(self.st2x, self.st2y, &dl) {
            return true;
        }
        self.cross_bsp_node(bsp.children[(side ^ 1) as usize] as i32)
    }

    fn cross_subsector(&mut self, num: usize) -> bool {
        let sub = self.level.subsectors[num];
        for s in sub.firstline..sub.firstline + sub.numlines {
            let seg = self.level.segs[s];
            let li = seg.linedef;
            if self.level.lines[li].validcount == self.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.validcount;
            let line = self.level.lines[li];
            let v1 = self.level.vertexes[line.v1];
            let v2 = self.level.vertexes[line.v2];
            let s1 = divline_side_sight(v1.x, v1.y, &self.strace);
            let s2 = divline_side_sight(v2.x, v2.y, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side_sight(self.strace.x, self.strace.y, &divl);
            let s2 = divline_side_sight(self.st2x, self.st2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 || line.backsector.is_none() {
                return false;
            }
            let front = &self.level.sectors[seg.frontsector];
            let back = &self.level.sectors[seg.backsector.unwrap_or(line.backsector.unwrap())];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.strace, &divl);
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
}

pub struct Links {
    pub x: Fixed,
    pub y: Fixed,
    pub flags: i32,
    pub snext: i32,
    pub sprev: i32,
    pub bnext: i32,
    pub bprev: i32,
    pub subsector: usize,
}
impl Mobj {
    pub fn clone_links(&self) -> Links {
        Links { x: self.x, y: self.y, flags: self.flags, snext: self.snext, sprev: self.sprev, bnext: self.bnext, bprev: self.bprev, subsector: self.subsector }
    }
}
