//! Movement, collision, shots, sight (chapter 05)
use crate::data::*;
use crate::game::*;

/// A line given by a start and two lengths: x, y, dx, dy
pub type Div = (i32, i32, i32, i32);

/// §1.2, side of a trace: 0 front, 1 back
pub fn div_side(x: i32, y: i32, l: &Div) -> i32 {
    let (lx, ly, ldx, ldy) = *l;
    if ldx == 0 {
        return if x <= lx { (ldy > 0) as i32 } else { (ldy < 0) as i32 };
    }
    if ldy == 0 {
        return if y <= ly { (ldx < 0) as i32 } else { (ldx > 0) as i32 };
    }
    let (dx, dy) = (x.wrapping_sub(lx), y.wrapping_sub(ly));
    if (ldy ^ ldx ^ dx ^ dy) < 0 {
        return ((ldy ^ dx) < 0) as i32;
    }
    let left = fmul(ldy >> 8, dx >> 8);
    let right = fmul(dy >> 8, ldx >> 8);
    (right >= left) as i32
}
/// §1.3, side of a split
pub fn node_side(x: i32, y: i32, l: &Div) -> usize {
    let (lx, ly, ldx, ldy) = *l;
    if ldx == 0 {
        return if x <= lx { (ldy > 0) as usize } else { (ldy < 0) as usize };
    }
    if ldy == 0 {
        return if y <= ly { (ldx < 0) as usize } else { (ldx > 0) as usize };
    }
    let (dx, dy) = (x.wrapping_sub(lx), y.wrapping_sub(ly));
    if (ldy ^ ldx ^ dx ^ dy) < 0 {
        return ((ldy ^ dx) < 0) as usize;
    }
    let left = fmul(ldy >> 16, dx);
    let right = fmul(dy, ldx >> 16);
    (right >= left) as usize
}
/// §1.1, side of a map line
pub fn line_side(x: i32, y: i32, l: &Line) -> i32 {
    if l.dx == 0 {
        return if x <= l.v1.0 { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.v1.1 { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let (dx, dy) = (x.wrapping_sub(l.v1.0), y.wrapping_sub(l.v1.1));
    let left = fmul(l.dy >> 16, dx);
    let right = fmul(dy, l.dx >> 16);
    (right >= left) as i32
}
/// §13.3: 2 is "on the line"
fn sight_side(x: i32, y: i32, l: &Div) -> i32 {
    let (lx, ly, ldx, ldy) = *l;
    if ldx == 0 {
        if x == lx {
            return 2;
        }
        return if x <= lx { (ldy > 0) as i32 } else { (ldy < 0) as i32 };
    }
    if ldy == 0 {
        if x == ly {
            return 2;
        }
        return if y <= ly { (ldx < 0) as i32 } else { (ldx > 0) as i32 };
    }
    let (dx, dy) = (x.wrapping_sub(lx), y.wrapping_sub(ly));
    let left = (ldy >> 16).wrapping_mul(dx >> 16);
    let right = (dy >> 16).wrapping_mul(ldx >> 16);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}
/// §1.4
fn crossing(trace: &Div, l: &Div) -> i32 {
    let den = fmul(l.3 >> 8, trace.2).wrapping_sub(fmul(l.2 >> 8, trace.3));
    if den == 0 {
        return 0;
    }
    let num = fmul(l.0.wrapping_sub(trace.0) >> 8, l.3).wrapping_add(fmul(trace.1.wrapping_sub(l.1) >> 8, l.2));
    fdiv(num, den)
}
fn ldiv(l: &Line) -> Div {
    (l.v1.0, l.v1.1, l.dx, l.dy)
}

enum Tr {
    Slide(usize),
    Aim,
    Shoot,
    Use(usize),
}
#[derive(Clone, Copy, Default)]
pub struct Shot {
    thing: i32,
    z: i32,
    top: i32,
    bottom: i32,
    slope: i32,
    damage: i32,
}

impl Game {
    pub fn subsector_at(&self, x: i32, y: i32) -> usize {
        if self.l.nodes.is_empty() {
            return 0;
        }
        let mut n = self.l.nodes.len() as u32 - 1;
        while n & 0x8000 == 0 {
            let nd = &self.l.nodes[n as usize];
            n = nd.child[node_side(x, y, &(nd.x, nd.y, nd.dx, nd.dy))];
        }
        (n & 0x7fff) as usize
    }
    pub fn sector_at(&self, x: i32, y: i32) -> usize {
        self.l.subsectors[self.subsector_at(x, y)].sector
    }
    #[inline]
    pub fn cell(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.l.bmwidth || by >= self.l.bmheight {
            return None;
        }
        let i = by.wrapping_mul(self.l.bmwidth).wrapping_add(bx) as usize;
        (i < self.l.blocklinks.len()).then_some(i)
    }
    fn cell_lines(&self, bx: i32, by: i32) -> usize {
        match self.cell(bx, by) {
            Some(c) => self.l.blockmap[4 + c] as u16 as usize,
            None => usize::MAX,
        }
    }
    // ------------------------------------------------------------ links (§2)
    pub fn unset_position(&mut self, m: usize) {
        let mo = &self.mobjs[m];
        let (sn, sp, bn, bp, sec, fl, x, y) = (mo.snext, mo.sprev, mo.bnext, mo.bprev, mo.sector, mo.flags, mo.x, mo.y);
        if fl & MF_NOSECTOR == 0 {
            if sn >= 0 {
                self.mobjs[sn as usize].sprev = sp;
            }
            if sp >= 0 {
                self.mobjs[sp as usize].snext = sn;
            } else {
                self.l.sectors[sec].things = sn;
            }
        }
        if fl & MF_NOBLOCKMAP == 0 {
            if bn >= 0 {
                self.mobjs[bn as usize].bprev = bp;
            }
            if bp >= 0 {
                self.mobjs[bp as usize].bnext = bn;
            } else {
                let bx = x.wrapping_sub(self.l.bmorgx) >> 23;
                let by = y.wrapping_sub(self.l.bmorgy) >> 23;
                if let Some(c) = self.cell(bx, by) {
                    self.l.blocklinks[c] = bn;
                }
            }
        }
    }
    pub fn set_position(&mut self, m: usize) {
        let (x, y, fl) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].flags);
        let ss = self.subsector_at(x, y);
        let sec = self.l.subsectors[ss].sector;
        self.mobjs[m].subsector = ss;
        self.mobjs[m].sector = sec;
        if fl & MF_NOSECTOR == 0 {
            let h = self.l.sectors[sec].things;
            self.mobjs[m].sprev = NONE;
            self.mobjs[m].snext = h;
            if h >= 0 {
                self.mobjs[h as usize].sprev = m as i32;
            }
            self.l.sectors[sec].things = m as i32;
        }
        if fl & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.l.bmorgx) >> 23;
            let by = y.wrapping_sub(self.l.bmorgy) >> 23;
            if let Some(c) = self.cell(bx, by) {
                let h = self.l.blocklinks[c];
                self.mobjs[m].bprev = NONE;
                self.mobjs[m].bnext = h;
                if h >= 0 {
                    self.mobjs[h as usize].bprev = m as i32;
                }
                self.l.blocklinks[c] = m as i32;
            } else {
                self.mobjs[m].bnext = NONE;
                self.mobjs[m].bprev = NONE;
            }
        }
    }
    /// Every object of a cell, with the next one looked up after the visit
    fn cell_things(&mut self, bx: i32, by: i32, mut f: impl FnMut(&mut Game, usize) -> bool) -> bool {
        let Some(c) = self.cell(bx, by) else { return true };
        let mut m = self.l.blocklinks[c];
        while m >= 0 {
            if !f(self, m as usize) {
                return false;
            }
            m = self.mobjs[m as usize].bnext;
        }
        true
    }
    pub fn things_in_cell(&mut self, bx: i32, by: i32, f: impl FnMut(&mut Game, usize) -> bool) -> bool {
        self.cell_things(bx, by, f)
    }

    // ------------------------------------------------------------ opening (§1.5)
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.l.lines[li];
        if l.sides[1] == -1 {
            self.openrange = 0;
            return;
        }
        let (f, b) = (&self.l.sectors[l.front as usize], &self.l.sectors[l.back as usize]);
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

    // ------------------------------------------------------------ position check (§3)
    fn check_begin(&mut self, m: usize, x: i32, y: i32) {
        self.tmthing = m as i32;
        self.tmflags = self.mobjs[m].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[m].radius;
        self.tmbbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let sec = self.sector_at(x, y);
        self.ceilingline = NONE;
        self.tmfloorz = self.l.sectors[sec].floor;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.l.sectors[sec].ceil;
        self.validcount += 1;
        self.numspechit = 0;
    }
    fn cell_range(&self, widen: i32) -> (i32, i32, i32, i32) {
        let b = &self.tmbbox;
        (
            b[2].wrapping_sub(self.l.bmorgx).wrapping_sub(widen) >> 23,
            b[3].wrapping_sub(self.l.bmorgx).wrapping_add(widen) >> 23,
            b[1].wrapping_sub(self.l.bmorgy).wrapping_sub(widen) >> 23,
            b[0].wrapping_sub(self.l.bmorgy).wrapping_add(widen) >> 23,
        )
    }
    pub fn check_position(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.check_begin(m, x, y);
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let (xl, xh, yl, yh) = self.cell_range(32 * FU);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.cell_things(bx, by, |g, t| g.check_thing(t)) {
                    return false;
                }
            }
        }
        let (xl, xh, yl, yh) = self.cell_range(0);
        for bx in xl..=xh {
            for by in yl..=yh {
                let mut p = self.cell_lines(bx, by);
                while p < self.l.blockmap.len() && self.l.blockmap[p] != -1 {
                    let li = self.l.blockmap[p] as u16 as usize;
                    p += 1;
                    if self.l.lines[li].valid == self.validcount {
                        continue;
                    }
                    self.l.lines[li].valid = self.validcount;
                    if !self.check_line(li) {
                        return false;
                    }
                }
            }
        }
        true
    }
    fn check_thing(&mut self, t: usize) -> bool {
        let th = &self.mobjs[t];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = self.tmthing as usize;
        let me = &self.mobjs[tm];
        let bd = th.radius.wrapping_add(me.radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= bd || th.y.wrapping_sub(self.tmy).wrapping_abs() >= bd {
            return true;
        }
        if t == tm {
            return true;
        }
        if me.flags & MF_SKULLFLY != 0 {
            let dmg = self.info(tm).damage;
            let d = self.roll(8, dmg);
            self.damage_mobj(t, tm as i32, tm as i32, d);
            let tm = self.tmthing as usize;
            let me = &mut self.mobjs[tm];
            me.flags &= !MF_SKULLFLY;
            me.momx = 0;
            me.momy = 0;
            me.momz = 0;
            let st = self.info(tm).spawnstate;
            self.set_state(tm, st);
            return false;
        }
        if me.flags & MF_MISSILE != 0 {
            if me.z > th.z.wrapping_add(th.height) || me.z.wrapping_add(me.height) < th.z {
                return true;
            }
            if me.target != NONE {
                let sh = self.mobjs[me.target as usize].typ;
                if sh == th.typ || (sh == 17 && th.typ == 15) || (sh == 15 && th.typ == 17) {
                    if t as i32 == me.target {
                        return true;
                    }
                    if th.typ != 0 {
                        return false;
                    }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 {
                return th.flags & MF_SOLID == 0;
            }
            let src = me.target;
            let dmg = self.info(tm).damage;
            let d = self.roll(MISSILE_ROLL, dmg);
            self.damage_mobj(t, tm as i32, src, d);
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.touch_special(t, tm);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }
    fn box_on_side(&self, b: &[i32; 4], l: &Line) -> i32 {
        let (p1, p2) = match l.slope {
            ST_HORIZ => {
                let (mut a, mut c) = ((b[0] > l.v1.1) as i32, (b[1] > l.v1.1) as i32);
                if l.dx < 0 {
                    a ^= 1;
                    c ^= 1;
                }
                (a, c)
            }
            ST_VERT => {
                let (mut a, mut c) = ((b[3] < l.v1.0) as i32, (b[2] < l.v1.0) as i32);
                if l.dy < 0 {
                    a ^= 1;
                    c ^= 1;
                }
                (a, c)
            }
            ST_POS => (line_side(b[2], b[0], l), line_side(b[3], b[1], l)),
            _ => (line_side(b[3], b[0], l), line_side(b[2], b[1], l)),
        };
        if p1 == p2 {
            p1
        } else {
            -1
        }
    }
    fn check_line(&mut self, li: usize) -> bool {
        let l = self.l.lines[li];
        let b = self.tmbbox;
        if b[3] <= l.bbox[2] || b[2] >= l.bbox[3] || b[0] <= l.bbox[1] || b[1] >= l.bbox[0] {
            return true;
        }
        if self.box_on_side(&b, &l) != -1 {
            return true;
        }
        if l.back == NONE {
            return false;
        }
        let me = &self.mobjs[self.tmthing as usize];
        if me.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if me.player == NONE && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.line_opening(li);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = li as i32;
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoffz {
            self.tmdropoffz = self.lowfloor;
        }
        if l.special != 0 {
            let n = self.numspechit.max(0) as usize;
            if n < self.spechit.len() {
                self.spechit[n] = li;
            } else {
                self.spechit.push(li);
            }
            self.numspechit = n as i32 + 1;
            if n + 1 > 8 {
                let val = 0x01C09C98 + 0x3E * li as i32;
                match n + 1 {
                    9..=12 => self.tmbbox[n + 1 - 9] = val,
                    13 if self.in_changesector => self.crushchange = true,
                    14 if self.in_changesector => self.nofit = false,
                    _ => {}
                }
            }
        }
        true
    }

    // ------------------------------------------------------------ moving (§4)
    pub fn try_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.check_position(m, x, y) {
            return false;
        }
        let mo = &self.mobjs[m];
        if mo.flags & MF_NOCLIP == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < mo.height {
                return false;
            }
            self.floatok = true;
            let tele = mo.flags & MF_TELEPORT != 0;
            if !tele && self.tmceilingz.wrapping_sub(mo.z) < mo.height {
                return false;
            }
            if !tele && self.tmfloorz.wrapping_sub(mo.z) > STEP_UP {
                return false;
            }
            if mo.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FU {
                return false;
            }
        }
        self.unset_position(m);
        let (f, c) = (self.tmfloorz, self.tmceilingz);
        let mo = &mut self.mobjs[m];
        let (ox, oy) = (mo.x, mo.y);
        mo.floorz = f;
        mo.ceilingz = c;
        mo.x = x;
        mo.y = y;
        self.set_position(m);
        if self.mobjs[m].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            while self.numspechit > 0 {
                self.numspechit -= 1;
                let li = self.spechit[self.numspechit as usize];
                let l = self.l.lines[li];
                let mo = &self.mobjs[m];
                let side = line_side(mo.x, mo.y, &l);
                let old = line_side(ox, oy, &l);
                if side != old && l.special != 0 {
                    self.cross_special(li, old, m);
                }
            }
            self.numspechit = -1;
        }
        true
    }

    // ------------------------------------------------------------ teleport placement (§5)
    pub fn teleport_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.check_begin(m, x, y);
        let (xl, xh, yl, yh) = self.cell_range(32 * FU);
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.cell_things(bx, by, |g, t| {
                    let tm = g.tmthing as usize;
                    let (th, me) = (&g.mobjs[t], &g.mobjs[tm]);
                    if th.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let bd = th.radius.wrapping_add(me.radius);
                    if th.x.wrapping_sub(g.tmx).wrapping_abs() >= bd || th.y.wrapping_sub(g.tmy).wrapping_abs() >= bd || t == tm {
                        return true;
                    }
                    if me.player == NONE && g.map != 30 {
                        return false;
                    }
                    g.damage_mobj(t, tm as i32, tm as i32, 10000);
                    true
                });
                if !ok {
                    return false;
                }
            }
        }
        self.unset_position(m);
        let (f, c) = (self.tmfloorz, self.tmceilingz);
        let mo = &mut self.mobjs[m];
        mo.floorz = f;
        mo.ceilingz = c;
        mo.x = x;
        mo.y = y;
        self.set_position(m);
        true
    }

    // ------------------------------------------------------------ sliding (§6)
    pub fn slide_move(&mut self, m: usize) {
        for _ in 0..2 {
            let mo = &self.mobjs[m];
            let (lx, tx) = if mo.momx > 0 {
                (mo.x.wrapping_add(mo.radius), mo.x.wrapping_sub(mo.radius))
            } else {
                (mo.x.wrapping_sub(mo.radius), mo.x.wrapping_add(mo.radius))
            };
            let (ly, ty) = if mo.momy > 0 {
                (mo.y.wrapping_add(mo.radius), mo.y.wrapping_sub(mo.radius))
            } else {
                (mo.y.wrapping_sub(mo.radius), mo.y.wrapping_add(mo.radius))
            };
            let (mx, my) = (mo.momx, mo.momy);
            let mut best = (FU + 1, 0usize);
            for (x, y) in [(lx, ly), (tx, ly), (lx, ty)] {
                if let Some((f, l)) = self.traverse(x, y, x.wrapping_add(mx), y.wrapping_add(my), false, &mut Tr::Slide(m), &mut Shot::default())
                {
                    if f < best.0 {
                        best = (f, l);
                    }
                }
            }
            if best.0 == FU + 1 {
                break;
            }
            let fr = best.0.wrapping_sub(0x800);
            if fr > 0 {
                let mo = &self.mobjs[m];
                let (nx, ny) = (mo.x.wrapping_add(fmul(mo.momx, fr)), mo.y.wrapping_add(fmul(mo.momy, fr)));
                if !self.try_move(m, nx, ny) {
                    break;
                }
            }
            let rem = (FU - (fr + 0x800)).min(FU);
            if rem <= 0 {
                return;
            }
            let mo = &self.mobjs[m];
            let (mut rx, mut ry) = (fmul(mo.momx, rem), fmul(mo.momy, rem));
            let l = self.l.lines[best.1];
            if l.slope == ST_HORIZ {
                ry = 0;
            } else if l.slope == ST_VERT {
                rx = 0;
            } else {
                let side = line_side(mo.x, mo.y, &l);
                let mut la = angle_to(0, 0, l.dx, l.dy);
                if side == 1 {
                    la = la.wrapping_add(ANG180);
                }
                let mut d = angle_to(0, 0, rx, ry).wrapping_sub(la);
                if d > ANG180 {
                    d = d.wrapping_add(ANG180);
                }
                let nl = fmul(aprox(rx, ry), cosa(d));
                rx = fmul(nl, cosa(la));
                ry = fmul(nl, sina(la));
            }
            let mo = &mut self.mobjs[m];
            mo.momx = rx;
            mo.momy = ry;
            let (nx, ny) = (mo.x.wrapping_add(rx), mo.y.wrapping_add(ry));
            if self.try_move(m, nx, ny) {
                return;
            }
        }
        let mo = &self.mobjs[m];
        let (x, y) = (mo.x, mo.y.wrapping_add(mo.momy));
        if !self.try_move(m, x, y) {
            let mo = &self.mobjs[m];
            let (x, y) = (mo.x.wrapping_add(mo.momx), mo.y);
            self.try_move(m, x, y);
        }
    }

    // ------------------------------------------------------------ traces (§7)
    fn note_crossing(&mut self, i: Intercept) {
        self.intercepts.push(i);
        let n = self.intercepts.len();
        if n <= 130 {
            return;
        }
        let kind = i.line as i32;
        let (lo, hi) = (i.frac as i16, (i.frac >> 16) as i16);
        match n {
            131 => self.openbottom = kind,
            143 => self.bulletslope = kind,
            145 => {
                let s = &mut self.playerstarts;
                s[0].angle = lo;
                s[0].typ = hi;
                s[0].options = kind as i16;
                s[1].x = 0;
            }
            146 => {
                let s = &mut self.playerstarts;
                s[1].typ = lo;
                s[1].options = hi;
                s[2].x = kind as i16;
                s[2].y = 0;
            }
            147 => {
                let s = &mut self.playerstarts;
                s[2].options = lo;
                s[3].x = hi;
                s[3].y = kind as i16;
                s[3].angle = 0;
            }
            148 => self.l.bmwidth = kind,
            149 => {
                self.l.bmorgx = i.frac;
                self.l.bmorgy = kind;
            }
            150 => self.l.bmheight = i.frac,
            _ => {}
        }
    }
    /// For a slide: the first blocking line
    fn traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, things: bool, tr: &mut Tr, sh: &mut Shot) -> Option<(i32, usize)> {
        let (mut x1, mut y1, mut x2, mut y2) = (x1, y1, x2, y2);
        self.validcount += 1;
        self.intercepts.clear();
        const BM: i32 = 128 * FU - 1;
        if x1.wrapping_sub(self.l.bmorgx) & BM == 0 {
            x1 = x1.wrapping_add(FU);
        }
        if y1.wrapping_sub(self.l.bmorgy) & BM == 0 {
            y1 = y1.wrapping_add(FU);
        }
        let trace: Div = (x1, y1, x2.wrapping_sub(x1), y2.wrapping_sub(y1));
        self.trace = trace;
        x1 = x1.wrapping_sub(self.l.bmorgx);
        y1 = y1.wrapping_sub(self.l.bmorgy);
        x2 = x2.wrapping_sub(self.l.bmorgx);
        y2 = y2.wrapping_sub(self.l.bmorgy);
        let (xt1, yt1, xt2, yt2) = (x1 >> 23, y1 >> 23, x2 >> 23, y2 >> 23);
        let guide = |a1: i32, at1: i32, at2: i32, a2: i32, b1: i32, b2: i32| -> (i32, i32, i32) {
            let (step, part, rate) = if at2 > at1 {
                (1, FU - ((a1 >> 7) & 0xffff), fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else if at2 < at1 {
                (-1, (a1 >> 7) & 0xffff, fdiv(b2.wrapping_sub(b1), a2.wrapping_sub(a1).wrapping_abs()))
            } else {
                (0, FU, 256 * FU)
            };
            (step, rate, (b1 >> 7).wrapping_add(fmul(part, rate)))
        };
        let (mxs, ystep, mut yi) = guide(x1, xt1, xt2, x2, y1, y2);
        let (mys, xstep, mut xi) = guide(y1, yt1, yt2, y2, x1, x2);
        let (mut mx, mut my) = (xt1, yt1);
        for _ in 0..64 {
            let mut p = self.cell_lines(mx, my);
            while p < self.l.blockmap.len() && self.l.blockmap[p] != -1 {
                let li = self.l.blockmap[p] as u16 as usize;
                p += 1;
                if self.l.lines[li].valid == self.validcount {
                    continue;
                }
                self.l.lines[li].valid = self.validcount;
                let l = &self.l.lines[li];
                let big = 16 * FU;
                let (s1, s2) = if trace.2 > big || trace.3 > big || trace.2 < -big || trace.3 < -big {
                    (div_side(l.v1.0, l.v1.1, &trace), div_side(l.v2.0, l.v2.1, &trace))
                } else {
                    (line_side(trace.0, trace.1, l), line_side(trace.0.wrapping_add(trace.2), trace.1.wrapping_add(trace.3), l))
                };
                if s1 == s2 {
                    continue;
                }
                let frac = crossing(&trace, &ldiv(l));
                if frac >= 0 {
                    self.note_crossing(Intercept { frac, line: true, idx: li });
                }
            }
            if things {
                let mut m = self.cell(mx, my).map_or(NONE, |c| self.l.blocklinks[c]);
                while m >= 0 {
                    let mo = &self.mobjs[m as usize];
                    let r = mo.radius;
                    let (xa, xb) = (mo.x.wrapping_sub(r), mo.x.wrapping_add(r));
                    let (ya, yb) = if (trace.2 ^ trace.3) > 0 {
                        (mo.y.wrapping_add(r), mo.y.wrapping_sub(r))
                    } else {
                        (mo.y.wrapping_sub(r), mo.y.wrapping_add(r))
                    };
                    let nx = mo.bnext;
                    if div_side(xa, ya, &trace) != div_side(xb, yb, &trace) {
                        let frac = crossing(&trace, &(xa, ya, xb.wrapping_sub(xa), yb.wrapping_sub(ya)));
                        if frac >= 0 {
                            self.note_crossing(Intercept { frac, line: false, idx: m as usize });
                        }
                    }
                    m = nx;
                }
            }
            if mx == xt2 && my == yt2 {
                break;
            }
            if yi >> 16 == my {
                yi = yi.wrapping_add(ystep);
                mx += mxs;
            } else if xi >> 16 == mx {
                xi = xi.wrapping_add(xstep);
                my += mys;
            }
        }
        let mut list = std::mem::take(&mut self.intercepts);
        list.sort_by_key(|i| i.frac);
        let mut res = None;
        for i in &list {
            if i.frac > FU {
                break;
            }
            let go = match tr {
                Tr::Slide(m) => {
                    if self.slide_blocks(*m, i.idx) {
                        res = Some((i.frac, i.idx));
                        false
                    } else {
                        true
                    }
                }
                Tr::Aim => self.aim_crossing(i, sh),
                Tr::Shoot => self.shoot_crossing(i, sh),
                Tr::Use(m) => self.use_crossing(*m, i.idx),
            };
            if !go {
                break;
            }
        }
        list.clear();
        self.intercepts = list;
        res
    }
    fn slide_blocks(&mut self, m: usize, li: usize) -> bool {
        let l = self.l.lines[li];
        let mo = &self.mobjs[m];
        if l.flags & ML_TWOSIDED == 0 {
            return line_side(mo.x, mo.y, &l) == 0;
        }
        let (h, z) = (mo.height, mo.z);
        self.line_opening(li);
        self.openrange < h || self.opentop.wrapping_sub(z) < h || self.openbottom.wrapping_sub(z) > STEP_UP
    }

    // ------------------------------------------------------------ aiming (§8)
    fn shot_start(&self, m: i32, angle: u32, range: i32) -> (i32, i32, i32, i32, i32) {
        let (x, y, z, h) = if m >= 0 {
            let o = &self.mobjs[m as usize];
            (o.x, o.y, o.z, o.height)
        } else {
            (0, 0, 0, 0)
        };
        let r = range >> 16;
        (
            x,
            y,
            x.wrapping_add(r.wrapping_mul(cosa(angle))),
            y.wrapping_add(r.wrapping_mul(sina(angle))),
            z.wrapping_add(h >> 1).wrapping_add(8 * FU),
        )
    }
    pub fn aim_line_attack(&mut self, m: i32, angle: u32, range: i32) -> i32 {
        let (x, y, x2, y2, z) = self.shot_start(m, angle, range);
        let mut sh = Shot { thing: m, z, top: 40960, bottom: -40960, slope: 0, damage: 0 };
        self.attackrange = range;
        self.linetarget = NONE;
        self.traverse(x, y, x2, y2, true, &mut Tr::Aim, &mut sh);
        if self.linetarget != NONE {
            sh.slope
        } else {
            0
        }
    }
    /// the differing floors and ceilings of a line; a missing back side counts as different
    fn differs(&self, l: &Line) -> (bool, bool) {
        if l.back == NONE {
            return (true, true);
        }
        let (f, b) = (&self.l.sectors[l.front as usize], &self.l.sectors[l.back as usize]);
        (f.floor != b.floor, f.ceil != b.ceil)
    }
    fn aim_crossing(&mut self, i: &Intercept, sh: &mut Shot) -> bool {
        let dist = fmul(self.attackrange, i.frac);
        if i.line {
            let l = self.l.lines[i.idx];
            if l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.line_opening(i.idx);
            if self.openbottom >= self.opentop {
                return false;
            }
            let (df, dc) = self.differs(&l);
            if df {
                let s = fdiv(self.openbottom.wrapping_sub(sh.z), dist);
                if s > sh.bottom {
                    sh.bottom = s
                }
            }
            if dc {
                let s = fdiv(self.opentop.wrapping_sub(sh.z), dist);
                if s < sh.top {
                    sh.top = s
                }
            }
            return sh.top > sh.bottom;
        }
        if i.idx as i32 == sh.thing {
            return true;
        }
        let th = &self.mobjs[i.idx];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let mut top = fdiv(th.z.wrapping_add(th.height).wrapping_sub(sh.z), dist);
        if top < sh.bottom {
            return true;
        }
        let mut bot = fdiv(th.z.wrapping_sub(sh.z), dist);
        if bot > sh.top {
            return true;
        }
        top = top.min(sh.top);
        bot = bot.max(sh.bottom);
        sh.slope = top.wrapping_add(bot) / 2;
        self.linetarget = i.idx as i32;
        false
    }

    // ------------------------------------------------------------ shots (§9)
    pub fn line_attack(&mut self, m: usize, angle: u32, range: i32, slope: i32, damage: i32) {
        let (x, y, x2, y2, z) = self.shot_start(m as i32, angle, range);
        let mut sh = Shot { thing: m as i32, z, top: 0, bottom: 0, slope, damage };
        self.attackrange = range;
        self.traverse(x, y, x2, y2, true, &mut Tr::Shoot, &mut sh);
    }
    fn hit_point(&self, frac: i32, back: i32, sh: &Shot) -> (i32, i32, i32) {
        let f = frac.wrapping_sub(fdiv(back, self.attackrange));
        let t = &self.trace;
        (
            t.0.wrapping_add(fmul(t.2, f)),
            t.1.wrapping_add(fmul(t.3, f)),
            sh.z.wrapping_add(fmul(sh.slope, fmul(f, self.attackrange))),
        )
    }
    fn shoot_crossing(&mut self, i: &Intercept, sh: &mut Shot) -> bool {
        // shooting a line may start other traces' results, so keep our own trace
        let trace = self.trace;
        if i.line {
            if self.l.lines[i.idx].special != 0 {
                self.shoot_special(sh.thing as usize, i.idx);
            }
            self.trace = trace;
            let l = self.l.lines[i.idx];
            let dist = fmul(self.attackrange, i.frac);
            let hit = if l.flags & ML_TWOSIDED == 0 {
                true
            } else {
                self.line_opening(i.idx);
                let (df, dc) = self.differs(&l);
                (df && fdiv(self.openbottom.wrapping_sub(sh.z), dist) > sh.slope) || (dc && fdiv(self.opentop.wrapping_sub(sh.z), dist) < sh.slope)
            };
            if !hit {
                return true;
            }
            let (x, y, z) = self.hit_point(i.frac, 4 * FU, sh);
            let fs = &self.l.sectors[l.front as usize];
            if fs.ceilpic == self.skyflat {
                if z > fs.ceil {
                    return false;
                }
                if l.back != NONE && self.l.sectors[l.back as usize].ceilpic == self.skyflat {
                    return false;
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        if i.idx as i32 == sh.thing {
            return true;
        }
        let th = &self.mobjs[i.idx];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fmul(self.attackrange, i.frac);
        if fdiv(th.z.wrapping_add(th.height).wrapping_sub(sh.z), dist) < sh.slope {
            return true;
        }
        if fdiv(th.z.wrapping_sub(sh.z), dist) > sh.slope {
            return true;
        }
        let noblood = th.flags & MF_NOBLOOD != 0;
        let (x, y, z) = self.hit_point(i.frac, 10 * FU, sh);
        if noblood {
            self.spawn_puff(x, y, z);
        } else {
            self.spawn_blood(x, y, z, sh.damage);
        }
        if sh.damage != 0 {
            self.damage_mobj(i.idx, sh.thing, sh.thing, sh.damage);
        }
        false
    }

    // ------------------------------------------------------------ using (§10)
    pub fn use_lines(&mut self, p: usize) {
        let m = self.players[p].mo as usize;
        let mo = &self.mobjs[m];
        let (x, y, a) = (mo.x, mo.y, mo.angle);
        let (x2, y2) = (x.wrapping_add(64 * cosa(a)), y.wrapping_add(64 * sina(a)));
        self.traverse(x, y, x2, y2, false, &mut Tr::Use(m), &mut Shot::default());
    }
    fn use_crossing(&mut self, m: usize, li: usize) -> bool {
        let l = self.l.lines[li];
        if l.special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                self.sound(Org::Mobj(m as i32), "noway");
                return false;
            }
            return true;
        }
        let side = line_side(self.mobjs[m].x, self.mobjs[m].y, &l);
        self.use_special(m, li, side);
        false
    }

    // ------------------------------------------------------------ blasts (§11)
    pub fn radius_attack(&mut self, spot: usize, source: i32, damage: i32) {
        let d = damage.wrapping_shl(16);
        let mo = &self.mobjs[spot];
        let (sx, sy) = (mo.x, mo.y);
        let yh = sy.wrapping_add(d).wrapping_sub(self.l.bmorgy) >> 23;
        let yl = sy.wrapping_sub(d).wrapping_sub(self.l.bmorgy) >> 23;
        let xh = sx.wrapping_add(d).wrapping_sub(self.l.bmorgx) >> 23;
        let xl = sx.wrapping_sub(d).wrapping_sub(self.l.bmorgx) >> 23;
        for by in yl..=yh {
            for bx in xl..=xh {
                self.cell_things(bx, by, |g, t| {
                    let th = &g.mobjs[t];
                    if th.flags & MF_SHOOTABLE == 0 || th.typ == 21 || th.typ == 19 {
                        return true;
                    }
                    let sp = &g.mobjs[spot];
                    let dx = th.x.wrapping_sub(sp.x).wrapping_abs();
                    let dy = th.y.wrapping_sub(sp.y).wrapping_abs();
                    let dist = (dx.max(dy).wrapping_sub(th.radius) >> 16).max(0);
                    if dist >= damage {
                        return true;
                    }
                    if g.check_sight(t, spot) {
                        g.damage_mobj(t, spot as i32, source, damage - dist);
                    }
                    true
                });
            }
        }
    }

    // ------------------------------------------------------------ squeeze check (§12)
    pub fn change_sector(&mut self, s: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let outer = std::mem::replace(&mut self.in_changesector, true);
        let b = self.l.sectors[s].blockbox;
        for bx in b[2]..=b[3] {
            for by in b[1]..=b[0] {
                self.cell_things(bx, by, |g, t| {
                    g.squeeze(t);
                    true
                });
            }
        }
        self.in_changesector = outer;
        self.nofit
    }
    fn squeeze(&mut self, t: usize) {
        let mo = &self.mobjs[t];
        let onfloor = mo.z == mo.floorz;
        let (x, y) = (mo.x, mo.y);
        self.check_position(t, x, y);
        let (f, c) = (self.tmfloorz, self.tmceilingz);
        let mo = &mut self.mobjs[t];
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
            self.set_state(t, 895);
            let mo = &mut self.mobjs[t];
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
            self.damage_mobj(t, NONE, NONE, 10);
            let mo = &self.mobjs[t];
            let (x, y, z) = (mo.x, mo.y, mo.z.wrapping_add(mo.height / 2));
            let b = self.spawn_mobj(x, y, z, crate::mobj::T_BLOOD);
            let mx = self.spread(12);
            let my = self.spread(12);
            self.mobjs[b].momx = mx;
            self.mobjs[b].momy = my;
        }
    }

    // ------------------------------------------------------------ sight (§13)
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let (a, b) = (&self.mobjs[t1], &self.mobjs[t2]);
        let n = a.sector * self.l.numsectors + b.sector;
        if self.l.reject[n >> 3] & (1 << (n & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        let z = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut s = Sight {
            z,
            top: b.z.wrapping_add(b.height).wrapping_sub(z),
            bottom: b.z.wrapping_sub(z),
            tr: (a.x, a.y, b.x.wrapping_sub(a.x), b.y.wrapping_sub(a.y)),
            x2: b.x,
            y2: b.y,
        };
        let root = if self.l.nodes.is_empty() { 0x8000 } else { self.l.nodes.len() as u32 - 1 };
        self.sight_node(root, &mut s)
    }
    fn sight_node(&mut self, n: u32, s: &mut Sight) -> bool {
        if n & 0x8000 != 0 {
            return self.sight_subsector((n & 0x7fff) as usize, s);
        }
        let nd = self.l.nodes[n as usize];
        let d = (nd.x, nd.y, nd.dx, nd.dy);
        let mut side = sight_side(s.tr.0, s.tr.1, &d);
        if side == 2 {
            side = 0;
        }
        if !self.sight_node(nd.child[side as usize], s) {
            return false;
        }
        if side == sight_side(s.x2, s.y2, &d) {
            return true;
        }
        self.sight_node(nd.child[side as usize ^ 1], s)
    }
    fn sight_subsector(&mut self, n: usize, s: &mut Sight) -> bool {
        let ss = self.l.subsectors[n];
        for k in ss.first..ss.first + ss.num {
            let li = self.l.segs[k].line;
            if self.l.lines[li].valid == self.validcount {
                continue;
            }
            self.l.lines[li].valid = self.validcount;
            let l = &self.l.lines[li];
            if sight_side(l.v1.0, l.v1.1, &s.tr) == sight_side(l.v2.0, l.v2.1, &s.tr) {
                continue;
            }
            let d = ldiv(l);
            if sight_side(s.tr.0, s.tr.1, &d) == sight_side(s.x2, s.y2, &d) {
                continue;
            }
            if l.back == NONE || l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let (f, b) = (&self.l.sectors[l.front as usize], &self.l.sectors[l.back as usize]);
            if f.floor == b.floor && f.ceil == b.ceil {
                continue;
            }
            let top = f.ceil.min(b.ceil);
            let bot = f.floor.max(b.floor);
            if bot >= top {
                return false;
            }
            let frac = crossing(&s.tr, &d);
            if f.floor != b.floor {
                let sl = fdiv(bot.wrapping_sub(s.z), frac);
                if sl > s.bottom {
                    s.bottom = sl
                }
            }
            if f.ceil != b.ceil {
                let sl = fdiv(top.wrapping_sub(s.z), frac);
                if sl < s.top {
                    s.top = sl
                }
            }
            if s.top <= s.bottom {
                return false;
            }
        }
        true
    }
}
struct Sight {
    z: i32,
    top: i32,
    bottom: i32,
    tr: Div,
    x2: i32,
    y2: i32,
}
