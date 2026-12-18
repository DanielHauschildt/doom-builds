//! Movement, collision, traces, shots and sight (chapter 05).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

pub type ThingFn = fn(&mut Game, usize) -> bool;
pub type LineFn = fn(&mut Game, usize) -> bool;
pub type TravFn = fn(&mut Game, Intercept) -> bool;

pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        return if x <= l.v1.x { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.v1.y { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fixed_mul(l.dy >> 16, dx);
    let right = fixed_mul(dy, l.dx >> 16);
    if right < left { 0 } else { 1 }
}

pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &DivLine) -> i32 {
    if l.dx == 0 {
        return if x <= l.x { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.y { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        return if (l.dy ^ dx) < 0 { 1 } else { 0 };
    }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

pub fn point_on_node_side(x: Fixed, y: Fixed, n: &Node) -> i32 {
    if n.dx == 0 {
        return if x <= n.x { (n.dy > 0) as i32 } else { (n.dy < 0) as i32 };
    }
    if n.dy == 0 {
        return if y <= n.y { (n.dx < 0) as i32 } else { (n.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        return if (n.dy ^ dx) < 0 { 1 } else { 0 };
    }
    let left = fixed_mul(n.dy >> 16, dx);
    let right = fixed_mul(dy, n.dx >> 16);
    if right < left { 0 } else { 1 }
}

/// Sight side test (05 §13.3): 0 front, 1 back, 2 on the line.
fn divline_side_sight(x: Fixed, y: Fixed, n: &DivLine) -> i32 {
    if n.dx == 0 {
        if x == n.x { return 2; }
        return if x <= n.x { (n.dy > 0) as i32 } else { (n.dy < 0) as i32 };
    }
    if n.dy == 0 {
        if x == n.y { return 2; }
        return if y <= n.y { (n.dx < 0) as i32 } else { (n.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    let left = (n.dy >> 16).wrapping_mul(dx >> 16);
    let right = (dy >> 16).wrapping_mul(n.dx >> 16);
    if right < left { 0 } else if left == right { 2 } else { 1 }
}

pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 { return 0; }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

fn line_divline(l: &Line) -> DivLine { DivLine { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy } }

impl Game {
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() { return 0; }
        let mut nodenum = self.nodes.len() - 1;
        loop {
            let n = &self.nodes[nodenum];
            let side = point_on_node_side(x, y, n) as usize;
            let c = n.children[side];
            if c & NF_SUBSECTOR != 0 { return (c & !NF_SUBSECTOR) as usize; }
            nodenum = c as usize;
        }
    }

    pub fn box_on_line_side(&self, tb: &[Fixed; 4], l: &Line) -> i32 {
        let (p1, p2);
        match l.slopetype {
            SlopeType::Horizontal => {
                let mut a = (tb[BOXTOP] > l.v1.y) as i32;
                let mut b = (tb[BOXBOTTOM] > l.v1.y) as i32;
                if l.dx < 0 { a ^= 1; b ^= 1; }
                p1 = a; p2 = b;
            }
            SlopeType::Vertical => {
                let mut a = (tb[BOXRIGHT] < l.v1.x) as i32;
                let mut b = (tb[BOXLEFT] < l.v1.x) as i32;
                if l.dy < 0 { a ^= 1; b ^= 1; }
                p1 = a; p2 = b;
            }
            SlopeType::Positive => {
                p1 = point_on_line_side(tb[BOXLEFT], tb[BOXTOP], l);
                p2 = point_on_line_side(tb[BOXRIGHT], tb[BOXBOTTOM], l);
            }
            SlopeType::Negative => {
                p1 = point_on_line_side(tb[BOXRIGHT], tb[BOXTOP], l);
                p2 = point_on_line_side(tb[BOXLEFT], tb[BOXBOTTOM], l);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lines[li];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.sectors[l.frontsector];
        let back = &self.sectors[l.backsector.unwrap()];
        self.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return true; }
        let offset = (y.wrapping_mul(self.bmapwidth).wrapping_add(x)) as usize + 4;
        if offset >= self.blockmap.len() { return true; }
        let mut p = self.blockmap[offset] as u16 as usize;
        loop {
            if p >= self.blockmap.len() { return true; }
            let ln = self.blockmap[p];
            if ln == -1 { break; }
            p += 1;
            let li = ln as u16 as usize;
            if li >= self.lines.len() { continue; }
            if self.lines[li].validcount == self.validcount { continue; }
            self.lines[li].validcount = self.validcount;
            if !f(self, li) { return false; }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return true; }
        let idx = (y.wrapping_mul(self.bmapwidth).wrapping_add(x)) as usize;
        if idx >= self.blocklinks.len() { return true; }
        let mut mo = self.blocklinks[idx];
        while mo != NIL {
            if !f(self, mo) { return false; }
            mo = self.mobjs[mo].bnext;
        }
        true
    }

    // ------------------------------------------------------------ position check
    fn pit_check_thing(g: &mut Game, thing: usize) -> bool {
        let t = &g.mobjs[thing];
        if t.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 { return true; }
        let tm = &g.mobjs[g.tmthing];
        let blockdist = t.radius.wrapping_add(tm.radius);
        if t.x.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(g.tmy).wrapping_abs() >= blockdist { return true; }
        if thing == g.tmthing { return true; }
        if tm.flags & MF_CHARGING != 0 {
            let dmg = g.mobjinfo[tm.type_ as usize].damage;
            let damage = ((g.p_random() % 8) + 1) * dmg;
            let tmt = g.tmthing;
            g.damage_mobj(thing, Some(tmt), Some(tmt), damage);
            let tmt = g.tmthing;
            let m = &mut g.mobjs[tmt];
            m.flags &= !MF_CHARGING;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let ss = g.mobjinfo[m.type_ as usize].spawnstate;
            g.set_mobj_state(tmt, ss);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > t.z.wrapping_add(t.height) { return true; }
            if tm.z.wrapping_add(tm.height) < t.z { return true; }
            if let Some(tg) = tm.target {
                let tt = g.mobjs[tg].type_;
                if tt == t.type_ || (tt == MT_HELL_KNIGHT && t.type_ == MT_BARON) || (tt == MT_BARON && t.type_ == MT_HELL_KNIGHT) {
                    if thing == tg { return true; }
                    if !g.infighting && t.type_ != MT_PLAYER { return false; }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 { return t.flags & MF_SOLID == 0; }
            let dmg = g.mobjinfo[tm.type_ as usize].damage;
            let src = g.tmthing;
            let target = tm.target;
            let damage = ((g.p_random() % 8) + 1) * dmg;
            g.damage_mobj(thing, Some(src), target, damage);
            return false;
        }
        if t.flags & MF_PICKUP != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if g.tmflags & MF_PICKS_UP_ITEMS != 0 {
                let tmt = g.tmthing;
                g.touch_special_thing(thing, tmt);
            }
            return !solid;
        }
        t.flags & MF_SOLID == 0
    }

    fn add_spechit(&mut self, ld: usize) {
        let n = self.numspechit.max(0) as usize;
        if n < self.spechit.len() { self.spechit[n] = ld; } else { self.spechit.push(ld); }
        self.numspechit = n as i32 + 1;
        if self.numspechit > 8 {
            let addr = 0x01C09C98i32.wrapping_add((ld as i32).wrapping_mul(62));
            match self.numspechit {
                9 => self.tmbbox[BOXTOP] = addr,
                10 => self.tmbbox[BOXBOTTOM] = addr,
                11 => self.tmbbox[BOXLEFT] = addr,
                12 => self.tmbbox[BOXRIGHT] = addr,
                13 => self.crushchange = true,
                14 => self.nofit = false,
                _ => {}
            }
        }
    }

    fn pit_check_line(g: &mut Game, ld: usize) -> bool {
        let l = &g.lines[ld];
        let tb = g.tmbbox;
        if tb[BOXRIGHT] <= l.bbox[BOXLEFT] || tb[BOXLEFT] >= l.bbox[BOXRIGHT] || tb[BOXTOP] <= l.bbox[BOXBOTTOM] || tb[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if g.box_on_line_side(&tb, l) != -1 { return true; }
        if l.backsector.is_none() { return false; }
        let tm = &g.mobjs[g.tmthing];
        if tm.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 { return false; }
            if tm.player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        let special = l.special;
        g.line_opening(ld);
        if g.opentop < g.tmceilingz {
            g.tmceilingz = g.opentop;
            g.ceilingline = Some(ld);
        }
        if g.openbottom > g.tmfloorz { g.tmfloorz = g.openbottom; }
        if g.lowfloor < g.tmdropoffz { g.tmdropoffz = g.lowfloor; }
        if special != 0 { g.add_spechit(ld); }
        true
    }

    pub fn check_position(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        self.ceilingline = None;
        let sec = &self.sectors[self.subsectors[ss].sector];
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if self.tmflags & MF_NO_CLIPPING != 0 { return true; }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let mut bx = xl;
        while bx <= xh {
            let mut by = yl;
            while by <= yh {
                if !self.block_things_iterator(bx, by, Game::pit_check_thing) { return false; }
                by += 1;
            }
            bx += 1;
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let mut bx = xl;
        while bx <= xh {
            let mut by = yl;
            while by <= yh {
                if !self.block_lines_iterator(bx, by, Game::pit_check_line) { return false; }
                by += 1;
            }
            bx += 1;
        }
        true
    }

    pub fn try_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) { return false; }
        let m = &self.mobjs[thing];
        if m.flags & MF_NO_CLIPPING == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < m.height { return false; }
            self.floatok = true;
            if m.flags & MF_TELEPORTING == 0 && self.tmceilingz.wrapping_sub(m.z) < m.height { return false; }
            if m.flags & MF_TELEPORTING == 0 && self.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT { return false; }
            if m.flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mobjs[thing].x, self.mobjs[thing].y);
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 { break; }
                let idx = self.numspechit as usize;
                let ld = self.spechit[idx];
                let (tx, ty) = (self.mobjs[thing].x, self.mobjs[thing].y);
                let side = point_on_line_side(tx, ty, &self.lines[ld]);
                let oldside = point_on_line_side(oldx, oldy, &self.lines[ld]);
                if side != oldside && self.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    /// Height adjustment after a floor or ceiling moved (05 §12).
    fn thing_height_clip(&mut self, thing: usize) -> bool {
        let onfloor = self.mobjs[thing].z == self.mobjs[thing].floorz;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        self.check_position(thing, x, y);
        let m = &mut self.mobjs[thing];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    fn pit_change_sector(g: &mut Game, thing: usize) -> bool {
        if g.thing_height_clip(thing) { return true; }
        if g.mobjs[thing].health <= 0 {
            g.set_mobj_state(thing, S_CRUSHED_REMAINS);
            let m = &mut g.mobjs[thing];
            if g.version != GameVersion::V1_2 { m.flags &= !MF_SOLID; }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if g.mobjs[thing].flags & MF_DROPPED != 0 {
            g.remove_mobj(thing);
            return true;
        }
        if g.mobjs[thing].flags & MF_SHOOTABLE == 0 { return true; }
        g.nofit = true;
        if g.crushchange && g.leveltime & 3 == 0 {
            g.damage_mobj(thing, None, None, 10);
            let m = &g.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = g.spawn_mobj(x, y, z, MT_BLOOD);
            let a = g.p_subrandom();
            g.mobjs[mo].momx = a << 12;
            let b = g.p_subrandom();
            g.mobjs[mo].momy = b << 12;
        }
        true
    }

    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, Game::pit_change_sector);
            }
        }
        self.nofit
    }

    // ------------------------------------------------------------ sliding
    fn ptr_slide_traverse(g: &mut Game, i: Intercept) -> bool {
        let li = i.idx;
        let sm = g.slidemo;
        let blocking;
        if g.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(g.mobjs[sm].x, g.mobjs[sm].y, &g.lines[li]) != 0 { return true; }
            blocking = true;
        } else {
            g.line_opening(li);
            let m = &g.mobjs[sm];
            blocking = g.openrange < m.height || g.opentop.wrapping_sub(m.z) < m.height || g.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
        }
        if !blocking { return true; }
        if i.frac < g.bestslidefrac {
            g.bestslidefrac = i.frac;
            g.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let l = &self.lines[ld];
        if l.slopetype == SlopeType::Horizontal { self.tmymove = 0; return; }
        if l.slopetype == SlopeType::Vertical { self.tmxmove = 0; return; }
        let sm = &self.mobjs[self.slidemo];
        let side = point_on_line_side(sm.x, sm.y, l);
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 { deltaangle = deltaangle.wrapping_add(ANG180); }
        let la = fine(lineangle);
        let da = fine(deltaangle);
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn slide_move(&mut self, mo: usize) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let m = self.mobjs[mo].clone();
            let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
            let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(m.momx), leady.wrapping_add(m.momy), true, false, Game::ptr_slide_traverse);
            let m = self.mobjs[mo].clone();
            self.path_traverse(trailx, leady, trailx.wrapping_add(m.momx), leady.wrapping_add(m.momy), true, false, Game::ptr_slide_traverse);
            let m = self.mobjs[mo].clone();
            self.path_traverse(leadx, traily, leadx.wrapping_add(m.momx), traily.wrapping_add(m.momy), true, false, Game::ptr_slide_traverse);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let m = &self.mobjs[mo];
                let newx = fixed_mul(m.momx, self.bestslidefrac);
                let newy = fixed_mul(m.momy, self.bestslidefrac);
                let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                if !self.try_move(mo, tx, ty) {
                    self.stairstep(mo);
                    return;
                }
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT { self.bestslidefrac = FRACUNIT; }
            if self.bestslidefrac <= 0 { return; }
            let m = &self.mobjs[mo];
            self.tmxmove = fixed_mul(m.momx, self.bestslidefrac);
            self.tmymove = fixed_mul(m.momy, self.bestslidefrac);
            let bl = self.bestslideline.unwrap();
            self.hit_slide_line(bl);
            let m = &mut self.mobjs[mo];
            m.momx = self.tmxmove;
            m.momy = self.tmymove;
            let (tx, ty) = (m.x.wrapping_add(self.tmxmove), m.y.wrapping_add(self.tmymove));
            if self.try_move(mo, tx, ty) { return; }
        }
    }

    fn stairstep(&mut self, mo: usize) {
        let m = &self.mobjs[mo];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let m = &self.mobjs[mo];
            let (x, y) = (m.x, m.y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    // ------------------------------------------------------------ traces
    fn add_intercept(&mut self, ic: Intercept) {
        self.intercepts.push(ic);
        let n = self.intercepts.len();
        if n > 130 {
            let kind = ic.is_line as i32;
            let low = (ic.frac as u32 & 0xffff) as i16 as i16;
            let high = ((ic.frac as u32) >> 16) as i16;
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
                148 => self.bmapwidth = kind,
                149 => {
                    self.bmaporgx = ic.frac;
                    self.bmaporgy = kind;
                }
                150 => self.bmapheight = ic.frac,
                _ => {}
            }
        }
    }

    fn pit_add_line_intercepts(g: &mut Game, ld: usize) -> bool {
        let tr = g.trace;
        let l = &g.lines[ld];
        let (s1, s2);
        if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(l.v1.x, l.v1.y, &tr);
            s2 = point_on_divline_side(l.v2.x, l.v2.y, &tr);
        } else {
            s1 = point_on_line_side(tr.x, tr.y, l);
            s2 = point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), l);
        }
        if s1 == s2 { return true; }
        let dl = line_divline(l);
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 { return true; }
        g.add_intercept(Intercept { frac, is_line: true, idx: ld });
        true
    }

    fn pit_add_thing_intercepts(g: &mut Game, th: usize) -> bool {
        let tr = g.trace;
        let t = &g.mobjs[th];
        let tracepositive = (tr.dx ^ tr.dy) > 0;
        let (x1, y1, x2, y2) = if tracepositive {
            (t.x.wrapping_sub(t.radius), t.y.wrapping_add(t.radius), t.x.wrapping_add(t.radius), t.y.wrapping_sub(t.radius))
        } else {
            (t.x.wrapping_sub(t.radius), t.y.wrapping_sub(t.radius), t.x.wrapping_add(t.radius), t.y.wrapping_add(t.radius))
        };
        let s1 = point_on_divline_side(x1, y1, &tr);
        let s2 = point_on_divline_side(x2, y2, &tr);
        if s1 == s2 { return true; }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 { return true; }
        g.add_intercept(Intercept { frac, is_line: false, idx: th });
        true
    }

    fn traverse_intercepts(&mut self, f: TravFn, maxfrac: Fixed) -> bool {
        let count = self.intercepts.len();
        let mut fracs: Vec<Fixed> = self.intercepts.iter().map(|i| i.frac).collect();
        let list = self.intercepts.clone();
        for _ in 0..count {
            let mut dist = i32::MAX;
            let mut best = usize::MAX;
            for (k, &fr) in fracs.iter().enumerate() {
                if fr < dist { dist = fr; best = k; }
            }
            if dist > maxfrac { return true; }
            if best == usize::MAX { return true; }
            if !f(self, list[best]) { return false; }
            fracs[best] = i32::MAX;
        }
        true
    }

    pub fn path_traverse(&mut self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, lines: bool, things: bool, trav: TravFn) -> bool {
        let linefn: Option<LineFn> = if lines { Some(Game::pit_add_line_intercepts) } else { None };
        if !self.path_walk(x1, y1, x2, y2, linefn, things) { return false; }
        self.traverse_intercepts(trav, FRACUNIT)
    }

    /// The walk through the grid of 05 §7.1, collecting crossings.
    fn path_walk(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, linefn: Option<LineFn>, things: bool) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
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
        let (mapxstep, ystep, partial);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, xstep, partial);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if let Some(lf) = linefn { if !self.block_lines_iterator(mapx, mapy, lf) { return false; } }
            if things && !self.block_things_iterator(mapx, mapy, Game::pit_add_thing_intercepts) { return false; }
            if mapx == xt2 && mapy == yt2 { break; }
            if (yintercept >> 16) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> 16) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        true
    }

    // ------------------------------------------------------------ aiming and shooting
    fn ptr_aim_traverse(g: &mut Game, i: Intercept) -> bool {
        if i.is_line {
            let li = i.idx;
            if g.lines[li].flags & ML_TWOSIDED == 0 { return false; }
            g.line_opening(li);
            if g.openbottom >= g.opentop { return false; }
            let dist = fixed_mul(g.attackrange, i.frac);
            let l = &g.lines[li];
            let fs = &g.sectors[l.frontsector];
            let bs = l.backsector.map(|b| &g.sectors[b]);
            if bs.is_none() || fs.floorheight != bs.unwrap().floorheight {
                let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
                if slope > g.bottomslope { g.bottomslope = slope; }
            }
            if bs.is_none() || fs.ceilingheight != bs.unwrap().ceilingheight {
                let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
                if slope < g.topslope { g.topslope = slope; }
            }
            if g.topslope <= g.bottomslope { return false; }
            return true;
        }
        let th = i.idx;
        if th == g.shootthing { return true; }
        let t = &g.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(g.attackrange, i.frac);
        let mut thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(g.shootz), dist);
        if thingtopslope < g.bottomslope { return true; }
        let mut thingbottomslope = fixed_div(t.z.wrapping_sub(g.shootz), dist);
        if thingbottomslope > g.topslope { return true; }
        if thingtopslope > g.topslope { thingtopslope = g.topslope; }
        if thingbottomslope < g.bottomslope { thingbottomslope = g.bottomslope; }
        g.aimslope = ((thingtopslope as i64 + thingbottomslope as i64) / 2) as i32;
        g.linetarget = Some(th);
        false
    }

    fn shooter_pos(&self, t1: Option<usize>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => { let m = &self.mobjs[t]; (m.x, m.y, m.z, m.height) }
            None => (0, 0, 0, 0),
        }
    }

    pub fn aim_line_attack_opt(&mut self, t1: Option<usize>, angle: Angle, distance: Fixed) -> Fixed {
        let a = fine(angle);
        self.shootthing = t1.unwrap_or(NIL);
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> 16).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> 16).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, true, true, Game::ptr_aim_traverse);
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    pub fn aim_line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed) -> Fixed {
        self.aim_line_attack_opt(Some(t1), angle, distance)
    }

    fn ptr_shoot_traverse(g: &mut Game, i: Intercept) -> bool {
        if i.is_line {
            let li = i.idx;
            if g.lines[li].special != 0 {
                let st = g.shootthing;
                g.shoot_special_line(st, li);
            }
            let mut hit = false;
            if g.lines[li].flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                g.line_opening(li);
                let dist = fixed_mul(g.attackrange, i.frac);
                let l = &g.lines[li];
                match l.backsector {
                    None => {
                        let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
                        if slope > g.aimslope { hit = true; } else {
                            let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
                            if slope < g.aimslope { hit = true; }
                        }
                    }
                    Some(b) => {
                        let fs = &g.sectors[l.frontsector];
                        let bs = &g.sectors[b];
                        if fs.floorheight != bs.floorheight {
                            let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
                            if slope > g.aimslope { hit = true; }
                        }
                        if !hit && fs.ceilingheight != bs.ceilingheight {
                            let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
                            if slope < g.aimslope { hit = true; }
                        }
                    }
                }
            }
            if !hit { return true; }
            let frac = i.frac.wrapping_sub(fixed_div(4 * FRACUNIT, g.attackrange));
            let x = g.trace.x.wrapping_add(fixed_mul(g.trace.dx, frac));
            let y = g.trace.y.wrapping_add(fixed_mul(g.trace.dy, frac));
            let z = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
            let l = &g.lines[li];
            let fs = &g.sectors[l.frontsector];
            if fs.ceilingpic == g.skyflatnum {
                if z > fs.ceilingheight { return false; }
                if let Some(b) = l.backsector {
                    if g.sectors[b].ceilingpic == g.skyflatnum { return false; }
                }
            }
            g.spawn_puff(x, y, z);
            return false;
        }
        let th = i.idx;
        if th == g.shootthing { return true; }
        let t = &g.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(g.attackrange, i.frac);
        let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(g.shootz), dist);
        if thingtopslope < g.aimslope { return true; }
        let thingbottomslope = fixed_div(t.z.wrapping_sub(g.shootz), dist);
        if thingbottomslope > g.aimslope { return true; }
        let frac = i.frac.wrapping_sub(fixed_div(10 * FRACUNIT, g.attackrange));
        let x = g.trace.x.wrapping_add(fixed_mul(g.trace.dx, frac));
        let y = g.trace.y.wrapping_add(fixed_mul(g.trace.dy, frac));
        let z = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
        if t.flags & MF_NO_BLOOD != 0 { g.spawn_puff(x, y, z); } else { let d = g.la_damage; g.spawn_blood(x, y, z, d); }
        if g.la_damage != 0 {
            let st = g.shootthing;
            let d = g.la_damage;
            g.damage_mobj(th, Some(st), Some(st), d);
        }
        false
    }

    pub fn line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = fine(angle);
        self.shootthing = t1;
        self.la_damage = damage;
        let m = &self.mobjs[t1];
        let x2 = m.x.wrapping_add((distance >> 16).wrapping_mul(finecosine(a)));
        let y2 = m.y.wrapping_add((distance >> 16).wrapping_mul(finesine(a)));
        self.shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        let (x, y) = (m.x, m.y);
        self.path_traverse(x, y, x2, y2, true, true, Game::ptr_shoot_traverse);
    }

    // ------------------------------------------------------------ use
    fn ptr_use_traverse(g: &mut Game, i: Intercept) -> bool {
        let li = i.idx;
        if g.lines[li].special == 0 {
            g.line_opening(li);
            if g.openrange <= 0 {
                let u = g.usething;
                g.start_sound(SoundOrigin::Mobj(u), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let u = g.usething;
        let side = if point_on_line_side(g.mobjs[u].x, g.mobjs[u].y, &g.lines[li]) == 1 { 1 } else { 0 };
        g.use_special_line(u, li, side);
        false
    }

    pub fn use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.usething = mo;
        let m = &self.mobjs[mo];
        let a = fine(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> 16).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> 16).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, true, false, Game::ptr_use_traverse);
    }

    // ------------------------------------------------------------ blasts
    fn pit_radius_attack(g: &mut Game, thing: usize) -> bool {
        let t = &g.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        if t.type_ == MT_CYBERDEMON || t.type_ == MT_SPIDER_MASTERMIND { return true; }
        let bs = &g.mobjs[g.bombspot];
        let dx = t.x.wrapping_sub(bs.x).wrapping_abs();
        let dy = t.y.wrapping_sub(bs.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(t.radius) >> 16;
        if dist < 0 { dist = 0; }
        if dist >= g.bombdamage { return true; }
        let spot = g.bombspot;
        if g.check_sight(thing, spot) {
            let src = g.bombsource;
            let d = g.bombdamage - dist;
            g.damage_mobj(thing, Some(spot), src, d);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: usize, source: Option<usize>, damage: i32) {
        let dist = damage.wrapping_shl(16);
        let s = &self.mobjs[spot];
        let yh = s.y.wrapping_add(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = s.y.wrapping_sub(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = s.x.wrapping_add(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = s.x.wrapping_sub(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        let mut y = yl;
        while y <= yh {
            let mut x = xl;
            while x <= xh {
                self.block_things_iterator(x, y, Game::pit_radius_attack);
                x += 1;
            }
            y += 1;
        }
    }

    // ------------------------------------------------------------ teleport placement
    fn pit_stomp_thing(g: &mut Game, thing: usize) -> bool {
        let t = &g.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let tm = &g.mobjs[g.tmthing];
        let blockdist = t.radius.wrapping_add(tm.radius);
        if t.x.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(g.tmy).wrapping_abs() >= blockdist { return true; }
        if thing == g.tmthing { return true; }
        if tm.player.is_none() && g.gamemap != 30 { return false; }
        let tmt = g.tmthing;
        g.damage_mobj(thing, Some(tmt), Some(tmt), 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        self.ceilingline = None;
        let sec = &self.sectors[self.subsectors[ss].sector];
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let mut bx = xl;
        while bx <= xh {
            let mut by = yl;
            while by <= yh {
                if !self.block_things_iterator(bx, by, Game::pit_stomp_thing) { return false; }
                by += 1;
            }
            bx += 1;
        }
        self.unset_thing_position(thing);
        let m = &mut self.mobjs[thing];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        m.x = x;
        m.y = y;
        self.set_thing_position(thing);
        true
    }

    // ------------------------------------------------------------ sight
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let s1 = self.sector_of(t1);
        let s2 = self.sector_of(t2);
        let pnum = s1 * self.sectors.len() + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        let rb = if bytenum < self.rejectmatrix.len() { self.rejectmatrix[bytenum] } else { 0 };
        if rb & bitnum != 0 {
            self.sightcounts[0] += 1;
            return false;
        }
        self.sightcounts[1] += 1;
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        let sz = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut st = SightState {
            zstart: sz,
            top: b.z.wrapping_add(b.height).wrapping_sub(sz),
            bottom: b.z.wrapping_sub(sz),
            trace: DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        if self.version == GameVersion::V1_2 { return self.sight_v12(t1, t2, &mut st); }
        if self.nodes.is_empty() { return self.cross_subsector(0, &mut st); }
        self.cross_bsp_node(self.nodes.len() as i32 - 1, &mut st)
    }

    /// Collecting for sight in version 1.2 (16 §16.5.9).
    fn pit_add_line_sight_v12(g: &mut Game, ld: usize) -> bool {
        let tr = g.trace;
        let l = &g.lines[ld];
        let s1 = point_on_divline_side(l.v1.x, l.v1.y, &tr);
        let s2 = point_on_divline_side(l.v2.x, l.v2.y, &tr);
        if s1 == s2 { return true; }
        let dl = line_divline(l);
        let s1 = point_on_divline_side(tr.x, tr.y, &dl);
        let s2 = point_on_divline_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), &dl);
        if s1 == s2 { return true; }
        if l.backsector.is_none() { return false; }
        let frac = intercept_vector(&tr, &dl);
        g.add_intercept(Intercept { frac, is_line: true, idx: ld });
        true
    }

    /// Sight in version 1.2: through the blocks (16 §16.5.9).
    fn sight_v12(&mut self, t1: usize, t2: usize, st: &mut SightState) -> bool {
        let (x1, y1) = (self.mobjs[t1].x, self.mobjs[t1].y);
        let (x2, y2) = (self.mobjs[t2].x, self.mobjs[t2].y);
        if !self.path_walk(x1, y1, x2, y2, Some(Game::pit_add_line_sight_v12), false) { return false; }
        let list = self.intercepts.clone();
        let mut fracs: Vec<Fixed> = list.iter().map(|i| i.frac).collect();
        for _ in 0..list.len() {
            let mut dist = i32::MAX;
            let mut best = usize::MAX;
            for (k, &fr) in fracs.iter().enumerate() {
                if fr < dist { dist = fr; best = k; }
            }
            if dist > FRACUNIT || best == usize::MAX { break; }
            fracs[best] = i32::MAX;
            let li = list[best].idx;
            self.line_opening(li);
            if self.openrange <= 0 { return false; }
            let l = &self.lines[li];
            let fs = &self.sectors[l.frontsector];
            let bs = &self.sectors[l.backsector.unwrap()];
            if fs.floorheight != bs.floorheight {
                let slope = fixed_div(self.openbottom.wrapping_sub(st.zstart), dist);
                if slope > st.bottom { st.bottom = slope; }
            }
            if fs.ceilingheight != bs.ceilingheight {
                let slope = fixed_div(self.opentop.wrapping_sub(st.zstart), dist);
                if slope < st.top { st.top = slope; }
            }
            if st.top <= st.bottom { return false; }
        }
        true
    }

    fn cross_subsector(&mut self, num: usize, st: &mut SightState) -> bool {
        let sub = self.subsectors[num];
        for s in sub.firstline..sub.firstline + sub.numlines {
            let seg = &self.segs[s];
            let li = seg.linedef;
            if self.lines[li].validcount == self.validcount { continue; }
            self.lines[li].validcount = self.validcount;
            let l = &self.lines[li];
            let s1 = divline_side_sight(l.v1.x, l.v1.y, &st.trace);
            let s2 = divline_side_sight(l.v2.x, l.v2.y, &st.trace);
            if s1 == s2 { continue; }
            let divl = DivLine { x: l.v1.x, y: l.v1.y, dx: l.v2.x.wrapping_sub(l.v1.x), dy: l.v2.y.wrapping_sub(l.v1.y) };
            let s1 = divline_side_sight(st.trace.x, st.trace.y, &divl);
            let s2 = divline_side_sight(st.t2x, st.t2y, &divl);
            if s1 == s2 { continue; }
            if l.backsector.is_none() { return false; }
            if l.flags & ML_TWOSIDED == 0 { return false; }
            let front = &self.sectors[seg.frontsector];
            let back = match seg.backsector { Some(b) if b != DUMMY_SECTOR => &self.sectors[b], _ => &self.dummy_sector };
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&st.trace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(st.zstart), frac);
                if slope > st.bottom { st.bottom = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(st.zstart), frac);
                if slope < st.top { st.top = slope; }
            }
            if st.top <= st.bottom { return false; }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32, st: &mut SightState) -> bool {
        if bspnum & NF_SUBSECTOR as i32 != 0 {
            if bspnum == -1 { return self.cross_subsector(0, st); }
            return self.cross_subsector((bspnum & !(NF_SUBSECTOR as i32)) as usize, st);
        }
        let n = self.nodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let mut side = divline_side_sight(st.trace.x, st.trace.y, &dl);
        if side == 2 { side = 0; }
        if !self.cross_bsp_node(n.children[side as usize] as i32, st) { return false; }
        if side == divline_side_sight(st.t2x, st.t2y, &dl) { return true; }
        self.cross_bsp_node(n.children[(side ^ 1) as usize] as i32, st)
    }
}

pub struct SightState { zstart: Fixed, top: Fixed, bottom: Fixed, trace: DivLine, t2x: Fixed, t2y: Fixed }
