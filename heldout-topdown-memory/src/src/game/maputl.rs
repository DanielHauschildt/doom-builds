//! Geometry helpers, blockmap iteration and path traversal (p_maputl).

use super::*;

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

/// P_PointOnLineSide
pub fn point_on_line_side(x: Fixed, y: Fixed, lv: &Level, l: usize) -> i32 {
    let line = &lv.lines[l];
    let v1 = lv.vertexes[line.v1];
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

/// P_BoxOnLineSide: 0 or 1 if the box is on one side, -1 if it crosses.
pub fn box_on_line_side(tmbox: &[Fixed; 4], lv: &Level, l: usize) -> i32 {
    let ld = &lv.lines[l];
    let v1 = lv.vertexes[ld.v1];
    let (p1, p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            let mut a = (tmbox[BOXTOP] > v1.y) as i32;
            let mut b = (tmbox[BOXBOTTOM] > v1.y) as i32;
            if ld.dx < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Vertical => {
            let mut a = (tmbox[BOXRIGHT] < v1.x) as i32;
            let mut b = (tmbox[BOXLEFT] < v1.x) as i32;
            if ld.dy < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], lv, l);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], lv, l);
        }
        SlopeType::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], lv, l);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], lv, l);
        }
    }
    if p1 == p2 {
        p1
    } else {
        -1
    }
}

/// P_PointOnDivlineSide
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
    if (line.dy ^ line.dx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
        if (line.dy ^ dx) as u32 & 0x8000_0000 != 0 {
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

pub fn make_divline(lv: &Level, l: usize) -> DivLine {
    let li = &lv.lines[l];
    let v1 = lv.vertexes[li.v1];
    DivLine { x: v1.x, y: v1.y, dx: li.dx, dy: li.dy }
}

/// P_InterceptVector
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    /// P_LineOpening
    pub fn line_opening(&mut self, l: usize) {
        let line = &self.level.lines[l];
        if line.sidenum[1] == -1 {
            self.opening.range = 0;
            return;
        }
        let front = &self.level.sectors[line.frontsector.unwrap()];
        let back = &self.level.sectors[line.backsector.unwrap()];
        self.opening.top = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.opening.bottom = front.floorheight;
            self.opening.lowfloor = back.floorheight;
        } else {
            self.opening.bottom = back.floorheight;
            self.opening.lowfloor = front.floorheight;
        }
        self.opening.range = self.opening.top - self.opening.bottom;
    }

    /// P_UnsetThingPosition
    pub fn unset_thing_position(&mut self, id: MobjId) {
        let flags = self.mo(id).flags;
        if flags & MF_NOBLOCKMAP == 0 && self.mo(id).in_blocks {
            let (next, prev) = (self.mo(id).bnext, self.mo(id).bprev);
            if let Some(n) = next {
                self.mo_mut(n).bprev = prev;
            }
            if let Some(p) = prev {
                self.mo_mut(p).bnext = next;
            } else {
                let m = self.mo(id);
                let bx = (m.x.wrapping_sub(self.level.bmaporgx)) >> MAPBLOCKSHIFT;
                let by = (m.y.wrapping_sub(self.level.bmaporgy)) >> MAPBLOCKSHIFT;
                if bx >= 0 && bx < self.level.bmapwidth && by >= 0 && by < self.level.bmapheight {
                    self.blocklinks[(by * self.level.bmapwidth + bx) as usize] = next;
                }
            }
            let m = self.mo_mut(id);
            m.in_blocks = false;
            m.bnext = None;
            m.bprev = None;
        }
    }

    /// P_SetThingPosition
    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = self.mo(id);
            (m.x, m.y, m.flags)
        };
        let ss = self.level.point_in_subsector(x, y);
        self.mo_mut(id).subsector = ss;
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = (x.wrapping_sub(self.level.bmaporgx)) >> MAPBLOCKSHIFT;
            let by = (y.wrapping_sub(self.level.bmaporgy)) >> MAPBLOCKSHIFT;
            if bx >= 0 && bx < self.level.bmapwidth && by >= 0 && by < self.level.bmapheight {
                let idx = (by * self.level.bmapwidth + bx) as usize;
                let head = self.blocklinks[idx];
                {
                    let m = self.mo_mut(id);
                    m.bprev = None;
                    m.bnext = head;
                    m.in_blocks = true;
                }
                if let Some(h) = head {
                    self.mo_mut(h).bprev = Some(id);
                }
                self.blocklinks[idx] = Some(id);
            } else {
                let m = self.mo_mut(id);
                m.bnext = None;
                m.bprev = None;
                m.in_blocks = false;
            }
        }
    }

    pub fn sector_of(&self, id: MobjId) -> usize {
        self.level.subsectors[self.mo(id).subsector].sector
    }

    /// The lines of a block of the blockmap (with validcount check done by the caller).
    pub fn block_lines(&self, x: i32, y: i32) -> Vec<usize> {
        let mut out = Vec::new();
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return out;
        }
        let bm = &self.level.blockmap;
        let off = y * self.level.bmapwidth + x;
        let mut p = bm[4 + off as usize] as u16 as usize;
        // the first entry of each list is 0 (and is a line 0 for vanilla iteration)
        while p < bm.len() && bm[p] != -1 {
            out.push(bm[p] as u16 as usize);
            p += 1;
        }
        out
    }

    /// P_BlockLinesIterator. The function returns false to stop.
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let lines = self.block_lines(x, y);
        for l in lines {
            if l >= self.level.lines.len() {
                continue;
            }
            if self.level.lines[l].validcount == self.validcount {
                continue;
            }
            self.level.lines[l].validcount = self.validcount;
            if !f(self, l) {
                return false;
            }
        }
        true
    }

    /// P_BlockThingsIterator
    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, MobjId) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let mut cur = self.blocklinks[(y * self.level.bmapwidth + x) as usize];
        while let Some(id) = cur {
            let next = self.mo(id).bnext;
            if !f(self, id) {
                return false;
            }
            cur = next;
        }
        true
    }

    /// PIT_AddLineIntercepts
    fn add_line_intercepts(&mut self, ld: usize) -> bool {
        let lv = &self.level;
        let line = &lv.lines[ld];
        let v1 = lv.vertexes[line.v1];
        let v2 = lv.vertexes[line.v2];
        let t = self.trace;
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(v1.x, v1.y, &t);
            s2 = point_on_divline_side(v2.x, v2.y, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, lv, ld);
            s2 = point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), lv, ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = make_divline(lv, ld);
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        if self.earlyout && frac < FRACUNIT && line.backsector.is_none() {
            return false;
        }
        self.intercepts.push(Intercept { frac, kind: InterceptKind::Line(ld) });
        true
    }

    /// PIT_AddThingIntercepts
    fn add_thing_intercepts(&mut self, thing: MobjId) -> bool {
        let m = self.mo(thing);
        let t = self.trace;
        let tracepositive = (t.dx ^ t.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = m.x - m.radius;
            y1 = m.y + m.radius;
            x2 = m.x + m.radius;
            y2 = m.y - m.radius;
        } else {
            x1 = m.x - m.radius;
            y1 = m.y - m.radius;
            x2 = m.x + m.radius;
            y2 = m.y + m.radius;
        }
        let s1 = point_on_divline_side(x1, y1, &t);
        let s2 = point_on_divline_side(x2, y2, &t);
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.intercepts.push(Intercept { frac, kind: InterceptKind::Thing(thing) });
        true
    }

    /// P_TraverseIntercepts
    fn traverse_intercepts(&mut self, f: &mut dyn FnMut(&mut Game, Intercept) -> bool, maxfrac: Fixed) -> bool {
        let n = self.intercepts.len();
        for _ in 0..n {
            let mut dist = i32::MAX;
            let mut best = None;
            for (i, ic) in self.intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = Some(i);
                }
            }
            if dist > maxfrac {
                return true;
            }
            let Some(bi) = best else { return true };
            let ic = self.intercepts[bi];
            if !f(self, ic) {
                return false;
            }
            self.intercepts[bi].frac = i32::MAX;
        }
        true
    }

    /// P_PathTraverse
    pub fn path_traverse(
        &mut self,
        mut x1: Fixed,
        mut y1: Fixed,
        mut x2: Fixed,
        mut y2: Fixed,
        flags: i32,
        trav: &mut dyn FnMut(&mut Game, Intercept) -> bool,
    ) -> bool {
        self.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        self.intercepts.clear();
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        if (x1.wrapping_sub(orgx)) & (MAPBLOCKSIZE - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(orgy)) & (MAPBLOCKSIZE - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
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

pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
