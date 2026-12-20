//! Sides, openings, cells and traces (chapter 05 §1, §2, §7, §14.2).
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::tables::*;
use super::Game;

#[derive(Clone, Copy, Debug, Default)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub enum InterceptTarget {
    Line(usize),
    Thing(MobjId),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub d: InterceptTarget,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

/// Side of a line (§1.1): 0 front, 1 back.
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line, v1: Vertex) -> i32 {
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

/// Side of a trace (§1.2).
pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &Divline) -> i32 {
    if l.dx == 0 {
        if x <= l.x {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.y {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if ((l.dy ^ l.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((l.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// Crossing fraction (§1.4) of `v1` along the trace `v2`.
pub fn intercept_vector(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn line_v1(&self, l: usize) -> Vertex {
        self.lvl.vertexes[self.lvl.lines[l].v1]
    }

    pub fn point_on_line_side(&self, x: Fixed, y: Fixed, l: usize) -> i32 {
        let line = &self.lvl.lines[l];
        point_on_line_side(x, y, line, self.lvl.vertexes[line.v1])
    }

    pub fn make_divline(&self, l: usize) -> Divline {
        let line = &self.lvl.lines[l];
        let v = self.lvl.vertexes[line.v1];
        Divline { x: v.x, y: v.y, dx: line.dx, dy: line.dy }
    }

    /// Which side of the line the box is on; -1 if it crosses.
    pub fn box_on_line_side(&self, tmbox: &[Fixed; 4], l: usize) -> i32 {
        let ld = &self.lvl.lines[l];
        let v1 = self.lvl.vertexes[ld.v1];
        let (mut p1, mut p2);
        match ld.slopetype {
            SlopeType::Horizontal => {
                p1 = (tmbox[BOXTOP] > v1.y) as i32;
                p2 = (tmbox[BOXBOTTOM] > v1.y) as i32;
                if ld.dx < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            SlopeType::Vertical => {
                p1 = (tmbox[BOXRIGHT] < v1.x) as i32;
                p2 = (tmbox[BOXLEFT] < v1.x) as i32;
                if ld.dy < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            SlopeType::Positive => {
                p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld, v1);
                p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld, v1);
            }
            SlopeType::Negative => {
                p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld, v1);
                p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld, v1);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    /// Opening of a line (§1.5). Sets the last opening.
    pub fn line_opening(&mut self, l: usize) {
        let ld = &self.lvl.lines[l];
        if ld.sidenum[1] == -1 {
            self.ms.openrange = 0;
            return;
        }
        let front = &self.lvl.sectors[ld.frontsector];
        let back = &self.lvl.sectors[ld.backsector.unwrap()];
        self.ms.opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
        if front.floorheight > back.floorheight {
            self.ms.openbottom = front.floorheight;
            self.ms.lowfloor = back.floorheight;
        } else {
            self.ms.openbottom = back.floorheight;
            self.ms.lowfloor = front.floorheight;
        }
        self.ms.openrange = self.ms.opentop.wrapping_sub(self.ms.openbottom);
    }

    // ---- links ----

    pub fn block_index(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let bx = (x.wrapping_sub(self.lvl.bmaporgx)) >> MAPBLOCKSHIFT;
        let by = (y.wrapping_sub(self.lvl.bmaporgy)) >> MAPBLOCKSHIFT;
        if bx >= 0 && bx < self.lvl.bmapwidth && by >= 0 && by < self.lvl.bmapheight {
            let i = (by * self.lvl.bmapwidth + bx) as usize;
            if i < self.lvl.blocklinks.len() {
                return Some(i);
            }
        }
        None
    }

    /// Takes an object out of its sector and cell lists.
    pub fn unset_thing_position(&mut self, id: MobjId) {
        let (flags, snext, sprev, bnext, bprev, x, y, ss) = {
            let m = &self.mobjs[id];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.x, m.y, m.subsector)
        };
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            if let Some(n) = snext {
                self.mobjs[n].sprev = sprev;
            }
            if let Some(p) = sprev {
                self.mobjs[p].snext = snext;
            } else {
                let sec = self.lvl.subsectors[ss].sector;
                self.lvl.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            if let Some(n) = bnext {
                self.mobjs[n].bprev = bprev;
            }
            if let Some(p) = bprev {
                self.mobjs[p].bnext = bnext;
            } else if let Some(i) = self.block_index(x, y) {
                self.lvl.blocklinks[i] = bnext;
            }
        }
    }

    /// Links an object at its position (§2).
    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id];
            (m.x, m.y, m.flags)
        };
        let ss = self.lvl.point_in_subsector(x, y);
        self.mobjs[id].subsector = ss;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let sec = self.lvl.subsectors[ss].sector;
            let head = self.lvl.sectors[sec].thinglist;
            self.mobjs[id].sprev = None;
            self.mobjs[id].snext = head;
            if let Some(h) = head {
                self.mobjs[h].sprev = Some(id);
            }
            self.lvl.sectors[sec].thinglist = Some(id);
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            match self.block_index(x, y) {
                Some(i) => {
                    let head = self.lvl.blocklinks[i];
                    self.mobjs[id].bprev = None;
                    self.mobjs[id].bnext = head;
                    if let Some(h) = head {
                        self.mobjs[h].bprev = Some(id);
                    }
                    self.lvl.blocklinks[i] = Some(id);
                }
                None => {
                    self.mobjs[id].bnext = None;
                    self.mobjs[id].bprev = None;
                }
            }
        }
    }

    /// Visits the lines of a cell. Returns false if the function stopped.
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lvl.bmapwidth || y >= self.lvl.bmapheight {
            return true;
        }
        let cell = (y * self.lvl.bmapwidth + x) as usize;
        let idx = 4 + cell;
        if idx >= self.lvl.blockmap.len() {
            return true;
        }
        let mut list = self.lvl.blockmap[idx] as u16 as usize;
        loop {
            if list >= self.lvl.blockmap.len() {
                return true;
            }
            let ln = self.lvl.blockmap[list];
            if ln == -1 {
                break;
            }
            let ln = ln as u16 as usize;
            list += 1;
            if ln >= self.lvl.lines.len() {
                continue;
            }
            if self.lvl.lines[ln].validcount == self.validcount {
                continue;
            }
            self.lvl.lines[ln].validcount = self.validcount;
            if !f(self, ln) {
                return false;
            }
        }
        true
    }

    /// Visits the objects of a cell.
    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, MobjId) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lvl.bmapwidth || y >= self.lvl.bmapheight {
            return true;
        }
        let cell = (y * self.lvl.bmapwidth + x) as usize;
        if cell >= self.lvl.blocklinks.len() {
            return true;
        }
        let mut m = self.lvl.blocklinks[cell];
        while let Some(id) = m {
            if !f(self, id) {
                return false;
            }
            m = self.mobjs[id].bnext;
        }
        true
    }

    // ---- traces ----

    fn intercept_overflow(&mut self, count: usize, kind: i32, frac: Fixed) {
        // §14.2: from the 131st crossing on
        match count {
            131 => self.ms.openbottom = kind,
            143 => self.ms.bulletslope = kind,
            145 => {
                let low = frac as i16;
                let high = (frac >> 16) as i16;
                self.playerstarts[0].angle = low;
                self.playerstarts[0].ty = high;
                self.playerstarts[0].options = kind as i16;
                self.playerstarts[1].x = 0;
            }
            146 => {
                let low = frac as i16;
                let high = (frac >> 16) as i16;
                self.playerstarts[1].ty = low;
                self.playerstarts[1].options = high;
                self.playerstarts[2].x = kind as i16;
                self.playerstarts[2].y = 0;
            }
            147 => {
                let low = frac as i16;
                let high = (frac >> 16) as i16;
                self.playerstarts[2].options = low;
                self.playerstarts[3].x = high;
                self.playerstarts[3].y = kind as i16;
                self.playerstarts[3].angle = 0;
            }
            148 => self.lvl.bmapwidth = kind,
            149 => {
                self.lvl.bmaporgx = frac;
                self.lvl.bmaporgy = kind;
            }
            150 => self.lvl.bmapheight = frac,
            _ => {}
        }
    }

    /// Walks a trace through the grid and hands the crossings to `trav`
    /// nearest first (§7). Returns false if `trav` stopped it.
    pub fn path_traverse(
        &mut self,
        x1: Fixed,
        y1: Fixed,
        x2: Fixed,
        y2: Fixed,
        flags: i32,
        trav: &mut dyn FnMut(&mut Game, &Intercept, &Divline) -> bool,
    ) -> bool {
        let mut x1 = x1;
        let mut y1 = y1;
        let earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        let mut intercepts: Vec<Intercept> = Vec::new();
        if (x1.wrapping_sub(self.lvl.bmaporgx)) & ((MAPBLOCKUNITS << FRACBITS) - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.lvl.bmaporgy)) & ((MAPBLOCKUNITS << FRACBITS) - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        let trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(self.lvl.bmaporgx);
        let y1 = y1.wrapping_sub(self.lvl.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        let x2 = x2.wrapping_sub(self.lvl.bmaporgx);
        let y2 = y2.wrapping_sub(self.lvl.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, partial, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        let mut stopped = false;
        for _count in 0..64 {
            if flags & PT_ADDLINES != 0 {
                let ok = self.block_lines_iterator(mapx, mapy, &mut |g: &mut Game, ld: usize| {
                    let line = &g.lvl.lines[ld];
                    let (s1, s2);
                    if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
                        let a = g.lvl.vertexes[line.v1];
                        let b = g.lvl.vertexes[line.v2];
                        s1 = point_on_divline_side(a.x, a.y, &trace);
                        s2 = point_on_divline_side(b.x, b.y, &trace);
                    } else {
                        s1 = g.point_on_line_side(trace.x, trace.y, ld);
                        s2 = g.point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), ld);
                    }
                    if s1 == s2 {
                        return true;
                    }
                    let dl = g.make_divline(ld);
                    let frac = intercept_vector(&trace, &dl);
                    if frac < 0 {
                        return true;
                    }
                    if earlyout && frac < FRACUNIT && g.lvl.lines[ld].backsector.is_none() {
                        return false;
                    }
                    intercepts.push(Intercept { frac, d: InterceptTarget::Line(ld) });
                    let n = intercepts.len();
                    if n > 130 {
                        g.intercept_overflow(n, 1, frac);
                    }
                    true
                });
                if !ok {
                    stopped = true;
                    break;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                let ok = self.block_things_iterator(mapx, mapy, &mut |g: &mut Game, th: MobjId| {
                    let t = &g.mobjs[th];
                    let tracepositive = (trace.dx ^ trace.dy) > 0;
                    let (x1, y1, x2, y2);
                    if tracepositive {
                        x1 = t.x.wrapping_sub(t.radius);
                        y1 = t.y.wrapping_add(t.radius);
                        x2 = t.x.wrapping_add(t.radius);
                        y2 = t.y.wrapping_sub(t.radius);
                    } else {
                        x1 = t.x.wrapping_sub(t.radius);
                        y1 = t.y.wrapping_sub(t.radius);
                        x2 = t.x.wrapping_add(t.radius);
                        y2 = t.y.wrapping_add(t.radius);
                    }
                    let s1 = point_on_divline_side(x1, y1, &trace);
                    let s2 = point_on_divline_side(x2, y2, &trace);
                    if s1 == s2 {
                        return true;
                    }
                    let dl = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
                    let frac = intercept_vector(&trace, &dl);
                    if frac < 0 {
                        return true;
                    }
                    intercepts.push(Intercept { frac, d: InterceptTarget::Thing(th) });
                    let n = intercepts.len();
                    if n > 130 {
                        g.intercept_overflow(n, 0, frac);
                    }
                    true
                });
                if !ok {
                    stopped = true;
                    break;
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
        if stopped {
            return false;
        }
        // traverse intercepts
        let maxfrac = FRACUNIT;
        let mut count = intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            let mut best = None;
            for (i, ic) in intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = Some(i);
                }
            }
            if dist > maxfrac {
                return true;
            }
            let i = match best {
                Some(i) => i,
                None => return true,
            };
            let ic = intercepts[i];
            if !trav(self, &ic, &trace) {
                return false;
            }
            intercepts[i].frac = MAXINT;
        }
        true
    }
}

/// Used by sight and others: angle of a fine index.
pub fn fine_index(a: Angle) -> usize {
    (a >> ANGLETOFINESHIFT) as usize
}

#[allow(dead_code)]
fn _unused() -> usize {
    FINESINE.len()
}

pub fn _player_count() -> usize {
    MAXPLAYERS
}
