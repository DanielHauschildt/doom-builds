//! Map utilities: sides, openings, blockmap links, traces (chapter 05 §1, §2, §7).
use crate::tables::*;
use super::setup::MAPBLOCKSHIFT;
use super::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub enum InterceptKind {
    Line(usize),
    Thing(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub kind: InterceptKind,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;

/// §1.1 side of a line: 0 front, 1 back.
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        if x <= l.v1x {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.v1y {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.v1x);
    let dy = y.wrapping_sub(l.v1y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// §1.2 side of a trace.
pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &DivLine) -> i32 {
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
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((line.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// §1.3 point on a node's side.
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> i32 {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as i32;
        }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as i32;
        }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Box on line side: 0 front, 1 back, -1 crosses.
pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (p1, p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            p1 = (tmbox[BOXTOP] > ld.v1y) as i32;
            p2 = (tmbox[BOXBOTTOM] > ld.v1y) as i32;
            if ld.dx < 0 {
                return if p1 == p2 { p1 ^ 1 } else { -1 };
            }
        }
        SlopeType::Vertical => {
            p1 = (tmbox[BOXRIGHT] < ld.v1x) as i32;
            p2 = (tmbox[BOXLEFT] < ld.v1x) as i32;
            if ld.dy < 0 {
                return if p1 == p2 { p1 ^ 1 } else { -1 };
            }
        }
        SlopeType::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        SlopeType::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p1 == p2 { p1 } else { -1 }
}

pub fn make_divline(l: &Line) -> DivLine {
    DivLine { x: l.v1x, y: l.v1y, dx: l.dx, dy: l.dy }
}

/// §1.4 crossing fraction.
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    /// §1.5 opening of a line.
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lev.lines[li];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.lev.sectors[l.frontsector];
        let back = &self.lev.sectors[l.backsector.unwrap()];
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

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.lev.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = self.lev.nodes.len() - 1;
        loop {
            let node = &self.lev.nodes[nodenum];
            let side = point_on_node_side(x, y, node);
            let child = node.children[side as usize];
            if child & NF_SUBSECTOR != 0 {
                return (child & !NF_SUBSECTOR) as usize;
            }
            nodenum = child as usize;
        }
    }

    #[inline]
    pub fn cell_index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.lev.bmapwidth || y >= self.lev.bmapheight {
            return None;
        }
        let i = (y as i64 * self.lev.bmapwidth as i64 + x as i64) as usize;
        if i < self.lev.blocklinks.len() { Some(i) } else { None }
    }

    pub fn unset_thing_position(&mut self, t: usize) {
        let flags = self.mobjs[t].flags;
        if flags & MF_NOTINSECTORLIST == 0 {
            let (snext, sprev) = (self.mobjs[t].snext, self.mobjs[t].sprev);
            if let Some(n) = snext {
                self.mobjs[n].sprev = sprev;
            }
            if let Some(p) = sprev {
                self.mobjs[p].snext = snext;
            } else {
                let sec = self.lev.subsectors[self.mobjs[t].subsector].sector;
                self.lev.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOTINBLOCKMAP == 0 {
            let (bnext, bprev) = (self.mobjs[t].bnext, self.mobjs[t].bprev);
            if let Some(n) = bnext {
                self.mobjs[n].bprev = bprev;
            }
            if let Some(p) = bprev {
                self.mobjs[p].bnext = bnext;
            } else {
                let bx = self.mobjs[t].x.wrapping_sub(self.lev.bmaporgx) >> MAPBLOCKSHIFT;
                let by = self.mobjs[t].y.wrapping_sub(self.lev.bmaporgy) >> MAPBLOCKSHIFT;
                if let Some(c) = self.cell_index(bx, by) {
                    self.lev.blocklinks[c] = bnext;
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, t: usize) {
        let ss = self.point_in_subsector(self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[t].subsector = ss;
        let flags = self.mobjs[t].flags;
        if flags & MF_NOTINSECTORLIST == 0 {
            let sec = self.lev.subsectors[ss].sector;
            let head = self.lev.sectors[sec].thinglist;
            self.mobjs[t].sprev = None;
            self.mobjs[t].snext = head;
            if let Some(h) = head {
                self.mobjs[h].sprev = Some(t);
            }
            self.lev.sectors[sec].thinglist = Some(t);
        }
        if flags & MF_NOTINBLOCKMAP == 0 {
            let bx = self.mobjs[t].x.wrapping_sub(self.lev.bmaporgx) >> MAPBLOCKSHIFT;
            let by = self.mobjs[t].y.wrapping_sub(self.lev.bmaporgy) >> MAPBLOCKSHIFT;
            if let Some(c) = self.cell_index(bx, by) {
                let head = self.lev.blocklinks[c];
                self.mobjs[t].bprev = None;
                self.mobjs[t].bnext = head;
                if let Some(h) = head {
                    self.mobjs[h].bprev = Some(t);
                }
                self.lev.blocklinks[c] = Some(t);
            } else {
                self.mobjs[t].bnext = None;
                self.mobjs[t].bprev = None;
            }
        }
    }

    /// Visit the lines of a cell. Returns false if the callback stopped it.
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lev.bmapwidth || y >= self.lev.bmapheight {
            return true;
        }
        let cell = (y as i64 * self.lev.bmapwidth as i64 + x as i64) as usize;
        if 4 + cell >= self.lev.blockmap.len() {
            return true;
        }
        let mut list = self.lev.block_offset(cell);
        loop {
            if list >= self.lev.blockmap.len() {
                return true;
            }
            let ln = self.lev.blockmap[list];
            if ln == -1 {
                return true;
            }
            list += 1;
            let ln = ln as u16 as usize;
            if ln >= self.lev.lines.len() {
                continue;
            }
            if self.lev.lines[ln].validcount == self.validcount {
                continue;
            }
            self.lev.lines[ln].validcount = self.validcount;
            if !f(self, ln) {
                return false;
            }
        }
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        let Some(c) = self.cell_index(x, y) else { return true };
        let mut m = self.lev.blocklinks[c];
        while let Some(i) = m {
            if !f(self, i) {
                return false;
            }
            m = self.mobjs[i].bnext;
        }
        true
    }

    fn intercept_overflow(&mut self, frac: Fixed, kind: i32) {
        let n = self.intercepts.len(); // 1-based number of this crossing
        let low = (frac as u32 & 0xffff) as u16 as i16;
        let high = ((frac as u32) >> 16) as u16 as i16;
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
            148 => self.lev.bmapwidth = kind,
            149 => {
                self.lev.bmaporgx = frac;
                self.lev.bmaporgy = kind;
            }
            150 => self.lev.bmapheight = frac,
            _ => {}
        }
    }

    fn add_line_intercepts(&mut self, ld: usize) -> bool {
        let l = self.lev.lines[ld];
        let t = self.trace;
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(l.v1x, l.v1y, &t);
            s2 = point_on_divline_side(l.v2x, l.v2y, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, &l);
            s2 = point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), &l);
        }
        if s1 == s2 {
            return true;
        }
        let dl = make_divline(&l);
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.intercepts.push(Intercept { frac, kind: InterceptKind::Line(ld) });
        if self.intercepts.len() > 130 {
            self.intercept_overflow(frac, 1);
        }
        true
    }

    fn add_thing_intercepts(&mut self, th: usize) -> bool {
        let m = &self.mobjs[th];
        let t = self.trace;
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
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.intercepts.push(Intercept { frac, kind: InterceptKind::Thing(th) });
        if self.intercepts.len() > 130 {
            self.intercept_overflow(frac, 0);
        }
        true
    }

    /// Hand over crossings by rising fraction (§7.3).
    pub fn traverse_intercepts(&mut self, func: &mut dyn FnMut(&mut Game, Intercept) -> bool, maxfrac: Fixed) -> bool {
        let n = self.intercepts.len();
        let mut used = vec![false; n];
        let mut count = n;
        while count > 0 {
            count -= 1;
            let mut dist = i32::MAX;
            let mut best: Option<usize> = None;
            for i in 0..n {
                if !used[i] && self.intercepts[i].frac < dist {
                    dist = self.intercepts[i].frac;
                    best = Some(i);
                }
            }
            if dist > maxfrac {
                return true;
            }
            let Some(b) = best else { return true };
            let ic = self.intercepts[b];
            if !func(self, ic) {
                return false;
            }
            used[b] = true;
        }
        true
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: &mut dyn FnMut(&mut Game, Intercept) -> bool) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.lev.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.lev.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.lev.bmaporgx);
        y1 = y1.wrapping_sub(self.lev.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.lev.bmaporgx);
        y2 = y2.wrapping_sub(self.lev.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mut partial, ystep);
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
        let (mapystep, xstep);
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
                if !self.block_lines_iterator(mapx, mapy, &mut |g, l| g.add_line_intercepts(l)) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, &mut |g, t| g.add_thing_intercepts(t)) {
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
        self.traverse_intercepts(trav, FRACUNIT)
    }
}
