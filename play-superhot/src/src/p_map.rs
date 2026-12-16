//! Chapter 05: movement, collision, hitscan, use, radius attacks, sight.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::sound::Origin;

type ThingFn = fn(&mut Game, usize) -> bool;
type TravFn = fn(&mut Game, Intercept) -> bool;
const PT_ADDLINES: i32 = 1;
const PT_ADDTHINGS: i32 = 2;

pub fn point_on_line_side(x: i32, y: i32, l: &Line) -> i32 {
    if l.dx == 0 { return if x <= l.x1 { l.dy > 0 } else { l.dy < 0 } as i32; }
    if l.dy == 0 { return if y <= l.y1 { l.dx < 0 } else { l.dx > 0 } as i32; }
    let left = fixed_mul(l.dy >> 16, x - l.x1);
    let right = fixed_mul(y - l.y1, l.dx >> 16);
    !(right < left) as i32
}
fn box_on_line_side(b: &[i32; 4], l: &Line) -> i32 {
    let (p1, p2) = match l.slope {
        Slope::Horizontal => {
            let f = (l.dx < 0) as i32;
            ((b[BOXTOP] > l.y1) as i32 ^ f, (b[BOXBOTTOM] > l.y1) as i32 ^ f)
        }
        Slope::Vertical => {
            let f = (l.dy < 0) as i32;
            ((b[BOXRIGHT] < l.x1) as i32 ^ f, (b[BOXLEFT] < l.x1) as i32 ^ f)
        }
        Slope::Positive => (point_on_line_side(b[BOXLEFT], b[BOXTOP], l), point_on_line_side(b[BOXRIGHT], b[BOXBOTTOM], l)),
        Slope::Negative => (point_on_line_side(b[BOXRIGHT], b[BOXTOP], l), point_on_line_side(b[BOXLEFT], b[BOXBOTTOM], l)),
    };
    if p1 == p2 { p1 } else { -1 }
}
fn point_on_divline_side(x: i32, y: i32, l: &DivLine) -> i32 {
    if l.dx == 0 { return if x <= l.x { l.dy > 0 } else { l.dy < 0 } as i32; }
    if l.dy == 0 { return if y <= l.y { l.dx < 0 } else { l.dx > 0 } as i32; }
    let (dx, dy) = (x - l.x, y - l.y);
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 { return ((l.dy ^ dx) < 0) as i32; }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    !(right < left) as i32
}
pub fn point_on_node_side(x: i32, y: i32, n: &Node) -> usize {
    if n.dx == 0 { return if x <= n.x { n.dy > 0 } else { n.dy < 0 } as usize; }
    if n.dy == 0 { return if y <= n.y { n.dx < 0 } else { n.dx > 0 } as usize; }
    let (dx, dy) = (x - n.x, y - n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 { return ((n.dy ^ dx) < 0) as usize; }
    let left = fixed_mul(n.dy >> 16, dx);
    let right = fixed_mul(dy, n.dx >> 16);
    !(right < left) as usize
}
fn intercept_vector(v2: &DivLine, v1: &DivLine) -> i32 {
    let den = fixed_mul(v1.dy >> 8, v2.dx) - fixed_mul(v1.dx >> 8, v2.dy);
    if den == 0 { return 0; }
    let num = fixed_mul((v1.x - v2.x) >> 8, v1.dy) + fixed_mul((v2.y - v1.y) >> 8, v1.dx);
    fixed_div(num, den)
}
fn divline_side(x: i32, y: i32, n: &DivLine) -> i32 {
    if n.dx == 0 {
        if x == n.x { return 2; }
        return if x <= n.x { n.dy > 0 } else { n.dy < 0 } as i32;
    }
    if n.dy == 0 {
        if x == n.y { return 2; } // sic: original bug compares x with node.y
        return if y <= n.y { n.dx < 0 } else { n.dx > 0 } as i32;
    }
    let (dx, dy) = (x - n.x, y - n.y);
    let left = (n.dy >> 16) * (dx >> 16);
    let right = (dy >> 16) * (n.dx >> 16);
    if right < left { 0 } else if left == right { 2 } else { 1 }
}

impl Game {
    pub fn line_opening(&mut self, l: usize) {
        let li = &self.lines[l];
        if li.sidenum[1] == -1 || li.back == NIL { self.openrange = 0; return; }
        let (f, b) = (&self.sectors[li.front], &self.sectors[li.back]);
        self.opentop = f.ceilingheight.min(b.ceilingheight);
        if f.floorheight > b.floorheight { self.openbottom = f.floorheight; self.lowfloor = b.floorheight; }
        else { self.openbottom = b.floorheight; self.lowfloor = f.floorheight; }
        self.openrange = self.opentop - self.openbottom;
    }
    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() { return 0; }
        let mut n = self.nodes.len() as i32 - 1;
        while n & NF_SUBSECTOR == 0 {
            let nd = &self.nodes[n as usize];
            n = nd.children[point_on_node_side(x, y, nd)];
        }
        (n & !NF_SUBSECTOR) as usize
    }
    fn block_index(&self, x: i32, y: i32) -> usize {
        let (bx, by) = ((x - self.bmaporgx) >> 23, (y - self.bmaporgy) >> 23);
        self.cell(bx, by)
    }
    #[inline] fn cell(&self, bx: i32, by: i32) -> usize {
        if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight { return NIL; }
        let i = (by * self.bmapwidth + bx) as usize;
        if i < self.blocklinks.len() { i } else { NIL }
    }
    pub fn unset_thing_position(&mut self, m: usize) {
        let t = self.mobjs[m];
        if t.flags & MF_NOSECTOR == 0 {
            if t.snext != NIL { self.mobjs[t.snext].sprev = t.sprev; }
            if t.sprev != NIL { self.mobjs[t.sprev].snext = t.snext; } else {
                let s = self.subsectors[t.subsector].sector;
                self.sectors[s].thinglist = t.snext;
            }
        }
        if t.flags & MF_NOBLOCKMAP == 0 {
            if t.bnext != NIL { self.mobjs[t.bnext].bprev = t.bprev; }
            if t.bprev != NIL { self.mobjs[t.bprev].bnext = t.bnext; } else {
                let c = self.block_index(t.x, t.y);
                if c != NIL { self.blocklinks[c] = t.bnext; }
            }
        }
    }
    pub fn set_thing_position(&mut self, m: usize) {
        let (x, y, flags) = { let t = &self.mobjs[m]; (t.x, t.y, t.flags) };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[m].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let s = self.subsectors[ss].sector;
            let head = self.sectors[s].thinglist;
            self.mobjs[m].sprev = NIL;
            self.mobjs[m].snext = head;
            if head != NIL { self.mobjs[head].sprev = m; }
            self.sectors[s].thinglist = m;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let c = self.block_index(x, y);
            self.mobjs[m].bprev = NIL;
            if c != NIL {
                let head = self.blocklinks[c];
                self.mobjs[m].bnext = head;
                if head != NIL { self.mobjs[head].bprev = m; }
                self.blocklinks[c] = m;
            } else { self.mobjs[m].bnext = NIL; }
        }
    }
    fn block_lines(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return true; }
        let mut p = self.blockmaplump[(y * self.bmapwidth + x) as usize + 4];
        loop {
            let Some(&l) = self.blockmaplump.get(p as usize) else { return true };
            if l == -1 { return true; }
            p += 1;
            let li = &mut self.lines[l as usize];
            if li.validcount == self.validcount { continue; }
            li.validcount = self.validcount;
            if !f(self, l as usize) { return false; }
        }
    }
    pub fn block_things(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        let c = self.cell(x, y);
        if c == NIL { return true; }
        let mut m = self.blocklinks[c];
        while m != NIL {
            if !f(self, m) { return false; }
            m = self.mobjs[m].bnext;
        }
        true
    }

    // ---- position checking
    fn pit_check_thing(&mut self, t: usize) -> bool {
        let th = self.mobjs[t];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 { return true; }
        let tm = self.tmthing;
        let tmo = self.mobjs[tm];
        let bd = th.radius + tmo.radius;
        if abs32(th.x - self.tmx) >= bd || abs32(th.y - self.tmy) >= bd { return true; }
        if t == tm { return true; }
        let tinfo = self.mobjinfo[tmo.typ];
        if tmo.flags & MF_SKULLFLY != 0 {
            let damage = (self.p_random() % 8 + 1) * tinfo.damage;
            self.damage_mobj(t, tm, tm, damage);
            let mo = &mut self.mobjs[tm];
            mo.flags &= !MF_SKULLFLY;
            mo.momx = 0; mo.momy = 0; mo.momz = 0;
            self.set_mobj_state(tm, tinfo.spawnstate);
            return false;
        }
        if tmo.flags & MF_MISSILE != 0 {
            if tmo.z > th.z + th.height || tmo.z + tmo.height < th.z { return true; }
            if tmo.target != NIL {
                let tt = self.mobjs[tmo.target].typ;
                if tt == th.typ || (tt == MT_KNIGHT && th.typ == MT_BRUISER) || (tt == MT_BRUISER && th.typ == MT_KNIGHT) {
                    if t == tmo.target { return true; }
                    if th.typ != MT_PLAYER { return false; }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 { return th.flags & MF_SOLID == 0; }
            let damage = (self.p_random() % 8 + 1) * tinfo.damage;
            self.damage_mobj(t, tm, tmo.target, damage);
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            if self.tmflags & MF_PICKUP != 0 { self.touch_special_thing(t, tm); }
            return th.flags & MF_SOLID == 0;
        }
        th.flags & MF_SOLID == 0
    }
    fn pit_check_line(&mut self, l: usize) -> bool {
        let li = &self.lines[l];
        let b = &self.tmbbox;
        if b[BOXRIGHT] <= li.bbox[BOXLEFT] || b[BOXLEFT] >= li.bbox[BOXRIGHT] || b[BOXTOP] <= li.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= li.bbox[BOXTOP] { return true; }
        if box_on_line_side(b, li) != -1 { return true; }
        if li.back == NIL { return false; }
        let tm = &self.mobjs[self.tmthing];
        if tm.flags & MF_MISSILE == 0 {
            if li.flags & ML_BLOCKING != 0 { return false; }
            if tm.player == NIL && li.flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        let special = li.special;
        self.line_opening(l);
        if self.opentop < self.tmceilingz { self.tmceilingz = self.opentop; self.ceilingline = l; }
        if self.openbottom > self.tmfloorz { self.tmfloorz = self.openbottom; }
        if self.lowfloor < self.tmdropoffz { self.tmdropoffz = self.lowfloor; }
        if special != 0 {
            let n = self.numspechit as usize;
            if n < self.spechit.len() { self.spechit[n] = l; } else { self.spechit.push(l); }
            self.numspechit += 1;
            // DOS v1.9 memory layout past spechit[8] (chapter 05 quirk 6)
            let addr = 0x01C0_9C98 + (l as i32) * 0x3E;
            match self.numspechit {
                9..=12 => self.tmbbox[self.numspechit as usize - 9] = addr,
                13 => self.crushchange = addr,
                14 => self.nofit = addr,
                _ => {}
            }
        }
        true
    }
    fn set_tm(&mut self, m: usize, x: i32, y: i32) {
        let t = &self.mobjs[m];
        self.tmthing = m; self.tmflags = t.flags; self.tmx = x; self.tmy = y;
        self.tmbbox = [y + t.radius, y - t.radius, x - t.radius, x + t.radius];
        let s = self.subsectors[self.point_in_subsector(x, y)].sector;
        self.ceilingline = NIL;
        self.tmfloorz = self.sectors[s].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.sectors[s].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }
    fn tm_things(&mut self, f: ThingFn) -> bool {
        let b = self.tmbbox;
        let xl = (b[BOXLEFT] - self.bmaporgx - MAXRADIUS) >> 23;
        let xh = (b[BOXRIGHT] - self.bmaporgx + MAXRADIUS) >> 23;
        let yl = (b[BOXBOTTOM] - self.bmaporgy - MAXRADIUS) >> 23;
        let yh = (b[BOXTOP] - self.bmaporgy + MAXRADIUS) >> 23;
        for bx in xl..=xh { for by in yl..=yh { if !self.block_things(bx, by, f) { return false; } } }
        true
    }
    pub fn check_position(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.set_tm(m, x, y);
        if self.tmflags & MF_NOCLIP != 0 { return true; }
        if !self.tm_things(Game::pit_check_thing) { return false; }
        let b = self.tmbbox;
        let xl = (b[BOXLEFT] - self.bmaporgx) >> 23;
        let xh = (b[BOXRIGHT] - self.bmaporgx) >> 23;
        let yl = (b[BOXBOTTOM] - self.bmaporgy) >> 23;
        let yh = (b[BOXTOP] - self.bmaporgy) >> 23;
        for bx in xl..=xh { for by in yl..=yh { if !self.block_lines(bx, by, Game::pit_check_line) { return false; } } }
        true
    }
    pub fn try_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.check_position(m, x, y) { return false; }
        let t = &self.mobjs[m];
        if t.flags & MF_NOCLIP == 0 {
            if self.tmceilingz - self.tmfloorz < t.height { return false; }
            self.floatok = true;
            if t.flags & MF_TELEPORT == 0 && self.tmceilingz - t.z < t.height { return false; }
            if t.flags & MF_TELEPORT == 0 && self.tmfloorz - t.z > 24 * FRACUNIT { return false; }
            if t.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz - self.tmdropoffz > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(m);
        let t = &mut self.mobjs[m];
        let (oldx, oldy) = (t.x, t.y);
        t.floorz = self.tmfloorz; t.ceilingz = self.tmceilingz;
        t.x = x; t.y = y;
        self.set_thing_position(m);
        if self.mobjs[m].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let old = self.numspechit;
                self.numspechit = old - 1;
                if old == 0 { break; }
                let l = self.spechit[self.numspechit as usize];
                let li = &self.lines[l];
                let t = &self.mobjs[m];
                let side = point_on_line_side(t.x, t.y, li);
                let oldside = point_on_line_side(oldx, oldy, li);
                if side != oldside && li.special != 0 { self.cross_special_line(l, oldside, m); }
            }
        }
        true
    }
    pub fn thing_height_clip(&mut self, m: usize) -> bool {
        let t = &self.mobjs[m];
        let onfloor = t.z == t.floorz;
        let (x, y) = (t.x, t.y);
        self.check_position(m, x, y);
        let t = &mut self.mobjs[m];
        t.floorz = self.tmfloorz; t.ceilingz = self.tmceilingz;
        if onfloor { t.z = t.floorz; } else if t.z + t.height > t.ceilingz { t.z = t.ceilingz - t.height; }
        !(t.ceilingz - t.floorz < t.height)
    }
    fn pit_stomp_thing(&mut self, t: usize) -> bool {
        let th = self.mobjs[t];
        if th.flags & MF_SHOOTABLE == 0 { return true; }
        let tm = self.mobjs[self.tmthing];
        let bd = th.radius + tm.radius;
        if abs32(th.x - self.tmx) >= bd || abs32(th.y - self.tmy) >= bd || t == self.tmthing { return true; }
        if tm.player == NIL && self.gamemap != 30 { return false; }
        self.damage_mobj(t, self.tmthing, self.tmthing, 10000);
        true
    }
    pub fn teleport_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.set_tm(m, x, y);
        if !self.tm_things(Game::pit_stomp_thing) { return false; }
        self.unset_thing_position(m);
        let t = &mut self.mobjs[m];
        t.floorz = self.tmfloorz; t.ceilingz = self.tmceilingz;
        t.x = x; t.y = y;
        self.set_thing_position(m);
        true
    }

    // ---- sliding
    fn hit_slide_line(&mut self, l: usize) {
        let li = &self.lines[l];
        match li.slope { Slope::Horizontal => { self.tmymove = 0; return; } Slope::Vertical => { self.tmxmove = 0; return; } _ => {} }
        let s = &self.mobjs[self.slidemo];
        let side = point_on_line_side(s.x, s.y, li);
        let mut lineangle = point_to_angle(0, 0, li.dx, li.dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle(0, 0, self.tmxmove, self.tmymove);
        let mut delta = moveangle.wrapping_sub(lineangle);
        if delta > ANG180 { delta = delta.wrapping_add(ANG180); }
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, acos(delta));
        self.tmxmove = fixed_mul(newlen, acos(lineangle));
        self.tmymove = fixed_mul(newlen, asin(lineangle));
    }
    fn ptr_slide(&mut self, i: Intercept) -> bool {
        if !i.isaline { fatal("PTR_SlideTraverse: not a line?"); }
        let l = i.d;
        let s = self.mobjs[self.slidemo];
        if self.lines[l].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(s.x, s.y, &self.lines[l]) != 0 { return true; }
        } else {
            self.line_opening(l);
            if !(self.openrange < s.height || self.opentop - s.z < s.height || self.openbottom - s.z > 24 * FRACUNIT) { return true; }
        }
        if i.frac < self.bestslidefrac {
            self.secondslidefrac = self.bestslidefrac;
            self.bestslidefrac = i.frac;
            self.bestslideline = l;
        }
        false
    }
    pub fn slide_move(&mut self, m: usize) {
        self.slidemo = m;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            let mo = self.mobjs[m];
            let stair = 'a: {
                if hitcount == 3 { break 'a true; }
                let (leadx, trailx) = if mo.momx > 0 { (mo.x + mo.radius, mo.x - mo.radius) } else { (mo.x - mo.radius, mo.x + mo.radius) };
                let (leady, traily) = if mo.momy > 0 { (mo.y + mo.radius, mo.y - mo.radius) } else { (mo.y - mo.radius, mo.y + mo.radius) };
                self.bestslidefrac = FRACUNIT + 1;
                self.path_traverse(leadx, leady, leadx + mo.momx, leady + mo.momy, PT_ADDLINES, Game::ptr_slide);
                self.path_traverse(trailx, leady, trailx + mo.momx, leady + mo.momy, PT_ADDLINES, Game::ptr_slide);
                self.path_traverse(leadx, traily, leadx + mo.momx, traily + mo.momy, PT_ADDLINES, Game::ptr_slide);
                if self.bestslidefrac == FRACUNIT + 1 { break 'a true; }
                self.bestslidefrac -= 0x800;
                if self.bestslidefrac > 0 {
                    let nx = fixed_mul(mo.momx, self.bestslidefrac);
                    let ny = fixed_mul(mo.momy, self.bestslidefrac);
                    if !self.try_move(m, mo.x + nx, mo.y + ny) { break 'a true; }
                }
                false
            };
            if stair {
                let mo = self.mobjs[m];
                if !self.try_move(m, mo.x, mo.y + mo.momy) {
                    let mo = self.mobjs[m];
                    self.try_move(m, mo.x + mo.momx, mo.y);
                }
                return;
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT { self.bestslidefrac = FRACUNIT; }
            if self.bestslidefrac <= 0 { return; }
            let mo = self.mobjs[m];
            self.tmxmove = fixed_mul(mo.momx, self.bestslidefrac);
            self.tmymove = fixed_mul(mo.momy, self.bestslidefrac);
            self.hit_slide_line(self.bestslideline);
            let mo = &mut self.mobjs[m];
            mo.momx = self.tmxmove; mo.momy = self.tmymove;
            let (x, y) = (mo.x + self.tmxmove, mo.y + self.tmymove);
            if self.try_move(m, x, y) { return; }
        }
    }

    // ---- path traversal
    fn add_intercept(&mut self, i: Intercept) {
        let n = self.intercepts.len();
        self.intercepts.push(i);
        if n > 128 {
            let loc = (n as i32 - 129) * 12;
            self.intercepts_memory_write(loc, i.frac);
            self.intercepts_memory_write(loc + 4, i.isaline as i32);
            self.intercepts_memory_write(loc + 8, 0); // pointer value: not reproducible
        }
    }
    /// Chapter 05 quirk 7: the 22-region table behind `intercepts[]`.
    fn intercepts_memory_write(&mut self, loc: i32, v: i32) {
        const LENS: [i32; 22] = [4, 4, 4, 4, 4, 4, 4, 4, 120, 8, 4, 4, 4, 4, 40, 4, 4, 4, 4, 4, 4, 4];
        let mut off = 0;
        for (i, len) in LENS.iter().enumerate() {
            if off + len > loc {
                match i + 1 {
                    4 => self.lowfloor = v,
                    5 => self.openbottom = v,
                    6 => self.opentop = v,
                    7 => self.openrange = v,
                    11 => self.bulletslope = v,
                    15 => {
                        let k = ((loc - off) / 2) as usize;
                        for (j, w) in [(k, v as i16 as i32), (k + 1, (v >> 16) as i16 as i32)] {
                            let t = &mut self.playerstarts[j / 5];
                            match j % 5 { 0 => t.x = w, 1 => t.y = w, 2 => t.angle = w, 3 => t.typ = w, _ => t.options = w }
                        }
                    }
                    17 => self.bmapwidth = v,
                    19 => self.bmaporgx = v,
                    20 => self.bmaporgy = v,
                    22 => self.bmapheight = v,
                    _ => {}
                }
                return;
            }
            off += len;
        }
    }
    fn pit_add_line(&mut self, l: usize) -> bool {
        let li = &self.lines[l];
        let t = &self.trace;
        let big = 16 * FRACUNIT;
        let (s1, s2) = if t.dx > big || t.dy > big || t.dx < -big || t.dy < -big {
            (point_on_divline_side(li.x1, li.y1, t), point_on_divline_side(li.x2, li.y2, t))
        } else {
            (point_on_line_side(t.x, t.y, li), point_on_line_side(t.x + t.dx, t.y + t.dy, li))
        };
        if s1 == s2 { return true; }
        let dl = DivLine { x: li.x1, y: li.y1, dx: li.dx, dy: li.dy };
        let frac = intercept_vector(t, &dl);
        if frac < 0 { return true; }
        if self.earlyout && frac < FRACUNIT && li.back == NIL { return false; }
        self.add_intercept(Intercept { frac, isaline: true, d: l });
        true
    }
    fn pit_add_thing(&mut self, m: usize) -> bool {
        let th = &self.mobjs[m];
        let r = th.radius;
        let t = &self.trace;
        let (x1, y1, x2, y2) = if (t.dx ^ t.dy) > 0 { (th.x - r, th.y + r, th.x + r, th.y - r) } else { (th.x - r, th.y - r, th.x + r, th.y + r) };
        if point_on_divline_side(x1, y1, t) == point_on_divline_side(x2, y2, t) { return true; }
        let dl = DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        let frac = intercept_vector(t, &dl);
        if frac < 0 { return true; }
        self.add_intercept(Intercept { frac, isaline: false, d: m });
        true
    }
    fn traverse_intercepts(&mut self, f: TravFn, maxfrac: i32) -> bool {
        let count = self.intercepts.len();
        for _ in 0..count {
            let mut dist = MAXINT;
            let mut best = 0;
            for (i, s) in self.intercepts.iter().enumerate() { if s.frac < dist { dist = s.frac; best = i; } }
            if dist > maxfrac { return true; }
            let i = self.intercepts[best];
            if !f(self, i) { return false; }
            self.intercepts[best].frac = MAXINT;
        }
        true
    }
    fn path_traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, flags: i32, trav: TravFn) -> bool {
        let (mut x1, mut y1, mut x2, mut y2) = (x1, y1, x2, y2);
        self.earlyout = flags & 4 != 0;
        self.validcount += 1;
        self.intercepts.clear();
        if (x1 - self.bmaporgx) & ((128 << 16) - 1) == 0 { x1 += FRACUNIT; }
        if (y1 - self.bmaporgy) & ((128 << 16) - 1) == 0 { y1 += FRACUNIT; }
        self.trace = DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        x1 -= self.bmaporgx; y1 -= self.bmaporgy;
        let (xt1, yt1) = (x1 >> 23, y1 >> 23);
        x2 -= self.bmaporgx; y2 -= self.bmaporgy;
        let (xt2, yt2) = (x2 >> 23, y2 >> 23);
        let axis = |a1: i32, a2: i32, b1: i32, b2: i32, t1: i32, t2: i32| {
            if t2 > t1 { (1, FRACUNIT - ((a1 >> 7) & (FRACUNIT - 1)), fixed_div(b2 - b1, abs32(a2 - a1))) }
            else if t2 < t1 { (-1, (a1 >> 7) & (FRACUNIT - 1), fixed_div(b2 - b1, abs32(a2 - a1))) }
            else { (0, FRACUNIT, 256 * FRACUNIT) }
        };
        let (mapxstep, partial, ystep) = axis(x1, x2, y1, y2, xt1, xt2);
        let mut yintercept = (y1 >> 7) + fixed_mul(partial, ystep);
        let (mapystep, partial, xstep) = axis(y1, y2, x1, x2, yt1, yt2);
        let mut xintercept = (x1 >> 7) + fixed_mul(partial, xstep);
        let (mut mapx, mut mapy) = (xt1, yt1);
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.block_lines(mapx, mapy, Game::pit_add_line) { return false; }
            if flags & PT_ADDTHINGS != 0 && !self.block_things(mapx, mapy, Game::pit_add_thing) { return false; }
            if mapx == xt2 && mapy == yt2 { break; }
            if yintercept >> 16 == mapy { yintercept += ystep; mapx += mapxstep; }
            else if xintercept >> 16 == mapx { xintercept += xstep; mapy += mapystep; }
        }
        self.traverse_intercepts(trav, FRACUNIT)
    }

    // ---- hitscan
    fn ptr_aim(&mut self, i: Intercept) -> bool {
        let dist = fixed_mul(self.attackrange, i.frac);
        if i.isaline {
            let li = &self.lines[i.d];
            if li.flags & ML_TWOSIDED == 0 { return false; }
            let (f, b) = (li.front, li.back);
            self.line_opening(i.d);
            if self.openbottom >= self.opentop { return false; }
            if b == NIL { return false; }
            if self.sectors[f].floorheight != self.sectors[b].floorheight {
                let s = fixed_div(self.openbottom - self.shootz, dist);
                if s > self.bottomslope { self.bottomslope = s; }
            }
            if self.sectors[f].ceilingheight != self.sectors[b].ceilingheight {
                let s = fixed_div(self.opentop - self.shootz, dist);
                if s < self.topslope { self.topslope = s; }
            }
            return self.topslope > self.bottomslope;
        }
        if i.d == self.shootthing { return true; }
        let th = &self.mobjs[i.d];
        if th.flags & MF_SHOOTABLE == 0 { return true; }
        let mut top = fixed_div(th.z + th.height - self.shootz, dist);
        if top < self.bottomslope { return true; }
        let mut bot = fixed_div(th.z - self.shootz, dist);
        if bot > self.topslope { return true; }
        if top > self.topslope { top = self.topslope; }
        if bot < self.bottomslope { bot = self.bottomslope; }
        self.aimslope = (top + bot) / 2;
        self.linetarget = i.d;
        false
    }
    pub fn aim_line_attack(&mut self, t1: usize, angle: u32, distance: i32) -> i32 {
        let t = self.mobjs[t1];
        self.shootthing = t1;
        let x2 = t.x + (distance >> 16) * acos(angle);
        let y2 = t.y + (distance >> 16) * asin(angle);
        self.shootz = t.z + (t.height >> 1) + 8 * FRACUNIT;
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = NIL;
        self.path_traverse(t.x, t.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim);
        if self.linetarget != NIL { self.aimslope } else { 0 }
    }
    pub fn line_attack(&mut self, t1: usize, angle: u32, distance: i32, slope: i32, damage: i32) {
        let t = self.mobjs[t1];
        self.shootthing = t1;
        self.la_damage = damage;
        let x2 = t.x + (distance >> 16) * acos(angle);
        let y2 = t.y + (distance >> 16) * asin(angle);
        self.shootz = t.z + (t.height >> 1) + 8 * FRACUNIT;
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(t.x, t.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot);
    }
    fn shoot_point(&self, frac: i32, back: i32) -> (i32, i32, i32) {
        let f = frac - fixed_div(back * FRACUNIT, self.attackrange);
        (self.trace.x + fixed_mul(self.trace.dx, f), self.trace.y + fixed_mul(self.trace.dy, f),
            self.shootz + fixed_mul(self.aimslope, fixed_mul(f, self.attackrange)))
    }
    fn ptr_shoot(&mut self, i: Intercept) -> bool {
        if i.isaline {
            if self.lines[i.d].special != 0 { self.shoot_special_line(self.shootthing, i.d); }
            let li = &self.lines[i.d];
            let (f, b) = (li.front, li.back);
            if li.flags & ML_TWOSIDED != 0 && b != NIL {
                self.line_opening(i.d);
                let dist = fixed_mul(self.attackrange, i.frac);
                let (fs, bs) = (&self.sectors[f], &self.sectors[b]);
                let hit = (fs.floorheight != bs.floorheight && fixed_div(self.openbottom - self.shootz, dist) > self.aimslope)
                    || (fs.ceilingheight != bs.ceilingheight && fixed_div(self.opentop - self.shootz, dist) < self.aimslope);
                if !hit { return true; }
            }
            let (x, y, z) = self.shoot_point(i.frac, 4);
            if self.sectors[f].ceilingpic == self.r.skyflatnum {
                if z > self.sectors[f].ceilingheight { return false; }
                if b != NIL && self.sectors[b].ceilingpic == self.r.skyflatnum { return false; }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        if i.d == self.shootthing { return true; }
        let th = self.mobjs[i.d];
        if th.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(self.attackrange, i.frac);
        if fixed_div(th.z + th.height - self.shootz, dist) < self.aimslope { return true; }
        if fixed_div(th.z - self.shootz, dist) > self.aimslope { return true; }
        let (x, y, z) = self.shoot_point(i.frac, 10);
        if th.flags & MF_NOBLOOD != 0 { self.spawn_puff(x, y, z); } else { self.spawn_blood(x, y, z, self.la_damage); }
        if self.la_damage != 0 { self.damage_mobj(i.d, self.shootthing, self.shootthing, self.la_damage); }
        false
    }

    // ---- use
    pub fn use_lines(&mut self, p: usize) {
        self.usething = self.players[p].mo;
        let mo = &self.mobjs[self.usething];
        let (x1, y1) = (mo.x, mo.y);
        let (x2, y2) = (x1 + 64 * acos(mo.angle), y1 + 64 * asin(mo.angle));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, Game::ptr_use);
    }
    fn ptr_use(&mut self, i: Intercept) -> bool {
        if self.lines[i.d].special == 0 {
            self.line_opening(i.d);
            if self.openrange <= 0 { self.start_sound(Origin::Mobj(self.usething), sfx_noway); return false; }
            return true;
        }
        let mo = &self.mobjs[self.usething];
        let side = point_on_line_side(mo.x, mo.y, &self.lines[i.d]);
        self.use_special_line(self.usething, i.d, side);
        false
    }

    // ---- radius attack
    pub fn radius_attack(&mut self, spot: usize, source: usize, damage: i32) {
        let s = self.mobjs[spot];
        let dist = damage << 16;
        let yh = (s.y + dist - self.bmaporgy) >> 23;
        let yl = (s.y - dist - self.bmaporgy) >> 23;
        let xh = (s.x + dist - self.bmaporgx) >> 23;
        let xl = (s.x - dist - self.bmaporgx) >> 23;
        self.bombspot = spot; self.bombsource = source; self.bombdamage = damage;
        for y in yl..=yh { for x in xl..=xh { self.block_things(x, y, Game::pit_radius_attack); } }
    }
    fn pit_radius_attack(&mut self, m: usize) -> bool {
        let t = &self.mobjs[m];
        if t.flags & MF_SHOOTABLE == 0 || t.typ == MT_CYBORG || t.typ == MT_SPIDER { return true; }
        let b = &self.mobjs[self.bombspot];
        let d = abs32(t.x - b.x).max(abs32(t.y - b.y));
        let d = ((d - t.radius) >> 16).max(0);
        if d >= self.bombdamage { return true; }
        if self.check_sight(m, self.bombspot) { self.damage_mobj(m, self.bombspot, self.bombsource, self.bombdamage - d); }
        true
    }

    // ---- sector height changes
    pub fn change_sector(&mut self, s: usize, crunch: i32) -> bool {
        self.nofit = 0;
        self.crushchange = crunch;
        let b = self.sectors[s].blockbox;
        for x in b[BOXLEFT]..=b[BOXRIGHT] { for y in b[BOXBOTTOM]..=b[BOXTOP] { self.block_things(x, y, Game::pit_change_sector); } }
        self.nofit != 0
    }
    fn pit_change_sector(&mut self, m: usize) -> bool {
        if self.thing_height_clip(m) { return true; }
        let t = self.mobjs[m];
        if t.health <= 0 {
            self.set_mobj_state(m, S_GIBS);
            let t = &mut self.mobjs[m];
            t.flags &= !MF_SOLID; t.height = 0; t.radius = 0;
            return true;
        }
        if t.flags & MF_DROPPED != 0 { self.remove_mobj(m); return true; }
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        self.nofit = 1;
        if self.crushchange != 0 && self.leveltime & 3 == 0 {
            self.damage_mobj(m, NIL, NIL, 10);
            let t = self.mobjs[m];
            let b = self.spawn_mobj(t.x, t.y, t.z + t.height / 2, MT_BLOOD);
            let mx = self.p_subrandom() << 12;
            let my = self.p_subrandom() << 12;
            self.mobjs[b].momx = mx; self.mobjs[b].momy = my;
        }
        true
    }

    // ---- sight
    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.subsectors[num];
        for i in ss.firstline..ss.firstline + ss.numlines {
            let sg = self.segs[i];
            let li = &mut self.lines[sg.line];
            if li.validcount == self.validcount { continue; }
            li.validcount = self.validcount;
            if divline_side(li.x1, li.y1, &self.strace) == divline_side(li.x2, li.y2, &self.strace) { continue; }
            let dl = DivLine { x: li.x1, y: li.y1, dx: li.x2 - li.x1, dy: li.y2 - li.y1 };
            if divline_side(self.strace.x, self.strace.y, &dl) == divline_side(self.t2x, self.t2y, &dl) { continue; }
            if li.flags & ML_TWOSIDED == 0 || sg.back == NIL { return false; }
            let (f, b) = (&self.sectors[sg.front], &self.sectors[sg.back]);
            if f.floorheight == b.floorheight && f.ceilingheight == b.ceilingheight { continue; }
            let top = f.ceilingheight.min(b.ceilingheight);
            let bot = f.floorheight.max(b.floorheight);
            if bot >= top { return false; }
            let frac = intercept_vector(&self.strace, &dl);
            if f.floorheight != b.floorheight {
                let s = fixed_div(bot - self.sightzstart, frac);
                if s > self.bottomslope { self.bottomslope = s; }
            }
            if f.ceilingheight != b.ceilingheight {
                let s = fixed_div(top - self.sightzstart, frac);
                if s < self.topslope { self.topslope = s; }
            }
            if self.topslope <= self.bottomslope { return false; }
        }
        true
    }
    fn cross_bsp(&mut self, n: i32) -> bool {
        if n & NF_SUBSECTOR != 0 {
            return self.cross_subsector(if n == -1 { 0 } else { (n & !NF_SUBSECTOR) as usize });
        }
        let nd = &self.nodes[n as usize];
        let dl = DivLine { x: nd.x, y: nd.y, dx: nd.dx, dy: nd.dy };
        let ch = nd.children;
        let mut side = divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 { side = 0; }
        if !self.cross_bsp(ch[side as usize]) { return false; }
        if side == divline_side(self.t2x, self.t2y, &dl) { return true; }
        self.cross_bsp(ch[side as usize ^ 1])
    }
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let pnum = self.mobj_sector(t1) * self.sectors.len() + self.mobj_sector(t2);
        if self.reject.get(pnum >> 3).copied().unwrap_or(0) & (1 << (pnum & 7)) != 0 { return false; }
        self.validcount += 1;
        let (a, b) = (self.mobjs[t1], self.mobjs[t2]);
        self.sightzstart = a.z + a.height - (a.height >> 2);
        self.topslope = (b.z + b.height) - self.sightzstart;
        self.bottomslope = b.z - self.sightzstart;
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x - a.x, dy: b.y - a.y };
        self.t2x = b.x; self.t2y = b.y;
        self.cross_bsp(self.nodes.len() as i32 - 1)
    }
}
