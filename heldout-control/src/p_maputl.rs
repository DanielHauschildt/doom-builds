//! Geometry helpers, blockmap iteration, path traversal (p_maputl.c) and
//! line of sight (p_sight.c).
use crate::defs::*;
use crate::game::Game;
use crate::tables::*;

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

pub fn point_on_line_side(x: i32, y: i32, l: &Line) -> usize {
    if l.dx == 0 {
        return if x <= l.v1.x { (l.dy > 0) as usize } else { (l.dy < 0) as usize };
    }
    if l.dy == 0 {
        return if y <= l.v1.y { (l.dx < 0) as usize } else { (l.dx > 0) as usize };
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fmul(l.dy >> 16, dx);
    let right = fmul(dy, l.dx >> 16);
    (right >= left) as usize
}

/// -1 if the box crosses the line, else the side.
pub fn box_on_line_side(b: &[i32; 4], l: &Line) -> i32 {
    let (p1, p2);
    match l.slopetype {
        Slope::Horizontal => {
            let f = l.dx < 0;
            p1 = (b[BOXTOP] > l.v1.y) ^ f;
            p2 = (b[BOXBOTTOM] > l.v1.y) ^ f;
        }
        Slope::Vertical => {
            let f = l.dy < 0;
            p1 = (b[BOXRIGHT] < l.v1.x) ^ f;
            p2 = (b[BOXLEFT] < l.v1.x) ^ f;
        }
        Slope::Positive => {
            p1 = point_on_line_side(b[BOXLEFT], b[BOXTOP], l) != 0;
            p2 = point_on_line_side(b[BOXRIGHT], b[BOXBOTTOM], l) != 0;
        }
        Slope::Negative => {
            p1 = point_on_line_side(b[BOXRIGHT], b[BOXTOP], l) != 0;
            p2 = point_on_line_side(b[BOXLEFT], b[BOXBOTTOM], l) != 0;
        }
    }
    if p1 == p2 { p1 as i32 } else { -1 }
}

fn point_on_divline_side(x: i32, y: i32, l: &Divline) -> usize {
    if l.dx == 0 {
        return if x <= l.x { (l.dy > 0) as usize } else { (l.dy < 0) as usize };
    }
    if l.dy == 0 {
        return if y <= l.y { (l.dx < 0) as usize } else { (l.dx > 0) as usize };
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        return ((l.dy ^ dx) < 0) as usize;
    }
    let left = fmul(l.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, l.dx >> 8);
    (right >= left) as usize
}

fn intercept_vector(v2: &Divline, v1: &Divline) -> i32 {
    let den = fmul(v1.dy >> 8, v2.dx).wrapping_sub(fmul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fmul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fmul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fdiv(num, den)
}

/// P_DivlineSide: 0 front, 1 back, 2 on the line.
fn divline_side(x: i32, y: i32, n: &Divline) -> i32 {
    if n.dx == 0 {
        if x == n.x {
            return 2;
        }
        return if x <= n.x { (n.dy > 0) as i32 } else { (n.dy < 0) as i32 };
    }
    if n.dy == 0 {
        if x == n.y {
            return 2; // sic: compares x with y
        }
        return if y <= n.y { (n.dx < 0) as i32 } else { (n.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    let left = (n.dy >> 16).wrapping_mul(dx >> 16);
    let right = (dy >> 16).wrapping_mul(n.dx >> 16);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

impl Game {
    pub fn line_opening(&mut self, l: usize) {
        let ld = &self.lines[l];
        if ld.sidenum[1] == -1 {
            self.openrange = 0; // single sided line
            return;
        }
        let f = &self.sectors[ld.front];
        let b = &self.sectors[ld.back];
        self.opentop = f.ceilingheight.min(b.ceilingheight);
        if f.floorheight > b.floorheight {
            self.openbottom = f.floorheight;
            self.lowfloor = b.floorheight;
        } else {
            self.openbottom = b.floorheight;
            self.lowfloor = f.floorheight;
        }
        self.openrange = self.opentop - self.openbottom;
    }

    fn block_of(&self, x: i32, y: i32) -> Option<usize> {
        let bx = x.wrapping_sub(self.bmaporgx) >> 23;
        let by = y.wrapping_sub(self.bmaporgy) >> 23;
        (bx >= 0 && bx < self.bmapwidth && by >= 0 && by < self.bmapheight).then(|| (by * self.bmapwidth + bx) as usize)
    }

    pub fn unset_thing_position(&mut self, t: usize) {
        let (snext, sprev, bnext, bprev, flags) =
            (self.m[t].snext, self.m[t].sprev, self.m[t].bnext, self.m[t].bprev, self.m[t].flags);
        if flags & crate::info::MF_NOSECTOR == 0 {
            if snext != NIL {
                self.m[snext].sprev = sprev;
            }
            if sprev != NIL {
                self.m[sprev].snext = snext;
            } else {
                let s = self.subsectors[self.m[t].subsector].sector;
                self.sectors[s].thinglist = snext;
            }
        }
        if flags & crate::info::MF_NOBLOCKMAP == 0 {
            if bnext != NIL {
                self.m[bnext].bprev = bprev;
            }
            if bprev != NIL {
                self.m[bprev].bnext = bnext;
            } else if let Some(b) = self.block_of(self.m[t].x, self.m[t].y) {
                self.blocklinks[b] = bnext;
            }
        }
    }

    pub fn set_thing_position(&mut self, t: usize) {
        let (x, y, flags) = (self.m[t].x, self.m[t].y, self.m[t].flags);
        let ss = self.point_in_subsector(x, y);
        self.m[t].subsector = ss;
        if flags & crate::info::MF_NOSECTOR == 0 {
            let s = self.subsectors[ss].sector;
            let head = self.sectors[s].thinglist;
            self.m[t].sprev = NIL;
            self.m[t].snext = head;
            if head != NIL {
                self.m[head].sprev = t;
            }
            self.sectors[s].thinglist = t;
        }
        if flags & crate::info::MF_NOBLOCKMAP == 0 {
            self.m[t].bprev = NIL;
            if let Some(b) = self.block_of(x, y) {
                let head = self.blocklinks[b];
                self.m[t].bnext = head;
                if head != NIL {
                    self.m[head].bprev = t;
                }
                self.blocklinks[b] = t;
            } else {
                self.m[t].bnext = NIL; // thing is off the map
            }
        }
    }

    pub fn block_lines(&mut self, x: i32, y: i32, f: fn(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let mut p = self.blockmaplump[(4 + y * self.bmapwidth + x) as usize] as isize;
        loop {
            let l = usize::try_from(p).ok().and_then(|p| self.blockmaplump.get(p)).copied().unwrap_or(-1);
            if l == -1 {
                return true;
            }
            p += 1;
            let l = l as u16 as usize;
            if self.lines[l].validcount == self.validcount {
                continue; // line has already been checked
            }
            self.lines[l].validcount = self.validcount;
            if !f(self, l) {
                return false;
            }
        }
    }

    pub fn block_things(&mut self, x: i32, y: i32, f: fn(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let mut t = self.blocklinks[(y * self.bmapwidth + x) as usize];
        while t != NIL {
            if !f(self, t) {
                return false;
            }
            t = self.m[t].bnext;
        }
        true
    }

    fn add_intercept(&mut self, i: Intercept) {
        self.intercepts.push(i);
        if self.intercepts.len() > 128 {
            self.intercepts_overrun(i);
        }
    }

    /// The original intercepts array has 128 entries; further ones overwrite the variables
    /// that follow it in memory (12 bytes per intercept, as three 32 bit words).
    fn intercepts_overrun(&mut self, i: Intercept) {
        let base = (self.intercepts.len() - 1 - 128) as i32 * 12;
        // the third word is a pointer in the original; only its "non-zero" nature matters
        for (k, v) in [i.frac, i.isaline as i32, 0x0100_0000 + i.d as i32].into_iter().enumerate() {
            let loc = base + k as i32 * 4;
            match loc {
                12 => self.lowfloor = v,
                16 => self.openbottom = v,
                20 => self.opentop = v,
                24 => self.openrange = v,
                156 => {}
                160 => self.bulletslope = v,
                176..=215 => {
                    // playerstarts: five 16 bit fields per entry
                    for h in 0..2 {
                        let idx = (loc - 176) / 2 + h;
                        let val = (v >> (16 * h)) as i16 as i32;
                        let s = &mut self.playerstarts[(idx / 5) as usize];
                        match idx % 5 {
                            0 => s.x = val,
                            1 => s.y = val,
                            2 => s.angle = val,
                            3 => s.typ = val,
                            _ => s.options = val,
                        }
                    }
                }
                220 => self.bmapwidth = v,
                228 => self.bmaporgx = v,
                232 => self.bmaporgy = v,
                240 => self.bmapheight = v,
                _ => {}
            }
        }
    }

    fn add_line_intercepts(&mut self, l: usize) -> bool {
        let ld = &self.lines[l];
        let t = self.trace;
        let (s1, s2);
        if t.dx > FU * 16 || t.dy > FU * 16 || t.dx < -FU * 16 || t.dy < -FU * 16 {
            s1 = point_on_divline_side(ld.v1.x, ld.v1.y, &t);
            s2 = point_on_divline_side(ld.v2.x, ld.v2.y, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, ld);
            s2 = point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let frac = intercept_vector(&t, &Divline { x: ld.v1.x, y: ld.v1.y, dx: ld.dx, dy: ld.dy });
        if frac < 0 {
            return true; // behind source
        }
        if self.earlyout && frac < FU && ld.back == NIL {
            return false; // stop checking
        }
        self.add_intercept(Intercept { frac, isaline: true, d: l });
        true
    }

    fn add_thing_intercepts(&mut self, th: usize) -> bool {
        let t = self.trace;
        let m = &self.m[th];
        let r = m.radius;
        let x1 = m.x - r;
        let x2 = m.x + r;
        // check a corner to corner crossection for hit
        let (y1, y2) = if (t.dx ^ t.dy) > 0 { (m.y + r, m.y - r) } else { (m.y - r, m.y + r) };
        if point_on_divline_side(x1, y1, &t) == point_on_divline_side(x2, y2, &t) {
            return true;
        }
        let frac = intercept_vector(&t, &Divline { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 });
        if frac < 0 {
            return true;
        }
        self.add_intercept(Intercept { frac, isaline: false, d: th });
        true
    }

    fn traverse_intercepts(&mut self, f: fn(&mut Game, Intercept) -> bool) -> bool {
        for _ in 0..self.intercepts.len() {
            let mut dist = i32::MAX;
            let mut best = NIL;
            for (i, s) in self.intercepts.iter().enumerate() {
                if s.frac < dist {
                    dist = s.frac;
                    best = i;
                }
            }
            if dist > FU || best == NIL {
                return true; // checked everything in range
            }
            let i = self.intercepts[best];
            if !f(self, i) {
                return false;
            }
            self.intercepts[best].frac = i32::MAX;
        }
        true
    }

    pub fn path_traverse(
        &mut self, mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32, flags: i32, f: fn(&mut Game, Intercept) -> bool,
    ) -> bool {
        self.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        self.intercepts.clear();
        let mask = 128 * FU - 1;
        if x1.wrapping_sub(self.bmaporgx) & mask == 0 {
            x1 += FU; // don't side exactly on a line
        }
        if y1.wrapping_sub(self.bmaporgy) & mask == 0 {
            y1 += FU;
        }
        self.trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.bmaporgx);
        y1 = y1.wrapping_sub(self.bmaporgy);
        x2 = x2.wrapping_sub(self.bmaporgx);
        y2 = y2.wrapping_sub(self.bmaporgy);
        let (xt1, yt1, xt2, yt2) = (x1 >> 23, y1 >> 23, x2 >> 23, y2 >> 23);
        let step = |a1: i32, a2: i32, b1: i32, b2: i32, t1: i32, t2: i32| -> (i32, i32, i32) {
            if t2 > t1 {
                (1, FU - ((a1 >> 7) & (FU - 1)), fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else if t2 < t1 {
                (-1, (a1 >> 7) & (FU - 1), fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else {
                (0, FU, 256 * FU)
            }
        };
        let (mapxstep, partial, ystep) = step(x1, x2, y1, y2, xt1, xt2);
        let mut yintercept = (y1 >> 7).wrapping_add(fmul(partial, ystep));
        let (mapystep, partial, xstep) = step(y1, y2, x1, x2, yt1, yt2);
        let mut xintercept = (x1 >> 7).wrapping_add(fmul(partial, xstep));
        let (mut mapx, mut mapy) = (xt1, yt1);
        // count is present to prevent a round off error from skipping the break
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.block_lines(mapx, mapy, Game::add_line_intercepts) {
                return false; // early out
            }
            if flags & PT_ADDTHINGS != 0 && !self.block_things(mapx, mapy, Game::add_thing_intercepts) {
                return false;
            }
            if mapx == xt2 && mapy == yt2 {
                break;
            }
            if yintercept >> 16 == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if xintercept >> 16 == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        self.traverse_intercepts(f)
    }

    // ---- p_sight ----

    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.subsectors[num];
        for s in ss.firstline..ss.firstline + ss.numlines {
            let seg = self.segs[s];
            let ld = &mut self.lines[seg.line];
            if ld.validcount == self.validcount {
                continue;
            }
            ld.validcount = self.validcount;
            let (v1, v2) = (ld.v1, ld.v2);
            if divline_side(v1.x, v1.y, &self.strace) == divline_side(v2.x, v2.y, &self.strace) {
                continue;
            }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            if divline_side(self.strace.x, self.strace.y, &divl) == divline_side(self.t2x, self.t2y, &divl) {
                continue;
            }
            // stop because it is not two sided anyway
            if ld.back == NIL || ld.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let f = &self.sectors[seg.front];
            let b = &self.sectors[seg.back];
            if f.floorheight == b.floorheight && f.ceilingheight == b.ceilingheight {
                continue; // no wall to block sight with
            }
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.strace, &divl);
            if f.floorheight != b.floorheight {
                let slope = fdiv(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.sightbottom {
                    self.sightbottom = slope;
                }
            }
            if f.ceilingheight != b.ceilingheight {
                let slope = fdiv(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.sighttop {
                    self.sighttop = slope;
                }
            }
            if self.sighttop <= self.sightbottom {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, n: u16) -> bool {
        if n & 0x8000 != 0 {
            return self.cross_subsector(if n == 0xffff { 0 } else { (n & 0x7fff) as usize });
        }
        let node = self.nodes[n as usize];
        let mut side = divline_side(self.strace.x, self.strace.y, &node.d);
        if side == 2 {
            side = 0; // an "on" should cross both sides
        }
        if !self.cross_bsp_node(node.children[side as usize]) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, &node.d) {
            return true; // the line doesn't touch the other side
        }
        self.cross_bsp_node(node.children[side as usize ^ 1])
    }

    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let a = &self.m[t1];
        let b = &self.m[t2];
        let pnum =
            self.subsectors[a.subsector].sector * self.sectors.len() + self.subsectors[b.subsector].sector;
        if self.reject[pnum >> 3] & (1 << (pnum & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.sighttop = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.sightbottom = b.z.wrapping_sub(self.sightzstart);
        self.strace = Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        if self.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        self.cross_bsp_node(self.nodes.len() as u16 - 1)
    }
}
