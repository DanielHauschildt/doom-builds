// Collision, movement, traces, shots, use, blasts, crushing, sight (chapter 05).
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::tables::*;

pub type PitThing = fn(&mut Game, i32) -> bool;
pub type PitLine = fn(&mut Game, i32) -> bool;
pub type Traverser = fn(&mut Game, Intercept) -> bool;

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
const MAPBTOFRAC: i32 = 7;
pub const USERANGE: Fixed = 64 * FRACUNIT;

#[inline]
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        if x <= l.v1.x {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.v1.y {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

#[inline]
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
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        if (l.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

#[inline]
pub fn intercept_vector(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

#[inline]
fn divline_side(x: Fixed, y: Fixed, n: &Divline) -> i32 {
    if n.dx == 0 {
        if x == n.x {
            return 2;
        }
        if x <= n.x {
            return (n.dy > 0) as i32;
        }
        return (n.dy < 0) as i32;
    }
    if n.dy == 0 {
        if x == n.y {
            return 2;
        }
        if y <= n.y {
            return (n.dx < 0) as i32;
        }
        return (n.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    let left = (n.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(n.dx >> FRACBITS);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

impl Game {
    fn box_on_line_side(&self, ld: &Line) -> i32 {
        let tb = &self.tmbbox;
        let (p1, p2) = match ld.slopetype {
            Slope::Horizontal => {
                let mut p1 = (tb[BOXTOP] > ld.v1.y) as i32;
                let mut p2 = (tb[BOXBOTTOM] > ld.v1.y) as i32;
                if ld.dx < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
                (p1, p2)
            }
            Slope::Vertical => {
                let mut p1 = (tb[BOXRIGHT] < ld.v1.x) as i32;
                let mut p2 = (tb[BOXLEFT] < ld.v1.x) as i32;
                if ld.dy < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
                (p1, p2)
            }
            Slope::Positive => (
                point_on_line_side(tb[BOXLEFT], tb[BOXTOP], ld),
                point_on_line_side(tb[BOXRIGHT], tb[BOXBOTTOM], ld),
            ),
            Slope::Negative => (
                point_on_line_side(tb[BOXRIGHT], tb[BOXTOP], ld),
                point_on_line_side(tb[BOXLEFT], tb[BOXBOTTOM], ld),
            ),
        };
        if p1 == p2 { p1 } else { -1 }
    }

    pub fn line_opening(&mut self, li: i32) {
        let l = &self.lv.lines[li as usize];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.lv.sectors[l.frontsector as usize];
        let back = &self.lv.sectors[l.backsector as usize];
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

    // ---------------- block iterators ----------------
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, func: PitLine) -> bool {
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight {
            return true;
        }
        let cell = (y * self.lv.bmapwidth + x) as usize;
        if 4 + cell >= self.lv.blockmaplump.len() {
            return true;
        }
        let mut offset = self.lv.blockmaplump[4 + cell];
        if offset < 0 {
            offset &= 0xffff;
        }
        let mut p = offset as usize;
        loop {
            if p >= self.lv.blockmaplump.len() {
                return true;
            }
            let li = self.lv.blockmaplump[p];
            if li == -1 {
                return true;
            }
            p += 1;
            let li = li & 0xffff;
            if li as usize >= self.lv.lines.len() {
                continue;
            }
            let vc = &mut self.lv.line_vc[li as usize];
            if *vc == self.validcount {
                continue;
            }
            *vc = self.validcount;
            if !func(self, li) {
                return false;
            }
        }
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, func: PitThing) -> bool {
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight {
            return true;
        }
        let idx = (y * self.lv.bmapwidth + x) as usize;
        if idx >= self.lv.blocklinks.len() {
            return true;
        }
        let mut m = self.lv.blocklinks[idx];
        while m != -1 {
            if !func(self, m) {
                return false;
            }
            m = self.mobjs[m as usize].bnext;
        }
        true
    }

    // ---------------- position checks (§3) ----------------
    fn add_spechit(&mut self, ld: i32) {
        let n = self.numspechit as usize;
        if n < self.spechit.len() {
            self.spechit[n] = ld;
        } else {
            self.spechit.push(ld);
        }
        self.numspechit += 1;
        if self.numspechit > 8 {
            let addr = 0x01C09C98i32.wrapping_add(ld.wrapping_mul(0x3E));
            match self.numspechit {
                9 | 10 | 11 | 12 => self.tmbbox[(self.numspechit - 9) as usize] = addr,
                13 => self.crushchange = addr,
                14 => self.nofit = addr,
                _ => {}
            }
        }
    }

    pub fn check_position(&mut self, thing: i32, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        let (flags, radius) = (self.mo(thing).flags, self.mo(thing).radius);
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.lv.sectors[self.lv.subsectors[ss].sector as usize];
        self.ceilingline = -1;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if flags & MF_NO_CLIPPING != 0 {
            return true;
        }
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, pit_check_thing) {
                    return false;
                }
            }
        }
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, pit_check_line) {
                    return false;
                }
            }
        }
        true
    }

    pub fn try_move(&mut self, thing: i32, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let (flags, height, z) = (self.mo(thing).flags, self.mo(thing).height, self.mo(thing).z);
        if flags & MF_NO_CLIPPING == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < height {
                return false;
            }
            self.floatok = true;
            if flags & MF_TELEPORTING == 0 && self.tmceilingz.wrapping_sub(z) < height {
                return false;
            }
            if flags & MF_TELEPORTING == 0 && self.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT {
                return false;
            }
            if flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mo(thing).x, self.mo(thing).y);
        {
            let (fz, cz) = (self.tmfloorz, self.tmceilingz);
            let m = self.mom(thing);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mo(thing).flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                let (tx, ty) = (self.mo(thing).x, self.mo(thing).y);
                let l = &self.lv.lines[ld as usize];
                let side = point_on_line_side(tx, ty, l);
                let oldside = point_on_line_side(oldx, oldy, l);
                if side != oldside && l.special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    pub fn teleport_move(&mut self, thing: i32, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        let (flags, radius) = (self.mo(thing).flags, self.mo(thing).radius);
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.lv.sectors[self.lv.subsectors[ss].sector as usize];
        self.ceilingline = -1;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, pit_stomp_thing) {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let (fz, cz) = (self.tmfloorz, self.tmceilingz);
            let m = self.mom(thing);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ---------------- sliding (§6) ----------------
    pub fn slide_move(&mut self, mo: i32) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let (x, y, momx, momy, radius) = {
                let m = self.mo(mo);
                (m.x, m.y, m.momx, m.momy, m.radius)
            };
            let (leadx, trailx) = if momx > 0 {
                (x.wrapping_add(radius), x.wrapping_sub(radius))
            } else {
                (x.wrapping_sub(radius), x.wrapping_add(radius))
            };
            let (leady, traily) = if momy > 0 {
                (y.wrapping_add(radius), y.wrapping_sub(radius))
            } else {
                (y.wrapping_sub(radius), y.wrapping_add(radius))
            };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, ptr_slide_traverse);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, ptr_slide_traverse);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), PT_ADDLINES, ptr_slide_traverse);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let (x, y, momx, momy) = {
                    let m = self.mo(mo);
                    (m.x, m.y, m.momx, m.momy)
                };
                let newx = fixed_mul(momx, self.bestslidefrac);
                let newy = fixed_mul(momy, self.bestslidefrac);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
                    self.stairstep(mo);
                    return;
                }
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT {
                self.bestslidefrac = FRACUNIT;
            }
            if self.bestslidefrac <= 0 {
                return;
            }
            let (momx, momy) = (self.mo(mo).momx, self.mo(mo).momy);
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            self.hit_slide_line(self.bestslideline);
            let (tx, ty) = (self.tmxmove, self.tmymove);
            {
                let m = self.mom(mo);
                m.momx = tx;
                m.momy = ty;
            }
            let (x, y) = (self.mo(mo).x, self.mo(mo).y);
            if self.try_move(mo, x.wrapping_add(tx), y.wrapping_add(ty)) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: i32) {
        let (x, y, momx, momy) = {
            let m = self.mo(mo);
            (m.x, m.y, m.momx, m.momy)
        };
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = (self.mo(mo).x, self.mo(mo).y);
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    fn hit_slide_line(&mut self, ld: i32) {
        let l = &self.lv.lines[ld as usize];
        if l.slopetype == Slope::Horizontal {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == Slope::Vertical {
            self.tmxmove = 0;
            return;
        }
        let sm = &self.mobjs[self.slidemo as usize];
        let side = point_on_line_side(sm.x, sm.y, l);
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = (lineangle >> ANGLETOFINESHIFT) as usize;
        let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    // ---------------- traces (§7) ----------------
    fn add_intercept(&mut self, ic: Intercept) {
        let n = self.intercepts.len() + 1; // 1-based crossing number
        self.intercepts.push(ic);
        if n > 130 {
            let kind = ic.isaline as i32;
            let frac = ic.frac;
            let low = (frac & 0xffff) as i16;
            let high = ((frac >> 16) & 0xffff) as i16;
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
                148 => self.lv.bmapwidth = kind,
                149 => {
                    self.lv.bmaporgx = frac;
                    self.lv.bmaporgy = kind;
                }
                150 => self.lv.bmapheight = frac,
                _ => {}
            }
        }
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: Traverser) -> bool {
        self.earlyout = false;
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.lv.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.lv.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.lv.bmaporgx);
        y1 = y1.wrapping_sub(self.lv.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.lv.bmaporgx);
        y2 = y2.wrapping_sub(self.lv.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial, ystep);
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
        let (mapystep, partial, xstep);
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
                if !self.block_lines_iterator(mapx, mapy, pit_add_line_intercepts) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, pit_add_thing_intercepts) {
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

    fn traverse_intercepts(&mut self, func: Traverser, maxfrac: Fixed) -> bool {
        let mut ics = std::mem::take(&mut self.intercepts);
        let mut count = ics.len();
        let mut result = true;
        while count > 0 {
            count -= 1;
            let mut dist = i32::MAX;
            let mut best = 0usize;
            for (i, ic) in ics.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = i;
                }
            }
            if dist > maxfrac {
                break;
            }
            let ic = ics[best];
            if !func(self, ic) {
                result = false;
                break;
            }
            ics[best].frac = i32::MAX;
        }
        ics.clear();
        if self.intercepts.capacity() < ics.capacity() {
            self.intercepts = ics;
        }
        result
    }

    // ---------------- aiming and shooting (§8, §9) ----------------
    pub fn aim_line_attack(&mut self, t1: i32, angle: Angle, distance: Fixed) -> Fixed {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let (x, y, z, h) = if t1 == -1 {
            (0, 0, 0, 0)
        } else {
            let m = self.mo(t1);
            (m.x, m.y, m.z, m.height)
        };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = -1;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, ptr_aim_traverse);
        if self.linetarget != -1 {
            return self.aimslope;
        }
        0
    }

    pub fn line_attack(&mut self, t1: i32, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        self.la_damage = damage;
        let (x, y, z, h) = {
            let m = self.mo(t1);
            (m.x, m.y, m.z, m.height)
        };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, ptr_shoot_traverse);
    }

    // ---------------- using (§10) ----------------
    pub fn use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        self.usething = mo;
        let (x1, y1, ang) = (self.mo(mo).x, self.mo(mo).y, self.mo(mo).angle);
        let an = (ang >> ANGLETOFINESHIFT) as usize;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, ptr_use_traverse);
    }

    // ---------------- blasts (§11) ----------------
    pub fn radius_attack(&mut self, spot: i32, source: i32, damage: i32) {
        let dist = damage << FRACBITS;
        let (sx, sy) = (self.mo(spot).x, self.mo(spot).y);
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let yh = sy.wrapping_add(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, pit_radius_attack);
            }
        }
    }

    // ---------------- moving floors (§12) ----------------
    pub fn change_sector(&mut self, sector: i32, crunch: i32) -> i32 {
        self.nofit = 0;
        self.crushchange = crunch;
        let bb = self.lv.sectors[sector as usize].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, pit_change_sector);
            }
        }
        self.nofit
    }

    fn thing_height_clip(&mut self, thing: i32) -> bool {
        let onfloor = self.mo(thing).z == self.mo(thing).floorz;
        let (x, y) = (self.mo(thing).x, self.mo(thing).y);
        self.check_position(thing, x, y);
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        let m = self.mom(thing);
        m.floorz = fz;
        m.ceilingz = cz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    // ---------------- sight (§13) ----------------
    pub fn check_sight(&mut self, t1: i32, t2: i32) -> bool {
        let s1 = self.mo(t1).sector as usize;
        let s2 = self.mo(t2).sector as usize;
        let pnum = s1 * self.lv.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        let rj = if bytenum < self.lv.reject.len() { self.lv.reject[bytenum] } else { 0 };
        if rj & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        let (a, b) = (*self.mo(t1), *self.mo(t2));
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        if self.lv.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        self.cross_bsp_node(self.lv.nodes.len() - 1)
    }

    fn cross_bsp_node(&mut self, bspnum: usize) -> bool {
        let node = self.lv.nodes[bspnum];
        let dl = Divline { x: node.x, y: node.y, dx: node.dx, dy: node.dy };
        let mut side = divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        let c = node.children[side as usize];
        let r = if c & 0x8000 != 0 { self.cross_subsector((c & 0x7fff) as usize) } else { self.cross_bsp_node(c as usize) };
        if !r {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        let c = node.children[(side ^ 1) as usize];
        if c & 0x8000 != 0 { self.cross_subsector((c & 0x7fff) as usize) } else { self.cross_bsp_node(c as usize) }
    }

    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.lv.subsectors[num];
        let vc = self.validcount;
        for s in ss.firstline..ss.firstline + ss.numlines {
            let li = self.lv.seg_line[s as usize] as usize;
            let mark = &mut self.lv.line_vc[li];
            if *mark == vc {
                continue;
            }
            *mark = vc;
            let line = self.lv.sight[li];
            let s1 = divline_side(line.x1, line.y1, &self.strace);
            let s2 = divline_side(line.x2, line.y2, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = Divline { x: line.x1, y: line.y1, dx: line.x2.wrapping_sub(line.x1), dy: line.y2.wrapping_sub(line.y1) };
            let s1 = divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.back < 0 {
                return false;
            }
            let front = &self.lv.sectors[line.front as usize];
            let back = &self.lv.sectors[line.back as usize];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }
}

// ---------------- iterator callbacks ----------------
fn pit_check_thing(g: &mut Game, thing: i32) -> bool {
    let tm = g.tmthing;
    let (tflags, tradius, tx, ty, ttype) = {
        let t = g.mo(thing);
        (t.flags, t.radius, t.x, t.y, t.type_)
    };
    if tflags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
        return true;
    }
    let blockdist = tradius.wrapping_add(g.mo(tm).radius);
    if tx.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || ty.wrapping_sub(g.tmy).wrapping_abs() >= blockdist {
        return true;
    }
    if thing == tm {
        return true;
    }
    let tmflags_now = g.mo(tm).flags;
    if tmflags_now & MF_CHARGING != 0 {
        let dmg = ((g.p_random() % 8) + 1) * g.mobjinfo[g.mo(tm).type_].damage;
        g.damage_mobj(thing, tm, tm, dmg);
        let tm2 = g.tmthing;
        let ss = g.mobjinfo[g.mo(tm2).type_].spawnstate;
        {
            let m = g.mom(tm2);
            m.flags &= !MF_CHARGING;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        g.set_mobj_state(tm2, ss);
        return false;
    }
    if tmflags_now & MF_MISSILE != 0 {
        let (mz, mh, mtarget) = (g.mo(tm).z, g.mo(tm).height, g.mo(tm).target);
        let (thz, thh) = (g.mo(thing).z, g.mo(thing).height);
        if mz > thz.wrapping_add(thh) {
            return true;
        }
        if mz.wrapping_add(mh) < thz {
            return true;
        }
        if mtarget != -1 {
            let tt = g.mo(mtarget).type_;
            if tt == ttype || (tt == MT_KNIGHT && ttype == MT_BRUISER) || (tt == MT_BRUISER && ttype == MT_KNIGHT) {
                if thing == mtarget {
                    return true;
                }
                if ttype != MT_PLAYER {
                    return false;
                }
            }
        }
        if tflags & MF_SHOOTABLE == 0 {
            return tflags & MF_SOLID == 0;
        }
        let dmg = ((g.p_random() % 8) + 1) * g.mobjinfo[g.mo(tm).type_].damage;
        g.damage_mobj(thing, tm, mtarget, dmg);
        return false;
    }
    if tflags & MF_PICKUP != 0 {
        let solid = tflags & MF_SOLID != 0;
        if g.tmflags & MF_PICKS_UP_ITEMS != 0 {
            g.touch_special_thing(thing, tm);
        }
        return !solid;
    }
    tflags & MF_SOLID == 0
}

fn pit_check_line(g: &mut Game, ld: i32) -> bool {
    {
        let l = &g.lv.lines[ld as usize];
        let tb = &g.tmbbox;
        if tb[BOXRIGHT] <= l.bbox[BOXLEFT]
            || tb[BOXLEFT] >= l.bbox[BOXRIGHT]
            || tb[BOXTOP] <= l.bbox[BOXBOTTOM]
            || tb[BOXBOTTOM] >= l.bbox[BOXTOP]
        {
            return true;
        }
        if g.box_on_line_side(l) != -1 {
            return true;
        }
        if l.backsector == -1 {
            return false;
        }
        let tm = g.mo(g.tmthing);
        if tm.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player == -1 && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
    }
    g.line_opening(ld);
    if g.opentop < g.tmceilingz {
        g.tmceilingz = g.opentop;
        g.ceilingline = ld;
    }
    if g.openbottom > g.tmfloorz {
        g.tmfloorz = g.openbottom;
    }
    if g.lowfloor < g.tmdropoffz {
        g.tmdropoffz = g.lowfloor;
    }
    if g.lv.lines[ld as usize].special != 0 {
        g.add_spechit(ld);
    }
    true
}

fn pit_stomp_thing(g: &mut Game, thing: i32) -> bool {
    let t = g.mo(thing);
    if t.flags & MF_SHOOTABLE == 0 {
        return true;
    }
    let tm = g.tmthing;
    let blockdist = t.radius.wrapping_add(g.mo(tm).radius);
    if t.x.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(g.tmy).wrapping_abs() >= blockdist {
        return true;
    }
    if thing == tm {
        return true;
    }
    if g.mo(tm).player == -1 && g.gamemap != 30 {
        return false;
    }
    g.damage_mobj(thing, tm, tm, 10000);
    true
}

fn ptr_slide_traverse(g: &mut Game, ic: Intercept) -> bool {
    let li = ic.idx;
    let blocking;
    {
        let l = &g.lv.lines[li as usize];
        let sm = g.mo(g.slidemo);
        if l.flags & ML_TWOSIDED == 0 {
            if point_on_line_side(sm.x, sm.y, l) != 0 {
                return true;
            }
            blocking = true;
        } else {
            blocking = false;
        }
    }
    if !blocking {
        g.line_opening(li);
        let sm = g.mo(g.slidemo);
        let blocked = g.openrange < sm.height
            || g.opentop.wrapping_sub(sm.z) < sm.height
            || g.openbottom.wrapping_sub(sm.z) > 24 * FRACUNIT;
        if !blocked {
            return true;
        }
    }
    if ic.frac < g.bestslidefrac {
        g.secondslidefrac = g.bestslidefrac;
        g.secondslideline = g.bestslideline;
        g.bestslidefrac = ic.frac;
        g.bestslideline = li;
    }
    false
}

fn pit_add_line_intercepts(g: &mut Game, ld: i32) -> bool {
    let tr = g.trace;
    let l = &g.lv.lines[ld as usize];
    let (s1, s2);
    if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
        s1 = point_on_divline_side(l.v1.x, l.v1.y, &tr);
        s2 = point_on_divline_side(l.v2.x, l.v2.y, &tr);
    } else {
        s1 = point_on_line_side(tr.x, tr.y, l);
        s2 = point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), l);
    }
    if s1 == s2 {
        return true;
    }
    let dl = Divline { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy };
    let frac = intercept_vector(&tr, &dl);
    if frac < 0 {
        return true;
    }
    g.add_intercept(Intercept { frac, isaline: true, idx: ld });
    true
}

fn pit_add_thing_intercepts(g: &mut Game, thing: i32) -> bool {
    let tr = g.trace;
    let t = g.mo(thing);
    let tracepositive = (tr.dx ^ tr.dy) > 0;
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
    let s1 = point_on_divline_side(x1, y1, &tr);
    let s2 = point_on_divline_side(x2, y2, &tr);
    if s1 == s2 {
        return true;
    }
    let dl = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
    let frac = intercept_vector(&tr, &dl);
    if frac < 0 {
        return true;
    }
    g.add_intercept(Intercept { frac, isaline: false, idx: thing });
    true
}

fn ptr_aim_traverse(g: &mut Game, ic: Intercept) -> bool {
    if ic.isaline {
        let li = ic.idx;
        if g.lv.lines[li as usize].flags & ML_TWOSIDED == 0 {
            return false;
        }
        g.line_opening(li);
        if g.openbottom >= g.opentop {
            return false;
        }
        let dist = fixed_mul(g.attackrange, ic.frac);
        let l = &g.lv.lines[li as usize];
        let (fdiff, cdiff) = if l.backsector == -1 {
            (true, true)
        } else {
            let f = &g.lv.sectors[l.frontsector as usize];
            let b = &g.lv.sectors[l.backsector as usize];
            (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
        };
        if fdiff {
            let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
            if slope > g.bottomslope {
                g.bottomslope = slope;
            }
        }
        if cdiff {
            let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
            if slope < g.topslope {
                g.topslope = slope;
            }
        }
        if g.topslope <= g.bottomslope {
            return false;
        }
        return true;
    }
    let th = ic.idx;
    if th == g.shootthing {
        return true;
    }
    let t = g.mo(th);
    if t.flags & MF_SHOOTABLE == 0 {
        return true;
    }
    let dist = fixed_mul(g.attackrange, ic.frac);
    let mut thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(g.shootz), dist);
    if thingtopslope < g.bottomslope {
        return true;
    }
    let mut thingbottomslope = fixed_div(t.z.wrapping_sub(g.shootz), dist);
    if thingbottomslope > g.topslope {
        return true;
    }
    if thingtopslope > g.topslope {
        thingtopslope = g.topslope;
    }
    if thingbottomslope < g.bottomslope {
        thingbottomslope = g.bottomslope;
    }
    g.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
    g.linetarget = th;
    false
}

fn ptr_shoot_traverse(g: &mut Game, ic: Intercept) -> bool {
    if ic.isaline {
        let li = ic.idx;
        if g.lv.lines[li as usize].special != 0 {
            g.shoot_special_line(g.shootthing, li);
        }
        let mut hit = false;
        if g.lv.lines[li as usize].flags & ML_TWOSIDED == 0 {
            hit = true;
        } else {
            g.line_opening(li);
            let dist = fixed_mul(g.attackrange, ic.frac);
            let l = &g.lv.lines[li as usize];
            if l.backsector == -1 {
                let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
                if slope > g.aimslope {
                    hit = true;
                } else {
                    let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
                    if slope < g.aimslope {
                        hit = true;
                    }
                }
            } else {
                let f = &g.lv.sectors[l.frontsector as usize];
                let b = &g.lv.sectors[l.backsector as usize];
                if f.floorheight != b.floorheight {
                    let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
                    if slope > g.aimslope {
                        hit = true;
                    }
                }
                if !hit && f.ceilingheight != b.ceilingheight {
                    let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
                    if slope < g.aimslope {
                        hit = true;
                    }
                }
            }
        }
        if !hit {
            return true;
        }
        let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, g.attackrange));
        let x = g.trace.x.wrapping_add(fixed_mul(g.trace.dx, frac));
        let y = g.trace.y.wrapping_add(fixed_mul(g.trace.dy, frac));
        let z = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
        let l = &g.lv.lines[li as usize];
        let f = &g.lv.sectors[l.frontsector as usize];
        if f.ceilingpic == g.skyflatnum {
            if z > f.ceilingheight {
                return false;
            }
            if l.backsector != -1 && g.lv.sectors[l.backsector as usize].ceilingpic == g.skyflatnum {
                return false;
            }
        }
        g.spawn_puff(x, y, z);
        return false;
    }
    let th = ic.idx;
    if th == g.shootthing {
        return true;
    }
    let t = g.mo(th);
    if t.flags & MF_SHOOTABLE == 0 {
        return true;
    }
    let dist = fixed_mul(g.attackrange, ic.frac);
    let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(g.shootz), dist);
    if thingtopslope < g.aimslope {
        return true;
    }
    let thingbottomslope = fixed_div(t.z.wrapping_sub(g.shootz), dist);
    if thingbottomslope > g.aimslope {
        return true;
    }
    let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, g.attackrange));
    let x = g.trace.x.wrapping_add(fixed_mul(g.trace.dx, frac));
    let y = g.trace.y.wrapping_add(fixed_mul(g.trace.dy, frac));
    let z = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
    if g.mo(th).flags & MF_NO_BLOOD != 0 {
        g.spawn_puff(x, y, z);
    } else {
        let d = g.la_damage;
        g.spawn_blood(x, y, z, d);
    }
    if g.la_damage != 0 {
        let (s, d) = (g.shootthing, g.la_damage);
        g.damage_mobj(th, s, s, d);
    }
    false
}

fn ptr_use_traverse(g: &mut Game, ic: Intercept) -> bool {
    let li = ic.idx;
    if g.lv.lines[li as usize].special == 0 {
        g.line_opening(li);
        if g.openrange <= 0 {
            // sound noway
            return false;
        }
        return true;
    }
    let ut = g.usething;
    let (ux, uy) = (g.mo(ut).x, g.mo(ut).y);
    let side = if point_on_line_side(ux, uy, &g.lv.lines[li as usize]) == 1 { 1 } else { 0 };
    g.use_special_line(ut, li, side);
    false
}

fn pit_radius_attack(g: &mut Game, thing: i32) -> bool {
    let t = g.mo(thing);
    if t.flags & MF_SHOOTABLE == 0 {
        return true;
    }
    if t.type_ == MT_CYBORG || t.type_ == MT_SPIDER {
        return true;
    }
    let bs = g.mo(g.bombspot);
    let dx = t.x.wrapping_sub(bs.x).wrapping_abs();
    let dy = t.y.wrapping_sub(bs.y).wrapping_abs();
    let mut dist = if dx > dy { dx } else { dy };
    dist = dist.wrapping_sub(t.radius) >> FRACBITS;
    if dist < 0 {
        dist = 0;
    }
    if dist >= g.bombdamage {
        return true;
    }
    if g.check_sight(thing, g.bombspot) {
        let (s, src, d) = (g.bombspot, g.bombsource, g.bombdamage - dist);
        g.damage_mobj(thing, s, src, d);
    }
    true
}

fn pit_change_sector(g: &mut Game, thing: i32) -> bool {
    if g.thing_height_clip(thing) {
        return true;
    }
    if g.mo(thing).health <= 0 {
        g.set_mobj_state(thing, 895);
        let m = g.mom(thing);
        m.flags &= !MF_SOLID;
        m.height = 0;
        m.radius = 0;
        return true;
    }
    if g.mo(thing).flags & MF_DROPPED != 0 {
        g.remove_mobj(thing);
        return true;
    }
    if g.mo(thing).flags & MF_SHOOTABLE == 0 {
        return true;
    }
    g.nofit = 1;
    if g.crushchange != 0 && g.leveltime & 3 == 0 {
        g.damage_mobj(thing, -1, -1, 10);
        let (x, y, z, h) = {
            let m = g.mo(thing);
            (m.x, m.y, m.z, m.height)
        };
        let mo = g.spawn_mobj(x, y, z.wrapping_add(h / 2), MT_BLOOD);
        let mx = g.p_subrandom() << 12;
        g.mom(mo).momx = mx;
        let my = g.p_subrandom() << 12;
        g.mom(mo).momy = my;
    }
    true
}
