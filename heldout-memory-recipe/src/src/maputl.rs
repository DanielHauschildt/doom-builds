// p_maputl.c equivalents
use crate::defs::*;
use crate::game::*;
use crate::tables::*;

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;

pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let dx = dx.wrapping_abs();
    let dy = dy.wrapping_abs();
    if dx < dy { dx.wrapping_add(dy).wrapping_sub(dx >> 1) } else { dx.wrapping_add(dy).wrapping_sub(dy >> 1) }
}

pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        if x <= l.v1.x { return (l.dy > 0) as i32; }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.v1.y { return (l.dx < 0) as i32; }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (mut p, mut p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            p = (tmbox[BOXTOP] > ld.v1.y) as i32;
            p2 = (tmbox[BOXBOTTOM] > ld.v1.y) as i32;
            if ld.dx < 0 { p ^= 1; p2 ^= 1; }
        }
        SlopeType::Vertical => {
            p = (tmbox[BOXRIGHT] < ld.v1.x) as i32;
            p2 = (tmbox[BOXLEFT] < ld.v1.x) as i32;
            if ld.dy < 0 { p ^= 1; p2 ^= 1; }
        }
        SlopeType::Positive => {
            p = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        SlopeType::Negative => {
            p = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p == p2 { p } else { -1 }
}

pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &DivLine) -> i32 {
    if line.dx == 0 {
        if x <= line.x { return (line.dy > 0) as i32; }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y { return (line.dx < 0) as i32; }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((line.dy ^ dx) as u32) & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

pub fn make_divline(li: &Line) -> DivLine {
    DivLine { x: li.v1.x, y: li.v1.y, dx: li.dx, dy: li.dy }
}

pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x { return (node.dy > 0) as usize; }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y { return (node.dx < 0) as usize; }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

impl Game {
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.lv.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.lv.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.lv.nodes[nodenum as usize];
            let side = point_on_node_side(x, y, node);
            nodenum = node.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }

    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lv.lines[li];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.lv.sectors[l.frontsector];
        let back = &self.lv.sectors[l.backsector.unwrap_or(l.frontsector)];
        self.opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    pub fn unset_thing_position(&mut self, th: MobjId) {
        let (flags, snext, sprev, bnext, bprev, ss, x, y) = {
            let m = &self.mobjs[th];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.subsector, m.x, m.y)
        };
        if flags & MF_NOSECTOR == 0 {
            if let Some(n) = snext { self.mobjs[n].sprev = sprev; }
            if let Some(p) = sprev {
                self.mobjs[p].snext = snext;
            } else {
                let sec = self.lv.subsectors[ss].sector;
                self.lv.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = bnext { self.mobjs[n].bprev = bprev; }
            if let Some(p) = bprev {
                self.mobjs[p].bnext = bnext;
            } else {
                let bx = x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && bx < self.lv.bmapwidth && by >= 0 && by < self.lv.bmapheight {
                    self.lv.blocklinks[(by * self.lv.bmapwidth + bx) as usize] = bnext;
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, th: MobjId) {
        let (x, y, flags) = { let m = &self.mobjs[th]; (m.x, m.y, m.flags) };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[th].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.lv.subsectors[ss].sector;
            let head = self.lv.sectors[sec].thinglist;
            self.mobjs[th].sprev = None;
            self.mobjs[th].snext = head;
            if let Some(h) = head { self.mobjs[h].sprev = Some(th); }
            self.lv.sectors[sec].thinglist = Some(th);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
            if bx >= 0 && bx < self.lv.bmapwidth && by >= 0 && by < self.lv.bmapheight {
                let idx = (by * self.lv.bmapwidth + bx) as usize;
                let head = self.lv.blocklinks[idx];
                self.mobjs[th].bprev = None;
                self.mobjs[th].bnext = head;
                if let Some(h) = head { self.mobjs[h].bprev = Some(th); }
                self.lv.blocklinks[idx] = Some(th);
            } else {
                self.mobjs[th].bnext = None;
                self.mobjs[th].bprev = None;
            }
        }
    }

    pub fn block_lines_iterator(&mut self, x: i32, y: i32, func: fn(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight {
            return true;
        }
        let offset = (y * self.lv.bmapwidth + x) as usize;
        let mut list = self.lv.blockmap[4 + offset] as usize;
        loop {
            let Some(&v) = self.lv.blockmap.get(list) else { break };
            if v == 0xffff { break; }
            list += 1;
            let ld = v as usize;
            if ld >= self.lv.lines.len() { continue; }
            if self.lv.lines[ld].validcount == self.validcount { continue; }
            self.lv.lines[ld].validcount = self.validcount;
            if !func(self, ld) { return false; }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, func: fn(&mut Game, MobjId) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight {
            return true;
        }
        let mut mo = self.lv.blocklinks[(y * self.lv.bmapwidth + x) as usize];
        while let Some(m) = mo {
            if !func(self, m) { return false; }
            mo = self.mobjs[m].bnext;
        }
        true
    }

    fn pit_add_line_intercepts(g: &mut Game, ld: usize) -> bool {
        let l = g.lv.lines[ld];
        let t = g.trace;
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(l.v1.x, l.v1.y, &t);
            s2 = point_on_divline_side(l.v2.x, l.v2.y, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, &l);
            s2 = point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), &l);
        }
        if s1 == s2 { return true; }
        let dl = make_divline(&l);
        let frac = intercept_vector(&t, &dl);
        if frac < 0 { return true; }
        if g.earlyout && frac < FRACUNIT && l.backsector.is_none() {
            return false;
        }
        g.intercepts.push(Intercept { frac, isaline: true, line: ld, thing: 0 });
        true
    }

    fn pit_add_thing_intercepts(g: &mut Game, th: MobjId) -> bool {
        let t = g.trace;
        let m = &g.mobjs[th];
        let tracepositive = (t.dx ^ t.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = m.x - m.radius; y1 = m.y + m.radius; x2 = m.x + m.radius; y2 = m.y - m.radius;
        } else {
            x1 = m.x - m.radius; y1 = m.y - m.radius; x2 = m.x + m.radius; y2 = m.y + m.radius;
        }
        let s1 = point_on_divline_side(x1, y1, &t);
        let s2 = point_on_divline_side(x2, y2, &t);
        if s1 == s2 { return true; }
        let dl = DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 { return true; }
        g.intercepts.push(Intercept { frac, isaline: false, line: 0, thing: th });
        true
    }

    fn traverse_intercepts(&mut self, func: fn(&mut Game, &Intercept) -> bool, maxfrac: Fixed) -> bool {
        let mut count = self.intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = i32::MAX;
            let mut inn = 0;
            for (i, s) in self.intercepts.iter().enumerate() {
                if s.frac < dist {
                    dist = s.frac;
                    inn = i;
                }
            }
            if dist > maxfrac { return true; }
            let ic = self.intercepts[inn];
            if !func(self, &ic) { return false; }
            self.intercepts[inn].frac = i32::MAX;
        }
        true
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: fn(&mut Game, &Intercept) -> bool) -> bool {
        self.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.lv.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 { x1 = x1.wrapping_add(FRACUNIT); }
        if (y1.wrapping_sub(self.lv.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 { y1 = y1.wrapping_add(FRACUNIT); }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.lv.bmaporgx);
        y1 = y1.wrapping_sub(self.lv.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.lv.bmaporgx);
        y2 = y2.wrapping_sub(self.lv.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mut partial, ystep, mapystep, xstep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, ystep));
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_iterator(mapx, mapy, Game::pit_add_line_intercepts) { return false; }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, Game::pit_add_thing_intercepts) { return false; }
            }
            if mapx == xt2 && mapy == yt2 { break; }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        self.traverse_intercepts(trav, FRACUNIT)
    }
}
