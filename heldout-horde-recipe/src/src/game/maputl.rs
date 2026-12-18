//! Map utilities: side tests, openings, blockmap links, iterators and traces (chapter 05 §1, §2, §7).
use super::fixed::*;
use super::info::mf;
use super::level::*;
use super::*;

#[derive(Clone, Copy, Debug, Default)]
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

pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

/// §1.1
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line, v: &[Vertex]) -> usize {
    let v1 = v[l.v1];
    if l.dx == 0 {
        if x <= v1.x {
            return (l.dy > 0) as usize;
        }
        return (l.dy < 0) as usize;
    }
    if l.dy == 0 {
        if y <= v1.y {
            return (l.dx < 0) as usize;
        }
        return (l.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fmul(l.dy >> FRACBITS, dx);
    let right = fmul(dy, l.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

/// §3.3 box side; -1 if crossing
pub fn box_on_line_side(b: &[Fixed; 4], l: &Line, v: &[Vertex]) -> i32 {
    let v1 = v[l.v1];
    let (mut p1, mut p2);
    match l.slopetype {
        Slope::Horizontal => {
            p1 = (b[BOXTOP] > v1.y) as i32;
            p2 = (b[BOXBOTTOM] > v1.y) as i32;
            if l.dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        Slope::Vertical => {
            p1 = (b[BOXRIGHT] < v1.x) as i32;
            p2 = (b[BOXLEFT] < v1.x) as i32;
            if l.dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        Slope::Positive => {
            p1 = point_on_line_side(b[BOXLEFT], b[BOXTOP], l, v) as i32;
            p2 = point_on_line_side(b[BOXRIGHT], b[BOXBOTTOM], l, v) as i32;
        }
        Slope::Negative => {
            p1 = point_on_line_side(b[BOXRIGHT], b[BOXTOP], l, v) as i32;
            p2 = point_on_line_side(b[BOXLEFT], b[BOXBOTTOM], l, v) as i32;
        }
    }
    if p1 == p2 {
        p1
    } else {
        -1
    }
}

/// §1.2
pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &DivLine) -> usize {
    if l.dx == 0 {
        if x <= l.x {
            return (l.dy > 0) as usize;
        }
        return (l.dy < 0) as usize;
    }
    if l.dy == 0 {
        if y <= l.y {
            return (l.dx < 0) as usize;
        }
        return (l.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if ((l.dy ^ l.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((l.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fmul(l.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, l.dx >> 8);
    if right < left {
        0
    } else {
        1
    }
}

pub fn make_divline(l: &Line, v: &[Vertex]) -> DivLine {
    DivLine { x: v[l.v1].x, y: v[l.v1].y, dx: l.dx, dy: l.dy }
}

/// §1.4: v2 is the trace, v1 the other line
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fmul(v1.dy >> 8, v2.dx).wrapping_sub(fmul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fmul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fmul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fdiv(num, den)
}

impl Game {
    /// §1.5: sets the last opening
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lvl.lines[li];
        if l.sidenum[1] == -1 {
            self.tm.openrange = 0;
            return;
        }
        let front = &self.lvl.sectors[l.frontsector];
        let back = match l.backsector {
            Some(b) => &self.lvl.sectors[b],
            None => {
                self.tm.openrange = 0;
                return;
            }
        };
        self.tm.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.tm.openbottom = front.floorheight;
            self.tm.lowfloor = back.floorheight;
        } else {
            self.tm.openbottom = back.floorheight;
            self.tm.lowfloor = front.floorheight;
        }
        self.tm.openrange = self.tm.opentop.wrapping_sub(self.tm.openbottom);
    }

    pub fn unset_thing_position(&mut self, t: usize) {
        let (flags, snext, sprev, bnext, bprev, ss, x, y) = {
            let m = &self.lvl.mobjs[t];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.subsector, m.x, m.y)
        };
        if flags & mf::NOSECTOR == 0 {
            if let Some(n) = snext {
                self.lvl.mobjs[n].sprev = sprev;
            }
            if let Some(p) = sprev {
                self.lvl.mobjs[p].snext = snext;
            } else {
                let sec = self.lvl.subsectors[ss].sector;
                self.lvl.sectors[sec].thinglist = snext;
            }
        }
        if flags & mf::NOBLOCKMAP == 0 {
            if let Some(n) = bnext {
                self.lvl.mobjs[n].bprev = bprev;
            }
            if let Some(p) = bprev {
                self.lvl.mobjs[p].bnext = bnext;
            } else {
                let bx = x.wrapping_sub(self.lvl.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.lvl.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.lvl.bmapwidth && by < self.lvl.bmapheight {
                    let idx = (by * self.lvl.bmapwidth + bx) as usize;
                    if idx < self.lvl.blocklinks.len() {
                        self.lvl.blocklinks[idx] = bnext;
                    }
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, t: usize) {
        let (x, y, flags) = {
            let m = &self.lvl.mobjs[t];
            (m.x, m.y, m.flags)
        };
        let ss = self.lvl.point_in_subsector(x, y);
        self.lvl.mobjs[t].subsector = ss;
        if flags & mf::NOSECTOR == 0 {
            let sec = self.lvl.subsectors[ss].sector;
            let head = self.lvl.sectors[sec].thinglist;
            self.lvl.mobjs[t].sprev = None;
            self.lvl.mobjs[t].snext = head;
            if let Some(h) = head {
                self.lvl.mobjs[h].sprev = Some(t);
            }
            self.lvl.sectors[sec].thinglist = Some(t);
        }
        if flags & mf::NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.lvl.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.lvl.bmaporgy) >> MAPBLOCKSHIFT;
            let idx = (by.wrapping_mul(self.lvl.bmapwidth).wrapping_add(bx)) as usize;
            if bx >= 0 && by >= 0 && bx < self.lvl.bmapwidth && by < self.lvl.bmapheight && idx < self.lvl.blocklinks.len() {
                let head = self.lvl.blocklinks[idx];
                self.lvl.mobjs[t].bprev = None;
                self.lvl.mobjs[t].bnext = head;
                if let Some(h) = head {
                    self.lvl.mobjs[h].bprev = Some(t);
                }
                self.lvl.blocklinks[idx] = Some(t);
            } else {
                self.lvl.mobjs[t].bnext = None;
                self.lvl.mobjs[t].bprev = None;
            }
        }
    }

    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lvl.bmapwidth || y >= self.lvl.bmapheight {
            return true;
        }
        let offidx = 4 + (y * self.lvl.bmapwidth + x) as usize;
        if offidx >= self.lvl.blockmap.len() {
            return true;
        }
        let mut p = self.lvl.blockmap[offidx] as u16 as usize;
        loop {
            if p >= self.lvl.blockmap.len() {
                return true;
            }
            let v = self.lvl.blockmap[p];
            if v == -1 {
                break;
            }
            let li = v as u16 as usize;
            p += 1;
            if li >= self.lvl.lines.len() {
                continue;
            }
            if self.lvl.lines[li].validcount == self.validcount {
                continue;
            }
            self.lvl.lines[li].validcount = self.validcount;
            if !f(self, li) {
                return false;
            }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lvl.bmapwidth || y >= self.lvl.bmapheight {
            return true;
        }
        let idx = (y * self.lvl.bmapwidth + x) as usize;
        if idx >= self.lvl.blocklinks.len() {
            return true;
        }
        let mut m = self.lvl.blocklinks[idx];
        while let Some(t) = m {
            if !f(self, t) {
                return false;
            }
            m = self.lvl.mobjs[t].bnext;
        }
        true
    }

    fn add_intercept(&mut self, frac: Fixed, kind: InterceptKind) {
        self.tm.intercepts.push(Intercept { frac, kind });
        let n = self.tm.intercepts.len();
        if n > 130 {
            // chapter 05 §14.2 overflow effects
            let k = match kind {
                InterceptKind::Line(_) => 1,
                InterceptKind::Thing(_) => 0,
            };
            let lo = (frac as u32 & 0xffff) as u16 as i16;
            let hi = ((frac as u32) >> 16) as u16 as i16;
            match n {
                131 => self.tm.openbottom = k,
                143 => self.tm.bulletslope = k,
                145 => {
                    self.levelstarts[0].angle = lo;
                    self.levelstarts[0].type_ = hi;
                    self.levelstarts[0].options = k as i16;
                    self.levelstarts[1].x = 0;
                }
                146 => {
                    self.levelstarts[1].type_ = lo;
                    self.levelstarts[1].options = hi;
                    self.levelstarts[2].x = k as i16;
                    self.levelstarts[2].y = 0;
                }
                147 => {
                    self.levelstarts[2].options = lo;
                    self.levelstarts[3].x = hi;
                    self.levelstarts[3].y = k as i16;
                    self.levelstarts[3].angle = 0;
                }
                148 => self.lvl.bmapwidth = k,
                149 => {
                    self.lvl.bmaporgx = frac;
                    self.lvl.bmaporgy = k;
                }
                150 => self.lvl.bmapheight = frac,
                _ => {}
            }
        }
    }

    fn pit_add_line_intercepts(&mut self, li: usize) -> bool {
        let tr = self.tm.trace;
        let (s1, s2);
        {
            let l = &self.lvl.lines[li];
            let v = &self.lvl.vertexes;
            if tr.dx > 16 * FRACUNIT || tr.dy > 16 * FRACUNIT || tr.dx < -16 * FRACUNIT || tr.dy < -16 * FRACUNIT {
                s1 = point_on_divline_side(v[l.v1].x, v[l.v1].y, &tr);
                s2 = point_on_divline_side(v[l.v2].x, v[l.v2].y, &tr);
            } else {
                s1 = point_on_line_side(tr.x, tr.y, l, v);
                s2 = point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), l, v);
            }
        }
        if s1 == s2 {
            return true;
        }
        let dl = make_divline(&self.lvl.lines[li], &self.lvl.vertexes);
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, InterceptKind::Line(li));
        true
    }

    fn pit_add_thing_intercepts(&mut self, t: usize) -> bool {
        let tr = self.tm.trace;
        let m = &self.lvl.mobjs[t];
        let tracepositive = (tr.dx ^ tr.dy) > 0;
        let r = m.radius;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = m.x.wrapping_sub(r);
            y1 = m.y.wrapping_add(r);
            x2 = m.x.wrapping_add(r);
            y2 = m.y.wrapping_sub(r);
        } else {
            x1 = m.x.wrapping_sub(r);
            y1 = m.y.wrapping_sub(r);
            x2 = m.x.wrapping_add(r);
            y2 = m.y.wrapping_add(r);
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
        self.add_intercept(frac, InterceptKind::Thing(t));
        true
    }

    /// §7: returns false if the traverse function stopped it.
    pub fn path_traverse(
        &mut self,
        mut x1: Fixed,
        mut y1: Fixed,
        mut x2: Fixed,
        mut y2: Fixed,
        flags: i32,
        trav: &mut dyn FnMut(&mut Game, &Intercept) -> bool,
    ) -> bool {
        self.validcount += 1;
        self.tm.intercepts.clear();
        if (x1.wrapping_sub(self.lvl.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.lvl.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.tm.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.lvl.bmaporgx);
        y1 = y1.wrapping_sub(self.lvl.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.lvl.bmaporgx);
        y2 = y2.wrapping_sub(self.lvl.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial_x, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial_x = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial_x = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial_x = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fmul(partial_x, ystep));
        let (mapystep, partial_y, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial_y = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial_y = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial_y = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fmul(partial_y, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_iterator(mapx, mapy, &mut |g, l| g.pit_add_line_intercepts(l)) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, &mut |g, t| g.pit_add_thing_intercepts(t)) {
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
        let mut count = self.tm.intercepts.len();
        let maxfrac = FRACUNIT;
        while count > 0 {
            count -= 1;
            let mut dist = i32::MAX;
            let mut best = None;
            for (i, ic) in self.tm.intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = Some(i);
                }
            }
            if dist > maxfrac {
                return true;
            }
            let Some(bi) = best else { return true };
            let ic = self.tm.intercepts[bi];
            if !trav(self, &ic) {
                return false;
            }
            self.tm.intercepts[bi].frac = i32::MAX;
        }
        true
    }
}
