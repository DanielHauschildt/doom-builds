//! Side tests, openings, block iterators and traces (chapter 05 §1, §2, §7, §14.2).
use super::level::MAPBLOCKSHIFT;
use super::*;

pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

pub type LineFn = fn(&mut Game, usize) -> bool;
pub type ThingFn = fn(&mut Game, MobjId) -> bool;
pub type TravFn = fn(&mut Game, Intercept) -> bool;

impl Game {
    /// P_PointOnLineSide (§1.1)
    pub fn point_on_line_side(&self, x: Fixed, y: Fixed, l: usize) -> i32 {
        let line = &self.lines[l];
        let v1 = self.vertexes[line.v1];
        if line.dx == 0 {
            if x <= v1.x {
                return (line.dy > 0) as i32;
            }
            return (line.dy < 0) as i32;
        }
        if line.dy == 0 {
            if y <= v1.y {
                return (line.dx < 0) as i32;
            }
            return (line.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(v1.x);
        let dy = y.wrapping_sub(v1.y);
        let left = fixed_mul(line.dy >> FRACBITS, dx);
        let right = fixed_mul(dy, line.dx >> FRACBITS);
        if right < left {
            0
        } else {
            1
        }
    }

    /// P_BoxOnLineSide
    pub fn box_on_line_side(&self, tmbox: &[Fixed; 4], l: usize) -> i32 {
        let ld = &self.lines[l];
        let v1 = self.vertexes[ld.v1];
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
                p1 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], l);
                p2 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], l);
            }
            SlopeType::Negative => {
                p1 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], l);
                p2 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], l);
            }
        }
        if p1 == p2 {
            p1
        } else {
            -1
        }
    }

    /// P_LineOpening
    pub fn line_opening(&mut self, l: usize) {
        let line = &self.lines[l];
        if line.sidenum[1] == -1 {
            self.m.openrange = 0;
            return;
        }
        let front = &self.sectors[line.frontsector];
        let back = &self.sectors[line.backsector.unwrap()];
        let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
        let (openbottom, lowfloor) = if front.floorheight > back.floorheight {
            (front.floorheight, back.floorheight)
        } else {
            (back.floorheight, front.floorheight)
        };
        self.m.opentop = opentop;
        self.m.openbottom = openbottom;
        self.m.lowfloor = lowfloor;
        self.m.openrange = opentop.wrapping_sub(openbottom);
    }

    pub fn make_divline(&self, l: usize) -> DivLine {
        let line = &self.lines[l];
        let v1 = self.vertexes[line.v1];
        DivLine { x: v1.x, y: v1.y, dx: line.dx, dy: line.dy }
    }

    /// P_BlockLinesIterator
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let cell = (y as i64 * self.bmapwidth as i64 + x as i64) as usize;
        if 4 + cell >= self.blockmap.len() {
            return true;
        }
        let mut list = self.blockmap[4 + cell] as u16 as usize;
        loop {
            if list >= self.blockmap.len() {
                return true;
            }
            let v = self.blockmap[list];
            if v == -1 {
                break;
            }
            let ld = v as u16 as usize;
            list += 1;
            if ld >= self.lines.len() {
                continue;
            }
            if self.lines[ld].validcount == self.m.validcount {
                continue;
            }
            self.lines[ld].validcount = self.m.validcount;
            if !f(self, ld) {
                return false;
            }
        }
        true
    }

    /// P_BlockThingsIterator
    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let cell = (y as i64 * self.bmapwidth as i64 + x as i64) as usize;
        if cell >= self.blocklinks.len() {
            return true;
        }
        let mut mo = self.blocklinks[cell];
        while mo != NIL {
            if !f(self, mo) {
                return false;
            }
            mo = self.mobjs[mo as usize].bnext;
        }
        true
    }

    fn add_intercept(&mut self, ic: Intercept) {
        let k = self.m.intercepts.len() + 1;
        self.m.intercepts.push(ic);
        if k > 130 && !self.m.pure {
            self.intercepts_overrun(k, ic);
        }
    }

    fn intercepts_overrun(&mut self, k: usize, ic: Intercept) {
        let kind: i32 = if ic.isaline { 1 } else { 0 };
        let frac = ic.frac;
        let low = (frac & 0xffff) as i16;
        let high = ((frac >> 16) & 0xffff) as i16;
        match k {
            131 => self.m.openbottom = kind,
            143 => self.m.bulletslope = kind,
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
            148 => self.bmapwidth = kind,
            149 => {
                self.bmaporgx = frac;
                self.bmaporgy = kind;
            }
            150 => self.bmapheight = frac,
            _ => {}
        }
    }

    fn pit_add_line_intercepts(g: &mut Game, ld: usize) -> bool {
        let t = g.m.trace;
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            let v1 = g.line_v1(ld);
            let v2 = g.line_v2(ld);
            s1 = point_on_divline_side(v1.x, v1.y, &t);
            s2 = point_on_divline_side(v2.x, v2.y, &t);
        } else {
            s1 = g.point_on_line_side(t.x, t.y, ld);
            s2 = g.point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = g.make_divline(ld);
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        g.add_intercept(Intercept { frac, isaline: true, line: ld, thing: NIL });
        true
    }

    fn pit_add_thing_intercepts(g: &mut Game, th: MobjId) -> bool {
        let t = g.m.trace;
        let m = &g.mobjs[th as usize];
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
        g.add_intercept(Intercept { frac, isaline: false, line: 0, thing: th });
        true
    }

    fn traverse_intercepts(&mut self, func: TravFn, maxfrac: Fixed) -> bool {
        let mut count = self.m.intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            let mut inn = 0usize;
            for (i, ic) in self.m.intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    inn = i;
                }
            }
            if dist > maxfrac {
                return true;
            }
            let ic = self.m.intercepts[inn];
            if !func(self, ic) {
                return false;
            }
            self.m.intercepts[inn].frac = MAXINT;
        }
        true
    }

    /// P_PathTraverse
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: TravFn) -> bool {
        self.m.validcount = self.m.validcount.wrapping_add(1);
        self.m.intercepts.clear();
        if (x1.wrapping_sub(self.bmaporgx)) & (MAPBLOCKSIZE - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.bmaporgy)) & (MAPBLOCKSIZE - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.m.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.bmaporgx);
        y1 = y1.wrapping_sub(self.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.bmaporgx);
        y2 = y2.wrapping_sub(self.bmaporgy);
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
            if flags & PT_ADDLINES != 0 && !self.block_lines_iterator(mapx, mapy, Game::pit_add_line_intercepts) {
                return false;
            }
            if flags & PT_ADDTHINGS != 0 && !self.block_things_iterator(mapx, mapy, Game::pit_add_thing_intercepts) {
                return false;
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

/// P_PointOnDivlineSide (§1.2)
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
    if right < left {
        0
    } else {
        1
    }
}

/// P_InterceptVector (§1.4)
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}
