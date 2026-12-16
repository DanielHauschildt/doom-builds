//! Chapter 05: movement, collision, shots and sight.
use crate::math::*;
use crate::tables::*;
use crate::*;

fn straight_side(x: i32, y: i32, lx: i32, ly: i32, dx: i32, dy: i32) -> Option<usize> {
    if dx == 0 {
        return Some(if x <= lx { (dy > 0) as usize } else { (dy < 0) as usize });
    }
    if dy == 0 {
        return Some(if y <= ly { (dx < 0) as usize } else { (dx > 0) as usize });
    }
    None
}
/// §1.1: 0 front, 1 back.
pub fn side_of_line(x: i32, y: i32, l: &Line) -> usize {
    if let Some(s) = straight_side(x, y, l.x, l.y, l.dx, l.dy) {
        return s;
    }
    let a = fmul(l.dy >> 16, x.wrapping_sub(l.x));
    let b = fmul(y.wrapping_sub(l.y), l.dx >> 16);
    (b >= a) as usize
}
/// §1.2, for a line given as start and lengths.
pub fn side_of_trace(x: i32, y: i32, t: &[i32; 4]) -> usize {
    if let Some(s) = straight_side(x, y, t[0], t[1], t[2], t[3]) {
        return s;
    }
    let dx = x.wrapping_sub(t[0]);
    let dy = y.wrapping_sub(t[1]);
    if (t[3] ^ t[2] ^ dx ^ dy) < 0 {
        return ((t[3] ^ dx) < 0) as usize;
    }
    let a = fmul(t[3] >> 8, dx >> 8);
    let b = fmul(dy >> 8, t[2] >> 8);
    (b >= a) as usize
}
/// §1.3
pub fn side_of_node(x: i32, y: i32, n: &Node) -> usize {
    if let Some(s) = straight_side(x, y, n.x, n.y, n.dx, n.dy) {
        return s;
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        return ((n.dy ^ dx) < 0) as usize;
    }
    let a = fmul(n.dy >> 16, dx);
    let b = fmul(dy, n.dx >> 16);
    (b >= a) as usize
}
/// §1.4
pub fn crossing(trace: &[i32; 4], l: &[i32; 4]) -> i32 {
    let den = fmul(l[3] >> 8, trace[2]).wrapping_sub(fmul(l[2] >> 8, trace[3]));
    if den == 0 {
        return 0;
    }
    let num = fmul(l[0].wrapping_sub(trace[0]) >> 8, l[3]).wrapping_add(fmul(trace[1].wrapping_sub(l[1]) >> 8, l[2]));
    fdiv(num, den)
}
/// §13.3: 0 front, 1 back, 2 on the line.
fn sight_side(x: i32, y: i32, l: &[i32; 4]) -> i32 {
    if l[2] == 0 {
        if x == l[0] {
            return 2;
        }
        return if x <= l[0] { (l[3] > 0) as i32 } else { (l[3] < 0) as i32 };
    }
    if l[3] == 0 {
        if x == l[1] {
            return 2;
        }
        return if y <= l[1] { (l[2] < 0) as i32 } else { (l[2] > 0) as i32 };
    }
    let dx = x.wrapping_sub(l[0]);
    let dy = y.wrapping_sub(l[1]);
    let a = (l[3] >> 16).wrapping_mul(dx >> 16);
    let b = (dy >> 16).wrapping_mul(l[2] >> 16);
    if b < a {
        0
    } else if a == b {
        2
    } else {
        1
    }
}
impl Line {
    pub fn vec(&self) -> [i32; 4] {
        [self.x, self.y, self.dx, self.dy]
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Trav { Aim, Shoot, Use, Slide, Use12 }

impl Game {
    /// §1.5
    pub fn opening(&mut self, li: usize) {
        let l = &self.lines[li];
        if l.back < 0 {
            self.tm.openrange = 0;
            return;
        }
        let (f, b) = (&self.sectors[l.front as usize], &self.sectors[l.back as usize]);
        self.tm.opentop = f.ceil.min(b.ceil);
        self.tm.openbottom = f.floor.max(b.floor);
        self.tm.lowfloor = f.floor.min(b.floor);
        self.tm.openrange = self.tm.opentop.wrapping_sub(self.tm.openbottom);
    }
    pub fn cell(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.bmw || y >= self.bmh {
            return None;
        }
        Some(y.wrapping_mul(self.bmw).wrapping_add(x) as usize)
    }
    #[inline]
    pub fn bx(&self, x: i32) -> i32 {
        x.wrapping_sub(self.bmorgx) >> 23
    }
    #[inline]
    pub fn by(&self, y: i32) -> i32 {
        y.wrapping_sub(self.bmorgy) >> 23
    }
    /// §2: takes an object out of its lists.
    pub fn unlink(&mut self, m: Id) {
        let o = self.obj[m];
        if o.flags & MF_NOT_IN_SECTOR_LIST == 0 {
            if o.snext != NIL {
                self.obj[o.snext].sprev = o.sprev;
            }
            if o.sprev != NIL {
                self.obj[o.sprev].snext = o.snext;
            } else {
                self.sectors[o.sector as usize].things = o.snext;
            }
        }
        if o.flags & MF_NOT_IN_BLOCKMAP == 0 {
            if o.bnext != NIL {
                self.obj[o.bnext].bprev = o.bprev;
            }
            if o.bprev != NIL {
                self.obj[o.bprev].bnext = o.bnext;
            } else if let Some(c) = self.cell(self.bx(o.x), self.by(o.y)) {
                if let Some(b) = self.blocklinks.get_mut(c) {
                    *b = o.bnext;
                }
            }
        }
    }
    pub fn link(&mut self, m: Id) {
        let (x, y, flags) = (self.obj[m].x, self.obj[m].y, self.obj[m].flags);
        let ss = self.subsector_at(x, y);
        let sec = self.ssecs[ss].sector;
        self.obj[m].sub = ss as u32;
        self.obj[m].sector = sec;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let head = self.sectors[sec as usize].things;
            self.obj[m].sprev = NIL;
            self.obj[m].snext = head;
            if head != NIL {
                self.obj[head].sprev = m;
            }
            self.sectors[sec as usize].things = m;
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            self.obj[m].bprev = NIL;
            self.obj[m].bnext = NIL;
            if let Some(c) = self.cell(self.bx(x), self.by(y)) {
                if c < self.blocklinks.len() {
                    let head = self.blocklinks[c];
                    self.obj[m].bnext = head;
                    if head != NIL {
                        self.obj[head].bprev = m;
                    }
                    self.blocklinks[c] = m;
                }
            }
        }
    }
    /// Line numbers of a cell, as a range of the blockmap.
    fn cell_list(&self, c: usize) -> usize {
        self.blockmap.get(4 + c).map_or(usize::MAX, |&o| o as u16 as usize)
    }
    fn cell_head(&self, x: i32, y: i32) -> Id {
        self.cell(x, y).and_then(|c| self.blocklinks.get(c).copied()).unwrap_or(NIL)
    }

    // ---- §3 position check ----
    pub fn begin_check(&mut self, m: Id, x: i32, y: i32) {
        let (r, fl) = (self.obj[m].radius, self.obj[m].flags);
        let s = self.sector_at(x, y);
        let t = &mut self.tm;
        t.thing = m;
        t.flags = fl;
        t.x = x;
        t.y = y;
        t.bbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        t.ceilingline = -1;
        t.floorz = self.sectors[s].floor;
        t.dropoffz = t.floorz;
        t.ceilingz = self.sectors[s].ceil;
        t.numspec = 0;
        self.valid = self.valid.wrapping_add(1);
    }
    pub fn check_position(&mut self, m: Id, x: i32, y: i32) -> bool {
        self.begin_check(m, x, y);
        if self.tm.flags & MF_NO_CLIPPING != 0 {
            return true;
        }
        let bb = self.tm.bbox;
        let w = 32 * U;
        let (xl, xh) = (self.bx(bb[LEFT].wrapping_sub(w)), self.bx(bb[RIGHT].wrapping_add(w)));
        let (yl, yh) = (self.by(bb[BOTTOM].wrapping_sub(w)), self.by(bb[TOP].wrapping_add(w)));
        for bx in xl..=xh {
            for by in yl..=yh {
                let mut o = self.cell_head(bx, by);
                while o != NIL {
                    if !self.touch_thing(o) {
                        return false;
                    }
                    o = self.obj[o].bnext;
                }
            }
        }
        let (xl, xh) = (self.bx(bb[LEFT]), self.bx(bb[RIGHT]));
        let (yl, yh) = (self.by(bb[BOTTOM]), self.by(bb[TOP]));
        let v = self.valid;
        for bx in xl..=xh {
            for by in yl..=yh {
                let Some(c) = self.cell(bx, by) else { continue };
                let mut p = self.cell_list(c);
                while let Some(&l) = self.blockmap.get(p) {
                    if l == -1 {
                        break;
                    }
                    let l = l as u16 as usize;
                    p += 1;
                    if l >= self.lines.len() || self.lines[l].valid == v {
                        continue;
                    }
                    self.lines[l].valid = v;
                    if !self.touch_line(l) {
                        return false;
                    }
                }
            }
        }
        true
    }
    /// §3.2. False: blocked.
    fn touch_thing(&mut self, o: Id) -> bool {
        let t = self.obj[o];
        if t.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let me = self.tm.thing;
        let c = self.obj[me];
        let bd = t.radius.wrapping_add(c.radius);
        if t.x.wrapping_sub(self.tm.x).wrapping_abs() >= bd || t.y.wrapping_sub(self.tm.y).wrapping_abs() >= bd {
            return true;
        }
        if o == me {
            return true;
        }
        if self.tm.flags & MF_CHARGING != 0 {
            let dmg = self.roll(8, self.info[c.typ as usize].damage);
            self.damage(o, me, me, dmg);
            // The checked object can be another one now (§0.2).
            let me = self.tm.thing;
            let q = &mut self.obj[me];
            q.flags &= !MF_CHARGING;
            q.momx = 0;
            q.momy = 0;
            q.momz = 0;
            let s = self.info[q.typ as usize].spawn;
            self.set_state(me, s);
            return false;
        }
        if self.tm.flags & MF_MISSILE != 0 {
            if c.z > t.z.wrapping_add(t.height) || c.z.wrapping_add(c.height) < t.z {
                return true;
            }
            if c.target != NIL {
                let st = self.obj[c.target].typ;
                if st == t.typ || (st == MT_HELL_KNIGHT && t.typ == MT_BARON) || (st == MT_BARON && t.typ == MT_HELL_KNIGHT) {
                    if o == c.target {
                        return true;
                    }
                    if t.typ != MT_PLAYER {
                        return false;
                    }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 {
                return t.flags & MF_SOLID == 0;
            }
            let dmg = self.roll(8, self.info[c.typ as usize].damage);
            self.damage(o, me, c.target, dmg);
            return false;
        }
        if t.flags & MF_PICKUP != 0 {
            if self.tm.flags & MF_PICKS_UP_ITEMS != 0 {
                self.touch_item(o, me);
            }
            return t.flags & MF_SOLID == 0;
        }
        t.flags & MF_SOLID == 0
    }
    /// §3.3. False: blocked.
    fn touch_line(&mut self, li: usize) -> bool {
        let bb = self.tm.bbox;
        let l = self.lines[li];
        if bb[RIGHT] <= l.bbox[LEFT] || bb[LEFT] >= l.bbox[RIGHT] || bb[TOP] <= l.bbox[BOTTOM] || bb[BOTTOM] >= l.bbox[TOP] {
            return true;
        }
        if box_on_line_side(&bb, &l) != -1 {
            return true;
        }
        if l.back < 0 {
            return false;
        }
        if self.obj[self.tm.thing].flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if self.obj[self.tm.thing].player < 0 && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.opening(li);
        let t = &mut self.tm;
        if t.opentop < t.ceilingz {
            t.ceilingz = t.opentop;
            t.ceilingline = li as i32;
        }
        if t.openbottom > t.floorz {
            t.floorz = t.openbottom;
        }
        if t.lowfloor < t.dropoffz {
            t.dropoffz = t.lowfloor;
        }
        if l.special != 0 {
            let n = t.numspec.max(0) as usize;
            if t.spechit.len() <= n {
                t.spechit.resize(n + 1, 0);
            }
            t.spechit[n] = li as u32;
            t.numspec = n as i32 + 1;
            if n >= 8 {
                // §14.1
                let v = 0x01C0_9C98i32.wrapping_add((li as i32).wrapping_mul(62));
                match n {
                    8 => t.bbox[TOP] = v,
                    9 => t.bbox[BOTTOM] = v,
                    10 => t.bbox[LEFT] = v,
                    11 => t.bbox[RIGHT] = v,
                    12 if t.squeezing => t.crush = true,
                    13 if t.squeezing => t.nofit = false,
                    _ => {}
                }
            }
        }
        true
    }

    // ---- §4 moving ----
    pub fn try_move(&mut self, m: Id, x: i32, y: i32) -> bool {
        self.tm.floatok = false;
        if !self.check_position(m, x, y) {
            return false;
        }
        let o = self.obj[m];
        if o.flags & MF_NO_CLIPPING == 0 {
            let t = &self.tm;
            if t.ceilingz.wrapping_sub(t.floorz) < o.height {
                return false;
            }
            self.tm.floatok = true;
            let t = &self.tm;
            if o.flags & MF_TELEPORTING == 0 {
                if t.ceilingz.wrapping_sub(o.z) < o.height {
                    return false;
                }
                if t.floorz.wrapping_sub(o.z) > 24 * U {
                    return false;
                }
            }
            if o.flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && t.floorz.wrapping_sub(t.dropoffz) > 24 * U {
                return false;
            }
        }
        self.unlink(m);
        let (oldx, oldy) = (o.x, o.y);
        let q = &mut self.obj[m];
        q.floorz = self.tm.floorz;
        q.ceilingz = self.tm.ceilingz;
        q.x = x;
        q.y = y;
        self.link(m);
        if self.obj[m].flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            while self.tm.numspec > 0 {
                self.tm.numspec -= 1;
                let li = self.tm.spechit[self.tm.numspec as usize] as usize;
                let l = self.lines[li];
                let side = side_of_line(self.obj[m].x, self.obj[m].y, &l);
                let old = side_of_line(oldx, oldy, &l);
                if side != old && l.special != 0 {
                    self.cross_line(li, old, m);
                }
            }
            self.tm.numspec = -1;
        }
        true
    }

    // ---- §5 teleport placement ----
    pub fn teleport_move(&mut self, m: Id, x: i32, y: i32) -> bool {
        self.begin_check(m, x, y);
        let bb = self.tm.bbox;
        let w = 32 * U;
        let (xl, xh) = (self.bx(bb[LEFT].wrapping_sub(w)), self.bx(bb[RIGHT].wrapping_add(w)));
        let (yl, yh) = (self.by(bb[BOTTOM].wrapping_sub(w)), self.by(bb[TOP].wrapping_add(w)));
        for bx in xl..=xh {
            for by in yl..=yh {
                let mut o = self.cell_head(bx, by);
                while o != NIL {
                    let t = self.obj[o];
                    let c = &self.obj[self.tm.thing];
                    let bd = t.radius.wrapping_add(c.radius);
                    if t.flags & MF_SHOOTABLE != 0
                        && t.x.wrapping_sub(self.tm.x).wrapping_abs() < bd
                        && t.y.wrapping_sub(self.tm.y).wrapping_abs() < bd
                        && o != self.tm.thing
                    {
                        if c.player < 0 && self.map != 30 {
                            return false;
                        }
                        let me = self.tm.thing;
                        self.damage(o, me, me, 10000);
                    }
                    o = self.obj[o].bnext;
                }
            }
        }
        self.unlink(m);
        let q = &mut self.obj[m];
        q.floorz = self.tm.floorz;
        q.ceilingz = self.tm.ceilingz;
        q.x = x;
        q.y = y;
        self.link(m);
        true
    }

    // ---- §6 sliding ----
    pub fn slide_move(&mut self, m: Id) {
        self.tm.slidemo = m;
        for _ in 0..2 {
            let o = self.obj[m];
            let r = o.radius;
            let (lx, tx) = if o.momx > 0 { (o.x + r, o.x - r) } else { (o.x - r, o.x + r) };
            let (ly, ty) = if o.momy > 0 { (o.y + r, o.y - r) } else { (o.y - r, o.y + r) };
            self.tm.bestfrac = U + 1;
            for (x, y) in [(lx, ly), (tx, ly), (lx, ty)] {
                self.traverse(x, y, x.wrapping_add(o.momx), y.wrapping_add(o.momy), false, Trav::Slide);
            }
            if self.tm.bestfrac == U + 1 {
                break;
            }
            let f = self.tm.bestfrac.wrapping_sub(0x800);
            if f > 0 {
                let nx = o.x.wrapping_add(fmul(o.momx, f));
                let ny = o.y.wrapping_add(fmul(o.momy, f));
                if !self.try_move(m, nx, ny) {
                    break;
                }
            }
            let rem = (U - self.tm.bestfrac).min(U);
            if rem <= 0 {
                return;
            }
            let q = self.obj[m];
            let mut rx = fmul(q.momx, rem);
            let mut ry = fmul(q.momy, rem);
            let l = self.lines[self.tm.bestline as usize];
            match l.slope {
                Slope::Horizontal => ry = 0,
                Slope::Vertical => rx = 0,
                _ => {
                    let mut la = point_to_angle(0, 0, l.dx, l.dy);
                    if side_of_line(q.x, q.y, &l) == 1 {
                        la = la.wrapping_add(ANG180);
                    }
                    let mut d = point_to_angle(0, 0, rx, ry).wrapping_sub(la);
                    if d > ANG180 {
                        d = d.wrapping_add(ANG180);
                    }
                    let nl = fmul(approx_dist(rx, ry), cosine(d));
                    rx = fmul(nl, cosine(la));
                    ry = fmul(nl, sine(la));
                }
            }
            self.obj[m].momx = rx;
            self.obj[m].momy = ry;
            let q = self.obj[m];
            if self.try_move(m, q.x.wrapping_add(rx), q.y.wrapping_add(ry)) {
                return;
            }
        }
        // stairstep
        let q = self.obj[m];
        if !self.try_move(m, q.x, q.y.wrapping_add(q.momy)) {
            let q = self.obj[m];
            self.try_move(m, q.x.wrapping_add(q.momx), q.y);
        }
    }
    fn slide_line(&mut self, i: &Intercept) -> bool {
        let li = i.idx as usize;
        let l = self.lines[li];
        let o = self.obj[self.tm.slidemo];
        if l.flags & ML_TWOSIDED == 0 {
            if side_of_line(o.x, o.y, &l) == 1 {
                return true;
            }
        } else {
            self.opening(li);
            let t = &self.tm;
            if t.openrange >= o.height && t.opentop.wrapping_sub(o.z) >= o.height && t.openbottom.wrapping_sub(o.z) <= 24 * U {
                return true;
            }
        }
        if i.frac < self.tm.bestfrac {
            self.tm.bestfrac = i.frac;
            self.tm.bestline = li as i32;
        }
        false
    }

    // ---- §7 traces ----
    pub fn traverse(&mut self, mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32, things: bool, f: Trav) {
        self.valid = self.valid.wrapping_add(1);
        self.icept.clear();
        if x1.wrapping_sub(self.bmorgx) & 0x7F_FFFF == 0 {
            x1 = x1.wrapping_add(U);
        }
        if y1.wrapping_sub(self.bmorgy) & 0x7F_FFFF == 0 {
            y1 = y1.wrapping_add(U);
        }
        self.tm.trace = [x1, y1, x2.wrapping_sub(x1), y2.wrapping_sub(y1)];
        x1 = x1.wrapping_sub(self.bmorgx);
        y1 = y1.wrapping_sub(self.bmorgy);
        x2 = x2.wrapping_sub(self.bmorgx);
        y2 = y2.wrapping_sub(self.bmorgy);
        let (xt1, yt1, xt2, yt2) = (x1 >> 23, y1 >> 23, x2 >> 23, y2 >> 23);
        let guide = |a1: i32, a2: i32, at1: i32, at2: i32, b1: i32, b2: i32| -> (i32, i32, i32) {
            let fr = (a1 >> 7) & 0xFFFF;
            let (step, part, rate) = if at2 > at1 {
                (1, U - fr, fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else if at2 < at1 {
                (-1, fr, fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else {
                (0, U, 256 * U)
            };
            (step, (b1 >> 7).wrapping_add(fmul(part, rate)), rate)
        };
        let (sx, mut yi, ystep) = guide(x1, x2, xt1, xt2, y1, y2);
        let (sy, mut xi, xstep) = guide(y1, y2, yt1, yt2, x1, x2);
        let (mut mx, mut my) = (xt1, yt1);
        for _ in 0..64 {
            self.cell_lines(mx, my);
            if things {
                let mut o = self.cell_head(mx, my);
                while o != NIL {
                    self.cross_thing(o);
                    o = self.obj[o].bnext;
                }
            }
            if mx == xt2 && my == yt2 {
                break;
            }
            if yi >> 16 == my {
                yi = yi.wrapping_add(ystep);
                mx += sx;
            } else if xi >> 16 == mx {
                xi = xi.wrapping_add(xstep);
                my += sy;
            }
        }
        let mut ic = std::mem::take(&mut self.icept);
        ic.sort_by_key(|i| i.frac);
        for i in ic.iter() {
            if i.frac > U {
                break;
            }
            let go = match f {
                Trav::Slide => self.slide_line(i),
                Trav::Aim => self.aim_at(i),
                Trav::Shoot => self.shoot_at(i),
                Trav::Use => self.use_at(i),
                Trav::Use12 => true,
            };
            if !go {
                break;
            }
        }
        self.icept = ic;
    }
    fn cell_lines(&mut self, bx: i32, by: i32) {
        let Some(c) = self.cell(bx, by) else { return };
        let mut p = self.cell_list(c);
        let t = self.tm.trace;
        // version 1.2 uses this walk for sight, with its own tests (chapter 16 §16.5.9)
        let sight = self.tm.sight12;
        if sight && self.tm.blocked {
            return;
        }
        let long = sight || t[2] > 16 * U || t[3] > 16 * U || t[2] < -16 * U || t[3] < -16 * U;
        while let Some(&l) = self.blockmap.get(p) {
            if l == -1 {
                break;
            }
            let li = l as u16 as usize;
            p += 1;
            if li >= self.lines.len() || self.lines[li].valid == self.valid {
                continue;
            }
            self.lines[li].valid = self.valid;
            let l = self.lines[li];
            let (a, b) = if long {
                let v2 = self.verts[l.v2 as usize];
                (side_of_trace(l.x, l.y, &t), side_of_trace(v2.x, v2.y, &t))
            } else {
                (side_of_line(t[0], t[1], &l), side_of_line(t[0].wrapping_add(t[2]), t[1].wrapping_add(t[3]), &l))
            };
            if a == b {
                continue;
            }
            if sight {
                let d = l.vec();
                if side_of_trace(t[0], t[1], &d) == side_of_trace(t[0].wrapping_add(t[2]), t[1].wrapping_add(t[3]), &d) {
                    continue;
                }
                if l.back < 0 {
                    self.tm.blocked = true;
                    return;
                }
            }
            let frac = crossing(&t, &l.vec());
            if frac >= 0 || sight {
                self.add_crossing(Intercept { frac, line: true, idx: li as u32 });
            }
        }
    }
    fn cross_thing(&mut self, o: Id) {
        let t = self.tm.trace;
        let m = &self.obj[o];
        let r = m.radius;
        let (x1, x2) = (m.x.wrapping_sub(r), m.x.wrapping_add(r));
        let (y1, y2) =
            if (t[2] ^ t[3]) > 0 { (m.y.wrapping_add(r), m.y.wrapping_sub(r)) } else { (m.y.wrapping_sub(r), m.y.wrapping_add(r)) };
        if side_of_trace(x1, y1, &t) == side_of_trace(x2, y2, &t) {
            return;
        }
        let frac = crossing(&t, &[x1, y1, x2.wrapping_sub(x1), y2.wrapping_sub(y1)]);
        if frac >= 0 {
            self.add_crossing(Intercept { frac, line: false, idx: o });
        }
    }
    fn add_crossing(&mut self, i: Intercept) {
        self.icept.push(i);
        let n = self.icept.len();
        if n <= 130 {
            return;
        }
        // §14.2
        let kind = i.line as i32;
        let (low, high) = (i.frac as i16, (i.frac >> 16) as i16);
        let k16 = kind as i16;
        match n {
            131 => self.tm.openbottom = kind,
            143 => self.tm.bulletslope = kind,
            145 => {
                let s = &mut self.playerstarts[0];
                s.angle = low;
                s.typ = high;
                s.options = k16;
                self.playerstarts[1].x = 0;
            }
            146 => {
                self.playerstarts[1].typ = low;
                self.playerstarts[1].options = high;
                self.playerstarts[2].x = k16;
                self.playerstarts[2].y = 0;
            }
            147 => {
                self.playerstarts[2].options = low;
                let s = &mut self.playerstarts[3];
                s.x = high;
                s.y = k16;
                s.angle = 0;
            }
            148 => self.bmw = kind,
            149 => {
                self.bmorgx = i.frac;
                self.bmorgy = kind;
            }
            150 => self.bmh = i.frac,
            _ => {}
        }
    }

    // ---- §8 aiming, §9 shots ----
    fn shooter(&self, m: Id) -> (i32, i32, i32, i32) {
        if m == NIL { (0, 0, 0, 0) } else { (self.obj[m].x, self.obj[m].y, self.obj[m].z, self.obj[m].height) }
    }
    pub fn aim(&mut self, m: Id, angle: u32, range: i32) -> i32 {
        let (x, y, z, h) = self.shooter(m);
        self.tm.shooter = m;
        let x2 = x.wrapping_add((range >> 16).wrapping_mul(cosine(angle)));
        let y2 = y.wrapping_add((range >> 16).wrapping_mul(sine(angle)));
        self.tm.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * U);
        self.tm.topslope = 40960;
        self.tm.bottomslope = -40960;
        self.tm.attackrange = range;
        self.tm.linetarget = NIL;
        self.traverse(x, y, x2, y2, true, Trav::Aim);
        if self.tm.linetarget != NIL { self.tm.aimslope } else { 0 }
    }
    fn aim_at(&mut self, i: &Intercept) -> bool {
        let dist = fmul(self.tm.attackrange, i.frac);
        if i.line {
            let l = self.lines[i.idx as usize];
            if l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.opening(i.idx as usize);
            if self.tm.openbottom >= self.tm.opentop {
                return false;
            }
            let (df, dc) = self.differ(&l);
            if df {
                let s = fdiv(self.tm.openbottom.wrapping_sub(self.tm.shootz), dist);
                self.tm.bottomslope = self.tm.bottomslope.max(s);
            }
            if dc {
                let s = fdiv(self.tm.opentop.wrapping_sub(self.tm.shootz), dist);
                self.tm.topslope = self.tm.topslope.min(s);
            }
            return self.tm.topslope > self.tm.bottomslope;
        }
        if i.idx == self.tm.shooter {
            return true;
        }
        let o = self.obj[i.idx];
        if o.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let mut top = fdiv(o.z.wrapping_add(o.height).wrapping_sub(self.tm.shootz), dist);
        if top < self.tm.bottomslope {
            return true;
        }
        let mut bot = fdiv(o.z.wrapping_sub(self.tm.shootz), dist);
        if bot > self.tm.topslope {
            return true;
        }
        top = top.min(self.tm.topslope);
        bot = bot.max(self.tm.bottomslope);
        self.tm.aimslope = top.wrapping_add(bot) / 2;
        self.tm.linetarget = i.idx;
        false
    }
    /// Whether the floors and the ceilings on both sides differ.
    fn differ(&self, l: &Line) -> (bool, bool) {
        if l.back < 0 {
            return (true, true);
        }
        let (f, b) = (&self.sectors[l.front as usize], &self.sectors[l.back as usize]);
        (f.floor != b.floor, f.ceil != b.ceil)
    }
    pub fn shoot(&mut self, m: Id, angle: u32, range: i32, slope: i32, damage: i32) {
        let (x, y, z, h) = self.shooter(m);
        self.tm.shooter = m;
        self.tm.damage = damage;
        let x2 = x.wrapping_add((range >> 16).wrapping_mul(cosine(angle)));
        let y2 = y.wrapping_add((range >> 16).wrapping_mul(sine(angle)));
        self.tm.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * U);
        self.tm.attackrange = range;
        self.tm.aimslope = slope;
        self.traverse(x, y, x2, y2, true, Trav::Shoot);
    }
    fn hit_point(&self, frac: i32, back: i32) -> (i32, i32, i32) {
        let f = frac.wrapping_sub(fdiv(back * U, self.tm.attackrange));
        let t = &self.tm.trace;
        (
            t[0].wrapping_add(fmul(t[2], f)),
            t[1].wrapping_add(fmul(t[3], f)),
            self.tm.shootz.wrapping_add(fmul(self.tm.aimslope, fmul(f, self.tm.attackrange))),
        )
    }
    fn shoot_at(&mut self, i: &Intercept) -> bool {
        let dist = fmul(self.tm.attackrange, i.frac);
        if i.line {
            let li = i.idx as usize;
            if self.lines[li].special != 0 {
                self.shoot_line(self.tm.shooter, li);
            }
            let l = self.lines[li];
            let mut hit = l.flags & ML_TWOSIDED == 0;
            if !hit {
                self.opening(li);
                let (df, dc) = self.differ(&l);
                hit = df && fdiv(self.tm.openbottom.wrapping_sub(self.tm.shootz), dist) > self.tm.aimslope
                    || dc && fdiv(self.tm.opentop.wrapping_sub(self.tm.shootz), dist) < self.tm.aimslope;
            }
            if !hit {
                return true;
            }
            let (x, y, z) = self.hit_point(i.frac, 4);
            let f = &self.sectors[l.front as usize];
            let sky = self.res.sky_flat;
            if f.ceilpic == sky {
                if z > f.ceil {
                    return false;
                }
                if l.back >= 0 && self.sectors[l.back as usize].ceilpic == sky {
                    return false;
                }
            }
            self.puff(x, y, z);
            return false;
        }
        if i.idx == self.tm.shooter {
            return true;
        }
        let o = self.obj[i.idx];
        if o.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if fdiv(o.z.wrapping_add(o.height).wrapping_sub(self.tm.shootz), dist) < self.tm.aimslope {
            return true;
        }
        if fdiv(o.z.wrapping_sub(self.tm.shootz), dist) > self.tm.aimslope {
            return true;
        }
        let (x, y, z) = self.hit_point(i.frac, 10);
        if o.flags & MF_NO_BLOOD != 0 {
            self.puff(x, y, z);
        } else {
            self.blood(x, y, z, self.tm.damage);
        }
        if self.tm.damage != 0 {
            self.damage(i.idx, self.tm.shooter, self.tm.shooter, self.tm.damage);
        }
        false
    }

    // ---- §10 using ----
    pub fn use_lines(&mut self, p: usize) {
        let m = self.players[p].mo;
        let o = self.obj[m];
        self.tm.shooter = m;
        let x2 = o.x.wrapping_add(64i32.wrapping_mul(cosine(o.angle)));
        let y2 = o.y.wrapping_add(64i32.wrapping_mul(sine(o.angle)));
        self.traverse(o.x, o.y, x2, y2, false, Trav::Use);
    }
    fn use_at(&mut self, i: &Intercept) -> bool {
        let li = i.idx as usize;
        let m = self.tm.shooter;
        if self.lines[li].special == 0 {
            self.opening(li);
            if self.tm.openrange <= 0 {
                self.sound(crate::sound::Src::Obj(m), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let side = side_of_line(self.obj[m].x, self.obj[m].y, &self.lines[li]);
        self.use_special_line(m, li, side);
        false
    }

    // ---- §11 blasts ----
    pub fn blast(&mut self, spot: Id, source: Id, damage: i32) {
        let d = damage.wrapping_shl(16);
        let (sx, sy) = (self.obj[spot].x, self.obj[spot].y);
        let (xl, xh) = (self.bx(sx.wrapping_sub(d)), self.bx(sx.wrapping_add(d)));
        let (yl, yh) = (self.by(sy.wrapping_sub(d)), self.by(sy.wrapping_add(d)));
        for by in yl..=yh {
            for bx in xl..=xh {
                let mut o = self.cell_head(bx, by);
                while o != NIL {
                    let t = self.obj[o];
                    if t.flags & MF_SHOOTABLE != 0 && t.typ != MT_CYBERDEMON && t.typ != MT_SPIDER_MASTERMIND {
                        let s = self.obj[spot];
                        let dx = t.x.wrapping_sub(s.x).wrapping_abs();
                        let dy = t.y.wrapping_sub(s.y).wrapping_abs();
                        let dist = (dx.max(dy).wrapping_sub(t.radius) >> 16).max(0);
                        if dist < damage && self.sight(o, spot) {
                            self.damage(o, spot, source, damage - dist);
                        }
                    }
                    o = self.obj[o].bnext;
                }
            }
        }
    }

    // ---- §12 moving floors and ceilings ----
    /// True: something doesn't fit.
    pub fn squeeze(&mut self, sector: usize, crush: bool) -> bool {
        self.tm.nofit = false;
        self.tm.crush = crush;
        let bb = self.sectors[sector].blockbox;
        for x in bb[LEFT]..=bb[RIGHT] {
            for y in bb[BOTTOM]..=bb[TOP] {
                let mut o = self.cell_head(x, y);
                while o != NIL {
                    self.squeeze_thing(o);
                    o = self.obj[o].bnext;
                }
            }
        }
        self.tm.nofit
    }
    fn squeeze_thing(&mut self, m: Id) {
        let o = self.obj[m];
        let onfloor = o.z == o.floorz;
        self.tm.squeezing = true;
        self.check_position(m, o.x, o.y);
        self.tm.squeezing = false;
        let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
        let q = &mut self.obj[m];
        q.floorz = fz;
        q.ceilingz = cz;
        if onfloor {
            q.z = fz;
        } else if q.z.wrapping_add(q.height) > cz {
            q.z = cz.wrapping_sub(q.height);
        }
        if cz.wrapping_sub(fz) >= q.height {
            return;
        }
        if q.health <= 0 {
            self.set_state(m, S_CRUSHED_REMAINS);
            let v12 = self.version < Version::V15;
            let q = &mut self.obj[m];
            if !v12 {
                q.flags &= !MF_SOLID;
            }
            q.height = 0;
            q.radius = 0;
            return;
        }
        if q.flags & MF_DROPPED != 0 {
            self.remove(m);
            return;
        }
        if q.flags & MF_SHOOTABLE == 0 {
            return;
        }
        self.tm.nofit = true;
        if self.tm.crush && self.leveltime & 3 == 0 {
            self.damage(m, NIL, NIL, 10);
            let o = self.obj[m];
            let b = self.spawn(o.x, o.y, o.z.wrapping_add(o.height / 2), MT_BLOOD);
            let mx = self.spread(12);
            self.obj[b].momx = mx;
            let my = self.spread(12);
            self.obj[b].momy = my;
        }
    }

    // ---- §13 sight ----
    pub fn sight(&mut self, a: Id, b: Id) -> bool {
        let (o1, o2) = (self.obj[a], self.obj[b]);
        let n = o1.sector as usize * self.sectors.len() + o2.sector as usize;
        if self.reject.get(n >> 3).is_some_and(|r| r & (1 << (n & 7)) != 0) {
            return false;
        }
        let eye = o1.z.wrapping_add(o1.height).wrapping_sub(o1.height >> 2);
        let top = o2.z.wrapping_add(o2.height).wrapping_sub(eye);
        let bot = o2.z.wrapping_sub(eye);
        self.valid = self.valid.wrapping_add(1);
        let t = [o1.x, o1.y, o2.x.wrapping_sub(o1.x), o2.y.wrapping_sub(o1.y)];
        let mut win = (top, bot);
        if self.version < Version::V15 {
            return self.sight_blocks(t, o2.x, o2.y, eye, win);
        }
        let root = if self.nodes.is_empty() { 0x8000 } else { self.nodes.len() as u32 - 1 };
        self.sight_node(root, &t, o2.x, o2.y, eye, &mut win)
    }
    fn sight_node(&mut self, n: u32, t: &[i32; 4], x2: i32, y2: i32, eye: i32, win: &mut (i32, i32)) -> bool {
        if n & 0x8000 != 0 {
            return self.sight_subsector((n & 0x7fff) as usize, t, x2, y2, eye, win);
        }
        let nd = &self.nodes[n as usize];
        let l = [nd.x, nd.y, nd.dx, nd.dy];
        let ch = nd.child;
        let mut s = sight_side(t[0], t[1], &l);
        if s == 2 {
            s = 0;
        }
        if !self.sight_node(ch[s as usize] as u32, t, x2, y2, eye, win) {
            return false;
        }
        if s == sight_side(x2, y2, &l) {
            return true;
        }
        self.sight_node(ch[s as usize ^ 1] as u32, t, x2, y2, eye, win)
    }
    fn sight_subsector(&mut self, n: usize, t: &[i32; 4], x2: i32, y2: i32, eye: i32, win: &mut (i32, i32)) -> bool {
        let ss = self.ssecs[n];
        for s in ss.first..ss.first + ss.num {
            let li = self.segs[s as usize].line as usize;
            if self.lines[li].valid == self.valid {
                continue;
            }
            self.lines[li].valid = self.valid;
            let l = self.lines[li];
            let v2 = self.verts[l.v2 as usize];
            if sight_side(l.x, l.y, t) == sight_side(v2.x, v2.y, t) {
                continue;
            }
            let d = l.vec();
            if sight_side(t[0], t[1], &d) == sight_side(x2, y2, &d) {
                continue;
            }
            if l.back < 0 || l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let (f, b) = (&self.sectors[l.front as usize], &self.sectors[l.back as usize]);
            if f.floor == b.floor && f.ceil == b.ceil {
                continue;
            }
            let (ot, ob) = (f.ceil.min(b.ceil), f.floor.max(b.floor));
            if ob >= ot {
                return false;
            }
            let frac = crossing(t, &d);
            if f.floor != b.floor {
                win.1 = win.1.max(fdiv(ob.wrapping_sub(eye), frac));
            }
            if f.ceil != b.ceil {
                win.0 = win.0.min(fdiv(ot.wrapping_sub(eye), frac));
            }
            if win.0 <= win.1 {
                return false;
            }
        }
        true
    }
    /// Sight of version 1.2 (chapter 16 §16.5.9), through the blocks.
    fn sight_blocks(&mut self, t: [i32; 4], x2: i32, y2: i32, eye: i32, mut win: (i32, i32)) -> bool {
        self.tm.sight12 = true;
        self.tm.blocked = false;
        self.traverse(t[0], t[1], x2, y2, false, Trav::Use12);
        self.tm.sight12 = false;
        if self.tm.blocked {
            return false;
        }
        let ic = std::mem::take(&mut self.icept);
        let mut ok = true;
        for i in ic.iter().filter(|i| i.line) {
            let l = self.lines[i.idx as usize];
            if i.frac > U {
                continue;
            }
            self.opening(i.idx as usize);
            if self.tm.openrange <= 0 {
                ok = false;
                break;
            }
            let (df, dc) = self.differ(&l);
            if df {
                win.1 = win.1.max(fdiv(self.tm.openbottom.wrapping_sub(eye), i.frac));
            }
            if dc {
                win.0 = win.0.min(fdiv(self.tm.opentop.wrapping_sub(eye), i.frac));
            }
            if win.0 <= win.1 {
                ok = false;
                break;
            }
        }
        self.icept = ic;
        ok
    }
}
/// −1 if the box lies on both sides of the line.
pub fn box_on_line_side(b: &[i32; 4], l: &Line) -> i32 {
    let (p1, p2) = match l.slope {
        Slope::Horizontal => {
            let (mut a, mut c) = ((b[TOP] > l.y) as usize, (b[BOTTOM] > l.y) as usize);
            if l.dx < 0 {
                a ^= 1;
                c ^= 1;
            }
            (a, c)
        }
        Slope::Vertical => {
            let (mut a, mut c) = ((b[RIGHT] < l.x) as usize, (b[LEFT] < l.x) as usize);
            if l.dy < 0 {
                a ^= 1;
                c ^= 1;
            }
            (a, c)
        }
        Slope::Rising => (side_of_line(b[LEFT], b[TOP], l), side_of_line(b[RIGHT], b[BOTTOM], l)),
        Slope::Falling => (side_of_line(b[RIGHT], b[TOP], l), side_of_line(b[LEFT], b[BOTTOM], l)),
    };
    if p1 == p2 { p1 as i32 } else { -1 }
}
