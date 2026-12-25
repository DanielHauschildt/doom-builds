//! Chapter 05 §1, §2, §7: sides, openings, linking, cells, traces.
use super::level::*;
use super::*;

pub const MAPBLOCKSHIFT: i32 = 16 + 7;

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
    Thing(MobjId),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub kind: InterceptKind,
}

/// §1.1 side of a point against a map line: 0 front, 1 back.
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        if x <= l.x1 {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.y1 {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.x1);
    let dy = y.wrapping_sub(l.y1);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// §1.2 side of a point against a trace.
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

pub fn make_divline(l: &Line) -> DivLine {
    DivLine { x: l.x1, y: l.y1, dx: l.dx, dy: l.dy }
}

/// §1.4 crossing fraction
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

/// Which side of the line a box is on: 0, 1 or -1 for crossing.
pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (p1, p2);
    match ld.slopetype {
        Slope::Horizontal => {
            p1 = (tmbox[BOXTOP] > ld.y1) as i32;
            p2 = (tmbox[BOXBOTTOM] > ld.y1) as i32;
            if ld.dx < 0 {
                return if p1 == p2 { p1 ^ 1 } else { -1 };
            }
        }
        Slope::Vertical => {
            p1 = (tmbox[BOXRIGHT] < ld.x1) as i32;
            p2 = (tmbox[BOXLEFT] < ld.x1) as i32;
            if ld.dy < 0 {
                return if p1 == p2 { p1 ^ 1 } else { -1 };
            }
        }
        Slope::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        Slope::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p1 == p2 { p1 } else { -1 }
}

impl Game {
    /// §1.5 opening of a line with a back side; one-sided lines leave the last opening.
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.level.lines[li];
        if l.sidenum[1] == -1 {
            self.g.openrange = 0;
            return;
        }
        let front = &self.level.sectors[l.frontsector];
        let back = &self.level.sectors[l.backsector.unwrap_or(l.frontsector)];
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
            } else {
                let bx = (m.x.wrapping_sub(self.level.bmaporgx)) >> MAPBLOCKSHIFT;
                let by = (m.y.wrapping_sub(self.level.bmaporgy)) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.level.bmapwidth && by < self.level.bmapheight {
                    self.level.blocklinks[(by * self.level.bmapwidth + bx) as usize] = m.bnext;
                }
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
            {
                let m = &mut self.mobjs[id as usize];
                m.sprev = None;
                m.snext = head;
            }
            if let Some(h) = head {
                self.mobjs[h as usize].sprev = Some(id);
            }
            self.level.sectors[sec].thinglist = Some(id);
        }
        if flags & mf::NOT_IN_BLOCKMAP == 0 {
            let bx = (x.wrapping_sub(self.level.bmaporgx)) >> MAPBLOCKSHIFT;
            let by = (y.wrapping_sub(self.level.bmaporgy)) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < self.level.bmapwidth && by < self.level.bmapheight {
                let idx = (by * self.level.bmapwidth + bx) as usize;
                let head = self.level.blocklinks[idx];
                {
                    let m = &mut self.mobjs[id as usize];
                    m.bprev = None;
                    m.bnext = head;
                }
                if let Some(h) = head {
                    self.mobjs[h as usize].bprev = Some(id);
                }
                self.level.blocklinks[idx] = Some(id);
            } else {
                let m = &mut self.mobjs[id as usize];
                m.bnext = None;
                m.bprev = None;
            }
        }
    }

    /// Lines of a cell, each once per validcount. Returns false if func stopped.
    pub fn block_lines_iterator(&mut self, bx: i32, by: i32, func: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        if bx < 0 || by < 0 || bx >= self.level.bmapwidth || by >= self.level.bmapheight {
            return true;
        }
        let list: Vec<i16> = self.level.block_lines(bx, by).to_vec();
        for l in list {
            let li = l as u16 as usize;
            if li >= self.level.lines.len() {
                continue;
            }
            if self.level.lines[li].validcount == self.g.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.g.validcount;
            if !func(self, li) {
                return false;
            }
        }
        true
    }

    pub fn block_things_iterator(&mut self, bx: i32, by: i32, func: &mut dyn FnMut(&mut Game, MobjId) -> bool) -> bool {
        if bx < 0 || by < 0 || bx >= self.level.bmapwidth || by >= self.level.bmapheight {
            return true;
        }
        let mut cur = self.level.blocklinks[(by * self.level.bmapwidth + bx) as usize];
        while let Some(id) = cur {
            if !func(self, id) {
                return false;
            }
            cur = self.mobjs[id as usize].bnext;
        }
        true
    }

    /// §7 trace through the grid; calls trav for each crossing nearest first.
    pub fn path_traverse(
        &mut self,
        x1: Fixed,
        y1: Fixed,
        x2: Fixed,
        y2: Fixed,
        addlines: bool,
        addthings: bool,
        trav: &mut dyn FnMut(&mut Game, &Intercept, &DivLine) -> bool,
    ) -> bool {
        self.g.validcount += 1;
        let mut intercepts: Vec<Intercept> = Vec::new();
        let mut x1 = x1;
        let mut y1 = y1;
        let org_x = self.level.bmaporgx;
        let org_y = self.level.bmaporgy;
        if (x1.wrapping_sub(org_x)) & (127 << 16) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(org_y)) & (127 << 16) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        let trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1r = x1.wrapping_sub(org_x);
        let y1r = y1.wrapping_sub(org_y);
        let xt1 = x1r >> MAPBLOCKSHIFT;
        let yt1 = y1r >> MAPBLOCKSHIFT;
        let x2r = x2.wrapping_sub(org_x);
        let y2r = y2.wrapping_sub(org_y);
        let xt2 = x2r >> MAPBLOCKSHIFT;
        let yt2 = y2r >> MAPBLOCKSHIFT;
        let (mapxstep, partial_x, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial_x = FRACUNIT - ((x1r >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2r.wrapping_sub(y1r), (x2r.wrapping_sub(x1r)).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial_x = (x1r >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2r.wrapping_sub(y1r), (x2r.wrapping_sub(x1r)).wrapping_abs());
        } else {
            mapxstep = 0;
            partial_x = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1r >> 7).wrapping_add(fixed_mul(partial_x, ystep));
        let (mapystep, partial_y, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial_y = FRACUNIT - ((y1r >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2r.wrapping_sub(x1r), (y2r.wrapping_sub(y1r)).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial_y = (y1r >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2r.wrapping_sub(x1r), (y2r.wrapping_sub(y1r)).wrapping_abs());
        } else {
            mapystep = 0;
            partial_y = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1r >> 7).wrapping_add(fixed_mul(partial_y, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        let earlyout = false;
        for _count in 0..64 {
            if addlines {
                let mut add = |g: &mut Game, li: usize| -> bool {
                    let l = &g.level.lines[li];
                    let (s1, s2);
                    if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
                        s1 = point_on_divline_side(l.x1, l.y1, &trace);
                        s2 = point_on_divline_side(l.x2, l.y2, &trace);
                    } else {
                        s1 = point_on_line_side(trace.x, trace.y, l);
                        s2 = point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), l);
                    }
                    if s1 == s2 {
                        return true;
                    }
                    let dl = make_divline(l);
                    let frac = intercept_vector(&trace, &dl);
                    if frac < 0 {
                        return true;
                    }
                    let _ = earlyout;
                    intercepts.push(Intercept { frac, kind: InterceptKind::Line(li) });
                    g.intercept_overflow(intercepts.len(), frac, 1);
                    true
                };
                if !self.block_lines_iterator(mapx, mapy, &mut add) {
                    return false;
                }
            }
            if addthings {
                let mut add = |g: &mut Game, id: MobjId| -> bool {
                    let m = &g.mobjs[id as usize];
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
                    let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
                    let frac = intercept_vector(&trace, &dl);
                    if frac < 0 {
                        return true;
                    }
                    intercepts.push(Intercept { frac, kind: InterceptKind::Thing(id) });
                    g.intercept_overflow(intercepts.len(), frac, 0);
                    true
                };
                if !self.block_things_iterator(mapx, mapy, &mut add) {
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
        // traverse
        let mut fracs: Vec<Fixed> = intercepts.iter().map(|i| i.frac).collect();
        let mut count = intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = i32::MAX;
            let mut best = None;
            for (i, &f) in fracs.iter().enumerate() {
                if f < dist {
                    dist = f;
                    best = Some(i);
                }
            }
            if dist > FRACUNIT {
                return true;
            }
            let bi = match best {
                Some(b) => b,
                None => return true,
            };
            let ic = Intercept { frac: intercepts[bi].frac, kind: intercepts[bi].kind };
            if !trav(self, &ic, &trace) {
                return false;
            }
            fracs[bi] = i32::MAX;
        }
        true
    }

    /// §14.2: crossings beyond 130 overwrite other values (only the parts that are defined).
    fn intercept_overflow(&mut self, n: usize, frac: Fixed, kind: i32) {
        match n {
            131 => self.g.openbottom = kind,
            // 148 to 150 would change the grid; not emulated (see REPORT.md)
            _ => {
                let _ = frac;
            }
        }
    }
}
