// Movement, collision, traces, shots, using, blasts, crushing (chapter 05).
use crate::defs::*;
use crate::fixed::*;
use crate::game::{Game, Intercept};
use crate::tables::{mf, mt, sfx};

pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = 7;

#[derive(Clone, Copy)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trav {
    Slide,
    Aim,
    Shoot,
    Use,
}

/// Side of a point for a map line (chapter 05 §1.1): false front, true back.
#[inline]
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line, v1: Vertex) -> bool {
    if l.dx == 0 {
        if x <= v1.x {
            return l.dy > 0;
        }
        return l.dy < 0;
    }
    if l.dy == 0 {
        if y <= v1.y {
            return l.dx < 0;
        }
        return l.dx > 0;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    right >= left
}

#[inline(always)]
fn point_on_line_side_hot(x: Fixed, y: Fixed, h: &LineHot) -> bool {
    if h.dx == 0 {
        if x <= h.v1x {
            return h.dy > 0;
        }
        return h.dy < 0;
    }
    if h.dy == 0 {
        if y <= h.v1y {
            return h.dx < 0;
        }
        return h.dx > 0;
    }
    let dx = x.wrapping_sub(h.v1x);
    let dy = y.wrapping_sub(h.v1y);
    let left = fixed_mul(h.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, h.dx >> FRACBITS);
    right >= left
}

/// Which side of a line a box is on (chapter 05), -1 if it crosses.
#[inline(always)]
fn box_on_line_side_hot(tmbox: &[Fixed; 4], h: &LineHot) -> i32 {
    const HORIZONTAL: u8 = SlopeType::Horizontal as u8;
    const VERTICAL: u8 = SlopeType::Vertical as u8;
    const POSITIVE: u8 = SlopeType::Positive as u8;
    let (p1, p2) = match h.slope {
        HORIZONTAL => {
            let p1 = tmbox[BOXTOP] > h.v1y;
            let p2 = tmbox[BOXBOTTOM] > h.v1y;
            if h.dx < 0 { (!p1, !p2) } else { (p1, p2) }
        }
        VERTICAL => {
            let p1 = tmbox[BOXRIGHT] < h.v1x;
            let p2 = tmbox[BOXLEFT] < h.v1x;
            if h.dy < 0 { (!p1, !p2) } else { (p1, p2) }
        }
        POSITIVE => (
            point_on_line_side_hot(tmbox[BOXLEFT], tmbox[BOXTOP], h),
            point_on_line_side_hot(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], h),
        ),
        _ => (
            point_on_line_side_hot(tmbox[BOXRIGHT], tmbox[BOXTOP], h),
            point_on_line_side_hot(tmbox[BOXLEFT], tmbox[BOXBOTTOM], h),
        ),
    };
    if p1 == p2 { p1 as i32 } else { -1 }
}

/// Side of a trace (chapter 05 §1.2).
#[inline]
pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &DivLine) -> bool {
    if line.dx == 0 {
        if x <= line.x {
            return line.dy > 0;
        }
        return line.dy < 0;
    }
    if line.dy == 0 {
        if y <= line.y {
            return line.dx < 0;
        }
        return line.dx > 0;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    if (line.dy ^ line.dx ^ dx ^ dy) < 0 {
        return (line.dy ^ dx) < 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    right >= left
}

/// Side of a split (chapter 05 §1.3). 0 front, 1 back.
#[inline]
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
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
        return ((node.dy ^ dx) < 0) as usize;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Crossing fraction (chapter 05 §1.4): trace v2, other line v1.
#[inline]
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = self.nodes.len() - 1;
        while nodenum & 0x8000 == 0 {
            let node = &self.nodes[nodenum];
            let side = point_on_node_side(x, y, node);
            nodenum = node.children[side] as usize;
        }
        nodenum & 0x7fff
    }

    #[inline]
    pub fn line_side(&self, x: Fixed, y: Fixed, l: usize) -> bool {
        let line = &self.lines[l];
        point_on_line_side(x, y, line, self.vertexes[line.v1])
    }

    fn box_on_line_side(&self, tmbox: &[Fixed; 4], l: usize) -> i32 {
        let ld = &self.lines[l];
        let v1 = self.vertexes[ld.v1];
        let (p1, p2) = match ld.slopetype {
            SlopeType::Horizontal => {
                let mut p1 = tmbox[BOXTOP] > v1.y;
                let mut p2 = tmbox[BOXBOTTOM] > v1.y;
                if ld.dx < 0 {
                    p1 = !p1;
                    p2 = !p2;
                }
                (p1, p2)
            }
            SlopeType::Vertical => {
                let mut p1 = tmbox[BOXRIGHT] < v1.x;
                let mut p2 = tmbox[BOXLEFT] < v1.x;
                if ld.dy < 0 {
                    p1 = !p1;
                    p2 = !p2;
                }
                (p1, p2)
            }
            SlopeType::Positive => (
                point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld, v1),
                point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld, v1),
            ),
            SlopeType::Negative => (
                point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld, v1),
                point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld, v1),
            ),
        };
        if p1 == p2 { p1 as i32 } else { -1 }
    }

    /// Opening of a line (chapter 05 §1.5).
    pub fn line_opening(&mut self, l: usize) {
        let ld = &self.lines[l];
        if ld.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.sectors[ld.frontsector];
        let back = &self.sectors[ld.backsector.unwrap()];
        self.opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    // ---------------- lists ----------------

    #[inline]
    fn cell_index(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight {
            return None;
        }
        let i = (by as i64 * self.bmapwidth as i64 + bx as i64) as usize;
        if i < self.blocklinks.len() { Some(i) } else { None }
    }

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let (flags, snext, sprev, bnext, bprev, insector, blockcell, x, y) = {
            let m = &self.mobjs[id as usize];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.insector, m.blockcell, m.x, m.y)
        };
        if flags & mf::NOT_IN_SECTOR_LIST == 0 && insector != usize::MAX {
            if snext != NONE {
                self.mobjs[snext as usize].sprev = sprev;
            }
            if sprev != NONE {
                self.mobjs[sprev as usize].snext = snext;
            } else {
                self.sectors[insector].thinglist = snext;
            }
            self.mobjs[id as usize].insector = usize::MAX;
        }
        if flags & mf::NOT_IN_BLOCKMAP == 0 && blockcell != -2 {
            if bnext != NONE {
                self.mobjs[bnext as usize].bprev = bprev;
            }
            if bprev != NONE {
                self.mobjs[bprev as usize].bnext = bnext;
            } else {
                let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
                if let Some(i) = self.cell_index(bx, by) {
                    self.blocklinks[i] = bnext;
                }
            }
            self.mobjs[id as usize].blockcell = -2;
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.flags)
        };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[id as usize].subsector = ss;
        if flags & mf::NOT_IN_SECTOR_LIST == 0 {
            let sec = self.subsectors[ss].sector;
            let head = self.sectors[sec].thinglist;
            {
                let m = &mut self.mobjs[id as usize];
                m.sprev = NONE;
                m.snext = head;
                m.insector = sec;
            }
            if head != NONE {
                self.mobjs[head as usize].sprev = id;
            }
            self.sectors[sec].thinglist = id;
        }
        if flags & mf::NOT_IN_BLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
            if let Some(i) = self.cell_index(bx, by) {
                let head = self.blocklinks[i];
                {
                    let m = &mut self.mobjs[id as usize];
                    m.bprev = NONE;
                    m.bnext = head;
                    m.blockcell = i as i32;
                }
                if head != NONE {
                    self.mobjs[head as usize].bprev = id;
                }
                self.blocklinks[i] = id;
            } else {
                let m = &mut self.mobjs[id as usize];
                m.bnext = NONE;
                m.bprev = NONE;
                m.blockcell = -1;
            }
        }
    }

    /// Line numbers of a cell, as stored (u16 offsets).
    #[inline]
    fn cell_lines_start(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight {
            return None;
        }
        let idx = 4 + (by as i64 * self.bmapwidth as i64 + bx as i64) as usize;
        if idx >= self.blockmap.len() {
            return None;
        }
        Some(self.blockmap[idx] as u16 as usize)
    }

    // ---------------- position check (chapter 05 §3) ----------------

    fn add_spechit(&mut self, l: usize) {
        let n = self.numspechit.max(0) as usize;
        if self.spechit.len() <= n {
            self.spechit.resize(n + 1, 0);
        }
        self.spechit[n] = l;
        if n >= 8 {
            let v = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(l as i32));
            match n {
                8 => self.tmbbox[BOXTOP] = v,
                9 => self.tmbbox[BOXBOTTOM] = v,
                10 => self.tmbbox[BOXLEFT] = v,
                11 => self.tmbbox[BOXRIGHT] = v,
                12 => {
                    if self.in_change_sector {
                        self.crushchange = true;
                    }
                }
                13 => {
                    if self.in_change_sector {
                        self.nofit = false;
                    }
                }
                _ => {}
            }
        }
        self.numspechit = n as i32 + 1;
    }

    fn pit_check_line(&mut self, l: usize) -> bool {
        let h = &self.line_hot[l];
        let tb = &self.tmbbox;
        if tb[BOXRIGHT] <= h.bbox[BOXLEFT] || tb[BOXLEFT] >= h.bbox[BOXRIGHT] || tb[BOXTOP] <= h.bbox[BOXBOTTOM] || tb[BOXBOTTOM] >= h.bbox[BOXTOP] {
            return true;
        }
        if box_on_line_side_hot(tb, h) != -1 {
            return true;
        }
        let ld = &self.lines[l];
        if ld.backsector.is_none() {
            return false;
        }
        let tm = &self.mobjs[self.tmthing as usize];
        if tm.flags & mf::MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player < 0 && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = ld.special;
        self.line_opening(l);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = l as i32;
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoffz {
            self.tmdropoffz = self.lowfloor;
        }
        if special != 0 {
            self.add_spechit(l);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let tmthing = self.tmthing;
        let (tflags, tx, ty, tradius, ttype, tz, theight) = {
            let t = &self.mobjs[thing as usize];
            (t.flags, t.x, t.y, t.radius, t.type_, t.z, t.height)
        };
        if tflags & (mf::SOLID | mf::PICKUP | mf::SHOOTABLE) == 0 {
            return true;
        }
        let tm = &self.mobjs[tmthing as usize];
        let blockdist = tradius.wrapping_add(tm.radius);
        if tx.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || ty.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tmthing {
            return true;
        }
        if tm.flags & mf::CHARGING != 0 {
            let dmg = self.mobjinfo[tm.type_].damage;
            let damage = ((self.p_random() % 8) + 1).wrapping_mul(dmg);
            self.damage_mobj(thing, tmthing, tmthing, damage);
            let cur = self.tmthing;
            {
                let m = &mut self.mobjs[cur as usize];
                m.flags &= !mf::CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
            }
            let ss = self.mobjinfo[self.mobjs[cur as usize].type_].spawnstate;
            self.set_mobj_state(cur, ss);
            return false;
        }
        if tm.flags & mf::MISSILE != 0 {
            if tm.z > tz.wrapping_add(theight) {
                return true;
            }
            if tm.z.wrapping_add(tm.height) < tz {
                return true;
            }
            let target = tm.target;
            if target != NONE {
                let ttt = self.mobjs[target as usize].type_;
                if ttt == ttype
                    || (ttt == mt::HELL_KNIGHT && ttype == mt::BARON)
                    || (ttt == mt::BARON && ttype == mt::HELL_KNIGHT)
                {
                    if thing == target {
                        return true;
                    }
                    if !self.infighting && ttype != mt::PLAYER {
                        return false;
                    }
                }
            }
            if tflags & mf::SHOOTABLE == 0 {
                return tflags & mf::SOLID == 0;
            }
            let dmg = self.mobjinfo[tm.type_].damage;
            let damage = ((self.p_random() % 8) + 1).wrapping_mul(dmg);
            self.damage_mobj(thing, tmthing, target, damage);
            return false;
        }
        if tflags & mf::PICKUP != 0 {
            let solid = tflags & mf::SOLID != 0;
            if self.tmflags & mf::PICKS_UP_ITEMS != 0 {
                self.touch_special_thing(thing, tmthing);
            }
            return !solid;
        }
        tflags & mf::SOLID == 0
    }

    fn block_things_iter_check(&mut self, bx: i32, by: i32) -> bool {
        let Some(i) = self.cell_index(bx, by) else { return true };
        let mut m = self.blocklinks[i];
        while m != NONE {
            if !self.pit_check_thing(m) {
                return false;
            }
            m = self.mobjs[m as usize].bnext;
        }
        true
    }

    fn block_lines_iter_check(&mut self, bx: i32, by: i32) -> bool {
        let Some(mut o) = self.cell_lines_start(bx, by) else { return true };
        loop {
            if o >= self.blockmap.len() {
                return true;
            }
            let v = self.blockmap[o];
            if v == -1 {
                return true;
            }
            let l = v as u16 as usize;
            o += 1;
            if l >= self.lines.len() {
                continue;
            }
            if self.line_valid[l] == self.validcount {
                continue;
            }
            self.line_valid[l] = self.validcount;
            if !self.pit_check_line(l) {
                return false;
            }
        }
    }

    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let _prof = crate::prof::Scope::new(6);
        let (flags, radius) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.radius)
        };
        self.tmthing = thing;
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.sectors[self.subsectors[ss].sector];
        self.ceilingline = -1;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if flags & mf::NO_CLIPPING != 0 {
            return true;
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iter_check(bx, by) {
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
                if !self.block_lines_iter_check(bx, by) {
                    return false;
                }
            }
        }
        true
    }

    /// Chapter 05 §4.
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let _prof = crate::prof::Scope::new(5);
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let (flags, height, z) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.height, m.z)
        };
        if flags & mf::NO_CLIPPING == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < height {
                return false;
            }
            self.floatok = true;
            if flags & mf::TELEPORTING == 0 && self.tmceilingz.wrapping_sub(z) < height {
                return false;
            }
            if flags & mf::TELEPORTING == 0 && self.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT {
                return false;
            }
            if flags & (mf::CROSSES_LEDGES | mf::FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = {
            let m = &mut self.mobjs[thing as usize];
            let o = (m.x, m.y);
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
            o
        };
        self.set_thing_position(thing);
        if flags & (mf::TELEPORTING | mf::NO_CLIPPING) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 || n < 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                let (tx, ty) = {
                    let m = &self.mobjs[thing as usize];
                    (m.x, m.y)
                };
                let side = self.line_side(tx, ty, ld);
                let oldside = self.line_side(oldx, oldy, ld);
                if side != oldside && self.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside as i32, thing);
                }
            }
        }
        true
    }

    /// Teleport placement (chapter 05 §5).
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.radius)
        };
        self.tmthing = thing;
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.sectors[self.subsectors[ss].sector];
        self.ceilingline = -1;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let Some(i) = self.cell_index(bx, by) else { continue };
                let mut m = self.blocklinks[i];
                while m != NONE {
                    if !self.pit_stomp_thing(m) {
                        return false;
                    }
                    m = self.mobjs[m as usize].bnext;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.mobjs[thing as usize];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    fn pit_stomp_thing(&mut self, thing: MobjId) -> bool {
        let t = &self.mobjs[thing as usize];
        if t.flags & mf::SHOOTABLE == 0 {
            return true;
        }
        let tm = &self.mobjs[self.tmthing as usize];
        let blockdist = t.radius.wrapping_add(tm.radius);
        if t.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == self.tmthing {
            return true;
        }
        if tm.player < 0 && self.gamemap != 30 {
            return false;
        }
        let tmthing = self.tmthing;
        self.damage_mobj(thing, tmthing, tmthing, 10000);
        true
    }

    // ---------------- sliding (chapter 05 §6) ----------------

    pub fn slide_move(&mut self, mo: MobjId) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let (x, y, radius, momx, momy) = {
                let m = &self.mobjs[mo as usize];
                (m.x, m.y, m.radius, m.momx, m.momy)
            };
            let (leadx, trailx) = if momx > 0 {
                (x.wrapping_add(radius), x.wrapping_sub(radius))
            } else {
                (x.wrapping_sub(radius), x.wrapping_add(radius))
            };
            let (leady, traily) = if momy > 0 {
                (y.wrapping_add(radius), y.wrapping_sub(radius))
            } else {
                (y.wrapping_sub(radius), y.wrapping_add(radius))
            };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), false, Trav::Slide);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), false, Trav::Slide);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), false, Trav::Slide);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let (mx, my, momx, momy) = {
                    let m = &self.mobjs[mo as usize];
                    (m.x, m.y, m.momx, m.momy)
                };
                let newx = fixed_mul(momx, self.bestslidefrac);
                let newy = fixed_mul(momy, self.bestslidefrac);
                if !self.try_move(mo, mx.wrapping_add(newx), my.wrapping_add(newy)) {
                    self.stairstep(mo);
                    return;
                }
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT {
                self.bestslidefrac = FRACUNIT;
            }
            if self.bestslidefrac <= 0 {
                return;
            }
            let (momx, momy) = {
                let m = &self.mobjs[mo as usize];
                (m.momx, m.momy)
            };
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            let bl = self.bestslideline as usize;
            self.hit_slide_line(bl);
            let (mx, my) = {
                let m = &mut self.mobjs[mo as usize];
                m.momx = self.tmxmove;
                m.momy = self.tmymove;
                (m.x, m.y)
            };
            if self.try_move(mo, mx.wrapping_add(self.tmxmove), my.wrapping_add(self.tmymove)) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let (x, y, momx, momy) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.momx, m.momy)
        };
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = {
                let m = &self.mobjs[mo as usize];
                (m.x, m.y)
            };
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    fn hit_slide_line(&mut self, l: usize) {
        let ld = &self.lines[l];
        if ld.slopetype == SlopeType::Horizontal {
            self.tmymove = 0;
            return;
        }
        if ld.slopetype == SlopeType::Vertical {
            self.tmxmove = 0;
            return;
        }
        let (sx, sy) = {
            let m = &self.mobjs[self.slidemo as usize];
            (m.x, m.y)
        };
        let side = self.line_side(sx, sy, l);
        let ld = &self.lines[l];
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
        if side {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = fine(lineangle);
        let da = fine(deltaangle);
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    fn ptr_slide_traverse(&mut self, inter: Intercept) -> bool {
        let li = inter.idx as usize;
        let (sx, sy, sz, sh) = {
            let m = &self.mobjs[self.slidemo as usize];
            (m.x, m.y, m.z, m.height)
        };
        let blocking = if self.lines[li].flags & ML_TWOSIDED == 0 {
            if self.line_side(sx, sy, li) {
                return true;
            }
            true
        } else {
            self.line_opening(li);
            self.openrange < sh || self.opentop.wrapping_sub(sz) < sh || self.openbottom.wrapping_sub(sz) > 24 * FRACUNIT
        };
        if !blocking {
            return true;
        }
        if inter.frac < self.bestslidefrac {
            self.secondslidefrac = self.bestslidefrac;
            self.secondslideline = self.bestslideline;
            self.bestslidefrac = inter.frac;
            self.bestslideline = li as i32;
        }
        false
    }

    // ---------------- traces (chapter 05 §7) ----------------

    fn add_intercept(&mut self, frac: Fixed, isaline: bool, idx: u32) {
        self.intercepts.push(Intercept { frac, isaline, idx });
        let n = self.intercepts.len(); // 1-based count of this crossing
        if n >= 131 {
            let kind = isaline as i32;
            match n {
                131 => self.openbottom = kind,
                143 => self.bulletslope = kind,
                145 => {
                    let low = frac as i16;
                    let high = (frac >> 16) as i16;
                    self.playerstarts[0].angle = low;
                    self.playerstarts[0].type_ = high;
                    self.playerstarts[0].options = kind as i16;
                    self.playerstarts[1].x = 0;
                }
                146 => {
                    let low = frac as i16;
                    let high = (frac >> 16) as i16;
                    self.playerstarts[1].type_ = low;
                    self.playerstarts[1].options = high;
                    self.playerstarts[2].x = kind as i16;
                    self.playerstarts[2].y = 0;
                }
                147 => {
                    let low = frac as i16;
                    let high = (frac >> 16) as i16;
                    self.playerstarts[2].options = low;
                    self.playerstarts[3].x = high;
                    self.playerstarts[3].y = kind as i16;
                    self.playerstarts[3].angle = 0;
                }
                148 => self.bmapwidth = kind,
                149 => {
                    self.bmaporgx = frac;
                    self.bmaporgy = kind;
                }
                150 => self.bmapheight = frac,
                _ => {}
            }
        }
    }

    fn trace_divline(&self) -> DivLine {
        DivLine { x: self.trace_x, y: self.trace_y, dx: self.trace_dx, dy: self.trace_dy }
    }

    fn pit_add_line_intercepts(&mut self, l: usize) {
        let trace = self.trace_divline();
        let ld = &self.lines[l];
        let v1 = self.vertexes[ld.v1];
        let v2 = self.vertexes[ld.v2];
        let (s1, s2) = if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
            (point_on_divline_side(v1.x, v1.y, &trace), point_on_divline_side(v2.x, v2.y, &trace))
        } else {
            (
                point_on_line_side(trace.x, trace.y, ld, v1),
                point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), ld, v1),
            )
        };
        if s1 == s2 {
            return;
        }
        let dl = DivLine { x: v1.x, y: v1.y, dx: ld.dx, dy: ld.dy };
        let frac = intercept_vector(&trace, &dl);
        if frac < 0 {
            return;
        }
        self.add_intercept(frac, true, l as u32);
    }

    fn pit_add_thing_intercepts(&mut self, thing: MobjId) {
        let trace = self.trace_divline();
        let t = &self.mobjs[thing as usize];
        let tracepositive = (trace.dx ^ trace.dy) > 0;
        let (x1, y1, x2, y2) = if tracepositive {
            (t.x.wrapping_sub(t.radius), t.y.wrapping_add(t.radius), t.x.wrapping_add(t.radius), t.y.wrapping_sub(t.radius))
        } else {
            (t.x.wrapping_sub(t.radius), t.y.wrapping_sub(t.radius), t.x.wrapping_add(t.radius), t.y.wrapping_add(t.radius))
        };
        let s1 = point_on_divline_side(x1, y1, &trace);
        let s2 = point_on_divline_side(x2, y2, &trace);
        if s1 == s2 {
            return;
        }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&trace, &dl);
        if frac < 0 {
            return;
        }
        self.add_intercept(frac, false, thing);
    }

    pub fn path_traverse(&mut self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, addthings: bool, trav: Trav) -> bool {
        let _prof = crate::prof::Scope::new(7);
        self.validcount += 1;
        self.intercepts.clear();
        let mut x1 = x1;
        let mut y1 = y1;
        if (x1.wrapping_sub(self.bmaporgx)) & (MAPBLOCKSIZE - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.bmaporgy)) & (MAPBLOCKSIZE - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace_x = x1;
        self.trace_y = y1;
        self.trace_dx = x2.wrapping_sub(x1);
        self.trace_dy = y2.wrapping_sub(y1);
        let x1 = x1.wrapping_sub(self.bmaporgx);
        let y1 = y1.wrapping_sub(self.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        let x2 = x2.wrapping_sub(self.bmaporgx);
        let y2 = y2.wrapping_sub(self.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, partial, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            // lines
            if let Some(mut o) = self.cell_lines_start(mapx, mapy) {
                loop {
                    if o >= self.blockmap.len() {
                        break;
                    }
                    let v = self.blockmap[o];
                    if v == -1 {
                        break;
                    }
                    o += 1;
                    let l = v as u16 as usize;
                    if l >= self.lines.len() {
                        continue;
                    }
                    if self.line_valid[l] == self.validcount {
                        continue;
                    }
                    self.line_valid[l] = self.validcount;
                    self.pit_add_line_intercepts(l);
                }
            }
            if addthings {
                if let Some(i) = self.cell_index(mapx, mapy) {
                    let mut m = self.blocklinks[i];
                    while m != NONE {
                        self.pit_add_thing_intercepts(m);
                        m = self.mobjs[m as usize].bnext;
                    }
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
        self.traverse_intercepts(trav)
    }

    fn traverse_intercepts(&mut self, trav: Trav) -> bool {
        let n = self.intercepts.len();
        if n == 0 {
            return true;
        }
        let mut order: Vec<(Fixed, usize)> = self.intercepts.iter().enumerate().map(|(i, x)| (x.frac, i)).collect();
        order.sort_unstable();
        for &(frac, i) in &order {
            if frac > FRACUNIT {
                return true;
            }
            let inter = self.intercepts[i];
            let cont = match trav {
                Trav::Slide => self.ptr_slide_traverse(inter),
                Trav::Aim => self.ptr_aim_traverse(inter),
                Trav::Shoot => self.ptr_shoot_traverse(inter),
                Trav::Use => self.ptr_use_traverse(inter),
            };
            if !cont {
                return false;
            }
        }
        true
    }

    // ---------------- aiming and shooting (chapter 05 §8, §9) ----------------

    fn shooter_pos(&self, t1: MobjId) -> (Fixed, Fixed, Fixed, Fixed) {
        if t1 == NONE {
            (0, 0, 0, 0)
        } else {
            let m = &self.mobjs[t1 as usize];
            (m.x, m.y, m.z, m.height)
        }
    }

    pub fn aim_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed) -> Fixed {
        let a = fine(angle);
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = NONE;
        self.path_traverse(x, y, x2, y2, true, Trav::Aim);
        if self.linetarget != NONE {
            return self.aimslope;
        }
        0
    }

    fn ptr_aim_traverse(&mut self, inter: Intercept) -> bool {
        if inter.isaline {
            let li = inter.idx as usize;
            if self.lines[li].flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.line_opening(li);
            if self.openbottom >= self.opentop {
                return false;
            }
            let dist = fixed_mul(self.attackrange, inter.frac);
            let ld = &self.lines[li];
            let (ffl, fce) = (self.sectors[ld.frontsector].floorheight, self.sectors[ld.frontsector].ceilingheight);
            let (floordiff, ceildiff) = match ld.backsector {
                Some(b) => (ffl != self.sectors[b].floorheight, fce != self.sectors[b].ceilingheight),
                None => (true, true),
            };
            if floordiff {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if ceildiff {
                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
            return true;
        }
        let th = inter.idx;
        if th == self.shootthing {
            return true;
        }
        let t = &self.mobjs[th as usize];
        if t.flags & mf::SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.attackrange, inter.frac);
        let mut thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.bottomslope {
            return true;
        }
        let mut thingbottomslope = fixed_div(t.z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.topslope {
            return true;
        }
        if thingtopslope > self.topslope {
            thingtopslope = self.topslope;
        }
        if thingbottomslope < self.bottomslope {
            thingbottomslope = self.bottomslope;
        }
        self.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
        self.linetarget = th;
        false
    }

    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = fine(angle);
        self.shootthing = t1;
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, true, Trav::Shoot);
    }

    fn hit_point(&self, frac: Fixed) -> (Fixed, Fixed, Fixed) {
        let x = self.trace_x.wrapping_add(fixed_mul(self.trace_dx, frac));
        let y = self.trace_y.wrapping_add(fixed_mul(self.trace_dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        (x, y, z)
    }

    fn ptr_shoot_traverse(&mut self, inter: Intercept) -> bool {
        if inter.isaline {
            let li = inter.idx as usize;
            if self.lines[li].special != 0 {
                let st = self.shootthing;
                self.shoot_special_line(st, li);
            }
            let mut hit = false;
            if self.lines[li].flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                self.line_opening(li);
                let dist = fixed_mul(self.attackrange, inter.frac);
                let ld = &self.lines[li];
                let (ffl, fce) = (self.sectors[ld.frontsector].floorheight, self.sectors[ld.frontsector].ceilingheight);
                let (floordiff, ceildiff) = match ld.backsector {
                    Some(b) => (ffl != self.sectors[b].floorheight, fce != self.sectors[b].ceilingheight),
                    None => (true, true),
                };
                if floordiff {
                    let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                    if slope > self.aimslope {
                        hit = true;
                    }
                }
                if !hit && ceildiff {
                    let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                    if slope < self.aimslope {
                        hit = true;
                    }
                }
                if !hit {
                    return true;
                }
            }
            // hit line
            let frac = inter.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
            let (x, y, z) = self.hit_point(frac);
            let ld = &self.lines[li];
            let fs = &self.sectors[ld.frontsector];
            if fs.ceilingpic == self.skyflatnum {
                if z > fs.ceilingheight {
                    return false;
                }
                if let Some(b) = ld.backsector {
                    if self.sectors[b].ceilingpic == self.skyflatnum {
                        return false;
                    }
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = inter.idx;
        if th == self.shootthing {
            return true;
        }
        let t = &self.mobjs[th as usize];
        if t.flags & mf::SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.attackrange, inter.frac);
        let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.aimslope {
            return true;
        }
        let thingbottomslope = fixed_div(t.z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.aimslope {
            return true;
        }
        let noblood = t.flags & mf::NO_BLOOD != 0;
        let frac = inter.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.attackrange));
        let (x, y, z) = self.hit_point(frac);
        if noblood {
            self.spawn_puff(x, y, z);
        } else {
            let d = self.la_damage;
            self.spawn_blood(x, y, z, d);
        }
        if self.la_damage != 0 {
            let st = self.shootthing;
            let d = self.la_damage;
            self.damage_mobj(th, st, st, d);
        }
        false
    }

    // ---------------- using (chapter 05 §10) ----------------

    pub fn use_lines(&mut self, p: usize) {
        let mo = self.players[p].mo;
        self.usething = mo;
        let m = &self.mobjs[mo as usize];
        let a = fine(m.angle);
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, false, Trav::Use);
    }

    fn ptr_use_traverse(&mut self, inter: Intercept) -> bool {
        let li = inter.idx as usize;
        if self.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                let u = self.usething;
                self.start_sound(SoundOrigin::Mobj(u), sfx::NOWAY);
                return false;
            }
            return true;
        }
        let (ux, uy) = {
            let m = &self.mobjs[self.usething as usize];
            (m.x, m.y)
        };
        let side = if self.line_side(ux, uy, li) { 1 } else { 0 };
        let u = self.usething;
        self.use_special_line(u, li, side);
        false
    }

    // ---------------- blasts (chapter 05 §11) ----------------

    pub fn radius_attack(&mut self, spot: MobjId, source: MobjId, damage: i32) {
        let dist = damage.wrapping_add(MAXRADIUS) << FRACBITS;
        let (sx, sy) = {
            let m = &self.mobjs[spot as usize];
            (m.x, m.y)
        };
        let yh = sy.wrapping_add(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                let Some(i) = self.cell_index(x, y) else { continue };
                let mut m = self.blocklinks[i];
                while m != NONE {
                    self.pit_radius_attack(m);
                    m = self.mobjs[m as usize].bnext;
                }
            }
        }
    }

    fn pit_radius_attack(&mut self, thing: MobjId) {
        let t = &self.mobjs[thing as usize];
        if t.flags & mf::SHOOTABLE == 0 {
            return;
        }
        if t.type_ == mt::CYBERDEMON || t.type_ == mt::SPIDER_MASTERMIND {
            return;
        }
        let b = &self.mobjs[self.bombspot as usize];
        let dx = t.x.wrapping_sub(b.x).wrapping_abs();
        let dy = t.y.wrapping_sub(b.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(t.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return;
        }
        let spot = self.bombspot;
        if self.check_sight(thing, spot) {
            let src = self.bombsource;
            let d = self.bombdamage - dist;
            self.damage_mobj(thing, spot, src, d);
        }
    }

    // ---------------- moving floors (chapter 05 §12) ----------------

    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let (x, y, onfloor) = {
            let m = &self.mobjs[thing as usize];
            (m.x, m.y, m.z == m.floorz)
        };
        self.check_position(thing, x, y);
        let m = &mut self.mobjs[thing as usize];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    fn pit_change_sector(&mut self, thing: MobjId) {
        if self.thing_height_clip(thing) {
            return;
        }
        if self.mobjs[thing as usize].health <= 0 {
            self.set_mobj_state(thing, crate::mobj::S_GIBS);
            let m = &mut self.mobjs[thing as usize];
            m.flags &= !mf::SOLID;
            m.height = 0;
            m.radius = 0;
            return;
        }
        if self.mobjs[thing as usize].flags & mf::DROPPED != 0 {
            self.remove_mobj(thing);
            return;
        }
        if self.mobjs[thing as usize].flags & mf::SHOOTABLE == 0 {
            return;
        }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, NONE, NONE, 10);
            let (x, y, z) = {
                let m = &self.mobjs[thing as usize];
                (m.x, m.y, m.z.wrapping_add(m.height / 2))
            };
            let mo = self.spawn_mobj(x, y, z, mt::BLOOD);
            let a = self.p_subrandom() << 12;
            self.mobjs[mo as usize].momx = a;
            let b = self.p_subrandom() << 12;
            self.mobjs[mo as usize].momy = b;
        }
    }

    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let prev = self.in_change_sector;
        self.in_change_sector = true;
        let bb = self.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                let Some(i) = self.cell_index(x, y) else { continue };
                let mut m = self.blocklinks[i];
                while m != NONE {
                    self.pit_change_sector(m);
                    m = self.mobjs[m as usize].bnext;
                }
            }
        }
        self.in_change_sector = prev;
        self.nofit
    }
}
