// Geometry helpers, blockmap iteration, path traversal (spec ch. 05)
use crate::defs::*;
use crate::game::*;

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LineFunc { CheckLine, AddLineIntercepts }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThingFunc { CheckThing, StompThing, AddThingIntercepts, RadiusAttack, ChangeSector, VileCheck }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TravFunc { Slide, Aim, Shoot, Use }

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
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x80000000 != 0 {
        if ((line.dy ^ dx) as u32) & 0x80000000 != 0 { return 1; }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 { return 0; }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn point_on_line_side(&self, x: Fixed, y: Fixed, li: usize) -> i32 {
        let l = &self.lines[li];
        let (v1x, v1y) = self.vertexes[l.v1];
        if l.dx == 0 {
            if x <= v1x { return (l.dy > 0) as i32; }
            return (l.dy < 0) as i32;
        }
        if l.dy == 0 {
            if y <= v1y { return (l.dx < 0) as i32; }
            return (l.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(v1x);
        let dy = y.wrapping_sub(v1y);
        let left = fixed_mul(l.dy >> FRACBITS, dx);
        let right = fixed_mul(dy, l.dx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }

    pub fn box_on_line_side(&self, tmbox: &[Fixed; 4], li: usize) -> i32 {
        let l = &self.lines[li];
        let (v1x, v1y) = self.vertexes[l.v1];
        let (p1, p2);
        match l.slopetype {
            ST_HORIZONTAL => {
                let mut a = (tmbox[BOXTOP] > v1y) as i32;
                let mut b = (tmbox[BOXBOTTOM] > v1y) as i32;
                if l.dx < 0 { a ^= 1; b ^= 1; }
                p1 = a; p2 = b;
            }
            ST_VERTICAL => {
                let mut a = (tmbox[BOXRIGHT] < v1x) as i32;
                let mut b = (tmbox[BOXLEFT] < v1x) as i32;
                if l.dy < 0 { a ^= 1; b ^= 1; }
                p1 = a; p2 = b;
            }
            ST_POSITIVE => {
                p1 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], li);
                p2 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], li);
            }
            _ => {
                p1 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], li);
                p2 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], li);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    pub fn make_divline(&self, li: usize) -> DivLine {
        let l = &self.lines[li];
        let (x, y) = self.vertexes[l.v1];
        DivLine { x, y, dx: l.dx, dy: l.dy }
    }

    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lines[li];
        if l.sidenum[1] == -1 { self.openrange = 0; return; }
        let front = &self.sectors[l.frontsector.unwrap()];
        let back = &self.sectors[l.backsector.unwrap()];
        self.opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight; self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight; self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    pub fn unset_thing_position(&mut self, m: usize) {
        let (flags, snext, sprev, bnext, bprev, x, y, ss) = {
            let t = &self.mobjs[m];
            (t.flags, t.snext, t.sprev, t.bnext, t.bprev, t.x, t.y, t.subsector)
        };
        if flags & MF_NOSECTOR == 0 {
            if let Some(n) = snext { self.mobjs[n].sprev = sprev; }
            if let Some(p) = sprev { self.mobjs[p].snext = snext; }
            else { let sec = self.subsectors[ss].sector; self.sectors[sec].thinglist = snext; }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = bnext { self.mobjs[n].bprev = bprev; }
            if let Some(p) = bprev { self.mobjs[p].bnext = bnext; }
            else {
                let bx = (x.wrapping_sub(self.bmaporgx)) >> MAPBLOCKSHIFT;
                let by = (y.wrapping_sub(self.bmaporgy)) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
                    self.blocklinks[(by * self.bmapwidth + bx) as usize] = bnext;
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, m: usize) {
        let (x, y, flags) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].flags);
        let ss = self.point_in_subsector(x, y);
        self.mobjs[m].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.subsectors[ss].sector;
            let head = self.sectors[sec].thinglist;
            self.mobjs[m].sprev = None;
            self.mobjs[m].snext = head;
            if let Some(h) = head { self.mobjs[h].sprev = Some(m); }
            self.sectors[sec].thinglist = Some(m);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = (x.wrapping_sub(self.bmaporgx)) >> MAPBLOCKSHIFT;
            let by = (y.wrapping_sub(self.bmaporgy)) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
                let idx = (by * self.bmapwidth + bx) as usize;
                let head = self.blocklinks[idx];
                self.mobjs[m].bprev = None;
                self.mobjs[m].bnext = head;
                if let Some(h) = head { self.mobjs[h].bprev = Some(m); }
                self.blocklinks[idx] = Some(m);
            } else {
                self.mobjs[m].bnext = None;
                self.mobjs[m].bprev = None;
            }
        }
    }

    pub fn block_lines_iterator(&mut self, x: i32, y: i32, func: LineFunc) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return true; }
        let offset = self.blockmaplump[4 + (y * self.bmapwidth + x) as usize] as i32;
        let mut list = offset as isize;
        loop {
            if list < 0 || list as usize >= self.blockmaplump.len() { break; }
            let ldn = self.blockmaplump[list as usize];
            if ldn == -1 { break; }
            list += 1;
            let ld = ldn as i32;
            if ld < 0 || ld as usize >= self.lines.len() { continue; }
            let ld = ld as usize;
            if self.lines[ld].validcount == self.validcount { continue; }
            self.lines[ld].validcount = self.validcount;
            let r = match func {
                LineFunc::CheckLine => self.pit_check_line(ld),
                LineFunc::AddLineIntercepts => self.pit_add_line_intercepts(ld),
            };
            if !r { return false; }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, func: ThingFunc) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return true; }
        let mut mo = self.blocklinks[(y * self.bmapwidth + x) as usize];
        while let Some(m) = mo {
            let r = match func {
                ThingFunc::CheckThing => self.pit_check_thing(m),
                ThingFunc::StompThing => self.pit_stomp_thing(m),
                ThingFunc::AddThingIntercepts => self.pit_add_thing_intercepts(m),
                ThingFunc::RadiusAttack => self.pit_radius_attack(m),
                ThingFunc::ChangeSector => self.pit_change_sector(m),
                ThingFunc::VileCheck => self.pit_vile_check(m),
            };
            if !r { return false; }
            mo = self.mobjs[m].bnext;
        }
        true
    }

    fn add_intercept(&mut self, frac: Fixed, isaline: bool, d: usize) {
        let n = self.intercepts.len();
        self.intercepts.push(Intercept { frac, isaline, d });
        if n > 128 {
            let loc = (n - 129) * 12;
            self.intercepts_overrun_write(loc, frac);
            self.intercepts_overrun_write(loc + 4, isaline as i32);
            // third write (pointer value) is not reproducible; skipped
        }
    }

    fn intercepts_overrun_write(&mut self, loc: usize, value: i32) {
        // region table (chapter 05 quirk 7)
        const REGIONS: [(usize, u8); 22] = [
            (4, 0), (4, 0), (4, 0), (4, 1), (4, 2), (4, 3), (4, 4), (4, 0), (120, 0), (8, 0), (4, 5),
            (4, 0), (4, 0), (4, 0), (40, 6), (4, 0), (4, 7), (4, 0), (4, 8), (4, 9), (4, 0), (4, 10)];
        let mut offset = 0;
        for &(len, target) in REGIONS.iter() {
            if offset + len > loc {
                match target {
                    1 => self.lowfloor = value,
                    2 => self.openbottom = value,
                    3 => self.opentop = value,
                    4 => self.openrange = value,
                    5 => self.bulletslope = value,
                    6 => {
                        let i = (loc - offset) / 2;
                        self.set_playerstart_i16(i, (value & 0xffff) as i16);
                        self.set_playerstart_i16(i + 1, ((value >> 16) & 0xffff) as i16);
                    }
                    7 => self.bmapwidth = value,
                    8 => self.bmaporgx = value,
                    9 => self.bmaporgy = value,
                    10 => self.bmapheight = value,
                    _ => {}
                }
                return;
            }
            offset += len;
        }
    }

    fn set_playerstart_i16(&mut self, i: usize, v: i16) {
        if i >= 20 { return; }
        let p = &mut self.playerstarts[i / 5];
        match i % 5 { 0 => p.x = v, 1 => p.y = v, 2 => p.angle = v, 3 => p.type_ = v, _ => p.options = v }
    }

    fn pit_add_line_intercepts(&mut self, ld: usize) -> bool {
        let tr = self.trace;
        let (s1, s2);
        if tr.dx > 16 * FRACUNIT || tr.dy > 16 * FRACUNIT || tr.dx < -16 * FRACUNIT || tr.dy < -16 * FRACUNIT {
            let l = &self.lines[ld];
            s1 = point_on_divline_side(self.vx(l.v1), self.vy(l.v1), &tr);
            s2 = point_on_divline_side(self.vx(l.v2), self.vy(l.v2), &tr);
        } else {
            s1 = self.point_on_line_side(tr.x, tr.y, ld);
            s2 = self.point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
        }
        if s1 == s2 { return true; }
        let dl = self.make_divline(ld);
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 { return true; }
        if self.earlyout && frac < FRACUNIT && self.lines[ld].backsector.is_none() { return false; }
        self.add_intercept(frac, true, ld);
        true
    }

    fn pit_add_thing_intercepts(&mut self, m: usize) -> bool {
        let tr = self.trace;
        let t = &self.mobjs[m];
        let r = t.radius;
        let tracepositive = (tr.dx ^ tr.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = t.x.wrapping_sub(r); y1 = t.y.wrapping_add(r); x2 = t.x.wrapping_add(r); y2 = t.y.wrapping_sub(r);
        } else {
            x1 = t.x.wrapping_sub(r); y1 = t.y.wrapping_sub(r); x2 = t.x.wrapping_add(r); y2 = t.y.wrapping_add(r);
        }
        let s1 = point_on_divline_side(x1, y1, &tr);
        let s2 = point_on_divline_side(x2, y2, &tr);
        if s1 == s2 { return true; }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 { return true; }
        self.add_intercept(frac, false, m);
        true
    }

    fn traverse_intercepts(&mut self, func: TravFunc, maxfrac: Fixed) -> bool {
        let count = self.intercepts.len();
        for _ in 0..count {
            let mut dist = MAXINT;
            let mut sel = usize::MAX;
            for (i, sc) in self.intercepts.iter().enumerate() {
                if sc.frac < dist { dist = sc.frac; sel = i; }
            }
            if dist > maxfrac { return true; }
            if sel == usize::MAX { return true; }
            let inter = self.intercepts[sel];
            let r = match func {
                TravFunc::Slide => self.ptr_slide_traverse(&inter),
                TravFunc::Aim => self.ptr_aim_traverse(&inter),
                TravFunc::Shoot => self.ptr_shoot_traverse(&inter),
                TravFunc::Use => self.ptr_use_traverse(&inter),
            };
            if !r { return false; }
            self.intercepts[sel].frac = MAXINT;
        }
        true
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: TravFunc) -> bool {
        self.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 { x1 = x1.wrapping_add(FRACUNIT); }
        if (y1.wrapping_sub(self.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 { y1 = y1.wrapping_add(FRACUNIT); }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.bmaporgx); y1 = y1.wrapping_sub(self.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT; let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.bmaporgx); y2 = y2.wrapping_sub(self.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT; let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mut partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1; partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1; partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0; partial = FRACUNIT; ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, xstep);
        if yt2 > yt1 {
            mapystep = 1; partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1; partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0; partial = FRACUNIT; xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1; let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_iterator(mapx, mapy, LineFunc::AddLineIntercepts) { return false; }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, ThingFunc::AddThingIntercepts) { return false; }
            }
            if mapx == xt2 && mapy == yt2 { break; }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep); mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep); mapy += mapystep;
            }
        }
        self.traverse_intercepts(trav, FRACUNIT)
    }
}
