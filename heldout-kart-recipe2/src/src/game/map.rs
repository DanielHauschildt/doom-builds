//! Movement, collision, traces, blasts, crushing and sight (chapter 05).
#![allow(dead_code)]
use super::defs::*;
use super::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy)]
pub struct Intercept {
    pub frac: Fixed,
    pub line: usize,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

/// §1.3 side of a split.
pub fn point_on_side_node(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as usize;
        }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as usize;
        }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if (node.dy ^ node.dx ^ dx ^ dy) < 0 {
        if (node.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// §1.1 side of a map line.
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> usize {
    if l.dx == 0 {
        if x <= l.v1.0 {
            return (l.dy > 0) as usize;
        }
        return (l.dy < 0) as usize;
    }
    if l.dy == 0 {
        if y <= l.v1.1 {
            return (l.dx < 0) as usize;
        }
        return (l.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(l.v1.0);
    let dy = y.wrapping_sub(l.v1.1);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// §1.2 side of a trace.
pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &DivLine) -> usize {
    if l.dx == 0 {
        if x <= l.x {
            return (l.dy > 0) as usize;
        }
        return (l.dy < 0) as usize;
    }
    if l.dy == 0 {
        if y <= l.y {
            return (l.dx < 0) as usize;
        }
        return (l.dx > 0) as usize;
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

/// §13.3 sight side test: 0 front, 1 back, 2 on the line.
pub fn divline_side_sight(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
    if node.dx == 0 {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return (node.dy > 0) as i32;
        }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return (node.dx < 0) as i32;
        }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

/// §1.4 crossing fraction of `v1` (the other line) along `v2` (the trace).
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

pub fn line_divline(l: &Line) -> DivLine {
    DivLine { x: l.v1.0, y: l.v1.1, dx: l.dx, dy: l.dy }
}

impl Game {
    /// §1.5
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lines[li];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.sectors[l.frontsector];
        let back = &self.sectors[l.backsector.unwrap_or(l.frontsector)];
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

    fn box_on_line_side(&self, tmbox: &[Fixed; 4], ld: &Line) -> i32 {
        let (p1, p2);
        match ld.slopetype {
            Slope::Horizontal => {
                let mut a = (tmbox[BOXTOP] > ld.v1.1) as i32;
                let mut b = (tmbox[BOXBOTTOM] > ld.v1.1) as i32;
                if ld.dx < 0 {
                    a ^= 1;
                    b ^= 1;
                }
                p1 = a;
                p2 = b;
            }
            Slope::Vertical => {
                let mut a = (tmbox[BOXRIGHT] < ld.v1.0) as i32;
                let mut b = (tmbox[BOXLEFT] < ld.v1.0) as i32;
                if ld.dy < 0 {
                    a ^= 1;
                    b ^= 1;
                }
                p1 = a;
                p2 = b;
            }
            Slope::Positive => {
                p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld) as i32;
                p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld) as i32;
            }
            Slope::Negative => {
                p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld) as i32;
                p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld) as i32;
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    /// Lines of a cell, each at most once per check. `f` returns false to stop.
    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let offset = self.blockmap[(4 + y * self.bmapwidth + x) as usize] as u16 as usize;
        let mut i = offset;
        while i < self.blockmap.len() && self.blockmap[i] != -1 {
            let li = self.blockmap[i] as u16 as usize;
            i += 1;
            if li >= self.lines.len() {
                continue;
            }
            if self.lines[li].validcount == self.validcount {
                continue;
            }
            self.lines[li].validcount = self.validcount;
            if !f(self, li) {
                return false;
            }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, MobjId) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let mut m = self.blocklinks[(y * self.bmapwidth + x) as usize];
        while m != NONE {
            if !f(self, m) {
                return false;
            }
            m = self.mo(m).bnext;
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let t = self.mo(thing);
        if t.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = self.mo(self.tmthing).clone();
        let t = t.clone();
        let blockdist = t.radius.wrapping_add(tm.radius);
        if iabs(t.x.wrapping_sub(self.tmx)) >= blockdist || iabs(t.y.wrapping_sub(self.tmy)) >= blockdist {
            return true;
        }
        if thing == self.tmthing {
            return true;
        }
        // variant: racers that overlap at the start of a move don't block each other
        if tm.racer.is_some() && t.racer.is_some() {
            if iabs(t.x.wrapping_sub(tm.x)) < blockdist && iabs(t.y.wrapping_sub(tm.y)) < blockdist {
                return true;
            }
        }
        let tmid = self.tmthing;
        if self.tmflags & MF_SKULLFLY != 0 {
            let dmg = ((self.p_random() % 8) + 1) * self.info.mobjinfo[tm.ty].damage;
            self.damage_mobj(thing, Some(tmid), Some(tmid), dmg, false);
            let tmid = self.tmthing;
            let m = self.mo_mut(tmid);
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let mty = m.ty;
            let st = self.info.mobjinfo[mty].spawnstate as usize;
            self.set_mobj_state(tmid, st);
            self.blocking_mobj = Some(thing);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > t.z.wrapping_add(t.height) {
                return true;
            }
            if tm.z.wrapping_add(tm.height) < t.z {
                return true;
            }
            if let Some(src) = tm.target {
                let sty = self.mo(src).ty;
                if sty == t.ty || (sty == MT_KNIGHT && t.ty == MT_BRUISER) || (sty == MT_BRUISER && t.ty == MT_KNIGHT) {
                    if thing == src {
                        return true;
                    }
                    if t.ty != MT_PLAYER {
                        self.blocking_mobj = Some(thing);
                        return false;
                    }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 {
                let solid = t.flags & MF_SOLID != 0;
                if solid {
                    self.blocking_mobj = Some(thing);
                }
                return !solid;
            }
            let dmg = ((self.p_random() % 8) + 1) * self.info.mobjinfo[tm.ty].damage;
            let src = tm.target;
            self.damage_mobj(thing, Some(tmid), src, dmg, true);
            self.blocking_mobj = Some(thing);
            return false;
        }
        if t.flags & MF_PICKUP != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP_ITEMS != 0 {
                self.touch_special_thing(thing, tmid);
            }
            if solid {
                self.blocking_mobj = Some(thing);
            }
            return !solid;
        }
        let solid = t.flags & MF_SOLID != 0;
        if solid {
            self.blocking_mobj = Some(thing);
        }
        !solid
    }

    fn pit_check_line(&mut self, li: usize) -> bool {
        let ld = &self.lines[li];
        if self.tmbbox[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || self.tmbbox[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || self.tmbbox[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || self.tmbbox[BOXBOTTOM] >= ld.bbox[BOXTOP]
        {
            return true;
        }
        let tmbbox = self.tmbbox;
        if self.box_on_line_side(&tmbbox, ld) != -1 {
            return true;
        }
        if ld.sidenum[1] == -1 {
            return false;
        }
        let tm = self.mo(self.tmthing);
        if tm.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player.is_none() && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = ld.special;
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
            if self.spechit.len() > n {
                self.spechit[n] = li;
            } else {
                self.spechit.push(li);
            }
            self.numspechit += 1;
            let cnt = self.numspechit;
            if cnt > 8 {
                let v = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(li as i32));
                match cnt {
                    9 => self.tmbbox[BOXTOP] = v,
                    10 => self.tmbbox[BOXBOTTOM] = v,
                    11 => self.tmbbox[BOXLEFT] = v,
                    12 => self.tmbbox[BOXRIGHT] = v,
                    13 => {
                        if self.flow.in_change_sector {
                            self.crushchange = true;
                        }
                    }
                    14 => {
                        if self.flow.in_change_sector {
                            self.nofit = false;
                        }
                    }
                    _ => {}
                }
            }
        }
        true
    }

    /// §3 position check.
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        self.tmflags = self.mo(thing).flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mo(thing).radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let sec = self.sector_at(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, m| g.pit_check_thing(m)) {
                    return false;
                }
            }
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, l| g.pit_check_line(l)) {
                    return false;
                }
            }
        }
        true
    }

    /// §4.
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = self.mo(thing).clone();
        if m.flags & MF_NOCLIP == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < m.height {
                return false;
            }
            self.floatok = true;
            if m.flags & MF_TELEPORT == 0 && self.tmceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mo(thing).x, self.mo(thing).y);
        {
            let (fz, cz) = (self.tmfloorz, self.tmceilingz);
            let m = self.mo_mut(thing);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mo(thing).flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let li = self.spechit[(n - 1) as usize];
                let (tx, ty) = (self.mo(thing).x, self.mo(thing).y);
                let side = point_on_line_side(tx, ty, &self.lines[li]);
                let oldside = point_on_line_side(oldx, oldy, &self.lines[li]);
                if side != oldside && self.lines[li].special != 0 {
                    self.cross_special_line(li, oldside, thing);
                }
            }
        }
        true
    }

    /// §5 teleport placement.
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        self.tmflags = self.mo(thing).flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mo(thing).radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let sec = self.sector_at(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, m| g.pit_stomp_thing(m)) {
                    return false;
                }
            }
        }
        self.place_at(thing, x, y);
        true
    }

    /// Move without any test (§5 step 3), with the found heights of the place.
    pub fn place_at(&mut self, thing: MobjId, x: Fixed, y: Fixed) {
        self.unset_thing_position(thing);
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        {
            let m = self.mo_mut(thing);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
    }

    fn pit_stomp_thing(&mut self, thing: MobjId) -> bool {
        let t = self.mo(thing);
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = self.mo(self.tmthing).clone();
        let t = t.clone();
        let blockdist = t.radius.wrapping_add(tm.radius);
        if iabs(t.x.wrapping_sub(self.tmx)) >= blockdist || iabs(t.y.wrapping_sub(self.tmy)) >= blockdist {
            return true;
        }
        if thing == self.tmthing {
            return true;
        }
        if tm.player.is_none() && self.gamemap != 30 {
            return false;
        }
        let tmid = self.tmthing;
        self.damage_mobj(thing, Some(tmid), Some(tmid), 10000, false);
        true
    }

    /// §6 sliding.
    pub fn slide_move(&mut self, mo: MobjId) {
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let m = self.mo(mo).clone();
            let (leadx, trailx) = if m.momx > 0 { (m.x + m.radius, m.x - m.radius) } else { (m.x - m.radius, m.x + m.radius) };
            let (leady, traily) = if m.momy > 0 { (m.y + m.radius, m.y - m.radius) } else { (m.y - m.radius, m.y + m.radius) };
            self.flow.bestslidefrac = FRACUNIT + 1;
            self.flow.slidemo = mo;
            self.path_traverse(leadx, leady, leadx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, &mut |g, ic| g.slide_traverse(ic));
            self.path_traverse(trailx, leady, trailx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, &mut |g, ic| g.slide_traverse(ic));
            self.path_traverse(leadx, traily, leadx.wrapping_add(m.momx), traily.wrapping_add(m.momy), PT_ADDLINES, &mut |g, ic| g.slide_traverse(ic));
            if self.flow.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            let mut best = self.flow.bestslidefrac - 0x800;
            if best > 0 {
                let m = self.mo(mo);
                let newx = fixed_mul(m.momx, best);
                let newy = fixed_mul(m.momy, best);
                let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                if !self.try_move(mo, tx, ty) {
                    self.stairstep(mo);
                    return;
                }
            }
            best = FRACUNIT - (best + 0x800);
            if best > FRACUNIT {
                best = FRACUNIT;
            }
            if best <= 0 {
                return;
            }
            let m = self.mo(mo).clone();
            self.flow.tmxmove = fixed_mul(m.momx, best);
            self.flow.tmymove = fixed_mul(m.momy, best);
            if let Some(bl) = self.flow.bestslideline {
                self.hit_slide_line(bl);
            }
            let (tx, ty) = (self.flow.tmxmove, self.flow.tmymove);
            {
                let m = self.mo_mut(mo);
                m.momx = tx;
                m.momy = ty;
            }
            let m = self.mo(mo);
            let (nx, ny) = (m.x.wrapping_add(tx), m.y.wrapping_add(ty));
            if self.try_move(mo, nx, ny) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let m = self.mo(mo);
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let m = self.mo(mo);
            let (x, y) = (m.x, m.y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    fn slide_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.line;
        let sm = self.mo(self.flow.slidemo).clone();
        let blocking = if self.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(sm.x, sm.y, &self.lines[li]) != 0 {
                return true;
            }
            true
        } else {
            self.line_opening(li);
            self.openrange < sm.height || self.opentop.wrapping_sub(sm.z) < sm.height || self.openbottom.wrapping_sub(sm.z) > 24 * FRACUNIT
        };
        if !blocking {
            return true;
        }
        if ic.frac < self.flow.bestslidefrac {
            self.flow.bestslidefrac = ic.frac;
            self.flow.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, li: usize) {
        let ld = self.lines[li].clone();
        if ld.slopetype == Slope::Horizontal {
            self.flow.tmymove = 0;
            return;
        }
        if ld.slopetype == Slope::Vertical {
            self.flow.tmxmove = 0;
            return;
        }
        let sm = self.mo(self.flow.slidemo);
        let side = point_on_line_side(sm.x, sm.y, &ld);
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.flow.tmxmove, self.flow.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = (lineangle >> ANGLETOFINESHIFT) as usize;
        let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let movelen = approx_distance(self.flow.tmxmove, self.flow.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.flow.tmxmove = fixed_mul(newlen, finecosine(la));
        self.flow.tmymove = fixed_mul(newlen, finesine(la));
    }

    /// §7 traces (lines only; this game never traces for objects).
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: &mut dyn FnMut(&mut Game, &Intercept) -> bool) -> bool {
        let earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        let mut intercepts: Vec<Intercept> = Vec::new();
        const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
        if (x1.wrapping_sub(self.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        let trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.bmaporgx);
        y1 = y1.wrapping_sub(self.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.bmaporgx);
        y2 = y2.wrapping_sub(self.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial_x, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial_x = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), iabs(x2.wrapping_sub(x1)));
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial_x = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), iabs(x2.wrapping_sub(x1)));
        } else {
            mapxstep = 0;
            partial_x = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial_x, ystep));
        let (mapystep, partial_y, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial_y = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), iabs(y2.wrapping_sub(y1)));
        } else if yt2 < yt1 {
            mapystep = -1;
            partial_y = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), iabs(y2.wrapping_sub(y1)));
        } else {
            mapystep = 0;
            partial_y = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial_y, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                let ok = self.block_lines_iterator(mapx, mapy, &mut |g, li| {
                    let ld = &g.lines[li];
                    let (s1, s2);
                    if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
                        s1 = point_on_divline_side(ld.v1.0, ld.v1.1, &trace);
                        s2 = point_on_divline_side(ld.v2.0, ld.v2.1, &trace);
                    } else {
                        s1 = point_on_line_side(trace.x, trace.y, ld);
                        s2 = point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), ld);
                    }
                    if s1 == s2 {
                        return true;
                    }
                    let dl = line_divline(ld);
                    let frac = intercept_vector(&trace, &dl);
                    if frac < 0 {
                        return true;
                    }
                    if earlyout && frac < FRACUNIT && ld.backsector.is_none() {
                        return false;
                    }
                    intercepts.push(Intercept { frac, line: li });
                    true
                });
                if !ok {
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
        // traverse in order of fraction
        let mut used = vec![false; intercepts.len()];
        loop {
            let mut dist = i32::MAX;
            let mut best = None;
            for (i, ic) in intercepts.iter().enumerate() {
                if !used[i] && ic.frac < dist {
                    dist = ic.frac;
                    best = Some(i);
                }
            }
            let Some(b) = best else { break };
            if dist > FRACUNIT {
                return true;
            }
            used[b] = true;
            let ic = intercepts[b];
            if !trav(self, &ic) {
                return false;
            }
        }
        true
    }

    /// §10 using.
    pub fn use_lines(&mut self, mo: MobjId) {
        let m = self.mo(mo);
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut |g, ic| {
            let li = ic.line;
            if g.lines[li].special == 0 {
                g.line_opening(li);
                if g.openrange <= 0 {
                    g.start_sound_mobj(mo, sound::sfx("noway"));
                    return false;
                }
                return true;
            }
            let m = g.mo(mo);
            let side = point_on_line_side(m.x, m.y, &g.lines[li]);
            g.use_special_line(mo, li, side);
            false
        });
    }

    /// §11 blasts.
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage << FRACBITS;
        let s = self.mo(spot);
        let yh = s.y.wrapping_add(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = s.y.wrapping_sub(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = s.x.wrapping_add(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = s.x.wrapping_sub(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, thing| {
                    let t = g.mo(thing);
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    if t.ty == MT_CYBORG || t.ty == MT_SPIDER {
                        return true;
                    }
                    let sp = g.mo(spot);
                    let dx = iabs(t.x.wrapping_sub(sp.x));
                    let dy = iabs(t.y.wrapping_sub(sp.y));
                    let mut d = if dx > dy { dx } else { dy };
                    d = d.wrapping_sub(t.radius) >> FRACBITS;
                    if d < 0 {
                        d = 0;
                    }
                    if d >= damage {
                        return true;
                    }
                    if g.check_sight(thing, spot) {
                        g.damage_mobj(thing, Some(spot), source, damage - d, false);
                    }
                    true
                });
            }
        }
    }

    /// §12 floors and ceilings that move.
    pub fn change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.sectors[sec].blockbox;
        self.flow.in_change_sector = true;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, thing| g.pit_change_sector(thing));
            }
        }
        self.flow.in_change_sector = false;
        self.nofit
    }

    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let onfloor = self.mo(thing).z == self.mo(thing).floorz;
        let (x, y) = (self.mo(thing).x, self.mo(thing).y);
        self.check_position(thing, x, y);
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        let m = self.mo_mut(thing);
        m.floorz = fz;
        m.ceilingz = cz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    fn pit_change_sector(&mut self, thing: MobjId) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        if self.mo(thing).health <= 0 {
            self.set_mobj_state(thing, S_GIBS);
            let m = self.mo_mut(thing);
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mo(thing).flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if self.mo(thing).flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        if self.crushchange && (self.leveltime & 3) == 0 {
            self.damage_mobj(thing, None, None, 10, false);
            let m = self.mo(thing);
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let b = self.spawn_mobj(x, y, z, MT_BLOOD);
            let r = self.rng.p_subrandom() << 12;
            self.mo_mut(b).momx = r;
            let r = self.rng.p_subrandom() << 12;
            self.mo_mut(b).momy = r;
        }
        true
    }

    /// §13 sight.
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let a = self.mo(t1).clone();
        let b = self.mo(t2).clone();
        let s1 = self.subsectors[a.subsector].sector;
        let s2 = self.subsectors[b.subsector].sector;
        let pnum = s1 * self.sectors.len() + s2;
        let byte = pnum >> 3;
        if byte < self.reject.len() && self.reject[byte] & (1 << (pnum & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        self.sight_zstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.sight_topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sight_zstart);
        self.sight_bottomslope = b.z.wrapping_sub(self.sight_zstart);
        self.sight_trace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.sight_t2x = b.x;
        self.sight_t2y = b.y;
        if self.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        self.cross_bsp_node(self.nodes.len() - 1)
    }

    fn cross_bsp_node(&mut self, bspnum: usize) -> bool {
        if bspnum & 0x8000 != 0 {
            return self.cross_subsector(bspnum & 0x7fff);
        }
        let n = &self.nodes[bspnum];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let children = n.children;
        let mut side = divline_side_sight(self.sight_trace.x, self.sight_trace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(children[side as usize] as usize) {
            return false;
        }
        if side == divline_side_sight(self.sight_t2x, self.sight_t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(children[(side ^ 1) as usize] as usize)
    }

    fn cross_subsector(&mut self, num: usize) -> bool {
        if num >= self.subsectors.len() {
            return true;
        }
        let ss = self.subsectors[num].clone();
        for si in ss.firstline..ss.firstline + ss.numlines {
            let seg = &self.segs[si];
            let li = seg.linedef;
            if self.lines[li].validcount == self.validcount {
                continue;
            }
            self.lines[li].validcount = self.validcount;
            let line = &self.lines[li];
            let s1 = divline_side_sight(line.v1.0, line.v1.1, &self.sight_trace);
            let s2 = divline_side_sight(line.v2.0, line.v2.1, &self.sight_trace);
            if s1 == s2 {
                continue;
            }
            let divl = line_divline(line);
            let s1 = divline_side_sight(self.sight_trace.x, self.sight_trace.y, &divl);
            let s2 = divline_side_sight(self.sight_t2x, self.sight_t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.backsector.is_none() {
                return false;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let front = &self.sectors[seg.frontsector];
            let back = &self.sectors[seg.backsector.unwrap_or(seg.frontsector)];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.sight_trace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sight_zstart), frac);
                if slope > self.sight_bottomslope {
                    self.sight_bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sight_zstart), frac);
                if slope < self.sight_topslope {
                    self.sight_topslope = slope;
                }
            }
            if self.sight_topslope <= self.sight_bottomslope {
                return false;
            }
        }
        true
    }
}

