//! Collision, sliding, traces, shots, blasts, squeezing and sight (spec chapter 05).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const MAXRADIUS: i32 = 32 * FRACUNIT;
const STEP: i32 = 24 * FRACUNIT;
const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

type Trav = fn(&mut Game, Intercept) -> bool;

#[inline]
pub fn on_line_side(x: i32, y: i32, l: &Line) -> usize {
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

fn divline_side(x: i32, y: i32, l: &Divline) -> usize {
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

/// Sight side test: 0 front, 1 back, 2 on the line.
fn sight_side(x: i32, y: i32, l: &Divline) -> usize {
    if l.dx == 0 {
        if x == l.x {
            return 2;
        }
        return if x <= l.x { (l.dy > 0) as usize } else { (l.dy < 0) as usize };
    }
    if l.dy == 0 {
        if x == l.y {
            return 2;
        }
        return if y <= l.y { (l.dx < 0) as usize } else { (l.dx > 0) as usize };
    }
    let dx = x.wrapping_sub(l.x) >> 16;
    let dy = y.wrapping_sub(l.y) >> 16;
    let left = (l.dy >> 16).wrapping_mul(dx);
    let right = dy.wrapping_mul(l.dx >> 16);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

fn intercept_vector(t: &Divline, l: &Divline) -> i32 {
    let den = fmul(l.dy >> 8, t.dx).wrapping_sub(fmul(l.dx >> 8, t.dy));
    if den == 0 {
        return 0;
    }
    let num = fmul(l.x.wrapping_sub(t.x) >> 8, l.dy).wrapping_add(fmul(t.y.wrapping_sub(l.y) >> 8, l.dx));
    fdiv(num, den)
}

#[inline]
fn line_div(l: &Line) -> Divline {
    Divline { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy }
}

impl Game {
    // ---- openings ----
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lines[li];
        let b = match l.back {
            None => {
                self.openrange = 0;
                return;
            }
            Some(b) => &self.sectors[b],
        };
        let f = &self.sectors[l.front];
        self.opentop = f.ceil.min(b.ceil);
        if f.floor > b.floor {
            self.openbottom = f.floor;
            self.lowfloor = b.floor;
        } else {
            self.openbottom = b.floor;
            self.lowfloor = f.floor;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    // ---- links ----
    fn block_index(&self, x: i32, y: i32) -> Option<usize> {
        let bx = x.wrapping_sub(self.borgx) >> 23;
        let by = y.wrapping_sub(self.borgy) >> 23;
        self.cell(bx, by)
    }
    #[inline]
    fn cell(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.bmapw || by >= self.bmaph {
            return None;
        }
        let i = by as usize * self.bmapw as usize + bx as usize;
        if i < self.blocklinks.len() { Some(i) } else { None }
    }

    pub fn unset_thing_position(&mut self, m: Id) {
        let (fl, x, y, sec, sn, sp, bn, bp) = {
            let o = self.m(m);
            (o.flags, o.x, o.y, o.sector, o.snext, o.sprev, o.bnext, o.bprev)
        };
        if fl & MF_NOT_IN_SECTOR_LIST == 0 {
            if let Some(n) = sn {
                self.mm(n).sprev = sp;
            }
            match sp {
                Some(p) => self.mm(p).snext = sn,
                None => self.sectors[sec].things = sn,
            }
        }
        if fl & MF_NOT_IN_BLOCKMAP == 0 {
            if let Some(n) = bn {
                self.mm(n).bprev = bp;
            }
            match bp {
                Some(p) => self.mm(p).bnext = bn,
                None => {
                    if let Some(c) = self.block_index(x, y) {
                        self.blocklinks[c] = bn;
                    }
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, m: Id) {
        let (fl, x, y) = {
            let o = self.m(m);
            (o.flags, o.x, o.y)
        };
        let sec = self.sector_at(x, y);
        self.mm(m).sector = sec;
        if fl & MF_NOT_IN_SECTOR_LIST == 0 {
            let h = self.sectors[sec].things;
            let o = self.mm(m);
            o.sprev = None;
            o.snext = h;
            if let Some(h) = h {
                self.mm(h).sprev = Some(m);
            }
            self.sectors[sec].things = Some(m);
        }
        if fl & MF_NOT_IN_BLOCKMAP == 0 {
            match self.block_index(x, y) {
                Some(c) => {
                    let h = self.blocklinks[c];
                    let o = self.mm(m);
                    o.bprev = None;
                    o.bnext = h;
                    if let Some(h) = h {
                        self.mm(h).bprev = Some(m);
                    }
                    self.blocklinks[c] = Some(m);
                }
                None => {
                    let o = self.mm(m);
                    o.bnext = None;
                    o.bprev = None;
                }
            }
        }
    }

    // ---- iterators ----
    #[inline]
    fn block_lines(&mut self, bx: i32, by: i32, f: fn(&mut Game, usize) -> bool) -> bool {
        if bx < 0 || by < 0 || bx >= self.bmapw || by >= self.bmaph {
            return true;
        }
        let i = by as usize * self.bmapw as usize + bx as usize;
        let mut p = match self.blockmap.get(4 + i) {
            Some(&o) => o as u16 as usize,
            None => return true,
        };
        while let Some(&l) = self.blockmap.get(p) {
            if l == -1 {
                break;
            }
            p += 1;
            let li = l as u16 as usize;
            if li >= self.lines.len() || self.lines[li].valid == self.validcount {
                continue;
            }
            self.lines[li].valid = self.validcount;
            if !f(self, li) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub(crate) fn block_things(&mut self, bx: i32, by: i32, f: &mut dyn FnMut(&mut Game, Id) -> bool) -> bool {
        let mut m = match self.cell(bx, by) {
            None => return true,
            Some(c) => self.blocklinks[c],
        };
        while let Some(t) = m {
            if !f(self, t) {
                return false;
            }
            m = self.m(t).bnext;
        }
        true
    }

    // ---- position check ----
    fn start_check(&mut self, m: Id, x: i32, y: i32) {
        self.tmthing = Some(m);
        self.tmflags = self.m(m).flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.m(m).radius;
        self.tmbbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let s = self.sector_at(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.sectors[s].floor;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.sectors[s].ceil;
        self.validcount += 1;
        self.numspechit = 0;
    }

    pub fn check_position(&mut self, m: Id, x: i32, y: i32) -> bool {
        self.start_check(m, x, y);
        if self.tmflags & MF_NO_CLIPPING != 0 {
            return true;
        }
        let b = self.tmbbox;
        let (ox, oy) = (self.borgx, self.borgy);
        let xl = b[LEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> 23;
        let xh = b[RIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> 23;
        let yl = b[BOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> 23;
        let yh = b[TOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, &mut |g, t| g.pit_check_thing(t)) {
                    return false;
                }
            }
        }
        let xl = b[LEFT].wrapping_sub(ox) >> 23;
        let xh = b[RIGHT].wrapping_sub(ox) >> 23;
        let yl = b[BOTTOM].wrapping_sub(oy) >> 23;
        let yh = b[TOP].wrapping_sub(oy) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines(bx, by, Game::pit_check_line) {
                    return false;
                }
            }
        }
        true
    }

    fn pit_check_thing(&mut self, t: Id) -> bool {
        let th = self.m(t);
        let tf = th.flags;
        if tf & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = self.tmthing.unwrap();
        let me = self.m(tm);
        let dist = th.radius.wrapping_add(me.radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= dist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= dist || t == tm {
            return true;
        }
        if me.flags & MF_CHARGING != 0 {
            let typ = me.typ;
            let damage = (self.rnd() % 8 + 1).wrapping_mul(self.infos[typ].damage);
            self.damage_mobj(t, Some(tm), Some(tm), damage);
            // a step of the woken victim can have changed the checked object
            let tm = self.tmthing.unwrap();
            let me = self.mm(tm);
            me.flags &= !MF_CHARGING;
            me.momx = 0;
            me.momy = 0;
            me.momz = 0;
            let s = self.info(tm).spawnstate;
            self.set_state(tm, s);
            return false;
        }
        if me.flags & MF_MISSILE != 0 {
            if me.z > th.z.wrapping_add(th.height) || me.z.wrapping_add(me.height) < th.z {
                return true;
            }
            if let Some(s) = me.target {
                let st = self.m(s).typ;
                let tt = th.typ;
                if st == tt || (st == MT_HELL_KNIGHT && tt == MT_BARON) || (st == MT_BARON && tt == MT_HELL_KNIGHT) {
                    if t == s {
                        return true;
                    }
                    if tt != MT_PLAYER {
                        return false;
                    }
                }
            }
            if tf & MF_SHOOTABLE == 0 {
                return tf & MF_SOLID == 0;
            }
            let (typ, src) = (me.typ, me.target);
            let damage = (self.rnd() % 8 + 1).wrapping_mul(self.infos[typ].damage);
            self.damage_mobj(t, Some(tm), src, damage);
            return false;
        }
        if tf & MF_PICKUP != 0 {
            let solid = tf & MF_SOLID != 0;
            if self.tmflags & MF_PICKS_UP_ITEMS != 0 {
                self.touch_special(t, tm);
            }
            return !solid;
        }
        tf & MF_SOLID == 0
    }

    fn pit_check_line(&mut self, li: usize) -> bool {
        let l = &self.lines[li];
        let b = self.tmbbox;
        if b[RIGHT] <= l.bbox[LEFT] || b[LEFT] >= l.bbox[RIGHT] || b[TOP] <= l.bbox[BOTTOM] || b[BOTTOM] >= l.bbox[TOP] {
            return true;
        }
        let crossed = match l.slope {
            Slope::Horizontal => (b[TOP] > l.v1.y) != (b[BOTTOM] > l.v1.y),
            Slope::Vertical => (b[RIGHT] < l.v1.x) != (b[LEFT] < l.v1.x),
            Slope::Positive => on_line_side(b[LEFT], b[TOP], l) != on_line_side(b[RIGHT], b[BOTTOM], l),
            Slope::Negative => on_line_side(b[RIGHT], b[TOP], l) != on_line_side(b[LEFT], b[BOTTOM], l),
        };
        if !crossed {
            return true;
        }
        if l.back.is_none() {
            return false;
        }
        let (flags, special) = (l.flags, l.special);
        let me = self.m(self.tmthing.unwrap());
        if me.flags & MF_MISSILE == 0 {
            if flags & 1 != 0 {
                return false;
            }
            if me.player.is_none() && flags & 2 != 0 {
                return false;
            }
        }
        self.line_opening(li);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = Some(li);
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoffz {
            self.tmdropoffz = self.lowfloor;
        }
        if special != 0 {
            let n = self.numspechit.max(0) as usize;
            if self.spechit.len() <= n {
                self.spechit.resize(n + 1, 0);
            }
            self.spechit[n] = li;
            self.numspechit += 1;
            let v = 0x01C0_9C98i32.wrapping_add((li as i32).wrapping_mul(62));
            match self.numspechit {
                k @ 9..=12 => self.tmbbox[k as usize - 9] = v,
                13 => self.crushchange = true,
                14 => self.nofit = false,
                _ => {}
            }
        }
        true
    }

    // ---- moving ----
    pub fn try_move(&mut self, m: Id, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.check_position(m, x, y) {
            return false;
        }
        let mo = &self.mobjs[m as usize];
        if mo.flags & MF_NO_CLIPPING == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < mo.height {
                return false;
            }
            self.floatok = true;
            if mo.flags & MF_TELEPORTING == 0 {
                if self.tmceilingz.wrapping_sub(mo.z) < mo.height {
                    return false;
                }
                if self.tmfloorz.wrapping_sub(mo.z) > STEP {
                    return false;
                }
            }
            if mo.flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > STEP {
                return false;
            }
        }
        let (oldx, oldy) = (mo.x, mo.y);
        self.relocate(m, x, y);
        if self.m(m).flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            while self.numspechit > 0 {
                self.numspechit -= 1;
                let li = self.spechit[self.numspechit as usize];
                let mo = self.m(m);
                let l = &self.lines[li];
                let side = on_line_side(mo.x, mo.y, l);
                let oldside = on_line_side(oldx, oldy, l);
                if side != oldside && l.special != 0 {
                    self.cross_special_line(li, oldside, m);
                }
            }
            self.numspechit = -1;
        }
        true
    }

    fn relocate(&mut self, m: Id, x: i32, y: i32) {
        self.unset_thing_position(m);
        let (f, c) = (self.tmfloorz, self.tmceilingz);
        let mo = self.mm(m);
        mo.floorz = f;
        mo.ceilingz = c;
        mo.x = x;
        mo.y = y;
        self.set_thing_position(m);
    }

    pub fn teleport_move(&mut self, m: Id, x: i32, y: i32) -> bool {
        self.start_check(m, x, y);
        let b = self.tmbbox;
        let (ox, oy) = (self.borgx, self.borgy);
        let xl = b[LEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> 23;
        let xh = b[RIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> 23;
        let yl = b[BOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> 23;
        let yh = b[TOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.block_things(bx, by, &mut |g, t| {
                    let th = g.m(t);
                    if th.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let tm = g.tmthing.unwrap();
                    let me = g.m(tm);
                    let d = th.radius.wrapping_add(me.radius);
                    if th.x.wrapping_sub(g.tmx).wrapping_abs() >= d || th.y.wrapping_sub(g.tmy).wrapping_abs() >= d || t == tm {
                        return true;
                    }
                    if me.player.is_none() && g.map != 30 {
                        return false;
                    }
                    g.damage_mobj(t, Some(tm), Some(tm), 10000);
                    true
                });
                if !ok {
                    return false;
                }
            }
        }
        self.relocate(m, x, y);
        true
    }

    // ---- sliding ----
    pub fn slide_move(&mut self, m: Id) {
        self.slidemo = m;
        let mut tries = 0;
        loop {
            tries += 1;
            if tries == 3 {
                break;
            }
            let mo = self.m(m);
            let r = mo.radius;
            let (x, y, mx, my) = (mo.x, mo.y, mo.momx, mo.momy);
            let (leadx, trailx) = if mx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if my > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.bestslidefrac = FRACUNIT + 1;
            for (sx, sy) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                self.path_traverse(sx, sy, sx.wrapping_add(mx), sy.wrapping_add(my), false, Game::ptr_slide);
            }
            if self.bestslidefrac == FRACUNIT + 1 {
                break;
            }
            let best = self.bestslidefrac;
            let f = best - 0x800;
            if f > 0 {
                let (nx, ny) = (fmul(mx, f), fmul(my, f));
                if !self.try_move(m, x.wrapping_add(nx), y.wrapping_add(ny)) {
                    break;
                }
            }
            let rem = (FRACUNIT - best).min(FRACUNIT);
            if rem <= 0 {
                return;
            }
            // the move can have changed the momentum (a crossed line can teleport)
            let mo = self.m(m);
            let mut tx = fmul(mo.momx, rem);
            let mut ty = fmul(mo.momy, rem);
            let l = &self.lines[self.bestslideline];
            match l.slope {
                Slope::Horizontal => ty = 0,
                Slope::Vertical => tx = 0,
                _ => {
                    let mut la = point_to_angle2(0, 0, l.dx, l.dy);
                    if on_line_side(mo.x, mo.y, l) == 1 {
                        la = la.wrapping_add(ANG180);
                    }
                    let mut d = point_to_angle2(0, 0, tx, ty).wrapping_sub(la);
                    if d > ANG180 {
                        d = d.wrapping_add(ANG180);
                    }
                    let len = fmul(approx_distance(tx, ty), cos_a(d));
                    tx = fmul(len, cos_a(la));
                    ty = fmul(len, sin_a(la));
                }
            }
            let mo = self.mm(m);
            mo.momx = tx;
            mo.momy = ty;
            let (x, y) = (mo.x, mo.y);
            if self.try_move(m, x.wrapping_add(tx), y.wrapping_add(ty)) {
                return;
            }
        }
        // stairstep
        let mo = self.m(m);
        let (x, y, my) = (mo.x, mo.y, mo.momy);
        if !self.try_move(m, x, y.wrapping_add(my)) {
            let mo = self.m(m);
            let (x, y, mx) = (mo.x, mo.y, mo.momx);
            self.try_move(m, x.wrapping_add(mx), y);
        }
    }

    fn ptr_slide(&mut self, i: Intercept) -> bool {
        let li = i.id as usize;
        let m = self.slidemo;
        let l = &self.lines[li];
        if l.flags & 4 == 0 {
            let mo = self.m(m);
            if on_line_side(mo.x, mo.y, l) == 1 {
                return true;
            }
        } else {
            self.line_opening(li);
            let mo = self.m(m);
            if self.openrange >= mo.height && self.opentop.wrapping_sub(mo.z) >= mo.height && self.openbottom.wrapping_sub(mo.z) <= STEP {
                return true;
            }
        }
        if i.frac < self.bestslidefrac {
            self.bestslidefrac = i.frac;
            self.bestslideline = li;
        }
        false
    }

    // ---- traces ----
    fn pit_add_line(&mut self, li: usize) -> bool {
        let t = self.trace;
        let l = &self.lines[li];
        let lim = 16 * FRACUNIT;
        let (s1, s2) = if t.dx > lim || t.dy > lim || t.dx < -lim || t.dy < -lim {
            (divline_side(l.v1.x, l.v1.y, &t), divline_side(l.v2.x, l.v2.y, &t))
        } else {
            (on_line_side(t.x, t.y, l), on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), l))
        };
        if s1 == s2 {
            return true;
        }
        let frac = intercept_vector(&t, &line_div(l));
        if frac >= 0 {
            self.add_intercept(Intercept { frac, line: true, id: li as u32 });
        }
        true
    }

    fn pit_add_thing(&mut self, t: Id) -> bool {
        let tr = self.trace;
        let o = self.m(t);
        let r = o.radius;
        let (x1, x2) = (o.x.wrapping_sub(r), o.x.wrapping_add(r));
        let (y1, y2) = if (tr.dx ^ tr.dy) > 0 {
            (o.y.wrapping_add(r), o.y.wrapping_sub(r))
        } else {
            (o.y.wrapping_sub(r), o.y.wrapping_add(r))
        };
        if divline_side(x1, y1, &tr) == divline_side(x2, y2, &tr) {
            return true;
        }
        let frac = intercept_vector(&tr, &Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) });
        if frac >= 0 {
            self.add_intercept(Intercept { frac, line: false, id: t });
        }
        true
    }

    fn add_intercept(&mut self, i: Intercept) {
        self.intercepts.push(i);
        let n = self.intercepts.len();
        if n <= 130 {
            return;
        }
        let kind = i.line as i32;
        let (low, high) = (i.frac as i16, (i.frac >> 16) as i16);
        let k16 = kind as i16;
        let ps = &mut self.playerstarts;
        match n {
            131 => self.openbottom = kind,
            143 => self.bulletslope = kind,
            145 => {
                ps[0].angle = low;
                ps[0].typ = high;
                ps[0].options = k16;
                ps[1].x = 0;
            }
            146 => {
                ps[1].typ = low;
                ps[1].options = high;
                ps[2].x = k16;
                ps[2].y = 0;
            }
            147 => {
                ps[2].options = low;
                ps[3].x = high;
                ps[3].y = k16;
                ps[3].angle = 0;
            }
            148 => self.bmapw = kind,
            149 => {
                self.borgx = i.frac;
                self.borgy = kind;
            }
            150 => self.bmaph = i.frac,
            _ => {}
        }
    }

    pub fn path_traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, things: bool, trav: Trav) -> bool {
        let (mut x1, mut y1) = (x1, y1);
        self.validcount += 1;
        self.intercepts.clear();
        const CELL: i32 = 128 * FRACUNIT;
        if x1.wrapping_sub(self.borgx) & (CELL - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if y1.wrapping_sub(self.borgy) & (CELL - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(self.borgx);
        let y1 = y1.wrapping_sub(self.borgy);
        let x2 = x2.wrapping_sub(self.borgx);
        let y2 = y2.wrapping_sub(self.borgy);
        let (xt1, yt1, xt2, yt2) = (x1 >> 23, y1 >> 23, x2 >> 23, y2 >> 23);
        let guide = |a1: i32, b1: i32, a2: i32, b2: i32, t1: i32, t2: i32| {
            let fr = (a1 >> 7) & 0xffff;
            let (step, part, rate) = if t2 > t1 {
                (1, FRACUNIT - fr, fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else if t2 < t1 {
                (-1, fr, fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else {
                (0, FRACUNIT, 256 * FRACUNIT)
            };
            (step, (b1 >> 7).wrapping_add(fmul(part, rate)), rate)
        };
        let (mxs, mut yi, ystep) = guide(x1, y1, x2, y2, xt1, xt2);
        let (mys, mut xi, xstep) = guide(y1, x1, y2, x2, yt1, yt2);
        let (mut mx, mut my) = (xt1, yt1);
        for _ in 0..64 {
            self.block_lines(mx, my, Game::pit_add_line);
            if things {
                self.block_things(mx, my, &mut |g, t| g.pit_add_thing(t));
            }
            if mx == xt2 && my == yt2 {
                break;
            }
            if (yi >> 16) == my {
                yi = yi.wrapping_add(ystep);
                mx += mxs;
            } else if (xi >> 16) == mx {
                xi = xi.wrapping_add(xstep);
                my += mys;
            }
        }
        // hand the crossings over, nearest first, equal ones in the order of finding
        let mut ints = std::mem::take(&mut self.intercepts);
        ints.sort_by_key(|i| i.frac);
        let mut res = true;
        for &i in ints.iter() {
            if i.frac > FRACUNIT {
                break;
            }
            if !trav(self, i) {
                res = false;
                break;
            }
        }
        self.intercepts = ints;
        res
    }

    // ---- aiming and shots ----
    fn trace_end(&self, t: Option<Id>, angle: u32, dist: i32) -> (i32, i32, i32, i32, i32) {
        let (x, y, z, h) = match t {
            Some(t) => { let o = self.m(t); (o.x, o.y, o.z, o.height) }
            None => (0, 0, 0, 0),
        };
        let d = dist >> 16;
        (
            x,
            y,
            x.wrapping_add(d.wrapping_mul(cos_a(angle))),
            y.wrapping_add(d.wrapping_mul(sin_a(angle))),
            z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT),
        )
    }

    pub fn aim_line_attack(&mut self, t: Option<Id>, angle: u32, dist: i32) -> i32 {
        let (x, y, x2, y2, sz) = self.trace_end(t, angle, dist);
        self.shootthing = t;
        self.shootz = sz;
        self.topslope = 40960;
        self.bottomslope = -40960;
        self.attackrange = dist;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, true, Game::ptr_aim);
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    fn ptr_aim(&mut self, i: Intercept) -> bool {
        let dist = fmul(self.attackrange, i.frac);
        if i.line {
            let li = i.id as usize;
            if self.lines[li].flags & 4 == 0 {
                return false;
            }
            self.line_opening(li);
            if self.openbottom >= self.opentop {
                return false;
            }
            let (df, dc) = self.heights_differ(li);
            if df {
                let s = fdiv(self.openbottom.wrapping_sub(self.shootz), dist);
                if s > self.bottomslope {
                    self.bottomslope = s;
                }
            }
            if dc {
                let s = fdiv(self.opentop.wrapping_sub(self.shootz), dist);
                if s < self.topslope {
                    self.topslope = s;
                }
            }
            return self.topslope > self.bottomslope;
        }
        if Some(i.id) == self.shootthing {
            return true;
        }
        let th = self.m(i.id);
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let top = fdiv(th.z.wrapping_add(th.height).wrapping_sub(self.shootz), dist);
        if top < self.bottomslope {
            return true;
        }
        let bot = fdiv(th.z.wrapping_sub(self.shootz), dist);
        if bot > self.topslope {
            return true;
        }
        self.aimslope = top.min(self.topslope).wrapping_add(bot.max(self.bottomslope)) / 2;
        self.linetarget = Some(i.id);
        false
    }

    fn heights_differ(&self, li: usize) -> (bool, bool) {
        let l = &self.lines[li];
        match l.back {
            None => (true, true),
            Some(b) => {
                let (f, b) = (&self.sectors[l.front], &self.sectors[b]);
                (f.floor != b.floor, f.ceil != b.ceil)
            }
        }
    }

    pub fn line_attack(&mut self, t: Option<Id>, angle: u32, dist: i32, slope: i32, damage: i32) {
        let (x, y, x2, y2, sz) = self.trace_end(t, angle, dist);
        self.shootthing = t;
        self.la_damage = damage;
        self.shootz = sz;
        self.attackrange = dist;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, true, Game::ptr_shoot);
    }

    fn hit_point(&self, frac: i32, closer: i32) -> (i32, i32, i32) {
        let f = frac.wrapping_sub(fdiv(closer, self.attackrange));
        let t = self.trace;
        (
            t.x.wrapping_add(fmul(t.dx, f)),
            t.y.wrapping_add(fmul(t.dy, f)),
            self.shootz.wrapping_add(fmul(self.aimslope, fmul(f, self.attackrange))),
        )
    }

    fn ptr_shoot(&mut self, i: Intercept) -> bool {
        let dist = fmul(self.attackrange, i.frac);
        if i.line {
            let li = i.id as usize;
            if self.lines[li].special != 0 {
                if let Some(t) = self.shootthing {
                    self.shoot_special_line(t, li);
                }
            }
            if self.lines[li].flags & 4 != 0 {
                self.line_opening(li);
                let (df, dc) = self.heights_differ(li);
                let hit = (df && fdiv(self.openbottom.wrapping_sub(self.shootz), dist) > self.aimslope)
                    || (dc && fdiv(self.opentop.wrapping_sub(self.shootz), dist) < self.aimslope);
                if !hit {
                    return true;
                }
            }
            let (x, y, z) = self.hit_point(i.frac, 4 * FRACUNIT);
            let l = &self.lines[li];
            let sky = self.tex.skyflat;
            if self.sectors[l.front].ceilpic == sky {
                if z > self.sectors[l.front].ceil {
                    return false;
                }
                if let Some(b) = l.back {
                    if self.sectors[b].ceilpic == sky {
                        return false;
                    }
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        if Some(i.id) == self.shootthing {
            return true;
        }
        let th = self.m(i.id);
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let noblood = th.flags & MF_NO_BLOOD != 0;
        if fdiv(th.z.wrapping_add(th.height).wrapping_sub(self.shootz), dist) < self.aimslope {
            return true;
        }
        if fdiv(th.z.wrapping_sub(self.shootz), dist) > self.aimslope {
            return true;
        }
        let (x, y, z) = self.hit_point(i.frac, 10 * FRACUNIT);
        let (src, dmg) = (self.shootthing, self.la_damage);
        if noblood {
            self.spawn_puff(x, y, z);
        } else {
            self.spawn_blood(x, y, z, dmg);
        }
        if dmg != 0 {
            self.damage_mobj(i.id, src, src, dmg);
        }
        false
    }

    // ---- using ----
    pub fn use_lines(&mut self, p: usize) {
        let m = self.players[p].mo.unwrap();
        let mo = self.m(m);
        let a = mo.angle;
        let (x, y) = (mo.x, mo.y);
        self.shootthing = Some(m);
        self.path_traverse(x, y, x.wrapping_add(64i32.wrapping_mul(cos_a(a))), y.wrapping_add(64i32.wrapping_mul(sin_a(a))), false, |g, i| {
            let li = i.id as usize;
            let m = g.shootthing.unwrap();
            if g.lines[li].special == 0 {
                g.line_opening(li);
                if g.openrange <= 0 {
                    g.sound_mobj(m, SFX_NOWAY);
                    return false;
                }
                return true;
            }
            let side = on_line_side(g.m(m).x, g.m(m).y, &g.lines[li]);
            g.use_special_line(m, li, side);
            false
        });
    }

    // ---- blasts ----
    pub fn radius_attack(&mut self, spot: Id, source: Option<Id>, damage: i32) {
        let d = damage << 16;
        let (x, y) = (self.m(spot).x, self.m(spot).y);
        let yh = y.wrapping_add(d).wrapping_sub(self.borgy) >> 23;
        let yl = y.wrapping_sub(d).wrapping_sub(self.borgy) >> 23;
        let xh = x.wrapping_add(d).wrapping_sub(self.borgx) >> 23;
        let xl = x.wrapping_sub(d).wrapping_sub(self.borgx) >> 23;
        for by in yl..=yh {
            for bx in xl..=xh {
                self.block_things(bx, by, &mut |g, t| {
                    let th = g.m(t);
                    if th.flags & MF_SHOOTABLE == 0 || th.typ == MT_CYBERDEMON || th.typ == MT_SPIDER_MASTERMIND {
                        return true;
                    }
                    let s = g.m(spot);
                    let dx = th.x.wrapping_sub(s.x).wrapping_abs();
                    let dy = th.y.wrapping_sub(s.y).wrapping_abs();
                    let dist = (dx.max(dy).wrapping_sub(th.radius) >> 16).max(0);
                    if dist >= damage {
                        return true;
                    }
                    if g.check_sight(t, spot) {
                        g.damage_mobj(t, Some(spot), source, damage - dist);
                    }
                    true
                });
            }
        }
    }

    // ---- moving floors and ceilings ----
    /// The squeeze check. Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sec: usize, crush: bool) -> bool {
        self.nofit = false;
        self.crushchange = crush;
        let b = self.sectors[sec].blockbox;
        for bx in b[LEFT]..=b[RIGHT] {
            for by in b[BOTTOM]..=b[TOP] {
                self.block_things(bx, by, &mut |g, t| {
                    g.pit_change_sector(t);
                    true
                });
            }
        }
        self.nofit
    }

    fn pit_change_sector(&mut self, t: Id) {
        let mo = self.m(t);
        let onfloor = mo.z == mo.floorz;
        let (x, y) = (mo.x, mo.y);
        self.check_position(t, x, y);
        let (f, c) = (self.tmfloorz, self.tmceilingz);
        let mo = self.mm(t);
        mo.floorz = f;
        mo.ceilingz = c;
        if onfloor {
            mo.z = f;
        } else if mo.z.wrapping_add(mo.height) > c {
            mo.z = c.wrapping_sub(mo.height);
        }
        if c.wrapping_sub(f) >= mo.height {
            return;
        }
        if mo.health <= 0 {
            self.set_state(t, S_CRUSHED_REMAINS);
            let mo = self.mm(t);
            mo.flags &= !MF_SOLID;
            mo.height = 0;
            mo.radius = 0;
            return;
        }
        if mo.flags & MF_DROPPED != 0 {
            self.remove_mobj(t);
            return;
        }
        if mo.flags & MF_SHOOTABLE == 0 {
            return;
        }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(t, None, None, 10);
            let mo = self.m(t);
            let (x, y, z) = (mo.x, mo.y, mo.z.wrapping_add(mo.height / 2));
            let b = self.spawn_mobj(x, y, z, MT_BLOOD);
            let mx = self.subrnd() << 12;
            let my = self.subrnd() << 12;
            let o = self.mm(b);
            o.momx = mx;
            o.momy = my;
        }
    }

    // ---- sight ----
    pub fn check_sight(&mut self, t1: Id, t2: Id) -> bool {
        let (a, b) = (&self.mobjs[t1 as usize], &self.mobjs[t2 as usize]);
        let pnum = a.sector * self.nsec + b.sector;
        if self.reject[pnum >> 3] & (1 << (pnum & 7)) != 0 {
            return false;
        }
        let eye = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let top = b.z.wrapping_add(b.height).wrapping_sub(eye);
        let bot = b.z.wrapping_sub(eye);
        let tr = Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        self.validcount += 1;
        self.sightzstart = eye;
        self.topslope = top;
        self.bottomslope = bot;
        let root = if self.nodes.is_empty() { 0x8000 } else { self.nodes.len() as u32 - 1 };
        self.cross_bsp(root as u16, &tr)
    }

    fn cross_bsp(&mut self, n: u16, tr: &Divline) -> bool {
        if n & 0x8000 != 0 {
            return self.cross_subsector((n & 0x7fff) as usize, tr);
        }
        let nd = &self.nodes[n as usize];
        let dl = Divline { x: nd.x, y: nd.y, dx: nd.dx, dy: nd.dy };
        let child = nd.child;
        let side = sight_side(tr.x, tr.y, &dl) & 1;
        if !self.cross_bsp(child[side], tr) {
            return false;
        }
        if side == sight_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        self.cross_bsp(child[side ^ 1], tr)
    }

    fn cross_subsector(&mut self, n: usize, tr: &Divline) -> bool {
        let ss = self.subsectors[n];
        for si in ss.first..ss.first + ss.num {
            let li = self.segs[si].line;
            let valid = self.validcount;
            let l = &mut self.lines[li];
            if l.valid == valid {
                continue;
            }
            l.valid = valid;
            let l = &self.lines[li];
            if sight_side(l.v1.x, l.v1.y, tr) == sight_side(l.v2.x, l.v2.y, tr) {
                continue;
            }
            let dl = line_div(l);
            if sight_side(tr.x, tr.y, &dl) == sight_side(self.t2x, self.t2y, &dl) {
                continue;
            }
            let back = match l.back {
                None => return false,
                Some(b) => b,
            };
            if l.flags & 4 == 0 {
                return false;
            }
            let (f, b) = (&self.sectors[l.front], &self.sectors[back]);
            if f.floor == b.floor && f.ceil == b.ceil {
                continue;
            }
            let top = f.ceil.min(b.ceil);
            let bottom = f.floor.max(b.floor);
            if bottom >= top {
                return false;
            }
            let frac = intercept_vector(tr, &dl);
            if f.floor != b.floor {
                let s = fdiv(bottom.wrapping_sub(self.sightzstart), frac);
                if s > self.bottomslope {
                    self.bottomslope = s;
                }
            }
            if f.ceil != b.ceil {
                let s = fdiv(top.wrapping_sub(self.sightzstart), frac);
                if s < self.topslope {
                    self.topslope = s;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }
}
