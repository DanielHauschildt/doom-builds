//! Collision, sliding, traces, shots, blasts, squeezing, sight (chapter 05).
use super::*;
use sound::Org;

const MAXRADIUS: i32 = 32 * FU;

/// The paint that a bullet leaves.
#[derive(Clone, Copy)]
pub struct ShotPaint {
    pub radius: i32,
    pub theirs: bool,
    /// the player who gets the points
    pub owner: i32,
    /// bullets of players drip on their way: place and angle
    pub drip: Option<(i32, i32, u32)>,
}

#[inline]
pub fn point_on_line_side(x: i32, y: i32, l: &Line) -> usize {
    if l.dx == 0 {
        return if x <= l.x1 { (l.dy > 0) as usize } else { (l.dy < 0) as usize };
    }
    if l.dy == 0 {
        return if y <= l.y1 { (l.dx < 0) as usize } else { (l.dx > 0) as usize };
    }
    let a = fmul(l.dy >> 16, x.wrapping_sub(l.x1));
    let b = fmul(y.wrapping_sub(l.y1), l.dx >> 16);
    (b >= a) as usize
}

pub fn divline_side(x: i32, y: i32, l: &Trace) -> usize {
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
    (fmul(dy >> 8, l.dx >> 8) >= fmul(l.dy >> 8, dx >> 8)) as usize
}

/// How far along trace `t` the line `l` crosses it.
pub fn intercept_vector(t: &Trace, l: &Trace) -> i32 {
    let den = fmul(l.dy >> 8, t.dx).wrapping_sub(fmul(l.dx >> 8, t.dy));
    if den == 0 {
        return 0;
    }
    let num = fmul((l.x.wrapping_sub(t.x)) >> 8, l.dy).wrapping_add(fmul((t.y.wrapping_sub(l.y)) >> 8, l.dx));
    fdiv(num, den)
}

/// Sight side test: 0 front, 1 back, 2 on the line.
fn sight_side(x: i32, y: i32, l: &Trace) -> u8 {
    if l.dx == 0 {
        if x == l.x {
            return 2;
        }
        return if x <= l.x { (l.dy > 0) as u8 } else { (l.dy < 0) as u8 };
    }
    if l.dy == 0 {
        if x == l.y {
            return 2;
        }
        return if y <= l.y { (l.dx < 0) as u8 } else { (l.dx > 0) as u8 };
    }
    let left = (l.dy >> 16).wrapping_mul(x.wrapping_sub(l.x) >> 16);
    let right = (y.wrapping_sub(l.y) >> 16).wrapping_mul(l.dx >> 16);
    if right < left { 0 } else if left == right { 2 } else { 1 }
}

impl Line {
    pub fn as_trace(&self) -> Trace {
        Trace { x: self.x1, y: self.y1, dx: self.dx, dy: self.dy }
    }
}

fn box_on_line_side(b: &[i32; 4], l: &Line) -> i32 {
    let (p1, p2);
    match l.slope {
        Slope::Horizontal => {
            let f = (l.dx < 0) as usize;
            p1 = (b[TOP] > l.y1) as usize ^ f;
            p2 = (b[BOTTOM] > l.y1) as usize ^ f;
        }
        Slope::Vertical => {
            let f = (l.dy < 0) as usize;
            p1 = (b[RIGHT] < l.x1) as usize ^ f;
            p2 = (b[LEFT] < l.x1) as usize ^ f;
        }
        Slope::Positive => {
            p1 = point_on_line_side(b[LEFT], b[TOP], l);
            p2 = point_on_line_side(b[RIGHT], b[BOTTOM], l);
        }
        Slope::Negative => {
            p1 = point_on_line_side(b[RIGHT], b[TOP], l);
            p2 = point_on_line_side(b[LEFT], b[BOTTOM], l);
        }
    }
    if p1 == p2 { p1 as i32 } else { -1 }
}

impl Game {
    // ---- links (§2) ----

    pub fn set_thing_position(&mut self, m: usize) {
        let (x, y, flags) = (self.mo[m].x, self.mo[m].y, self.mo[m].flags);
        let ss = self.point_in_subsector(x, y);
        let sec = self.ssecs[ss].sector;
        self.mo[m].subsector = ss;
        self.mo[m].sector = sec;
        if flags & MF_NOSECTOR == 0 {
            let head = self.sectors[sec].things;
            self.mo[m].sprev = NONE;
            self.mo[m].snext = head;
            if head != NONE {
                self.mo[head].sprev = m;
            }
            self.sectors[sec].things = m;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            match self.cell_at(x, y) {
                Some(c) => {
                    let head = self.blocklinks[c];
                    self.mo[m].bprev = NONE;
                    self.mo[m].bnext = head;
                    if head != NONE {
                        self.mo[head].bprev = m;
                    }
                    self.blocklinks[c] = m;
                }
                None => {
                    self.mo[m].bnext = NONE;
                    self.mo[m].bprev = NONE;
                }
            }
        }
    }

    fn cell_at(&self, x: i32, y: i32) -> Option<usize> {
        self.cell(x.wrapping_sub(self.bmaporgx) >> 23, y.wrapping_sub(self.bmaporgy) >> 23)
    }
    /// The number of a cell, or None outside the grid.
    #[inline]
    fn cell(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.bmapw || by >= self.bmaph {
            return None;
        }
        let c = by.wrapping_mul(self.bmapw).wrapping_add(bx) as usize;
        (c < self.blocklinks.len()).then_some(c)
    }

    pub fn unset_thing_position(&mut self, m: usize) {
        let o = &self.mo[m];
        let (flags, sn, sp, bn, bp, sec, x, y) = (o.flags, o.snext, o.sprev, o.bnext, o.bprev, o.sector, o.x, o.y);
        if flags & MF_NOSECTOR == 0 {
            if sn != NONE {
                self.mo[sn].sprev = sp;
            }
            if sp != NONE {
                self.mo[sp].snext = sn;
            } else {
                self.sectors[sec].things = sn;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if bn != NONE {
                self.mo[bn].bprev = bp;
            }
            if bp != NONE {
                self.mo[bp].bnext = bn;
            } else if let Some(c) = self.cell_at(x, y) {
                self.blocklinks[c] = bn;
            }
        }
    }

    pub fn line_opening(&mut self, l: usize) {
        let (f, b) = (self.lines[l].front, self.lines[l].back);
        if b == NONE {
            self.openrange = 0;
            return;
        }
        let (f, b) = (&self.sectors[f], &self.sectors[b]);
        self.opentop = f.ceil.min(b.ceil);
        self.openbottom = f.floor.max(b.floor);
        self.lowfloor = f.floor.min(b.floor);
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }
    /// Opening height without leaving a trace in the shared results.
    pub fn opening_height(&self, l: usize) -> i32 {
        let l = &self.lines[l];
        if l.back == NONE {
            return 0;
        }
        let (f, b) = (&self.sectors[l.front], &self.sectors[l.back]);
        f.ceil.min(b.ceil).wrapping_sub(f.floor.max(b.floor))
    }

    // ---- position check (§3) ----

    fn begin_check(&mut self, m: usize, x: i32, y: i32) {
        let r = self.mo[m].radius;
        let sec = self.sector_at(x, y);
        let s = &self.sectors[sec];
        let t = &mut self.tm;
        t.thing = m;
        t.flags = self.mo[m].flags;
        t.x = x;
        t.y = y;
        t.bbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        t.ceilingline = NONE;
        t.floorz = s.floor;
        t.dropoffz = s.floor;
        t.ceilingz = s.ceil;
        t.numspechit = 0;
        self.valid += 1;
    }

    fn cells(&self, b: &[i32; 4], wide: i32) -> (i32, i32, i32, i32) {
        (
            b[LEFT].wrapping_sub(self.bmaporgx).wrapping_sub(wide) >> 23,
            b[RIGHT].wrapping_sub(self.bmaporgx).wrapping_add(wide) >> 23,
            b[BOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(wide) >> 23,
            b[TOP].wrapping_sub(self.bmaporgy).wrapping_add(wide) >> 23,
        )
    }

    pub fn check_position(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.begin_check(m, x, y);
        if self.tm.flags & MF_NOCLIP != 0 {
            return true;
        }
        let (xl, xh, yl, yh) = self.cells(&self.tm.bbox, MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                let Some(c) = self.cell(bx, by) else { continue };
                let mut t = self.blocklinks[c];
                while t != NONE {
                    if !self.check_thing(t) {
                        return false;
                    }
                    t = self.mo[t].bnext;
                }
            }
        }
        let (xl, xh, yl, yh) = self.cells(&self.tm.bbox, 0);
        for bx in xl..=xh {
            for by in yl..=yh {
                let Some(c) = self.cell(bx, by) else { continue };
                let mut o = self.cell_lines(c as i32);
                while let Some(&l) = self.blockmap.get(o) {
                    if l == -1 {
                        break;
                    }
                    o += 1;
                    let l = l as u16 as usize;
                    if l >= self.lines.len() || self.lines[l].valid == self.valid {
                        continue;
                    }
                    self.lines[l].valid = self.valid;
                    if !self.check_line(l) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn check_line(&mut self, li: usize) -> bool {
        let l = &self.lines[li];
        let b = &self.tm.bbox;
        if b[RIGHT] <= l.bbox[LEFT] || b[LEFT] >= l.bbox[RIGHT] || b[TOP] <= l.bbox[BOTTOM] || b[BOTTOM] >= l.bbox[TOP] {
            return true;
        }
        if box_on_line_side(b, l) != -1 {
            return true;
        }
        if l.back == NONE {
            return false;
        }
        let special = l.special;
        if self.mo[self.tm.thing].flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if self.mo[self.tm.thing].player < 0 && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.line_opening(li);
        if self.opentop < self.tm.ceilingz {
            self.tm.ceilingz = self.opentop;
            self.tm.ceilingline = li;
        }
        if self.openbottom > self.tm.floorz {
            self.tm.floorz = self.openbottom;
        }
        if self.lowfloor < self.tm.dropoffz {
            self.tm.dropoffz = self.lowfloor;
        }
        if special != 0 {
            let n = self.tm.numspechit.max(0) as usize;
            if n < self.tm.spechit.len() { self.tm.spechit[n] = li } else { self.tm.spechit.push(li) }
            self.tm.numspechit = n as i32 + 1;
            let addr = 0x01C09C98i32.wrapping_add(li as i32 * 62);
            match n + 1 {
                k @ 9..=12 => self.tm.bbox[k - 9] = addr,
                13 if self.in_changesector => self.crushchange = true,
                14 if self.in_changesector => self.nofit = false,
                _ => {}
            }
        }
        true
    }

    fn check_thing(&mut self, t: usize) -> bool {
        let me = self.tm.thing;
        let o = &self.mo[t];
        if o.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let bd = o.radius + self.mo[me].radius;
        if (o.x.wrapping_sub(self.tm.x)).wrapping_abs() >= bd || (o.y.wrapping_sub(self.tm.y)).wrapping_abs() >= bd || t == me {
            return true;
        }
        let mf = self.mo[me].flags;
        if mf & MF_SKULLFLY != 0 {
            let dmg = (self.rnd() % 8 + 1) * self.info[self.mo[me].ty].damage;
            let (x, y) = (self.mo[t].x, self.mo[t].y);
            self.splat(x, y, 32, true, -1);
            self.damage_mobj(t, me, me, dmg);
            let c = self.tm.thing; // another one if the damage woke somebody who tried a step
            let o = &mut self.mo[c];
            o.flags &= !MF_SKULLFLY;
            o.momx = 0;
            o.momy = 0;
            o.momz = 0;
            let s = self.info[o.ty].spawn as usize;
            self.set_state(c, s);
            return false;
        }
        if mf & MF_MISSILE != 0 {
            let (a, o) = (&self.mo[me], &self.mo[t]);
            if a.z > o.z + o.height || a.z + a.height < o.z {
                return true;
            }
            if a.target != NONE {
                let (at, bt) = (self.mo[a.target].ty, o.ty);
                if at == bt || (at == mt::BARON && bt == mt::HELL_KNIGHT) || (at == mt::HELL_KNIGHT && bt == mt::BARON) {
                    if t == a.target {
                        return true;
                    }
                    if bt != mt::PLAYER {
                        return false;
                    }
                }
            }
            if o.flags & MF_SHOOTABLE == 0 {
                return o.flags & MF_SOLID == 0;
            }
            let (ty, shooter) = (a.ty, a.target);
            let dmg = (self.rnd() % 8 + 1) * self.info[ty].damage;
            self.damage_mobj(t, me, shooter, dmg);
            return false;
        }
        if self.mo[t].flags & MF_SPECIAL != 0 {
            let solid = self.mo[t].flags & MF_SOLID != 0;
            if self.tm.flags & MF_PICKUP != 0 {
                self.touch_special(t, me);
            }
            return !solid;
        }
        if self.mo[t].flags & MF_SOLID == 0 {
            return true;
        }
        // bodies of players that already overlap don't block each other (§6 of the variant)
        let (a, o) = (&self.mo[me], &self.mo[t]);
        a.player >= 0 && o.player >= 0 && (o.x - a.x).wrapping_abs() < bd && (o.y - a.y).wrapping_abs() < bd
    }

    // ---- moving (§4) ----

    pub fn try_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.check_position(m, x, y) {
            return false;
        }
        let o = &self.mo[m];
        if o.flags & MF_NOCLIP == 0 {
            let t = &self.tm;
            if t.ceilingz.wrapping_sub(t.floorz) < o.height {
                return false;
            }
            self.floatok = true;
            if o.flags & MF_TELEPORT == 0 {
                if t.ceilingz.wrapping_sub(o.z) < o.height || t.floorz.wrapping_sub(o.z) > 24 * FU {
                    return false;
                }
            }
            if o.flags & (MF_DROPOFF | MF_FLOAT) == 0 && t.floorz.wrapping_sub(t.dropoffz) > 24 * FU {
                return false;
            }
        }
        self.unset_thing_position(m);
        let (ox, oy) = (self.mo[m].x, self.mo[m].y);
        let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
        let o = &mut self.mo[m];
        o.floorz = fz;
        o.ceilingz = cz;
        o.x = x;
        o.y = y;
        self.set_thing_position(m);
        if self.mo[m].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            while self.tm.numspechit > 0 {
                self.tm.numspechit -= 1;
                let l = self.tm.spechit[self.tm.numspechit as usize];
                let side = point_on_line_side(self.mo[m].x, self.mo[m].y, &self.lines[l]);
                let old = point_on_line_side(ox, oy, &self.lines[l]);
                if side != old && self.lines[l].special != 0 {
                    self.cross_special_line(l, old, m);
                }
            }
            self.tm.numspechit = -1;
        }
        true
    }

    /// Teleport placement (§5).
    pub fn teleport_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.begin_check(m, x, y);
        let (xl, xh, yl, yh) = self.cells(&self.tm.bbox, MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                let Some(c) = self.cell(bx, by) else { continue };
                let mut t = self.blocklinks[c];
                while t != NONE {
                    let o = &self.mo[t];
                    let bd = o.radius + self.mo[m].radius;
                    if o.flags & MF_SHOOTABLE != 0 && (o.x - x).wrapping_abs() < bd && (o.y - y).wrapping_abs() < bd && t != m {
                        if self.mo[m].player < 0 && self.map != 30 {
                            return false;
                        }
                        self.damage_mobj(t, m, m, 10000);
                    }
                    t = self.mo[t].bnext;
                }
            }
        }
        self.unset_thing_position(m);
        let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
        let o = &mut self.mo[m];
        o.floorz = fz;
        o.ceilingz = cz;
        o.x = x;
        o.y = y;
        self.set_thing_position(m);
        true
    }

    // ---- sliding (§6) ----

    pub fn slide_move(&mut self, m: usize) {
        let mut tries = 0;
        loop {
            tries += 1;
            if tries == 3 {
                return self.stairstep(m);
            }
            let o = &self.mo[m];
            let (leadx, trailx) = if o.momx > 0 { (o.x + o.radius, o.x - o.radius) } else { (o.x - o.radius, o.x + o.radius) };
            let (leady, traily) = if o.momy > 0 { (o.y + o.radius, o.y - o.radius) } else { (o.y - o.radius, o.y + o.radius) };
            let (mx, my) = (o.momx, o.momy);
            let mut best = FU + 1;
            let mut bestline = NONE;
            for (x, y) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                self.path_traverse(x, y, x.wrapping_add(mx), y.wrapping_add(my), true, false, &mut |g, i| {
                    let l = &g.lines[i.id];
                    if l.flags & ML_TWOSIDED == 0 {
                        if point_on_line_side(g.mo[m].x, g.mo[m].y, l) == 1 {
                            return true;
                        }
                    } else {
                        g.line_opening(i.id);
                        let o = &g.mo[m];
                        if g.openrange >= o.height && g.opentop.wrapping_sub(o.z) >= o.height && g.openbottom.wrapping_sub(o.z) <= 24 * FU {
                            return true;
                        }
                    }
                    if i.frac < best {
                        best = i.frac;
                        bestline = i.id;
                    }
                    false
                });
            }
            if best == FU + 1 {
                return self.stairstep(m);
            }
            let f = best - 0x800;
            if f > 0 {
                let (nx, ny) = (fmul(self.mo[m].momx, f), fmul(self.mo[m].momy, f));
                let (x, y) = (self.mo[m].x + nx, self.mo[m].y + ny);
                if !self.try_move(m, x, y) {
                    return self.stairstep(m);
                }
            }
            let rest = (FU - (f + 0x800)).min(FU);
            if rest <= 0 {
                return;
            }
            let mut xm = fmul(self.mo[m].momx, rest);
            let mut ym = fmul(self.mo[m].momy, rest);
            let l = &self.lines[bestline];
            match l.slope {
                Slope::Horizontal => ym = 0,
                Slope::Vertical => xm = 0,
                _ => {
                    let side = point_on_line_side(self.mo[m].x, self.mo[m].y, l);
                    let mut la = angle_to(0, 0, l.dx, l.dy);
                    if side == 1 {
                        la = la.wrapping_add(ANG180);
                    }
                    let ma = angle_to(0, 0, xm, ym);
                    let mut da = ma.wrapping_sub(la);
                    if da > ANG180 {
                        da = da.wrapping_add(ANG180);
                    }
                    let len = fmul(approx_dist(xm, ym), cos(da));
                    xm = fmul(len, cos(la));
                    ym = fmul(len, sin(la));
                }
            }
            self.mo[m].momx = xm;
            self.mo[m].momy = ym;
            let (x, y) = (self.mo[m].x + xm, self.mo[m].y + ym);
            if self.try_move(m, x, y) {
                return;
            }
        }
    }

    fn stairstep(&mut self, m: usize) {
        let (x, y) = (self.mo[m].x, self.mo[m].y + self.mo[m].momy);
        if !self.try_move(m, x, y) {
            let (x, y) = (self.mo[m].x + self.mo[m].momx, self.mo[m].y);
            self.try_move(m, x, y);
        }
    }

    // ---- traces (§7) ----

    fn add_intercept(&mut self, frac: i32, is_line: bool, id: usize) {
        self.intercepts.push(Intercept { frac, is_line, id });
        let n = self.intercepts.len();
        if n > 130 {
            let kind = is_line as i32;
            let (lo, hi) = (frac as i16, (frac >> 16) as i16);
            let s = &mut self.playerstarts;
            match n {
                131 => self.openbottom = kind,
                143 => self.bulletslope = kind,
                145 => {
                    s[0][2] = lo;
                    s[0][3] = hi;
                    s[0][4] = kind as i16;
                    s[1][0] = 0;
                }
                146 => {
                    s[1][3] = lo;
                    s[1][4] = hi;
                    s[2][0] = kind as i16;
                    s[2][1] = 0;
                }
                147 => {
                    s[2][4] = lo;
                    s[3][0] = hi;
                    s[3][1] = kind as i16;
                    s[3][2] = 0;
                }
                148 => self.bmapw = kind,
                149 => {
                    self.bmaporgx = frac;
                    self.bmaporgy = kind;
                }
                150 => self.bmaph = frac,
                _ => {}
            }
        }
    }

    fn trace_cell(&mut self, bx: i32, by: i32, lines: bool, things: bool) {
        let tr = self.trace;
        if lines {
            if let Some(c) = self.cell(bx, by) {
                let mut o = self.cell_lines(c as i32);
                while let Some(&l) = self.blockmap.get(o) {
                    if l == -1 {
                        break;
                    }
                    o += 1;
                    let li = l as u16 as usize;
                    if li >= self.lines.len() || self.lines[li].valid == self.valid {
                        continue;
                    }
                    self.lines[li].valid = self.valid;
                    let l = &self.lines[li];
                    let big = 16 * FU;
                    let (s1, s2) = if tr.dx > big || tr.dy > big || tr.dx < -big || tr.dy < -big {
                        (divline_side(l.x1, l.y1, &tr), divline_side(l.x2, l.y2, &tr))
                    } else {
                        (point_on_line_side(tr.x, tr.y, l), point_on_line_side(tr.x + tr.dx, tr.y + tr.dy, l))
                    };
                    if s1 == s2 {
                        continue;
                    }
                    let f = intercept_vector(&tr, &l.as_trace());
                    if f >= 0 {
                        self.add_intercept(f, true, li);
                    }
                }
            }
        }
        if things {
            if let Some(c) = self.cell(bx, by) {
                let mut t = self.blocklinks[c];
                while t != NONE {
                    let o = &self.mo[t];
                    let r = o.radius;
                    let (x1, y1, x2, y2) = if (tr.dx ^ tr.dy) > 0 {
                        (o.x - r, o.y + r, o.x + r, o.y - r)
                    } else {
                        (o.x - r, o.y - r, o.x + r, o.y + r)
                    };
                    if divline_side(x1, y1, &tr) != divline_side(x2, y2, &tr) {
                        let f = intercept_vector(&tr, &Trace { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 });
                        if f >= 0 {
                            self.add_intercept(f, false, t);
                        }
                    }
                    t = self.mo[t].bnext;
                }
            }
        }
    }

    pub fn path_traverse(
        &mut self, mut x1: i32, mut y1: i32, x2: i32, y2: i32, lines: bool, things: bool,
        f: &mut dyn FnMut(&mut Game, Intercept) -> bool,
    ) -> bool {
        self.valid += 1;
        self.intercepts.clear();
        let mb = 128 * FU - 1;
        if x1.wrapping_sub(self.bmaporgx) & mb == 0 {
            x1 = x1.wrapping_add(FU);
        }
        if y1.wrapping_sub(self.bmaporgy) & mb == 0 {
            y1 = y1.wrapping_add(FU);
        }
        self.trace = Trace { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let (x1, y1) = (x1.wrapping_sub(self.bmaporgx), y1.wrapping_sub(self.bmaporgy));
        let (x2, y2) = (x2.wrapping_sub(self.bmaporgx), y2.wrapping_sub(self.bmaporgy));
        let (xt1, yt1, xt2, yt2) = (x1 >> 23, y1 >> 23, x2 >> 23, y2 >> 23);
        let guide = |a1: i32, at1: i32, at2: i32, b1: i32, da: i32, db: i32| {
            let (step, partial, rate) = if at2 > at1 {
                (1, FU - ((a1 >> 7) & 0xffff), fdiv(db, da.wrapping_abs()))
            } else if at2 < at1 {
                (-1, (a1 >> 7) & 0xffff, fdiv(db, da.wrapping_abs()))
            } else {
                (0, FU, 256 * FU)
            };
            (step, rate, (b1 >> 7).wrapping_add(fmul(partial, rate)))
        };
        let (dx, dy) = (x2.wrapping_sub(x1), y2.wrapping_sub(y1));
        let (sx, ystep, mut yint) = guide(x1, xt1, xt2, y1, dx, dy);
        let (sy, xstep, mut xint) = guide(y1, yt1, yt2, x1, dy, dx);
        let (mut mx, mut my) = (xt1, yt1);
        for _ in 0..64 {
            self.trace_cell(mx, my, lines, things);
            if mx == xt2 && my == yt2 {
                break;
            }
            if yint >> 16 == my {
                yint = yint.wrapping_add(ystep);
                mx += sx;
            } else if xint >> 16 == mx {
                xint = xint.wrapping_add(xstep);
                my += sy;
            }
        }
        let mut v = std::mem::take(&mut self.intercepts);
        v.sort_by_key(|i| i.frac);
        let mut all = true;
        for i in v.iter() {
            if i.frac > FU {
                break;
            }
            if !f(self, *i) {
                all = false;
                break;
            }
        }
        v.clear();
        self.intercepts = v;
        all
    }

    // ---- aiming and shots (§8, §9) ----

    pub fn aim_line_attack(&mut self, t1: usize, angle: u32, dist: i32) -> i32 {
        let o = self.target_or_origin(t1);
        let x2 = o.x.wrapping_add((dist >> 16).wrapping_mul(cos(angle)));
        let y2 = o.y.wrapping_add((dist >> 16).wrapping_mul(sin(angle)));
        let shootz = o.z + (o.height >> 1) + 8 * FU;
        let mut top = 40960;
        let mut bot = -40960;
        self.attackrange = dist;
        self.linetarget = NONE;
        let mut slope = 0;
        self.path_traverse(o.x, o.y, x2, y2, true, true, &mut |g, i| {
            let d = fmul(dist, i.frac);
            if i.is_line {
                let (fl, f, b) = (g.lines[i.id].flags, g.lines[i.id].front, g.lines[i.id].back);
                if fl & ML_TWOSIDED == 0 {
                    return false;
                }
                g.line_opening(i.id);
                if g.openbottom >= g.opentop {
                    return false;
                }
                if b == NONE || g.sectors[f].floor != g.sectors[b].floor {
                    bot = bot.max(fdiv(g.openbottom.wrapping_sub(shootz), d));
                }
                if b == NONE || g.sectors[f].ceil != g.sectors[b].ceil {
                    top = top.min(fdiv(g.opentop.wrapping_sub(shootz), d));
                }
                return top > bot;
            }
            let t = &g.mo[i.id];
            if i.id == t1 || t.flags & MF_SHOOTABLE == 0 {
                return true;
            }
            let ts = fdiv(t.z + t.height - shootz, d);
            let bs = fdiv(t.z - shootz, d);
            if ts < bot || bs > top {
                return true;
            }
            slope = (ts.min(top) + bs.max(bot)) / 2;
            g.linetarget = i.id;
            false
        });
        if self.linetarget != NONE { slope } else { 0 }
    }

    pub fn line_attack(&mut self, t1: usize, angle: u32, dist: i32, slope: i32, damage: i32, paint: Option<ShotPaint>) {
        let o = self.target_or_origin(t1);
        let x2 = o.x.wrapping_add((dist >> 16).wrapping_mul(cos(angle)));
        let y2 = o.y.wrapping_add((dist >> 16).wrapping_mul(sin(angle)));
        let shootz = o.z + (o.height >> 1) + 8 * FU;
        self.attackrange = dist;
        let mut hit = false;
        self.path_traverse(o.x, o.y, x2, y2, true, true, &mut |g, i| {
            let d = fmul(dist, i.frac);
            let place = |g: &Game, back: i32| {
                let fr = i.frac.wrapping_sub(fdiv(back, dist));
                (
                    fr,
                    g.trace.x.wrapping_add(fmul(g.trace.dx, fr)),
                    g.trace.y.wrapping_add(fmul(g.trace.dy, fr)),
                    shootz.wrapping_add(fmul(slope, fmul(fr, dist))),
                )
            };
            if i.is_line {
                if g.lines[i.id].special != 0 {
                    g.shoot_special_line(t1, i.id);
                }
                let (fl, f, b) = (g.lines[i.id].flags, g.lines[i.id].front, g.lines[i.id].back);
                if fl & ML_TWOSIDED != 0 {
                    g.line_opening(i.id);
                    let hitlow = (b == NONE || g.sectors[f].floor != g.sectors[b].floor) && fdiv(g.openbottom.wrapping_sub(shootz), d) > slope;
                    let hithigh = (b == NONE || g.sectors[f].ceil != g.sectors[b].ceil) && fdiv(g.opentop.wrapping_sub(shootz), d) < slope;
                    if !hitlow && !hithigh {
                        return true;
                    }
                }
                let (fr, x, y, z) = place(g, 4 * FU);
                hit = true;
                let sky = g.res.skyflat;
                let is_sky = g.sectors[f].ceilpic == sky && (z > g.sectors[f].ceil || (b != NONE && g.sectors[b].ceilpic == sky));
                if let Some(p) = paint {
                    g.bullet_paint(&p, dist, Some((fr, x, y)));
                    if !is_sky {
                        let (hx, hy) = (g.trace.x.wrapping_add(fmul(g.trace.dx, i.frac)), g.trace.y.wrapping_add(fmul(g.trace.dy, i.frac)));
                        let hz = shootz.wrapping_add(fmul(slope, d));
                        let side = point_on_line_side(g.trace.x, g.trace.y, &g.lines[i.id]);
                        g.wall_splat(i.id, side, hx, hy, hz, p.radius, p.theirs);
                    }
                }
                if !is_sky {
                    let pf = g.spawn_puff(x, y, z);
                    g.mo[pf].tint = if t1 != NONE && g.mo[t1].player >= 0 { 1 } else { 2 };
                }
                return false;
            }
            let t = &g.mo[i.id];
            if i.id == t1 || t.flags & MF_SHOOTABLE == 0 {
                return true;
            }
            if fdiv(t.z + t.height - shootz, d) < slope || fdiv(t.z - shootz, d) > slope {
                return true;
            }
            let noblood = t.flags & MF_NOBLOOD != 0;
            let victim_player = t.player >= 0;
            let (fr, x, y, z) = place(g, 10 * FU);
            hit = true;
            let pf = if noblood { g.spawn_puff(x, y, z) } else { g.spawn_blood(x, y, z, damage) };
            let yours = if noblood { t1 != NONE && g.mo[t1].player >= 0 } else { !victim_player };
            g.mo[pf].tint = if yours { 1 } else { 2 };
            if let Some(p) = paint {
                g.bullet_paint(&p, dist, Some((fr, x, y)));
            }
            if damage != 0 {
                g.damage_mobj(i.id, t1, t1, damage);
            }
            false
        });
        if !hit {
            if let Some(p) = paint {
                self.bullet_paint(&p, dist, None);
            }
        }
    }

    // ---- using (§10) ----

    pub fn use_lines(&mut self, n: usize) {
        let m = self.players[n].mo;
        let o = &self.mo[m];
        let (x1, y1, an) = (o.x, o.y, o.angle);
        let x2 = x1.wrapping_add(64i32.wrapping_mul(cos(an)));
        let y2 = y1.wrapping_add(64i32.wrapping_mul(sin(an)));
        self.path_traverse(x1, y1, x2, y2, true, false, &mut |g, i| {
            if g.lines[i.id].special == 0 {
                g.line_opening(i.id);
                if g.openrange <= 0 {
                    g.sound(Org::Mobj(m), sfx::NOWAY);
                    return false;
                }
                return true;
            }
            let side = point_on_line_side(g.mo[m].x, g.mo[m].y, &g.lines[i.id]);
            g.use_special_line(m, i.id, side);
            false
        });
    }

    // ---- blasts (§11) ----

    pub fn radius_attack(&mut self, spot: usize, source: usize, damage: i32) {
        let (x, y) = (self.mo[spot].x, self.mo[spot].y);
        let d = damage << 16;
        let b = [y.wrapping_add(d), y.wrapping_sub(d), x.wrapping_sub(d), x.wrapping_add(d)];
        let (xl, xh, yl, yh) = self.cells(&b, 0);
        for by in yl..=yh {
            for bx in xl..=xh {
                let Some(c) = self.cell(bx, by) else { continue };
                let mut t = self.blocklinks[c];
                while t != NONE {
                    let o = &self.mo[t];
                    if o.flags & MF_SHOOTABLE != 0 && o.ty != mt::CYBERDEMON && o.ty != mt::SPIDER_MASTERMIND {
                        let s = &self.mo[spot];
                        let dx = o.x.wrapping_sub(s.x).wrapping_abs();
                        let dy = o.y.wrapping_sub(s.y).wrapping_abs();
                        let dist = ((dx.max(dy).wrapping_sub(o.radius)) >> 16).max(0);
                        if dist < damage && self.check_sight(t, spot) {
                            self.damage_mobj(t, spot, source, damage - dist);
                        }
                    }
                    t = self.mo[t].bnext;
                }
            }
        }
    }

    // ---- squeezing (§12) ----

    /// Adapts all objects near the sector to its new heights. True: something doesn't fit.
    pub fn change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        self.in_changesector = true;
        let b = self.sectors[sec].blockbox;
        for bx in b[LEFT]..=b[RIGHT] {
            for by in b[BOTTOM]..=b[TOP] {
                let Some(c) = self.cell(bx, by) else { continue };
                let mut t = self.blocklinks[c];
                while t != NONE {
                    self.squeeze(t);
                    t = self.mo[t].bnext;
                }
            }
        }
        self.in_changesector = false;
        self.nofit
    }

    fn squeeze(&mut self, t: usize) {
        let (x, y) = (self.mo[t].x, self.mo[t].y);
        let onfloor = self.mo[t].z == self.mo[t].floorz;
        self.check_position(t, x, y);
        let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
        let o = &mut self.mo[t];
        o.floorz = fz;
        o.ceilingz = cz;
        if onfloor {
            o.z = fz;
        } else if o.z + o.height > cz {
            o.z = cz - o.height;
        }
        if cz.wrapping_sub(fz) >= o.height || o.flags & MF_SURRENDERED != 0 {
            return;
        }
        if o.health <= 0 {
            self.set_state(t, st::CRUSHED_REMAINS);
            let o = &mut self.mo[t];
            o.flags &= !MF_SOLID;
            o.height = 0;
            o.radius = 0;
            return;
        }
        if o.flags & MF_DROPPED != 0 {
            self.remove_mobj(t);
            return;
        }
        if o.flags & MF_SHOOTABLE == 0 {
            return;
        }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            let blue = self.mo[t].player >= 0;
            self.damage_mobj(t, NONE, NONE, 10);
            let o = &self.mo[t];
            let (x, y, z) = (o.x, o.y, o.z + o.height / 2);
            let b = self.spawn_mobj(x, y, z, mt::BLOOD);
            self.mo[b].tint = 1 + blue as u8;
            self.mo[b].momx = self.subrnd() << 12;
            self.mo[b].momy = self.subrnd() << 12;
        }
    }

    // ---- sight (§13) ----

    pub fn check_sight(&mut self, a: usize, b: usize) -> bool {
        let (o, t) = (&self.mo[a], &self.mo[b]);
        let n = o.sector * self.numsectors + t.sector;
        if self.reject.get(n >> 3).copied().unwrap_or(0) & (1 << (n & 7)) != 0 {
            return false;
        }
        self.valid += 1;
        let eye = o.z + o.height - (o.height >> 2);
        let mut s = Sight {
            g: self,
            tr: Trace { x: o.x, y: o.y, dx: t.x.wrapping_sub(o.x), dy: t.y.wrapping_sub(o.y) },
            x2: t.x, y2: t.y, eye,
            top: t.z + t.height - eye,
            bot: t.z - eye,
        };
        // the lines are marked while the game is borrowed
        s.run()
    }
}

struct Sight<'a> {
    g: &'a Game,
    tr: Trace,
    x2: i32,
    y2: i32,
    eye: i32,
    top: i32,
    bot: i32,
}

impl Sight<'_> {
    fn run(&mut self) -> bool {
        if self.g.nodes.is_empty() {
            return self.subsector(0);
        }
        self.node((self.g.nodes.len() - 1) as u16)
    }
    fn node(&mut self, n: u16) -> bool {
        if n & 0x8000 != 0 {
            return self.subsector(if n == 0xffff { 0 } else { (n & 0x7fff) as usize });
        }
        let d = &self.g.nodes[n as usize];
        let l = Trace { x: d.x, y: d.y, dx: d.dx, dy: d.dy };
        let mut side = sight_side(self.tr.x, self.tr.y, &l);
        if side == 2 {
            side = 0;
        }
        if !self.node(d.child[side as usize]) {
            return false;
        }
        if side == sight_side(self.x2, self.y2, &l) {
            return true;
        }
        self.node(d.child[side as usize ^ 1])
    }
    fn subsector(&mut self, n: usize) -> bool {
        let g = self.g;
        let ss = g.ssecs[n];
        for sg in &g.segs[ss.first..ss.first + ss.count] {
            // A line tested twice gives the same result, so nothing needs to be marked.
            let l = &g.lines[sg.line];
            if sight_side(l.x1, l.y1, &self.tr) == sight_side(l.x2, l.y2, &self.tr) {
                continue;
            }
            let dl = l.as_trace();
            if sight_side(self.tr.x, self.tr.y, &dl) == sight_side(self.x2, self.y2, &dl) {
                continue;
            }
            if l.back == NONE || l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let (f, b) = (&g.sectors[l.front], &g.sectors[l.back]);
            if f.floor == b.floor && f.ceil == b.ceil {
                continue;
            }
            let (ot, ob) = (f.ceil.min(b.ceil), f.floor.max(b.floor));
            if ob >= ot {
                return false;
            }
            let fr = intercept_vector(&self.tr, &dl);
            if f.floor != b.floor {
                self.bot = self.bot.max(fdiv(ob.wrapping_sub(self.eye), fr));
            }
            if f.ceil != b.ceil {
                self.top = self.top.min(fdiv(ot.wrapping_sub(self.eye), fr));
            }
            if self.top <= self.bot {
                return false;
            }
        }
        true
    }
}
