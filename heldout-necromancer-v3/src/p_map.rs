//! Movement, collision, hitscan and sight (spec 05).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

type LineFn = fn(&mut Game, usize) -> bool;
type TravFn = fn(&mut Game, Intercept) -> bool;

const PT_ADDLINES: i32 = 1;
const PT_ADDTHINGS: i32 = 2;

pub fn point_on_line_side(x: i32, y: i32, l: &Line) -> usize {
    if l.dx == 0 { return if x <= l.v1.x { l.dy > 0 } else { l.dy < 0 } as usize; }
    if l.dy == 0 { return if y <= l.v1.y { l.dx < 0 } else { l.dx > 0 } as usize; }
    let dx = x - l.v1.x;
    let dy = y - l.v1.y;
    let left = fmul(l.dy >> 16, dx);
    let right = fmul(dy, l.dx >> 16);
    if right < left { 0 } else { 1 }
}
fn box_on_line_side(b: &[i32; 4], l: &Line) -> i32 {
    let (p1, p2) = match l.slopetype {
        ST_HORIZONTAL => {
            let f = l.dx < 0;
            (((b[BOXTOP] > l.v1.y) ^ f) as usize, ((b[BOXBOTTOM] > l.v1.y) ^ f) as usize)
        }
        ST_VERTICAL => {
            let f = l.dy < 0;
            (((b[BOXRIGHT] < l.v1.x) ^ f) as usize, ((b[BOXLEFT] < l.v1.x) ^ f) as usize)
        }
        ST_POSITIVE => (point_on_line_side(b[BOXLEFT], b[BOXTOP], l), point_on_line_side(b[BOXRIGHT], b[BOXBOTTOM], l)),
        _ => (point_on_line_side(b[BOXRIGHT], b[BOXTOP], l), point_on_line_side(b[BOXLEFT], b[BOXBOTTOM], l)),
    };
    if p1 == p2 { p1 as i32 } else { -1 }
}
fn point_on_divline_side(x: i32, y: i32, l: &DivLine) -> usize {
    if l.dx == 0 { return if x <= l.x { l.dy > 0 } else { l.dy < 0 } as usize; }
    if l.dy == 0 { return if y <= l.y { l.dx < 0 } else { l.dx > 0 } as usize; }
    let dx = x - l.x;
    let dy = y - l.y;
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 { return ((l.dy ^ dx) < 0) as usize; }
    let left = fmul(l.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}
pub fn point_on_node_side(x: i32, y: i32, l: &Node) -> usize {
    if l.dx == 0 { return if x <= l.x { l.dy > 0 } else { l.dy < 0 } as usize; }
    if l.dy == 0 { return if y <= l.y { l.dx < 0 } else { l.dx > 0 } as usize; }
    let dx = x - l.x;
    let dy = y - l.y;
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 { return ((l.dy ^ dx) < 0) as usize; }
    let left = fmul(l.dy >> 16, dx);
    let right = fmul(dy, l.dx >> 16);
    if right < left { 0 } else { 1 }
}
fn make_divline(l: &Line) -> DivLine { DivLine { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy } }
fn intercept_vector(v2: &DivLine, v1: &DivLine) -> i32 {
    let den = fmul(v1.dy >> 8, v2.dx) - fmul(v1.dx >> 8, v2.dy);
    if den == 0 { return 0; }
    let num = fmul((v1.x - v2.x) >> 8, v1.dy) + fmul((v2.y - v1.y) >> 8, v1.dx);
    fdiv(num, den)
}
/// 0 front, 1 back, 2 on
fn divline_side(x: i32, y: i32, n: &DivLine) -> i32 {
    if n.dx == 0 {
        if x == n.x { return 2; }
        return if x <= n.x { n.dy > 0 } else { n.dy < 0 } as i32;
    }
    if n.dy == 0 {
        if x == n.y { return 2; } // original bug
        return if y <= n.y { n.dx < 0 } else { n.dx > 0 } as i32;
    }
    let dx = x - n.x;
    let dy = y - n.y;
    let left = (n.dy >> 16) * (dx >> 16);
    let right = (dy >> 16) * (n.dx >> 16);
    if right < left { 0 } else if left == right { 2 } else { 1 }
}

impl Game {
    pub fn line_opening(&mut self, line: usize) {
        let l = &self.lines[line];
        if l.sidenum[1] == NIL {
            self.openrange = 0;
            return;
        }
        let f = &self.sectors[l.front];
        let b = &self.sectors[l.back];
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

    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() { return 0; }
        let mut n = self.nodes.len() as i32 - 1;
        while n & 0x8000 == 0 {
            let node = &self.nodes[n as usize];
            n = node.children[point_on_node_side(x, y, node)];
        }
        (n & 0x7FFF) as usize
    }

    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        let bx = (x - self.bmaporgx) >> MAPBLOCKSHIFT;
        let by = (y - self.bmaporgy) >> MAPBLOCKSHIFT;
        self.cell_at(bx, by)
    }
    #[inline]
    fn cell_at(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight { None } else { Some((by * self.bmapwidth + bx) as usize) }
    }

    pub fn unset_thing_position(&mut self, mo: usize) {
        let m = self.mobjs[mo];
        if m.flags & MF_NOSECTOR == 0 {
            if m.snext != NIL { self.mobjs[m.snext].sprev = m.sprev; }
            if m.sprev != NIL { self.mobjs[m.sprev].snext = m.snext; } else {
                let s = self.sector_of(mo);
                self.sectors[s].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if m.bnext != NIL { self.mobjs[m.bnext].bprev = m.bprev; }
            if m.bprev != NIL { self.mobjs[m.bprev].bnext = m.bnext; } else if let Some(c) = self.cell(m.x, m.y) {
                self.blocklinks[c] = m.bnext;
            }
        }
    }
    pub fn set_thing_position(&mut self, mo: usize) {
        let (x, y, flags) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].flags);
        let ss = self.point_in_subsector(x, y);
        self.mobjs[mo].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let s = self.subsectors[ss].sector;
            let head = self.sectors[s].thinglist;
            self.mobjs[mo].sprev = NIL;
            self.mobjs[mo].snext = head;
            if head != NIL { self.mobjs[head].sprev = mo; }
            self.sectors[s].thinglist = mo;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(c) = self.cell(x, y) {
                let head = self.blocklinks[c];
                self.mobjs[mo].bprev = NIL;
                self.mobjs[mo].bnext = head;
                if head != NIL { self.mobjs[head].bprev = mo; }
                self.blocklinks[c] = mo;
            } else {
                self.mobjs[mo].bnext = NIL;
                self.mobjs[mo].bprev = NIL;
            }
        }
    }

    fn block_lines(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        let Some(c) = self.cell_at(x, y) else { return true };
        let mut p = self.blockmaplump[4 + c] as usize;
        loop {
            let l = self.blockmaplump[p];
            p += 1;
            if l == -1 { return true; }
            let l = l as usize;
            if self.lines[l].validcount == self.validcount { continue; }
            self.lines[l].validcount = self.validcount;
            if !f(self, l) { return false; }
        }
    }
    pub fn block_things(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        let Some(c) = self.cell_at(x, y) else { return true };
        let mut m = self.blocklinks[c];
        while m != NIL {
            if !f(self, m) { return false; }
            m = self.mobjs[m].bnext;
        }
        true
    }

    // ---- position checks
    fn pit_check_thing(&mut self, th: usize) -> bool {
        let t = self.mobjs[th];
        let tm = self.mobjs[self.tmthing];
        if t.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 { return true; }
        let bd = t.radius + tm.radius;
        if abs32(t.x - self.tmx) >= bd || abs32(t.y - self.tmy) >= bd { return true; }
        if th == self.tmthing { return true; }
        let tmo = self.tmthing;
        if tm.flags & MF_SKULLFLY != 0 {
            let damage = ((self.p_random() % 8) + 1) * self.info[tm.ty as usize].damage;
            self.damage_mobj(th, tmo, tmo, damage);
            let m = &mut self.mobjs[tmo];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let s = self.info[tm.ty as usize].spawnstate;
            self.set_mobj_state(tmo, s);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > t.z + t.height { return true; }
            if tm.z + tm.height < t.z { return true; }
            if tm.target != NIL {
                let sh = &self.mobjs[tm.target];
                let same = sh.ty == t.ty || (sh.ty == MT_KNIGHT && t.ty == MT_BRUISER) || (sh.ty == MT_BRUISER && t.ty == MT_KNIGHT);
                // Override 17.4: species immunity only between two thralls or two non-thralls.
                if same && (sh.flags ^ t.flags) & MF_THRALL == 0 {
                    if th == tm.target { return true; }
                    if t.ty != MT_PLAYER { return false; }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 { return t.flags & MF_SOLID == 0; }
            let damage = ((self.p_random() % 8) + 1) * self.info[tm.ty as usize].damage;
            self.damage_mobj(th, tmo, tm.target, damage);
            return false;
        }
        if t.flags & MF_SPECIAL != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 { self.touch_special_thing(th, tmo); }
            return !solid;
        }
        t.flags & MF_SOLID == 0
    }

    fn pit_check_line(&mut self, ln: usize) -> bool {
        let ld = self.lines[ln];
        let b = &self.tmbbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT] || b[BOXLEFT] >= ld.bbox[BOXRIGHT] || b[BOXTOP] <= ld.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= ld.bbox[BOXTOP] { return true; }
        if box_on_line_side(b, &ld) != -1 { return true; }
        if ld.back == NIL { return false; }
        let tm = &self.mobjs[self.tmthing];
        if tm.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 { return false; }
            if tm.player == NIL && ld.flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        self.line_opening(ln);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = ln;
        }
        if self.openbottom > self.tmfloorz { self.tmfloorz = self.openbottom; }
        if self.lowfloor < self.tmdropoffz { self.tmdropoffz = self.lowfloor; }
        if ld.special != 0 {
            self.spechit.truncate(self.numspechit.max(0) as usize);
            self.spechit.push(ln);
            self.numspechit += 1;
            if self.numspechit > 8 { self.spechit_overrun(ln); }
        }
        true
    }
    fn spechit_overrun(&mut self, ln: usize) {
        let addr = 0x01C0_9C98i32 + ln as i32 * 0x3E;
        match self.numspechit {
            n @ 9..=12 => self.tmbbox[n as usize - 9] = addr,
            13 => self.crushchange = addr != 0,
            14 => self.nofit = addr != 0,
            _ => {}
        }
    }

    fn setup_tm(&mut self, mo: usize, x: i32, y: i32) {
        let m = &self.mobjs[mo];
        self.tmthing = mo;
        self.tmflags = m.flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox = [y + m.radius, y - m.radius, x - m.radius, x + m.radius];
        let ss = self.point_in_subsector(x, y);
        let s = &self.sectors[self.subsectors[ss].sector];
        self.ceilingline = NIL;
        self.tmfloorz = s.floorheight;
        self.tmdropoffz = s.floorheight;
        self.tmceilingz = s.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }
    fn tm_thing_cells(&self) -> (i32, i32, i32, i32) {
        let b = &self.tmbbox;
        (
            (b[BOXLEFT] - self.bmaporgx - MAXRADIUS) >> 23,
            (b[BOXRIGHT] - self.bmaporgx + MAXRADIUS) >> 23,
            (b[BOXBOTTOM] - self.bmaporgy - MAXRADIUS) >> 23,
            (b[BOXTOP] - self.bmaporgy + MAXRADIUS) >> 23,
        )
    }

    pub fn check_position(&mut self, mo: usize, x: i32, y: i32) -> bool {
        self.setup_tm(mo, x, y);
        if self.tmflags & MF_NOCLIP != 0 { return true; }
        let (xl, xh, yl, yh) = self.tm_thing_cells();
        for bx in xl..=xh { for by in yl..=yh { if !self.block_things(bx, by, Game::pit_check_thing) { return false; } } }
        let b = self.tmbbox;
        let (xl, xh) = ((b[BOXLEFT] - self.bmaporgx) >> 23, (b[BOXRIGHT] - self.bmaporgx) >> 23);
        let (yl, yh) = ((b[BOXBOTTOM] - self.bmaporgy) >> 23, (b[BOXTOP] - self.bmaporgy) >> 23);
        for bx in xl..=xh { for by in yl..=yh { if !self.block_lines(bx, by, Game::pit_check_line) { return false; } } }
        true
    }

    pub fn try_move(&mut self, mo: usize, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.check_position(mo, x, y) { return false; }
        let m = &self.mobjs[mo];
        if m.flags & MF_NOCLIP == 0 {
            if self.tmceilingz - self.tmfloorz < m.height { return false; }
            self.floatok = true;
            if m.flags & MF_TELEPORT == 0 {
                if self.tmceilingz - m.z < m.height { return false; }
                if self.tmfloorz - m.z > 24 * FRACUNIT { return false; }
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz - self.tmdropoffz > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(mo);
        let m = &mut self.mobjs[mo];
        let (oldx, oldy) = (m.x, m.y);
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        m.x = x;
        m.y = y;
        self.set_thing_position(mo);
        if self.mobjs[mo].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let old = self.numspechit;
                self.numspechit = old - 1;
                if old == 0 { break; }
                let ln = self.spechit[self.numspechit as usize];
                let l = &self.lines[ln];
                let m = &self.mobjs[mo];
                let side = point_on_line_side(m.x, m.y, l);
                let oldside = point_on_line_side(oldx, oldy, l);
                if side != oldside && l.special != 0 { self.cross_special_line(ln, oldside, mo); }
            }
        }
        true
    }

    fn thing_height_clip(&mut self, mo: usize) -> bool {
        let m = self.mobjs[mo];
        let onfloor = m.z == m.floorz;
        self.check_position(mo, m.x, m.y);
        let m = &mut self.mobjs[mo];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        if onfloor { m.z = m.floorz; } else if m.z + m.height > m.ceilingz { m.z = m.ceilingz - m.height; }
        m.ceilingz - m.floorz >= m.height
    }

    fn pit_stomp_thing(&mut self, th: usize) -> bool {
        let t = self.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let bd = t.radius + self.mobjs[self.tmthing].radius;
        if abs32(t.x - self.tmx) >= bd || abs32(t.y - self.tmy) >= bd { return true; }
        if th == self.tmthing { return true; }
        if self.mobjs[self.tmthing].player == NIL && self.gamemap != 30 { return false; }
        let tm = self.tmthing;
        self.damage_mobj(th, tm, tm, 10000);
        true
    }
    pub fn teleport_move(&mut self, mo: usize, x: i32, y: i32) -> bool {
        self.setup_tm(mo, x, y);
        let (xl, xh, yl, yh) = self.tm_thing_cells();
        for bx in xl..=xh { for by in yl..=yh { if !self.block_things(bx, by, Game::pit_stomp_thing) { return false; } } }
        self.unset_thing_position(mo);
        let m = &mut self.mobjs[mo];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        m.x = x;
        m.y = y;
        self.set_thing_position(mo);
        true
    }

    // ---- sliding
    fn hit_slide_line(&mut self, ln: usize) {
        let ld = self.lines[ln];
        if ld.slopetype == ST_HORIZONTAL { self.tmymove = 0; return; }
        if ld.slopetype == ST_VERTICAL { self.tmxmove = 0; return; }
        let m = &self.mobjs[self.slidemo];
        let side = point_on_line_side(m.x, m.y, &ld);
        let mut lineangle = point_to_angle(0, 0, ld.dx, ld.dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle(0, 0, self.tmxmove, self.tmymove);
        let mut delta = moveangle.wrapping_sub(lineangle);
        if delta > ANG180 { delta = delta.wrapping_add(ANG180); }
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fmul(movelen, fcos(delta));
        self.tmxmove = fmul(newlen, fcos(lineangle));
        self.tmymove = fmul(newlen, fsin(lineangle));
    }
    fn ptr_slide(&mut self, i: Intercept) -> bool {
        let li = self.lines[i.id];
        let m = self.mobjs[self.slidemo];
        if li.flags & ML_TWOSIDED == 0 {
            if point_on_line_side(m.x, m.y, &li) != 0 { return true; }
        } else {
            self.line_opening(i.id);
            if self.openrange >= m.height && self.opentop - m.z >= m.height && self.openbottom - m.z <= 24 * FRACUNIT { return true; }
        }
        if i.frac < self.bestslidefrac {
            self.bestslidefrac = i.frac;
            self.bestslideline = i.id;
        }
        false
    }
    pub fn slide_move(&mut self, mo: usize) {
        self.slidemo = mo;
        let mut hit = 0;
        loop {
            hit += 1;
            let mut stair = hit == 3;
            if !stair {
                let m = self.mobjs[mo];
                let (leadx, trailx) = if m.momx > 0 { (m.x + m.radius, m.x - m.radius) } else { (m.x - m.radius, m.x + m.radius) };
                let (leady, traily) = if m.momy > 0 { (m.y + m.radius, m.y - m.radius) } else { (m.y - m.radius, m.y + m.radius) };
                self.bestslidefrac = FRACUNIT + 1;
                self.path_traverse(leadx, leady, leadx + m.momx, leady + m.momy, PT_ADDLINES, Game::ptr_slide);
                self.path_traverse(trailx, leady, trailx + m.momx, leady + m.momy, PT_ADDLINES, Game::ptr_slide);
                self.path_traverse(leadx, traily, leadx + m.momx, traily + m.momy, PT_ADDLINES, Game::ptr_slide);
                stair = self.bestslidefrac == FRACUNIT + 1;
            }
            if !stair {
                self.bestslidefrac -= 0x800;
                if self.bestslidefrac > 0 {
                    let m = self.mobjs[mo];
                    let nx = fmul(m.momx, self.bestslidefrac);
                    let ny = fmul(m.momy, self.bestslidefrac);
                    if !self.try_move(mo, m.x + nx, m.y + ny) { stair = true; }
                }
            }
            if stair {
                let m = self.mobjs[mo];
                if !self.try_move(mo, m.x, m.y + m.momy) {
                    let m = self.mobjs[mo];
                    self.try_move(mo, m.x + m.momx, m.y);
                }
                return;
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT { self.bestslidefrac = FRACUNIT; }
            if self.bestslidefrac <= 0 { return; }
            let m = self.mobjs[mo];
            self.tmxmove = fmul(m.momx, self.bestslidefrac);
            self.tmymove = fmul(m.momy, self.bestslidefrac);
            let l = self.bestslideline;
            self.hit_slide_line(l);
            let (tx, ty) = (self.tmxmove, self.tmymove);
            let m = &mut self.mobjs[mo];
            m.momx = tx;
            m.momy = ty;
            let (x, y) = (m.x + tx, m.y + ty);
            if self.try_move(mo, x, y) { return; }
        }
    }

    // ---- path traversal
    fn add_intercept(&mut self, frac: i32, isline: bool, id: usize) {
        let n = self.intercepts.len() as i32;
        self.intercepts.push(Intercept { frac, isline, id });
        if n > 128 {
            let loc = (n - 129) * 12;
            self.intercept_overrun(loc, frac);
            self.intercept_overrun(loc + 4, isline as i32);
            // The pointer value itself is not reproducible; use a plausible non-null address.
            self.intercept_overrun(loc + 8, 0x01C0_9C98);
        }
    }
    fn intercept_overrun(&mut self, loc: i32, v: i32) {
        match loc {
            12 => self.lowfloor = v,
            16 => self.openbottom = v,
            20 => self.opentop = v,
            24 => self.openrange = v,
            160 => self.bulletslope = v,
            176..=215 => {
                let i = (loc - 176) as usize / 2;
                for (k, w) in [(i, v as i16), (i + 1, (v >> 16) as i16)] {
                    let ps = &mut self.playerstarts[k / 5];
                    match k % 5 { 0 => ps.x = w, 1 => ps.y = w, 2 => ps.angle = w, 3 => ps.ty = w, _ => ps.options = w }
                }
            }
            220 => self.bmapwidth = v,
            228 => self.bmaporgx = v,
            232 => self.bmaporgy = v,
            240 => self.bmapheight = v,
            _ => {}
        }
    }
    fn pit_add_line(&mut self, ln: usize) -> bool {
        let t = self.trace;
        let ld = &self.lines[ln];
        let r = 16 * FRACUNIT;
        let (s1, s2) = if t.dx > r || t.dy > r || t.dx < -r || t.dy < -r {
            (point_on_divline_side(ld.v1.x, ld.v1.y, &t), point_on_divline_side(ld.v2.x, ld.v2.y, &t))
        } else {
            (point_on_line_side(t.x, t.y, ld), point_on_line_side(t.x + t.dx, t.y + t.dy, ld))
        };
        if s1 == s2 { return true; }
        let frac = intercept_vector(&t, &make_divline(ld));
        if frac < 0 { return true; }
        if self.earlyout && frac < FRACUNIT && ld.back == NIL { return false; }
        self.add_intercept(frac, true, ln);
        true
    }
    fn pit_add_thing(&mut self, th: usize) -> bool {
        let t = self.trace;
        let m = &self.mobjs[th];
        let r = m.radius;
        let (x1, y1, x2, y2) = if (t.dx ^ t.dy) > 0 { (m.x - r, m.y + r, m.x + r, m.y - r) } else { (m.x - r, m.y - r, m.x + r, m.y + r) };
        if point_on_divline_side(x1, y1, &t) == point_on_divline_side(x2, y2, &t) { return true; }
        let frac = intercept_vector(&t, &DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 });
        if frac < 0 { return true; }
        self.add_intercept(frac, false, th);
        true
    }
    fn traverse_intercepts(&mut self, f: TravFn, maxfrac: i32) -> bool {
        // The list is reused by nested traversals (e.g. P_CheckSight never does; specials may not either),
        // so walk a private copy like the original walks its static array.
        let n = self.intercepts.len();
        let mut list = std::mem::take(&mut self.intercepts);
        let mut ok = true;
        for _ in 0..n {
            let mut dist = MAXINT;
            let mut k = NIL;
            for (j, s) in list.iter().enumerate() { if s.frac < dist { dist = s.frac; k = j; } }
            if dist > maxfrac { break; }
            if k == NIL { break; }
            if !f(self, list[k]) { ok = false; break; }
            list[k].frac = MAXINT;
        }
        if self.intercepts.is_empty() { self.intercepts = list; }
        ok
    }
    fn path_traverse(&mut self, mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32, flags: i32, f: TravFn) -> bool {
        self.earlyout = flags & 4 != 0;
        self.validcount += 1;
        self.intercepts.clear();
        let bs = 128 * FRACUNIT - 1;
        if (x1 - self.bmaporgx) & bs == 0 { x1 += FRACUNIT; }
        if (y1 - self.bmaporgy) & bs == 0 { y1 += FRACUNIT; }
        self.trace = DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        x1 -= self.bmaporgx;
        y1 -= self.bmaporgy;
        let (xt1, yt1) = (x1 >> 23, y1 >> 23);
        x2 -= self.bmaporgx;
        y2 -= self.bmaporgy;
        let (xt2, yt2) = (x2 >> 23, y2 >> 23);
        let fr = FRACUNIT - 1;
        let (sx, partial, ystep) = if xt2 > xt1 { (1, FRACUNIT - ((x1 >> 7) & fr), fdiv(y2 - y1, abs32(x2 - x1))) }
            else if xt2 < xt1 { (-1, (x1 >> 7) & fr, fdiv(y2 - y1, abs32(x2 - x1))) }
            else { (0, FRACUNIT, 256 * FRACUNIT) };
        let mut yi = (y1 >> 7) + fmul(partial, ystep);
        let (sy, partial, xstep) = if yt2 > yt1 { (1, FRACUNIT - ((y1 >> 7) & fr), fdiv(x2 - x1, abs32(y2 - y1))) }
            else if yt2 < yt1 { (-1, (y1 >> 7) & fr, fdiv(x2 - x1, abs32(y2 - y1))) }
            else { (0, FRACUNIT, 256 * FRACUNIT) };
        let mut xi = (x1 >> 7) + fmul(partial, xstep);
        let (mut mapx, mut mapy) = (xt1, yt1);
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.block_lines(mapx, mapy, Game::pit_add_line) { return false; }
            if flags & PT_ADDTHINGS != 0 && !self.block_things(mapx, mapy, Game::pit_add_thing) { return false; }
            if mapx == xt2 && mapy == yt2 { break; }
            if yi >> 16 == mapy { yi += ystep; mapx += sx; } else if xi >> 16 == mapx { xi += xstep; mapy += sy; }
        }
        self.traverse_intercepts(f, FRACUNIT)
    }

    // ---- hitscan
    pub fn aim_line_attack(&mut self, t1: usize, angle: u32, distance: i32) -> i32 {
        let m = self.mobjs[t1];
        self.shootthing = t1;
        let x2 = m.x + (distance >> 16) * fcos(angle);
        let y2 = m.y + (distance >> 16) * fsin(angle);
        self.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = NIL;
        self.path_traverse(m.x, m.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim);
        if self.linetarget != NIL { self.aimslope } else { 0 }
    }
    fn ptr_aim(&mut self, i: Intercept) -> bool {
        if i.isline {
            let li = self.lines[i.id];
            if li.flags & ML_TWOSIDED == 0 { return false; }
            self.line_opening(i.id);
            if self.openbottom >= self.opentop { return false; }
            let dist = fmul(self.attackrange, i.frac);
            let (f, b) = (&self.sectors[li.front], &self.sectors[li.back]);
            if f.floorheight != b.floorheight {
                let s = fdiv(self.openbottom - self.shootz, dist);
                if s > self.bottomslope { self.bottomslope = s; }
            }
            if f.ceilingheight != b.ceilingheight {
                let s = fdiv(self.opentop - self.shootz, dist);
                if s < self.topslope { self.topslope = s; }
            }
            return self.topslope > self.bottomslope;
        }
        if i.id == self.shootthing { return true; }
        let th = &self.mobjs[i.id];
        if th.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fmul(self.attackrange, i.frac);
        let mut top = fdiv(th.z + th.height - self.shootz, dist);
        if top < self.bottomslope { return true; }
        let mut bot = fdiv(th.z - self.shootz, dist);
        if bot > self.topslope { return true; }
        if top > self.topslope { top = self.topslope; }
        if bot < self.bottomslope { bot = self.bottomslope; }
        self.aimslope = (top + bot) / 2;
        self.linetarget = i.id;
        false
    }
    pub fn line_attack(&mut self, t1: usize, angle: u32, distance: i32, slope: i32, damage: i32) {
        let m = self.mobjs[t1];
        self.shootthing = t1;
        self.la_damage = damage;
        let x2 = m.x + (distance >> 16) * fcos(angle);
        let y2 = m.y + (distance >> 16) * fsin(angle);
        self.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(m.x, m.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot);
    }
    fn shot_pos(&self, infrac: i32, back: i32) -> (i32, i32, i32) {
        let frac = infrac - fdiv(back, self.attackrange);
        (self.trace.x + fmul(self.trace.dx, frac), self.trace.y + fmul(self.trace.dy, frac), self.shootz + fmul(self.aimslope, fmul(frac, self.attackrange)))
    }
    fn ptr_shoot(&mut self, i: Intercept) -> bool {
        if i.isline {
            if self.lines[i.id].special != 0 { let s = self.shootthing; self.shoot_special_line(s, i.id); }
            let li = self.lines[i.id];
            if li.flags & ML_TWOSIDED != 0 {
                self.line_opening(i.id);
                let dist = fmul(self.attackrange, i.frac);
                let (f, b) = (&self.sectors[li.front], &self.sectors[li.back]);
                let hit = (f.floorheight != b.floorheight && fdiv(self.openbottom - self.shootz, dist) > self.aimslope)
                    || (f.ceilingheight != b.ceilingheight && fdiv(self.opentop - self.shootz, dist) < self.aimslope);
                if !hit { return true; }
            }
            let (x, y, z) = self.shot_pos(i.frac, 4 * FRACUNIT);
            let sky = self.gfx.skyflatnum;
            if self.sectors[li.front].ceilingpic == sky {
                if z > self.sectors[li.front].ceilingheight { return false; }
                if li.back != NIL && self.sectors[li.back].ceilingpic == sky { return false; }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        if i.id == self.shootthing { return true; }
        let th = self.mobjs[i.id];
        if th.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fmul(self.attackrange, i.frac);
        if fdiv(th.z + th.height - self.shootz, dist) < self.aimslope { return true; }
        if fdiv(th.z - self.shootz, dist) > self.aimslope { return true; }
        let (x, y, z) = self.shot_pos(i.frac, 10 * FRACUNIT);
        let dmg = self.la_damage;
        if th.flags & MF_NOBLOOD != 0 { self.spawn_puff(x, y, z); } else { self.spawn_blood(x, y, z, dmg); }
        if dmg != 0 { let s = self.shootthing; self.damage_mobj(i.id, s, s, dmg); }
        false
    }

    // ---- use
    pub fn use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        self.usething = mo;
        let m = self.mobjs[mo];
        let x2 = m.x + (USERANGE >> 16) * fcos(m.angle);
        let y2 = m.y + (USERANGE >> 16) * fsin(m.angle);
        self.path_traverse(m.x, m.y, x2, y2, PT_ADDLINES, Game::ptr_use);
    }
    fn ptr_use(&mut self, i: Intercept) -> bool {
        let th = self.usething;
        if self.lines[i.id].special == 0 {
            self.line_opening(i.id);
            if self.openrange <= 0 {
                self.start_sound(Origin::Mobj(th), sfx_noway);
                return false;
            }
            return true;
        }
        let side = point_on_line_side(self.mobjs[th].x, self.mobjs[th].y, &self.lines[i.id]);
        self.use_special_line(th, i.id, side);
        false
    }

    // ---- radius attack, crushing
    pub fn radius_attack(&mut self, spot: usize, source: usize, damage: i32) {
        let dist = damage << 16;
        let m = self.mobjs[spot];
        let (yh, yl) = ((m.y + dist - self.bmaporgy) >> 23, (m.y - dist - self.bmaporgy) >> 23);
        let (xh, xl) = ((m.x + dist - self.bmaporgx) >> 23, (m.x - dist - self.bmaporgx) >> 23);
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh { for x in xl..=xh { self.block_things(x, y, Game::pit_radius_attack); } }
    }
    fn pit_radius_attack(&mut self, th: usize) -> bool {
        let t = self.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 || t.ty == MT_CYBORG || t.ty == MT_SPIDER { return true; }
        let b = self.mobjs[self.bombspot];
        let dx = abs32(t.x - b.x);
        let dy = abs32(t.y - b.y);
        let dist = ((dx.max(dy) - t.radius) >> 16).max(0);
        if dist >= self.bombdamage { return true; }
        let (spot, src, dmg) = (self.bombspot, self.bombsource, self.bombdamage);
        if self.check_sight(th, spot) { self.damage_mobj(th, spot, src, dmg - dist); }
        true
    }
    pub fn change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let b = self.sectors[sec].blockbox;
        for x in b[BOXLEFT]..=b[BOXRIGHT] { for y in b[BOXBOTTOM]..=b[BOXTOP] { self.block_things(x, y, Game::pit_change_sector); } }
        self.nofit
    }
    fn pit_change_sector(&mut self, th: usize) -> bool {
        if self.thing_height_clip(th) { return true; }
        if self.mobjs[th].health <= 0 {
            self.set_mobj_state(th, S_GIBS);
            let m = &mut self.mobjs[th];
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[th].flags & MF_DROPPED != 0 {
            self.remove_mobj(th);
            return true;
        }
        if self.mobjs[th].flags & MF_SHOOTABLE == 0 { return true; }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(th, NIL, NIL, 10);
            let m = self.mobjs[th];
            let b = self.spawn_mobj(m.x, m.y, m.z + m.height / 2, MT_BLOOD);
            self.mobjs[b].momx = self.p_subrandom() << 12;
            self.mobjs[b].momy = self.p_subrandom() << 12;
        }
        true
    }

    // ---- sight
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let s1 = self.sector_of(t1);
        let s2 = self.sector_of(t2);
        let p = s1 * self.sectors.len() + s2;
        if self.reject.get(p >> 3).copied().unwrap_or(0) & (1 << (p & 7)) != 0 { return false; }
        self.validcount += 1;
        let (a, b) = (&self.mobjs[t1], &self.mobjs[t2]);
        self.sightzstart = a.z + a.height - (a.height >> 2);
        self.topslope = (b.z + b.height) - self.sightzstart;
        self.bottomslope = b.z - self.sightzstart;
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x - a.x, dy: b.y - a.y };
        self.t2x = b.x;
        self.t2y = b.y;
        self.cross_bsp_node(self.nodes.len() as i32 - 1)
    }
    fn cross_bsp_node(&mut self, n: i32) -> bool {
        if n & 0x8000 != 0 { return self.cross_subsector(if n == -1 { 0 } else { (n & 0x7FFF) as usize }); }
        let nd = &self.nodes[n as usize];
        let dl = DivLine { x: nd.x, y: nd.y, dx: nd.dx, dy: nd.dy };
        let ch = nd.children;
        let mut side = divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 { side = 0; }
        if !self.cross_bsp_node(ch[side as usize]) { return false; }
        if side == divline_side(self.t2x, self.t2y, &dl) { return true; }
        self.cross_bsp_node(ch[side as usize ^ 1])
    }
    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.subsectors[num];
        for k in ss.firstline..ss.firstline + ss.numlines {
            let seg = self.segs[k];
            let vc = self.validcount;
            let l = &mut self.lines[seg.line];
            if l.validcount == vc { continue; }
            l.validcount = vc;
            let l = &self.lines[seg.line];
            if divline_side(l.v1.x, l.v1.y, &self.strace) == divline_side(l.v2.x, l.v2.y, &self.strace) { continue; }
            let d = DivLine { x: l.v1.x, y: l.v1.y, dx: l.v2.x - l.v1.x, dy: l.v2.y - l.v1.y };
            if divline_side(self.strace.x, self.strace.y, &d) == divline_side(self.t2x, self.t2y, &d) { continue; }
            if l.flags & ML_TWOSIDED == 0 { return false; }
            let (f, b) = (&self.sectors[seg.front], &self.sectors[seg.back]);
            if f.floorheight == b.floorheight && f.ceilingheight == b.ceilingheight { continue; }
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&self.strace, &d);
            if f.floorheight != b.floorheight {
                let s = fdiv(openbottom - self.sightzstart, frac);
                if s > self.bottomslope { self.bottomslope = s; }
            }
            if f.ceilingheight != b.ceilingheight {
                let s = fdiv(opentop - self.sightzstart, frac);
                if s < self.topslope { self.topslope = s; }
            }
            if self.topslope <= self.bottomslope { return false; }
        }
        true
    }
}
