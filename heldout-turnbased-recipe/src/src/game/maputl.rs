//! Side tests, openings, linking objects, traces (chapter 05 §1, §2, §7, §14.2).

use super::fixed::*;
use super::level::*;
use super::mobj::*;
use super::*;

pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAPBLOCKUNITS: i32 = 128;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub enum InterceptD {
    Line(usize),
    Thing(MobjId),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub d: InterceptD,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Traverser {
    Aim,
    Shoot,
    Use,
    Slide,
}

impl Game {
    /// Side of a map line (chapter 05 §1.1). 0 front, 1 back.
    pub fn point_on_line_side(&self, x: Fixed, y: Fixed, line: usize) -> i32 {
        let l = &self.level.lines[line];
        let v1 = self.level.vertexes[l.v1];
        if l.dx == 0 {
            if x <= v1.x {
                return (l.dy > 0) as i32;
            }
            return (l.dy < 0) as i32;
        }
        if l.dy == 0 {
            if y <= v1.y {
                return (l.dx < 0) as i32;
            }
            return (l.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(v1.x);
        let dy = y.wrapping_sub(v1.y);
        let left = fixed_mul(l.dy >> FRACBITS, dx);
        let right = fixed_mul(dy, l.dx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }

    /// Which side of a line a box lies on, -1 if it crosses (chapter 05 §3.3).
    pub fn box_on_line_side(&self, tmbox: &[Fixed; 4], line: usize) -> i32 {
        let l = &self.level.lines[line];
        let v1 = self.level.vertexes[l.v1];
        let (p1, p2);
        match l.slopetype {
            ST_HORIZONTAL => {
                let mut a = (tmbox[BOXTOP] > v1.y) as i32;
                let mut b = (tmbox[BOXBOTTOM] > v1.y) as i32;
                if l.dx < 0 {
                    a ^= 1;
                    b ^= 1;
                }
                p1 = a;
                p2 = b;
            }
            ST_VERTICAL => {
                let mut a = (tmbox[BOXRIGHT] < v1.x) as i32;
                let mut b = (tmbox[BOXLEFT] < v1.x) as i32;
                if l.dy < 0 {
                    a ^= 1;
                    b ^= 1;
                }
                p1 = a;
                p2 = b;
            }
            ST_POSITIVE => {
                p1 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], line);
                p2 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], line);
            }
            _ => {
                p1 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], line);
                p2 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], line);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    /// Side of a node's dividing line (chapter 05 §1.3).
    pub fn point_on_node_side(&self, x: Fixed, y: Fixed, node: usize) -> usize {
        let n = &self.level.nodes[node];
        point_on_node_side(x, y, n)
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.level.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.level.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let side = self.point_on_node_side(x, y, nodenum as usize);
            nodenum = self.level.nodes[nodenum as usize].children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }

    /// Opening of a line (chapter 05 §1.5).
    pub fn line_opening(&mut self, line: usize) {
        let l = &self.level.lines[line];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.level.sectors[l.frontsector];
        let back = &self.level.sectors[l.backsector.unwrap_or(l.frontsector)];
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

    pub fn block_index(&self, bx: i32, by: i32) -> Option<usize> {
        let lv = &self.level;
        if bx < 0 || by < 0 || bx >= lv.bmapwidth || by >= lv.bmapheight {
            return None;
        }
        let i = by.wrapping_mul(lv.bmapwidth).wrapping_add(bx);
        if i < 0 || i as usize >= lv.blocklinks_len {
            return None;
        }
        Some(i as usize)
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mobjs[id].clone();
        if m.flags & MF_NOSECTOR == 0 {
            if let Some(n) = m.snext {
                self.mobjs[n].sprev = m.sprev;
            }
            if let Some(p) = m.sprev {
                self.mobjs[p].snext = m.snext;
            } else {
                let sec = self.level.subsectors[m.subsector].sector;
                self.level.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = m.bnext {
                self.mobjs[n].bprev = m.bprev;
            }
            if let Some(p) = m.bprev {
                self.mobjs[p].bnext = m.bnext;
            } else {
                let bx = m.x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
                let by = m.y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
                if let Some(i) = self.block_index(bx, by) {
                    self.level.blocklinks[i] = m.bnext;
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = (self.mobjs[id].x, self.mobjs[id].y, self.mobjs[id].flags);
        let ss = self.point_in_subsector(x, y);
        self.mobjs[id].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.level.subsectors[ss].sector;
            let head = self.level.sectors[sec].thinglist;
            self.mobjs[id].sprev = None;
            self.mobjs[id].snext = head;
            if let Some(h) = head {
                self.mobjs[h].sprev = Some(id);
            }
            self.level.sectors[sec].thinglist = Some(id);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
            if let Some(i) = self.block_index(bx, by) {
                let head = self.level.blocklinks[i];
                self.mobjs[id].bprev = None;
                self.mobjs[id].bnext = head;
                if let Some(h) = head {
                    self.mobjs[h].bprev = Some(id);
                }
                self.level.blocklinks[i] = Some(id);
            } else {
                self.mobjs[id].bnext = None;
                self.mobjs[id].bprev = None;
            }
        }
    }

    /// The list of lines of a cell, as stored (including its first entry).
    pub fn block_lines(&self, x: i32, y: i32) -> Vec<usize> {
        let lv = &self.level;
        let mut out = Vec::new();
        if x < 0 || y < 0 || x >= lv.bmapwidth || y >= lv.bmapheight {
            return out;
        }
        let offset = y.wrapping_mul(lv.bmapwidth).wrapping_add(x);
        let idx = 4i64 + offset as i64;
        if idx < 0 || idx as usize >= lv.blockmap.len() {
            return out;
        }
        let mut p = lv.blockmap[idx as usize] as u16 as usize;
        while p < lv.blockmap.len() && lv.blockmap[p] != -1 {
            out.push(lv.blockmap[p] as u16 as usize);
            p += 1;
        }
        out
    }

    /// The first object of a cell.
    pub fn block_first_thing(&self, x: i32, y: i32) -> Option<MobjId> {
        match self.block_index(x, y) {
            Some(i) => self.level.blocklinks[i],
            None => None,
        }
    }

    // ---------------- traces ----------------

    fn add_intercept(&mut self, frac: Fixed, d: InterceptD) {
        self.intercepts.push(Intercept { frac, d });
        let n = self.intercepts.len();
        if n > 130 {
            self.intercepts_overrun(n, frac, matches!(d, InterceptD::Line(_)));
        }
    }

    /// Effects of more than 130 crossings (chapter 05 §14.2).
    fn intercepts_overrun(&mut self, n: usize, frac: Fixed, isline: bool) {
        let kind = isline as i32;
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
            148 => self.level.bmapwidth = kind,
            149 => {
                self.level.bmaporgx = frac;
                self.level.bmaporgy = kind;
            }
            150 => self.level.bmapheight = frac,
            _ => {}
        }
    }

    fn add_line_intercepts(&mut self, ld: usize, flags: i32) -> bool {
        let tr = self.trace;
        let (s1, s2);
        let l = &self.level.lines[ld];
        let v1 = self.level.vertexes[l.v1];
        let v2 = self.level.vertexes[l.v2];
        if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(v1.x, v1.y, &tr);
            s2 = point_on_divline_side(v2.x, v2.y, &tr);
        } else {
            s1 = self.point_on_line_side(tr.x, tr.y, ld);
            s2 = self.point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: v1.x, y: v1.y, dx: l.dx, dy: l.dy };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        if flags & PT_EARLYOUT != 0 && frac < FRACUNIT && l.backsector.is_none() {
            return false;
        }
        self.add_intercept(frac, InterceptD::Line(ld));
        true
    }

    fn add_thing_intercepts(&mut self, thing: MobjId) -> bool {
        let tr = self.trace;
        let m = &self.mobjs[thing];
        let tracepositive = (tr.dx ^ tr.dy) > 0;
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
        let s1 = point_on_divline_side(x1, y1, &tr);
        let s2 = point_on_divline_side(x2, y2, &tr);
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, InterceptD::Thing(thing));
        true
    }

    fn block_lines_intercepts(&mut self, x: i32, y: i32, flags: i32) -> bool {
        for ld in self.block_lines(x, y) {
            if ld >= self.level.lines.len() {
                continue;
            }
            if self.level.lines[ld].validcount == self.validcount {
                continue;
            }
            self.level.lines[ld].validcount = self.validcount;
            if !self.add_line_intercepts(ld, flags) {
                return false;
            }
        }
        true
    }

    fn block_things_intercepts(&mut self, x: i32, y: i32) -> bool {
        let mut mo = self.block_first_thing(x, y);
        while let Some(m) = mo {
            if !self.add_thing_intercepts(m) {
                return false;
            }
            mo = self.mobjs[m].bnext;
        }
        true
    }

    /// Makes a trace and hands its crossings to a rule (chapter 05 §7).
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, x2: Fixed, y2: Fixed, flags: i32, trav: Traverser) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.level.bmaporgx)) & ((MAPBLOCKUNITS - 1) << FRACBITS | 0xffff) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.level.bmaporgy)) & ((MAPBLOCKUNITS - 1) << FRACBITS | 0xffff) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(self.level.bmaporgx);
        let y1 = y1.wrapping_sub(self.level.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        let x2 = x2.wrapping_sub(self.level.bmaporgx);
        let y2 = y2.wrapping_sub(self.level.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial_x, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial_x = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial_x = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else {
            mapxstep = 0;
            partial_x = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial_x, ystep));
        let (mapystep, partial_y, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial_y = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial_y = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else {
            mapystep = 0;
            partial_y = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial_y, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_intercepts(mapx, mapy, flags) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_intercepts(mapx, mapy) {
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

    fn traverse_intercepts(&mut self, trav: Traverser, maxfrac: Fixed) -> bool {
        let count = self.intercepts.len();
        for _ in 0..count {
            let mut dist = i32::MAX;
            let mut best = 0;
            for (i, ic) in self.intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = i;
                }
            }
            if dist > maxfrac {
                return true;
            }
            let ic = self.intercepts[best];
            let cont = match trav {
                Traverser::Aim => self.ptr_aim_traverse(ic),
                Traverser::Shoot => self.ptr_shoot_traverse(ic),
                Traverser::Use => self.ptr_use_traverse(ic),
                Traverser::Slide => self.ptr_slide_traverse(ic),
            };
            if !cont {
                return false;
            }
            self.intercepts[best].frac = i32::MAX;
        }
        true
    }
}

pub fn point_on_node_side(x: Fixed, y: Fixed, n: &Node) -> usize {
    if n.dx == 0 {
        if x <= n.x {
            return (n.dy > 0) as usize;
        }
        return (n.dy < 0) as usize;
    }
    if n.dy == 0 {
        if y <= n.y {
            return (n.dx < 0) as usize;
        }
        return (n.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        if (n.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(n.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, n.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Side of a trace (chapter 05 §1.2).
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
    if (line.dy ^ line.dx ^ dx ^ dy) < 0 {
        if (line.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// Crossing fraction (chapter 05 §1.4). v2 is the trace, v1 the other line.
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}
