// Movement, collision, traces, shots, sight (spec chapter 05)
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::tables::*;

pub const MAXINT: i32 = i32::MAX;

#[inline]
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line, v1: &Vertex) -> i32 {
    if l.dx == 0 {
        if x <= v1.x { return (l.dy > 0) as i32; }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= v1.y { return (l.dx < 0) as i32; }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fmul(l.dy >> FRACBITS, dx);
    let right = fmul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

#[inline]
pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &DivLine) -> i32 {
    if l.dx == 0 {
        if x <= l.x { return (l.dy > 0) as i32; }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.y { return (l.dx < 0) as i32; }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if ((l.dy ^ l.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((l.dy ^ dx) as u32) & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fmul(l.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

#[inline]
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fmul(v1.dy >> 8, v2.dx).wrapping_sub(fmul(v1.dx >> 8, v2.dy));
    if den == 0 { return 0; }
    let num = fmul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fmul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fdiv(num, den)
}

#[inline]
fn sight_divline_side(x: Fixed, y: Fixed, n: &DivLine) -> i32 {
    if n.dx == 0 {
        if x == n.x { return 2; }
        if x <= n.x { return (n.dy > 0) as i32; }
        return (n.dy < 0) as i32;
    }
    if n.dy == 0 {
        if x == n.y { return 2; }
        if y <= n.y { return (n.dx < 0) as i32; }
        return (n.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    let left = (n.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(n.dx >> FRACBITS);
    if right < left { 0 } else if left == right { 2 } else { 1 }
}

impl Game {
    #[inline]
    pub fn line_side(&self, x: Fixed, y: Fixed, l: u32) -> i32 {
        let ld = &self.lines[l as usize];
        point_on_line_side(x, y, ld, &self.vertexes[ld.v1 as usize])
    }

    pub fn box_on_line_side(&self, tmbox: &[Fixed; 4], l: u32) -> i32 {
        let ld = &self.lines[l as usize];
        let v1 = &self.vertexes[ld.v1 as usize];
        let (p1, p2);
        match ld.slopetype {
            ST_HORIZONTAL => {
                let mut a = (tmbox[BOXTOP] > v1.y) as i32;
                let mut b = (tmbox[BOXBOTTOM] > v1.y) as i32;
                if ld.dx < 0 { a ^= 1; b ^= 1; }
                p1 = a; p2 = b;
            }
            ST_VERTICAL => {
                let mut a = (tmbox[BOXRIGHT] < v1.x) as i32;
                let mut b = (tmbox[BOXLEFT] < v1.x) as i32;
                if ld.dy < 0 { a ^= 1; b ^= 1; }
                p1 = a; p2 = b;
            }
            ST_POSITIVE => {
                p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld, v1);
                p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld, v1);
            }
            _ => {
                p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld, v1);
                p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld, v1);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    pub fn line_opening(&mut self, l: u32) {
        let ld = &self.lines[l as usize];
        if ld.sidenum[1] == -1 { self.openrange = 0; return; }
        let f = &self.sectors[ld.frontsector as usize];
        let b = &self.sectors[ld.backsector as usize];
        self.opentop = if f.ceilingheight < b.ceilingheight { f.ceilingheight } else { b.ceilingheight };
        if f.floorheight > b.floorheight {
            self.openbottom = f.floorheight;
            self.lowfloor = b.floorheight;
        } else {
            self.openbottom = b.floorheight;
            self.lowfloor = f.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    #[inline]
    pub fn line_divline(&self, l: u32) -> DivLine {
        let ld = &self.lines[l as usize];
        let v1 = &self.vertexes[ld.v1 as usize];
        DivLine { x: v1.x, y: v1.y, dx: ld.dx, dy: ld.dy }
    }

    // ---------- block iterators ----------
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: fn(&mut Game, u32) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return true; }
        let cell = (y * self.bmapwidth + x) as usize;
        if 4 + cell >= self.blockmaplump.len() { return true; }
        let mut p = self.blockmaplump[4 + cell] as u16 as usize;
        loop {
            if p >= self.blockmaplump.len() { return true; }
            let ln = self.blockmaplump[p];
            if ln == -1 { break; }
            p += 1;
            let ln = ln as u16 as u32;
            if ln as usize >= self.lines.len() { continue; }
            let vc = &mut self.line_vc[ln as usize];
            if *vc == self.validcount { continue; }
            *vc = self.validcount;
            if !f(self, ln) { return false; }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: fn(&mut Game, u32) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return true; }
        let cell = (y * self.bmapwidth + x) as usize;
        if cell >= self.blocklinks.len() { return true; }
        let mut mo = self.blocklinks[cell];
        while mo != NIL {
            if !f(self, mo) { return false; }
            mo = self.mobjs[mo as usize].bnext;
        }
        true
    }

    // ---------- position checks ----------
    pub fn check_position(&mut self, thing: u32, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        let (flags, radius) = { let t = &self.mobjs[thing as usize]; (t.flags, t.radius) };
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.sectors[self.subsectors[ss as usize].sector as usize];
        self.ceilingline = NIL;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        self.spechit.clear();
        if flags & MF_NOCLIP != 0 { return true; }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, pit_check_thing) { return false; }
            }
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, pit_check_line) { return false; }
            }
        }
        true
    }

    pub fn try_move(&mut self, thing: u32, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) { return false; }
        let ti = thing as usize;
        let flags = self.mobjs[ti].flags;
        if flags & MF_NOCLIP == 0 {
            let t = &self.mobjs[ti];
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < t.height { return false; }
            self.floatok = true;
            if flags & MF_TELEPORT == 0 && self.tmceilingz.wrapping_sub(t.z) < t.height { return false; }
            if flags & MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(t.z) > 24 * FRACUNIT { return false; }
            if flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mobjs[ti].x, self.mobjs[ti].y);
        {
            let t = &mut self.mobjs[ti];
            t.floorz = self.tmfloorz;
            t.ceilingz = self.tmceilingz;
            t.x = x;
            t.y = y;
        }
        self.set_thing_position(thing);
        if flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 { self.numspechit = -1; break; }
                let ld = self.spechit[(n - 1) as usize];
                let (tx, ty) = (self.mobjs[ti].x, self.mobjs[ti].y);
                let side = self.line_side(tx, ty, ld);
                let oldside = self.line_side(oldx, oldy, ld);
                if side != oldside && self.lines[ld as usize].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    pub fn teleport_move(&mut self, thing: u32, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        let (flags, radius) = { let t = &self.mobjs[thing as usize]; (t.flags, t.radius) };
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.sectors[self.subsectors[ss as usize].sector as usize];
        self.ceilingline = NIL;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        self.spechit.clear();
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, pit_stomp_thing) { return false; }
            }
        }
        self.unset_thing_position(thing);
        {
            let t = &mut self.mobjs[thing as usize];
            t.floorz = self.tmfloorz;
            t.ceilingz = self.tmceilingz;
            t.x = x;
            t.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ---------- sliding ----------
    pub fn slide_move(&mut self, mo: u32) {
        self.slidemo = mo;
        let mut hitcount = 0;
        let mi = mo as usize;
        loop {
            hitcount += 1;
            if hitcount == 3 { self.stairstep(mo); return; }
            let (x, y, r, momx, momy) = { let m = &self.mobjs[mi]; (m.x, m.y, m.radius, m.momx, m.momy) };
            let (leadx, trailx) = if momx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if momy > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), true, false, ptr_slide_traverse);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), true, false, ptr_slide_traverse);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), true, false, ptr_slide_traverse);
            if self.bestslidefrac == FRACUNIT + 1 { self.stairstep(mo); return; }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let (momx, momy) = (self.mobjs[mi].momx, self.mobjs[mi].momy);
                let newx = fmul(momx, self.bestslidefrac);
                let newy = fmul(momy, self.bestslidefrac);
                let (x, y) = (self.mobjs[mi].x, self.mobjs[mi].y);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) { self.stairstep(mo); return; }
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT { self.bestslidefrac = FRACUNIT; }
            if self.bestslidefrac <= 0 { return; }
            let (momx, momy) = (self.mobjs[mi].momx, self.mobjs[mi].momy);
            self.tmxmove = fmul(momx, self.bestslidefrac);
            self.tmymove = fmul(momy, self.bestslidefrac);
            self.hit_slide_line(self.bestslideline);
            self.mobjs[mi].momx = self.tmxmove;
            self.mobjs[mi].momy = self.tmymove;
            let (x, y) = (self.mobjs[mi].x, self.mobjs[mi].y);
            if self.try_move(mo, x.wrapping_add(self.tmxmove), y.wrapping_add(self.tmymove)) { return; }
        }
    }

    fn stairstep(&mut self, mo: u32) {
        let (x, y, momx, momy) = { let m = &self.mobjs[mo as usize]; (m.x, m.y, m.momx, m.momy) };
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    fn hit_slide_line(&mut self, ld: u32) {
        let l = &self.lines[ld as usize];
        if l.slopetype == ST_HORIZONTAL { self.tmymove = 0; return; }
        if l.slopetype == ST_VERTICAL { self.tmxmove = 0; return; }
        let (sx, sy) = (self.mobjs[self.slidemo as usize].x, self.mobjs[self.slidemo as usize].y);
        let side = self.line_side(sx, sy, ld);
        let l = &self.lines[ld as usize];
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 { deltaangle = deltaangle.wrapping_add(ANG180); }
        let la = (lineangle >> ANGLETOFINESHIFT) as usize;
        let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fmul(movelen, finecosine(da));
        self.tmxmove = fmul(newlen, finecosine(la));
        self.tmymove = fmul(newlen, finesine(la));
    }

    // ---------- traces ----------
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, addlines: bool, addthings: bool, trav: fn(&mut Game, &Intercept) -> bool) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.bmaporgx)) & (MAPBLOCKSIZE - 1) == 0 { x1 = x1.wrapping_add(FRACUNIT); }
        if (y1.wrapping_sub(self.bmaporgy)) & (MAPBLOCKSIZE - 1) == 0 { y1 = y1.wrapping_add(FRACUNIT); }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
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
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fmul(partial, ystep));
        let (mapystep, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fmul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if addlines && !self.block_lines_iterator(mapx, mapy, pit_add_line_intercepts) { return false; }
            if addthings && !self.block_things_iterator(mapx, mapy, pit_add_thing_intercepts) { return false; }
            if mapx == xt2 && mapy == yt2 { break; }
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

    fn traverse_intercepts(&mut self, func: fn(&mut Game, &Intercept) -> bool, maxfrac: Fixed) -> bool {
        let mut count = self.intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            let mut best = usize::MAX;
            for (i, sc) in self.intercepts.iter().enumerate() {
                if sc.frac < dist { dist = sc.frac; best = i; }
            }
            if dist > maxfrac { return true; }
            if best == usize::MAX { return true; } // all MAXINT (cannot happen unless maxfrac == MAXINT)
            let ic = self.intercepts[best];
            if !func(self, &ic) { return false; }
            self.intercepts[best].frac = MAXINT;
        }
        true
    }

    fn add_intercept(&mut self, frac: Fixed, isaline: bool, d: u32) {
        self.intercepts.push(Intercept { frac, isaline, d });
        let n = self.intercepts.len();
        if n >= 131 {
            let kind = isaline as i32;
            match n {
                131 => self.openbottom = kind,
                143 => self.bulletslope = kind,
                145 => {
                    self.playerstarts[0].angle = frac as i16;
                    self.playerstarts[0].typ = (frac >> 16) as i16;
                    self.playerstarts[0].options = kind as i16;
                    self.playerstarts[1].x = 0;
                }
                146 => {
                    self.playerstarts[1].typ = frac as i16;
                    self.playerstarts[1].options = (frac >> 16) as i16;
                    self.playerstarts[2].x = kind as i16;
                    self.playerstarts[2].y = 0;
                }
                147 => {
                    self.playerstarts[2].options = frac as i16;
                    self.playerstarts[3].x = (frac >> 16) as i16;
                    self.playerstarts[3].y = kind as i16;
                    self.playerstarts[3].angle = 0;
                }
                148 => self.bmapwidth = kind,
                149 => { self.bmaporgx = frac; self.bmaporgy = kind; }
                150 => self.bmapheight = frac,
                _ => {}
            }
        }
    }

    // ---------- aiming & shooting ----------
    fn shooter_pos(&self, t1: u32) -> (Fixed, Fixed, Fixed, Fixed) {
        if t1 == NIL { return (0, 0, 0, 0); }
        let t = &self.mobjs[t1 as usize];
        (t.x, t.y, t.z, t.height)
    }

    pub fn aim_line_attack(&mut self, t1: u32, angle: u32, distance: Fixed) -> Fixed {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = NIL;
        self.path_traverse(x, y, x2, y2, true, true, ptr_aim_traverse);
        if self.linetarget != NIL { self.aimslope } else { 0 }
    }

    pub fn line_attack(&mut self, t1: u32, angle: u32, distance: Fixed, slope: Fixed, damage: i32) {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, true, true, ptr_shoot_traverse);
    }

    pub fn use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        self.usething = mo;
        let m = &self.mobjs[mo as usize];
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add(64i32.wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add(64i32.wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, true, false, ptr_use_traverse);
    }

    // ---------- radius attack ----------
    pub fn radius_attack(&mut self, spot: u32, source: u32, damage: i32) {
        let dist = damage.wrapping_shl(FRACBITS as u32);
        let (sx, sy) = (self.mobjs[spot as usize].x, self.mobjs[spot as usize].y);
        let yh = sy.wrapping_add(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, pit_radius_attack);
            }
        }
    }

    // ---------- sector change ----------
    pub fn change_sector(&mut self, sector: u32, crunch: bool) -> bool {
        self.nofit = 0;
        self.crushchange = crunch as i32;
        self.in_change_sector = true;
        let bb = self.sectors[sector as usize].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, pit_change_sector);
            }
        }
        self.in_change_sector = false;
        self.nofit != 0
    }

    fn thing_height_clip(&mut self, thing: u32) -> bool {
        let ti = thing as usize;
        let onfloor = self.mobjs[ti].z == self.mobjs[ti].floorz;
        let (x, y) = (self.mobjs[ti].x, self.mobjs[ti].y);
        self.check_position(thing, x, y);
        let t = &mut self.mobjs[ti];
        t.floorz = self.tmfloorz;
        t.ceilingz = self.tmceilingz;
        if onfloor {
            t.z = t.floorz;
        } else if t.z.wrapping_add(t.height) > t.ceilingz {
            t.z = t.ceilingz.wrapping_sub(t.height);
        }
        t.ceilingz.wrapping_sub(t.floorz) >= t.height
    }

    // ---------- sight ----------
    pub fn check_sight(&mut self, t1: u32, t2: u32) -> bool {
        let s1 = self.mobj_sector(t1) as usize;
        let s2 = self.mobj_sector(t2) as usize;
        let pnum = s1 * self.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if bytenum < self.rejectmatrix.len() && self.rejectmatrix[bytenum] & bitnum != 0 { return false; }
        self.validcount += 1;
        let (a, b) = (&self.mobjs[t1 as usize], &self.mobjs[t2 as usize]);
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.st_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.st_bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        if self.nodes.is_empty() { return self.cross_subsector(0); }
        self.cross_bsp_node((self.nodes.len() - 1) as u32)
    }

    fn cross_bsp_node(&mut self, bspnum: u32) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            return self.cross_subsector(bspnum & !NF_SUBSECTOR);
        }
        let n = &self.cnodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let children = n.children;
        let mut side = sight_divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 { side = 0; }
        if !self.cross_bsp_node(children[side as usize]) { return false; }
        if side == sight_divline_side(self.t2x, self.t2y, &dl) { return true; }
        self.cross_bsp_node(children[(side ^ 1) as usize])
    }

    fn cross_subsector(&mut self, num: u32) -> bool {
        let ss = &self.subsectors[num as usize];
        let first = ss.firstline as usize;
        let count = ss.numlines as usize;
        let vcnt = self.validcount;
        for i in first..first + count {
            let seg = self.sightsegs[i];
            let li = seg.line as usize;
            let (fs, bs) = (seg.fs, seg.bs);
            let vc = &mut self.line_vc[li];
            if *vc == vcnt { continue; }
            *vc = vcnt;
            let s1 = sight_divline_side(seg.x1, seg.y1, &self.strace);
            let s2 = sight_divline_side(seg.x2, seg.y2, &self.strace);
            if s1 == s2 { continue; }
            let divl = DivLine { x: seg.x1, y: seg.y1, dx: seg.x2.wrapping_sub(seg.x1), dy: seg.y2.wrapping_sub(seg.y1) };
            let s1 = sight_divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = sight_divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 { continue; }
            if seg.solid { return false; }
            let front = &self.sectors[fs as usize];
            let back = &self.sectors[bs as usize];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fdiv(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.st_bottomslope { self.st_bottomslope = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fdiv(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.st_topslope { self.st_topslope = slope; }
            }
            if self.st_topslope <= self.st_bottomslope { return false; }
        }
        true
    }
}

// ---------- iterator callbacks ----------
fn pit_check_thing(g: &mut Game, thing: u32) -> bool {
    let (tflags, tx, ty, tr, ttyp) = { let t = &g.mobjs[thing as usize]; (t.flags, t.x, t.y, t.radius, t.typ) };
    if tflags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 { return true; }
    let tm = g.tmthing;
    let blockdist = tr.wrapping_add(g.mobjs[tm as usize].radius);
    if tx.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || ty.wrapping_sub(g.tmy).wrapping_abs() >= blockdist { return true; }
    if thing == tm { return true; }
    let tmflags_now = g.mobjs[tm as usize].flags;
    if tmflags_now & MF_SKULLFLY != 0 {
        let r = g.p_random();
        let damage = ((r % 8) + 1) * g.mobjinfo[g.mobjs[tm as usize].typ].damage;
        g.damage_mobj(thing, tm, tm, damage);
        let cur = g.tmthing;
        let c = &mut g.mobjs[cur as usize];
        c.flags &= !MF_SKULLFLY;
        c.momx = 0; c.momy = 0; c.momz = 0;
        let ss = g.mobjinfo[c.typ].spawnstate;
        g.set_mobj_state(cur, ss);
        return false;
    }
    if tmflags_now & MF_MISSILE != 0 {
        let (mz, mh, mtarget, mtyp) = { let m = &g.mobjs[tm as usize]; (m.z, m.height, m.target, m.typ) };
        let (tz, th) = (g.mobjs[thing as usize].z, g.mobjs[thing as usize].height);
        if mz > tz.wrapping_add(th) { return true; }
        if mz.wrapping_add(mh) < tz { return true; }
        if mtarget != NIL {
            let ttype = g.mobjs[mtarget as usize].typ;
            if ttype == ttyp || (ttype == mt::MT_HELL_KNIGHT && ttyp == mt::MT_BARON) || (ttype == mt::MT_BARON && ttyp == mt::MT_HELL_KNIGHT) {
                if thing == mtarget { return true; }
                if ttyp != mt::MT_PLAYER && !g.infighting { return false; }
            }
        }
        if tflags & MF_SHOOTABLE == 0 { return tflags & MF_SOLID == 0; }
        let r = g.p_random();
        let damage = ((r % 8) + 1) * g.mobjinfo[mtyp].damage;
        g.damage_mobj(thing, tm, mtarget, damage);
        return false;
    }
    if tflags & MF_SPECIAL != 0 {
        let solid = tflags & MF_SOLID;
        if g.tmflags & MF_PICKUP != 0 { g.touch_special_thing(thing, tm); }
        return solid == 0;
    }
    tflags & MF_SOLID == 0
}

fn pit_check_line(g: &mut Game, ld: u32) -> bool {
    {
        let l = &g.lines[ld as usize];
        if g.tmbbox[BOXRIGHT] <= l.bbox[BOXLEFT] || g.tmbbox[BOXLEFT] >= l.bbox[BOXRIGHT]
            || g.tmbbox[BOXTOP] <= l.bbox[BOXBOTTOM] || g.tmbbox[BOXBOTTOM] >= l.bbox[BOXTOP] { return true; }
    }
    let bb = g.tmbbox;
    if g.box_on_line_side(&bb, ld) != -1 { return true; }
    let l = &g.lines[ld as usize];
    if l.sidenum[1] == -1 { return false; }
    let tm = g.tmthing;
    if g.mobjs[tm as usize].flags & MF_MISSILE == 0 {
        if l.flags & ML_BLOCKING != 0 { return false; }
        if l.flags & ML_BLOCKMONSTERS != 0 && g.mobjs[tm as usize].player < 0 { return false; }
    }
    let special = l.special;
    g.line_opening(ld);
    if g.opentop < g.tmceilingz { g.tmceilingz = g.opentop; g.ceilingline = ld; }
    if g.openbottom > g.tmfloorz { g.tmfloorz = g.openbottom; }
    if g.lowfloor < g.tmdropoffz { g.tmdropoffz = g.lowfloor; }
    if special != 0 {
        let idx = g.numspechit;
        if idx >= 0 && (idx as usize) < g.spechit.len() { g.spechit[idx as usize] = ld; g.spechit.truncate(idx as usize + 1); }
        else { g.spechit.push(ld); }
        g.numspechit += 1;
        let n = g.numspechit;
        if n > 8 {
            let val = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match n {
                9 => g.tmbbox[BOXTOP] = val,
                10 => g.tmbbox[BOXBOTTOM] = val,
                11 => g.tmbbox[BOXLEFT] = val,
                12 => g.tmbbox[BOXRIGHT] = val,
                13 => if g.in_change_sector { g.crushchange = 1; },
                14 => if g.in_change_sector { g.nofit = 0; },
                _ => {}
            }
        }
    }
    true
}

fn pit_stomp_thing(g: &mut Game, thing: u32) -> bool {
    let t = &g.mobjs[thing as usize];
    if t.flags & MF_SHOOTABLE == 0 { return true; }
    let tm = g.tmthing;
    let blockdist = t.radius.wrapping_add(g.mobjs[tm as usize].radius);
    if t.x.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(g.tmy).wrapping_abs() >= blockdist { return true; }
    if thing == tm { return true; }
    if g.mobjs[tm as usize].player < 0 && g.gamemap != 30 { return false; }
    g.damage_mobj(thing, tm, tm, 10000);
    true
}

fn pit_add_line_intercepts(g: &mut Game, ld: u32) -> bool {
    let tr = g.trace;
    let (s1, s2);
    if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
        let l = &g.lines[ld as usize];
        let v1 = &g.vertexes[l.v1 as usize];
        let v2 = &g.vertexes[l.v2 as usize];
        s1 = point_on_divline_side(v1.x, v1.y, &tr);
        s2 = point_on_divline_side(v2.x, v2.y, &tr);
    } else {
        s1 = g.line_side(tr.x, tr.y, ld);
        s2 = g.line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
    }
    if s1 == s2 { return true; }
    let dl = g.line_divline(ld);
    let frac = intercept_vector(&tr, &dl);
    if frac < 0 { return true; }
    g.add_intercept(frac, true, ld);
    true
}

fn pit_add_thing_intercepts(g: &mut Game, thing: u32) -> bool {
    let tr = g.trace;
    let t = &g.mobjs[thing as usize];
    let tracepositive = (tr.dx ^ tr.dy) > 0;
    let (x1, y1, x2, y2);
    if tracepositive {
        x1 = t.x.wrapping_sub(t.radius); y1 = t.y.wrapping_add(t.radius);
        x2 = t.x.wrapping_add(t.radius); y2 = t.y.wrapping_sub(t.radius);
    } else {
        x1 = t.x.wrapping_sub(t.radius); y1 = t.y.wrapping_sub(t.radius);
        x2 = t.x.wrapping_add(t.radius); y2 = t.y.wrapping_add(t.radius);
    }
    let s1 = point_on_divline_side(x1, y1, &tr);
    let s2 = point_on_divline_side(x2, y2, &tr);
    if s1 == s2 { return true; }
    let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
    let frac = intercept_vector(&tr, &dl);
    if frac < 0 { return true; }
    g.add_intercept(frac, false, thing);
    true
}

fn ptr_slide_traverse(g: &mut Game, ic: &Intercept) -> bool {
    let li = ic.d;
    let sm = g.slidemo as usize;
    let blocking;
    if g.lines[li as usize].flags & ML_TWOSIDED == 0 {
        let (x, y) = (g.mobjs[sm].x, g.mobjs[sm].y);
        if g.line_side(x, y, li) != 0 { return true; }
        blocking = true;
    } else {
        g.line_opening(li);
        let m = &g.mobjs[sm];
        blocking = g.openrange < m.height || g.opentop.wrapping_sub(m.z) < m.height || g.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
    }
    if !blocking { return true; }
    if ic.frac < g.bestslidefrac {
        g.bestslidefrac = ic.frac;
        g.bestslideline = li;
    }
    false
}

fn ptr_aim_traverse(g: &mut Game, ic: &Intercept) -> bool {
    if ic.isaline {
        let li = ic.d;
        if g.lines[li as usize].flags & ML_TWOSIDED == 0 { return false; }
        g.line_opening(li);
        if g.openbottom >= g.opentop { return false; }
        let dist = fmul(g.attackrange, ic.frac);
        let l = &g.lines[li as usize];
        let (fdiff, cdiff) = if l.sidenum[1] == -1 { (true, true) } else {
            let f = &g.sectors[l.frontsector as usize];
            let b = &g.sectors[l.backsector as usize];
            (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
        };
        if fdiff {
            let slope = fdiv(g.openbottom.wrapping_sub(g.shootz), dist);
            if slope > g.bottomslope { g.bottomslope = slope; }
        }
        if cdiff {
            let slope = fdiv(g.opentop.wrapping_sub(g.shootz), dist);
            if slope < g.topslope { g.topslope = slope; }
        }
        if g.topslope <= g.bottomslope { return false; }
        return true;
    }
    let th = ic.d;
    if th == g.shootthing { return true; }
    let t = &g.mobjs[th as usize];
    if t.flags & MF_SHOOTABLE == 0 { return true; }
    let dist = fmul(g.attackrange, ic.frac);
    let mut thingtopslope = fdiv(t.z.wrapping_add(t.height).wrapping_sub(g.shootz), dist);
    if thingtopslope < g.bottomslope { return true; }
    let mut thingbottomslope = fdiv(t.z.wrapping_sub(g.shootz), dist);
    if thingbottomslope > g.topslope { return true; }
    if thingtopslope > g.topslope { thingtopslope = g.topslope; }
    if thingbottomslope < g.bottomslope { thingbottomslope = g.bottomslope; }
    g.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
    g.linetarget = th;
    false
}

fn ptr_shoot_traverse(g: &mut Game, ic: &Intercept) -> bool {
    if ic.isaline {
        let li = ic.d;
        if g.lines[li as usize].special != 0 { let st = g.shootthing; g.shoot_special_line(st, li); }
        let mut hit = false;
        if g.lines[li as usize].flags & ML_TWOSIDED == 0 {
            hit = true;
        } else {
            g.line_opening(li);
            let dist = fmul(g.attackrange, ic.frac);
            let l = &g.lines[li as usize];
            let (fdiff, cdiff) = if l.sidenum[1] == -1 { (true, true) } else {
                let f = &g.sectors[l.frontsector as usize];
                let b = &g.sectors[l.backsector as usize];
                (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
            };
            if fdiff {
                let slope = fdiv(g.openbottom.wrapping_sub(g.shootz), dist);
                if slope > g.aimslope { hit = true; }
            }
            if !hit && cdiff {
                let slope = fdiv(g.opentop.wrapping_sub(g.shootz), dist);
                if slope < g.aimslope { hit = true; }
            }
        }
        if !hit { return true; }
        let frac = ic.frac.wrapping_sub(fdiv(4 * FRACUNIT, g.attackrange));
        let x = g.trace.x.wrapping_add(fmul(g.trace.dx, frac));
        let y = g.trace.y.wrapping_add(fmul(g.trace.dy, frac));
        let z = g.shootz.wrapping_add(fmul(g.aimslope, fmul(frac, g.attackrange)));
        let l = &g.lines[li as usize];
        let fs = &g.sectors[l.frontsector as usize];
        if fs.ceilingpic == g.skyflatnum {
            if z > fs.ceilingheight { return false; }
            if l.sidenum[1] != -1 && g.sectors[l.backsector as usize].ceilingpic == g.skyflatnum { return false; }
        }
        g.spawn_puff(x, y, z);
        return false;
    }
    let th = ic.d;
    if th == g.shootthing { return true; }
    let t = &g.mobjs[th as usize];
    if t.flags & MF_SHOOTABLE == 0 { return true; }
    let dist = fmul(g.attackrange, ic.frac);
    let thingtopslope = fdiv(t.z.wrapping_add(t.height).wrapping_sub(g.shootz), dist);
    if thingtopslope < g.aimslope { return true; }
    let thingbottomslope = fdiv(t.z.wrapping_sub(g.shootz), dist);
    if thingbottomslope > g.aimslope { return true; }
    let frac = ic.frac.wrapping_sub(fdiv(10 * FRACUNIT, g.attackrange));
    let x = g.trace.x.wrapping_add(fmul(g.trace.dx, frac));
    let y = g.trace.y.wrapping_add(fmul(g.trace.dy, frac));
    let z = g.shootz.wrapping_add(fmul(g.aimslope, fmul(frac, g.attackrange)));
    if t.flags & MF_NOBLOOD != 0 { g.spawn_puff(x, y, z); } else { let d = g.la_damage; g.spawn_blood(x, y, z, d); }
    if g.la_damage != 0 { let (s, d) = (g.shootthing, g.la_damage); g.damage_mobj(th, s, s, d); }
    false
}

fn ptr_use_traverse(g: &mut Game, ic: &Intercept) -> bool {
    let li = ic.d;
    if g.lines[li as usize].special == 0 {
        g.line_opening(li);
        if g.openrange <= 0 {
            let u = g.usething;
            g.start_sound_mobj(u, sfx::NOWAY);
            return false;
        }
        return true;
    }
    let u = g.usething;
    let (x, y) = (g.mobjs[u as usize].x, g.mobjs[u as usize].y);
    let side = if g.line_side(x, y, li) == 1 { 1 } else { 0 };
    g.use_special_line(u, li, side);
    false
}

fn pit_radius_attack(g: &mut Game, thing: u32) -> bool {
    let t = &g.mobjs[thing as usize];
    if t.flags & MF_SHOOTABLE == 0 { return true; }
    if t.typ == mt::MT_CYBERDEMON || t.typ == mt::MT_SPIDER_MASTERMIND { return true; }
    let bs = &g.mobjs[g.bombspot as usize];
    let dx = t.x.wrapping_sub(bs.x).wrapping_abs();
    let dy = t.y.wrapping_sub(bs.y).wrapping_abs();
    let mut dist = if dx > dy { dx } else { dy };
    dist = dist.wrapping_sub(t.radius) >> FRACBITS;
    if dist < 0 { dist = 0; }
    if dist >= g.bombdamage { return true; }
    let spot = g.bombspot;
    if g.check_sight(thing, spot) {
        let (src, dmg) = (g.bombsource, g.bombdamage);
        g.damage_mobj(thing, spot, src, dmg - dist);
    }
    true
}

fn pit_change_sector(g: &mut Game, thing: u32) -> bool {
    if g.thing_height_clip(thing) { return true; }
    let ti = thing as usize;
    if g.mobjs[ti].health <= 0 {
        g.set_mobj_state(thing, s::S_CRUSHED_REMAINS);
        let t = &mut g.mobjs[ti];
        t.flags &= !MF_SOLID;
        t.height = 0;
        t.radius = 0;
        return true;
    }
    if g.mobjs[ti].flags & MF_DROPPED != 0 { g.remove_mobj(thing); return true; }
    if g.mobjs[ti].flags & MF_SHOOTABLE == 0 { return true; }
    g.nofit = 1;
    if g.crushchange != 0 && g.leveltime & 3 == 0 {
        g.damage_mobj(thing, NIL, NIL, 10);
        let t = &g.mobjs[ti];
        let mo = g.spawn_mobj(t.x, t.y, t.z.wrapping_add(t.height / 2), mt::MT_BLOOD);
        let a = g.p_random(); let b = g.p_random();
        g.mobjs[mo as usize].momx = (a - b) << 12;
        let a = g.p_random(); let b = g.p_random();
        g.mobjs[mo as usize].momy = (a - b) << 12;
    }
    true
}
