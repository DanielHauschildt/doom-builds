//! Map utilities: sides, openings, blockmap, traces (chapter 05 §1, §2, §7).
use super::fixed::*;
use super::level::*;
use super::*;

#[derive(Clone, Copy, Debug, Default)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub enum InterceptKind {
    Line(usize),
    Thing(MobjId),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub kind: InterceptKind,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;

/// §1.1
pub fn point_on_line_side(x: Fixed, y: Fixed, line: &Line) -> usize {
    if line.dx == 0 {
        if x <= line.v1.x {
            return (line.dy > 0) as usize;
        }
        return (line.dy < 0) as usize;
    }
    if line.dy == 0 {
        if y <= line.v1.y {
            return (line.dx < 0) as usize;
        }
        return (line.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(line.v1.x);
    let dy = y.wrapping_sub(line.v1.y);
    let left = fixed_mul(line.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, line.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (p1, p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            let mut a = (tmbox[BOXTOP] > ld.v1.y) as i32;
            let mut b = (tmbox[BOXBOTTOM] > ld.v1.y) as i32;
            if ld.dx < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Vertical => {
            let mut a = (tmbox[BOXRIGHT] < ld.v1.x) as i32;
            let mut b = (tmbox[BOXLEFT] < ld.v1.x) as i32;
            if ld.dy < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld) as i32;
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld) as i32;
        }
        SlopeType::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld) as i32;
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld) as i32;
        }
    }
    if p1 == p2 { p1 } else { -1 }
}

/// §1.2
pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &Divline) -> usize {
    if line.dx == 0 {
        if x <= line.x {
            return (line.dy > 0) as usize;
        }
        return (line.dy < 0) as usize;
    }
    if line.dy == 0 {
        if y <= line.y {
            return (line.dx < 0) as usize;
        }
        return (line.dx > 0) as usize;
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

pub fn make_divline(li: &Line) -> Divline {
    Divline { x: li.v1.x, y: li.v1.y, dx: li.dx, dy: li.dy }
}

/// §1.4: v2 is the trace, v1 the other line.
pub fn intercept_vector(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn line_opening(&mut self, li: usize) {
        let line = &self.level.lines[li];
        if line.sidenum[1] == -1 {
            self.g.openrange = 0;
            return;
        }
        let front = &self.level.sectors[line.frontsector];
        let back = &self.level.sectors[line.backsector.unwrap_or(line.frontsector)];
        self.g.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.g.openbottom = front.floorheight;
            self.g.lowfloor = back.floorheight;
        } else {
            self.g.openbottom = back.floorheight;
            self.g.lowfloor = front.floorheight;
        }
        self.g.openrange = self.g.opentop.wrapping_sub(self.g.openbottom);
    }

    fn block_index(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let lv = &self.level;
        let bx = x.wrapping_sub(lv.bmaporgx) >> MAPBLOCKSHIFT;
        let by = y.wrapping_sub(lv.bmaporgy) >> MAPBLOCKSHIFT;
        if bx >= 0 && bx < lv.bmapwidth && by >= 0 && by < lv.bmapheight {
            let i = (by * lv.bmapwidth + bx) as usize;
            if i < lv.blocklinks.len() {
                return Some(i);
            }
        }
        None
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let m = self.mobjs[id as usize].clone();
        if m.flags & mf::NOT_IN_SECTOR_LIST == 0 {
            if let Some(n) = m.snext {
                self.mobjs[n as usize].sprev = m.sprev;
            }
            if let Some(p) = m.sprev {
                self.mobjs[p as usize].snext = m.snext;
            } else {
                let sec = self.level.subsectors[m.subsector].sector;
                self.level.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & mf::NOT_IN_BLOCKMAP == 0 {
            if let Some(n) = m.bnext {
                self.mobjs[n as usize].bprev = m.bprev;
            }
            if let Some(p) = m.bprev {
                self.mobjs[p as usize].bnext = m.bnext;
            } else if let Some(i) = self.block_index(m.x, m.y) {
                self.level.blocklinks[i] = m.bnext;
            }
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.flags)
        };
        let ss = self.level.point_in_subsector(x, y);
        self.mobjs[id as usize].subsector = ss;
        if flags & mf::NOT_IN_SECTOR_LIST == 0 {
            let sec = self.level.subsectors[ss].sector;
            let head = self.level.sectors[sec].thinglist;
            self.mobjs[id as usize].sprev = None;
            self.mobjs[id as usize].snext = head;
            if let Some(h) = head {
                self.mobjs[h as usize].sprev = Some(id);
            }
            self.level.sectors[sec].thinglist = Some(id);
        }
        if flags & mf::NOT_IN_BLOCKMAP == 0 {
            if let Some(i) = self.block_index(x, y) {
                let head = self.level.blocklinks[i];
                self.mobjs[id as usize].bprev = None;
                self.mobjs[id as usize].bnext = head;
                if let Some(h) = head {
                    self.mobjs[h as usize].bprev = Some(id);
                }
                self.level.blocklinks[i] = Some(id);
            } else {
                self.mobjs[id as usize].bnext = None;
                self.mobjs[id as usize].bprev = None;
            }
        }
    }

    /// Lines of a cell. The callback returns false to stop.
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        let lv = &self.level;
        if x < 0 || y < 0 || x >= lv.bmapwidth || y >= lv.bmapheight {
            return true;
        }
        let offset_idx = (y * lv.bmapwidth + x) as usize + 4;
        if offset_idx >= lv.blockmaplump.len() {
            return true;
        }
        let mut list = lv.blockmaplump[offset_idx] as u16 as usize;
        loop {
            let Some(&ln) = self.level.blockmaplump.get(list) else { return true };
            if ln == -1 {
                break;
            }
            list += 1;
            let ln = ln as u16 as usize;
            if ln >= self.level.lines.len() {
                continue;
            }
            if self.level.lines[ln].validcount == self.g.validcount {
                continue;
            }
            self.level.lines[ln].validcount = self.g.validcount;
            if !f(self, ln) {
                return false;
            }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, MobjId) -> bool) -> bool {
        let lv = &self.level;
        if x < 0 || y < 0 || x >= lv.bmapwidth || y >= lv.bmapheight {
            return true;
        }
        let i = (y * lv.bmapwidth + x) as usize;
        if i >= lv.blocklinks.len() {
            return true;
        }
        let mut mo = lv.blocklinks[i];
        while let Some(id) = mo {
            if !f(self, id) {
                return false;
            }
            mo = self.mobjs[id as usize].bnext;
        }
        true
    }

    /// Chapter 05 §14.2: effects of crossings beyond 130.
    fn intercept_overflow(&mut self, n: usize, is_line: bool, frac: Fixed) {
        let kind = is_line as i32;
        let low = (frac & 0xffff) as i16;
        let high = ((frac as u32) >> 16) as i16;
        match n {
            131 => self.g.openbottom = kind,
            143 => self.g.bulletslope = kind,
            145 => {
                self.playerstarts[0].angle = low;
                self.playerstarts[0].ty = high;
                self.playerstarts[0].options = kind as i16;
                self.playerstarts[1].x = 0;
            }
            146 => {
                self.playerstarts[1].ty = low;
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

    fn add_intercept(&mut self, ints: &mut Vec<Intercept>, ic: Intercept) {
        ints.push(ic);
        let n = ints.len();
        if n > 130 {
            let is_line = matches!(ic.kind, InterceptKind::Line(_));
            self.intercept_overflow(n, is_line, ic.frac);
        }
    }

    /// Trace through the blockmap (§7). The callback returns false to stop.
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: &mut dyn FnMut(&mut Game, &Intercept) -> bool) -> bool {
        self.g.earlyout = flags & PT_EARLYOUT != 0;
        self.g.validcount += 1;
        let mut intercepts: Vec<Intercept> = Vec::new();
        let (orgx, orgy) = (self.level.bmaporgx, self.level.bmaporgy);
        if (x1.wrapping_sub(orgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(orgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.g.trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(orgx);
        y1 = y1.wrapping_sub(orgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(orgx);
        y2 = y2.wrapping_sub(orgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial_x, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial_x = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial_x = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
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
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial_y = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial_y = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial_y, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _count in 0..64 {
            if flags & PT_ADDLINES != 0 {
                let mut ok = true;
                let mut cb = |g: &mut Game, ld: usize| -> bool {
                    let trace = g.g.trace;
                    let line = &g.level.lines[ld];
                    let (s1, s2);
                    if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
                        s1 = point_on_divline_side(line.v1.x, line.v1.y, &trace);
                        s2 = point_on_divline_side(line.v2.x, line.v2.y, &trace);
                    } else {
                        s1 = point_on_line_side(trace.x, trace.y, line);
                        s2 = point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), line);
                    }
                    if s1 == s2 {
                        return true;
                    }
                    let dl = make_divline(line);
                    let frac = intercept_vector(&trace, &dl);
                    if frac < 0 {
                        return true;
                    }
                    if g.g.earlyout && frac < FRACUNIT && line.backsector.is_none() {
                        ok = false;
                        return false;
                    }
                    g.add_intercept(&mut intercepts, Intercept { frac, kind: InterceptKind::Line(ld) });
                    true
                };
                self.block_lines_iterator(mapx, mapy, &mut cb);
                if !ok {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                let mut cb = |g: &mut Game, th: MobjId| -> bool {
                    let trace = g.g.trace;
                    let m = &g.mobjs[th as usize];
                    let tracepositive = (trace.dx ^ trace.dy) > 0;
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
                    g.add_intercept(&mut intercepts, Intercept { frac, kind: InterceptKind::Thing(th) });
                    true
                };
                self.block_things_iterator(mapx, mapy, &mut cb);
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
        let maxfrac = FRACUNIT;
        let mut count = intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            let mut best = 0usize;
            for (i, ic) in intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = i;
                }
            }
            if dist > maxfrac {
                return true;
            }
            let ic = intercepts[best];
            if !trav(self, &ic) {
                return false;
            }
            intercepts[best].frac = MAXINT;
        }
        true
    }
}
