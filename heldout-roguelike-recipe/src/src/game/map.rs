//! Movement, collision, traces, shots, use, blasts, crushing (chapter 05).
use super::types::*;
use super::Game;
use crate::data::*;
use crate::fixed::*;
use crate::level::*;

pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = 7;
pub const USERANGE: Fixed = 64 * FRACUNIT;

#[derive(Clone, Copy)]
pub enum InterceptKind {
    Line(usize),
    Thing(MobjId),
}

#[derive(Clone, Copy)]
pub struct Intercept {
    pub frac: Fixed,
    pub kind: InterceptKind,
}

#[derive(Clone, Copy, Default)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Trav {
    Slide,
    Aim,
    Shoot,
    Use,
}

#[derive(Clone, Copy, PartialEq)]
enum BlockFn {
    CheckThing,
    StompThing,
    RadiusAttack,
    ChangeSector,
    AddThings,
    VileCheck,
}

pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line, v1: Vertex) -> i32 {
    if l.dx == 0 {
        if x <= v1.x {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= v1.y {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &DivLine) -> i32 {
    if line.dx == 0 {
        if x <= line.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((line.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left {
        0
    } else {
        1
    }
}

pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn line_side(&self, x: Fixed, y: Fixed, li: usize) -> i32 {
        let l = &self.level.lines[li];
        point_on_line_side(x, y, l, self.level.vertexes[l.v1])
    }

    fn box_on_line_side(&self, tmbox: &[Fixed; 4], li: usize) -> i32 {
        let ld = &self.level.lines[li];
        let v1 = self.level.vertexes[ld.v1];
        let (mut p1, mut p2);
        match ld.slopetype {
            Slope::Horizontal => {
                p1 = (tmbox[BOXTOP] > v1.y) as i32;
                p2 = (tmbox[BOXBOTTOM] > v1.y) as i32;
                if ld.dx < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            Slope::Vertical => {
                p1 = (tmbox[BOXRIGHT] < v1.x) as i32;
                p2 = (tmbox[BOXLEFT] < v1.x) as i32;
                if ld.dy < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            Slope::Positive => {
                p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld, v1);
                p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld, v1);
            }
            Slope::Negative => {
                p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld, v1);
                p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld, v1);
            }
        }
        if p1 == p2 {
            p1
        } else {
            -1
        }
    }

    pub fn line_opening(&mut self, li: usize) {
        let l = &self.level.lines[li];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.level.sectors[l.frontsector.unwrap()];
        let back = &self.level.sectors[l.backsector.unwrap()];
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

    // ---------- block iterators ----------

    fn block_lines_iterator(&mut self, x: i32, y: i32, f: u8) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let cell = (y * self.level.bmapwidth + x) as usize;
        if 4 + cell >= self.level.blockmap.len() {
            return true;
        }
        let mut list = self.level.blockmap[4 + cell] as u16 as usize;
        loop {
            if list >= self.level.blockmap.len() {
                return true;
            }
            let ld = self.level.blockmap[list];
            if ld == -1 {
                break;
            }
            list += 1;
            let ld = ld as u16 as usize;
            if ld >= self.level.lines.len() {
                continue;
            }
            if self.level.lines[ld].validcount == self.validcount {
                continue;
            }
            self.level.lines[ld].validcount = self.validcount;
            let ok = match f {
                0 => self.pit_check_line(ld),
                _ => self.pit_add_line_intercepts(ld),
            };
            if !ok {
                return false;
            }
        }
        true
    }

    fn block_things_iterator(&mut self, x: i32, y: i32, f: BlockFn) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let idx = (y * self.level.bmapwidth + x) as usize;
        if idx >= self.level.blocklinks.len() {
            return true;
        }
        let mut mobj = self.level.blocklinks[idx];
        while mobj != NOMOBJ {
            let ok = match f {
                BlockFn::CheckThing => self.pit_check_thing(mobj),
                BlockFn::StompThing => self.pit_stomp_thing(mobj),
                BlockFn::RadiusAttack => self.pit_radius_attack(mobj),
                BlockFn::ChangeSector => self.pit_change_sector(mobj),
                BlockFn::AddThings => self.pit_add_thing_intercepts(mobj),
                BlockFn::VileCheck => self.pit_vile_check(mobj),
            };
            if !ok {
                return false;
            }
            mobj = self.mobjs[mobj as usize].bnext;
        }
        true
    }

    // ---------- position check ----------

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = self.level.lines[ld];
        let b = self.tmbbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if self.box_on_line_side(&b, ld) != -1 {
            return true;
        }
        if l.backsector.is_none() {
            return false;
        }
        let tm = &self.mobjs[self.tmthing as usize];
        if tm.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if l.flags & ML_BLOCKMONSTERS != 0 && tm.player.is_none() {
                return false;
            }
        }
        self.line_opening(ld);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = Some(ld);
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
                self.spechit[n] = ld;
            } else {
                self.spechit.push(ld);
            }
            self.numspechit += 1;
            let val = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match self.numspechit {
                9 => self.tmbbox[BOXTOP] = val,
                10 => self.tmbbox[BOXBOTTOM] = val,
                11 => self.tmbbox[BOXLEFT] = val,
                12 => self.tmbbox[BOXRIGHT] = val,
                13 => {
                    if self.in_change_sector {
                        self.crushchange = true;
                    }
                }
                14 => {
                    if self.in_change_sector {
                        self.nofit = false;
                    }
                }
                _ => {}
            }
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let th = self.mobjs[thing as usize].clone();
        if th.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tmthing = self.tmthing;
        let tm = self.mobjs[tmthing as usize].clone();
        let blockdist = th.radius.wrapping_add(tm.radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tmthing {
            return true;
        }
        if tm.flags & MF_CHARGING != 0 {
            let damage = ((self.p_random() % 8) + 1) * self.defs.mobjinfo[tm.type_].damage;
            self.damage_mobj(thing, tmthing, tmthing, damage);
            let cur = self.tmthing;
            let spawn = self.defs.mobjinfo[self.mobjs[cur as usize].type_].spawnstate;
            {
                let m = &mut self.mobjs[cur as usize];
                m.flags &= !MF_CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
            }
            self.set_mobj_state(cur, spawn);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > th.z.wrapping_add(th.height) {
                return true;
            }
            if tm.z.wrapping_add(tm.height) < th.z {
                return true;
            }
            if tm.target != NOMOBJ {
                let tt = self.mobjs[tm.target as usize].type_;
                if tt == th.type_ || (tt == MT_HELL_KNIGHT && th.type_ == MT_BARON) || (tt == MT_BARON && th.type_ == MT_HELL_KNIGHT) {
                    if thing == tm.target {
                        return true;
                    }
                    if th.type_ != MT_PLAYER {
                        return false;
                    }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 {
                return th.flags & MF_SOLID == 0;
            }
            let damage = ((self.p_random() % 8) + 1) * self.defs.mobjinfo[tm.type_].damage;
            self.damage_mobj(thing, tmthing, tm.target, damage);
            return false;
        }
        if th.flags & MF_PICKUP != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKS_UP_ITEMS != 0 {
                self.touch_special_thing(thing, tmthing);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    fn set_tm(&mut self, thing: MobjId, x: Fixed, y: Fixed) {
        self.tmthing = thing;
        self.tmflags = self.mobjs[thing as usize].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing as usize].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.level.point_in_subsector(x, y);
        let sec = &self.level.sectors[self.level.subsectors[ss].sector];
        self.ceilingline = None;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }

    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.set_tm(thing, x, y);
        if self.tmflags & MF_NO_CLIPPING != 0 {
            return true;
        }
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, BlockFn::CheckThing) {
                    return false;
                }
            }
        }
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, 0) {
                    return false;
                }
            }
        }
        true
    }

    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing as usize];
        if m.flags & MF_NO_CLIPPING == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < m.height {
                return false;
            }
            self.floatok = true;
            if m.flags & MF_TELEPORTING == 0 && self.tmceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & MF_TELEPORTING == 0 && self.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
        {
            let m = &mut self.mobjs[thing as usize];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing as usize].flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                let (tx, ty) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
                let side = self.line_side(tx, ty, ld);
                let oldside = self.line_side(oldx, oldy, ld);
                if side != oldside && self.level.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let (x, y, z, floorz) = {
            let m = &self.mobjs[thing as usize];
            (m.x, m.y, m.z, m.floorz)
        };
        let onfloor = z == floorz;
        self.check_position(thing, x, y);
        let (tf, tc) = (self.tmfloorz, self.tmceilingz);
        let m = &mut self.mobjs[thing as usize];
        m.floorz = tf;
        m.ceilingz = tc;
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
        let (health, flags) = (self.mobjs[thing as usize].health, self.mobjs[thing as usize].flags);
        if health <= 0 {
            self.set_mobj_state(thing, S_CRUSHED_REMAINS_895);
            let m = &mut self.mobjs[thing as usize];
            if self.version != 1 {
                m.flags &= !MF_SOLID;
            }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, NOMOBJ, NOMOBJ, 10);
            let (x, y, z) = {
                let m = &self.mobjs[thing as usize];
                (m.x, m.y, m.z.wrapping_add(m.height / 2))
            };
            let mo = self.spawn_mobj(x, y, z, MT_BLOOD);
            let r = self.p_subrandom() << 12;
            self.mobjs[mo as usize].momx = r;
            let r = self.p_subrandom() << 12;
            self.mobjs[mo as usize].momy = r;
        }
        true
    }

    /// Squeeze check (chapter 05 §12). Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        let saved = (self.in_change_sector, self.crushchange, self.nofit);
        self.nofit = false;
        self.crushchange = crunch;
        self.in_change_sector = true;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, BlockFn::ChangeSector);
            }
        }
        let r = self.nofit;
        self.in_change_sector = saved.0;
        if saved.0 {
            self.crushchange = saved.1;
            self.nofit = saved.2;
        }
        r
    }

    // ---------- teleport placement ----------

    fn pit_stomp_thing(&mut self, thing: MobjId) -> bool {
        let th = &self.mobjs[thing as usize];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = &self.mobjs[self.tmthing as usize];
        let blockdist = th.radius.wrapping_add(tm.radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == self.tmthing {
            return true;
        }
        if tm.player.is_none() && self.gamemap != 30 {
            return false;
        }
        let t = self.tmthing;
        self.damage_mobj(thing, t, t, 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.set_tm(thing, x, y);
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, BlockFn::StompThing) {
                    return false;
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

    // ---------- sliding ----------

    pub fn slide_move(&mut self, mo: MobjId) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let (x, y, r, momx, momy) = {
                let m = &self.mobjs[mo as usize];
                (m.x, m.y, m.radius, m.momx, m.momy)
            };
            let (leadx, trailx) = if momx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if momy > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), true, false, Trav::Slide);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), true, false, Trav::Slide);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), true, false, Trav::Slide);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let (x, y, momx, momy) = {
                    let m = &self.mobjs[mo as usize];
                    (m.x, m.y, m.momx, m.momy)
                };
                let newx = fixed_mul(momx, self.bestslidefrac);
                let newy = fixed_mul(momy, self.bestslidefrac);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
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
            let (momx, momy) = (self.mobjs[mo as usize].momx, self.mobjs[mo as usize].momy);
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            self.hit_slide_line(self.bestslideline);
            let (tx, ty) = (self.tmxmove, self.tmymove);
            let (x, y) = {
                let m = &mut self.mobjs[mo as usize];
                m.momx = tx;
                m.momy = ty;
                (m.x, m.y)
            };
            if self.try_move(mo, x.wrapping_add(tx), y.wrapping_add(ty)) {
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
            let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let l = self.level.lines[ld];
        if l.slopetype == Slope::Horizontal {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == Slope::Vertical {
            self.tmxmove = 0;
            return;
        }
        let sm = &self.mobjs[self.slidemo as usize];
        let side = self.line_side(sm.x, sm.y, ld);
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = (lineangle >> ANGLETOFINESHIFT) as usize;
        let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    fn ptr_slide_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        let l = self.level.lines[li];
        let sm = self.mobjs[self.slidemo as usize].clone();
        let blocking = if l.flags & ML_TWOSIDED == 0 {
            if self.line_side(sm.x, sm.y, li) != 0 {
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
        if ic.frac < self.bestslidefrac {
            self.bestslidefrac = ic.frac;
            self.bestslideline = li;
        }
        false
    }

    // ---------- traces ----------

    fn add_intercept(&mut self, frac: Fixed, kind: InterceptKind) {
        self.intercepts.push(Intercept { frac, kind });
        let n = self.intercepts.len();
        if n >= 131 {
            let k = match kind {
                InterceptKind::Line(_) => 1,
                InterceptKind::Thing(_) => 0,
            };
            let lo = (frac as u32 & 0xffff) as u16 as i16;
            let hi = ((frac as u32) >> 16) as u16 as i16;
            match n {
                131 => self.openbottom = k,
                143 => self.bulletslope = k,
                145 => {
                    let s = self.playerstarts[0].get_or_insert(MapThing::default());
                    s.angle = lo;
                    s.type_ = hi;
                    s.options = k as i16;
                    let s1 = self.playerstarts[1].get_or_insert(MapThing::default());
                    s1.x = 0;
                }
                146 => {
                    let s = self.playerstarts[1].get_or_insert(MapThing::default());
                    s.type_ = lo;
                    s.options = hi;
                    let s2 = self.playerstarts[2].get_or_insert(MapThing::default());
                    s2.x = k as i16;
                    s2.y = 0;
                }
                147 => {
                    let s = self.playerstarts[2].get_or_insert(MapThing::default());
                    s.options = lo;
                    let s3 = self.playerstarts[3].get_or_insert(MapThing::default());
                    s3.x = hi;
                    s3.y = k as i16;
                    s3.angle = 0;
                }
                148 => self.level.bmapwidth = k,
                149 => {
                    self.level.bmaporgx = frac;
                    self.level.bmaporgy = k;
                }
                150 => self.level.bmapheight = frac,
                _ => {}
            }
        }
    }

    fn pit_add_line_intercepts(&mut self, ld: usize) -> bool {
        let l = self.level.lines[ld];
        let t = self.trace;
        let v1 = self.level.vertexes[l.v1];
        let v2 = self.level.vertexes[l.v2];
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(v1.x, v1.y, &t);
            s2 = point_on_divline_side(v2.x, v2.y, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, &l, v1);
            s2 = point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), &l, v1);
        }
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: v1.x, y: v1.y, dx: l.dx, dy: l.dy };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, InterceptKind::Line(ld));
        true
    }

    fn pit_add_thing_intercepts(&mut self, thing: MobjId) -> bool {
        let t = self.trace;
        let th = &self.mobjs[thing as usize];
        let r = th.radius;
        let tracepositive = (t.dx ^ t.dy) > 0;
        let (x1, y1, x2, y2) = if tracepositive {
            (th.x.wrapping_sub(r), th.y.wrapping_add(r), th.x.wrapping_add(r), th.y.wrapping_sub(r))
        } else {
            (th.x.wrapping_sub(r), th.y.wrapping_sub(r), th.x.wrapping_add(r), th.y.wrapping_add(r))
        };
        let s1 = point_on_divline_side(x1, y1, &t);
        let s2 = point_on_divline_side(x2, y2, &t);
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, InterceptKind::Thing(thing));
        true
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, lines: bool, things: bool, trav: Trav) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.level.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.level.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.level.bmaporgx);
        y1 = y1.wrapping_sub(self.level.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.level.bmaporgx);
        y2 = y2.wrapping_sub(self.level.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mut partial, ystep);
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
        let (mapystep, xstep);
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
            if lines && !self.block_lines_iterator(mapx, mapy, 1) {
                return false;
            }
            if things && !self.block_things_iterator(mapx, mapy, BlockFn::AddThings) {
                return false;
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
        self.traverse_intercepts(trav, FRACUNIT)
    }

    fn traverse_intercepts(&mut self, trav: Trav, maxfrac: Fixed) -> bool {
        let mut count = self.intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            let mut best = 0;
            for (i, ic) in self.intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = i;
                }
            }
            if dist > maxfrac {
                return true;
            }
            let ic = self.intercepts[best];
            let cont = match trav {
                Trav::Slide => self.ptr_slide_traverse(ic),
                Trav::Aim => self.ptr_aim_traverse(ic),
                Trav::Shoot => self.ptr_shoot_traverse(ic),
                Trav::Use => self.ptr_use_traverse(ic),
            };
            if !cont {
                return false;
            }
            if best < self.intercepts.len() {
                self.intercepts[best].frac = MAXINT;
            }
        }
        true
    }

    // ---------- aiming and shooting ----------

    fn ptr_aim_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                let l = self.level.lines[li];
                if l.flags & ML_TWOSIDED == 0 {
                    return false;
                }
                self.line_opening(li);
                if self.openbottom >= self.opentop {
                    return false;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let (fdiff, cdiff) = match l.backsector {
                    None => (true, true),
                    Some(b) => {
                        let f = &self.level.sectors[l.frontsector.unwrap()];
                        let bk = &self.level.sectors[b];
                        (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                    }
                };
                if fdiff {
                    let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                    if slope > self.bottomslope {
                        self.bottomslope = slope;
                    }
                }
                if cdiff {
                    let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                    if slope < self.topslope {
                        self.topslope = slope;
                    }
                }
                self.topslope > self.bottomslope
            }
            InterceptKind::Thing(t) => {
                if t == self.shootthing {
                    return true;
                }
                let th = &self.mobjs[t as usize];
                if th.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let mut thingtopslope = fixed_div(th.z.wrapping_add(th.height).wrapping_sub(self.shootz), dist);
                if thingtopslope < self.bottomslope {
                    return true;
                }
                let mut thingbottomslope = fixed_div(th.z.wrapping_sub(self.shootz), dist);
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
                self.linetarget = t;
                false
            }
        }
    }

    fn shooter_pos(&self, t1: MobjId) -> (Fixed, Fixed, Fixed, Fixed) {
        if t1 == NOMOBJ {
            (0, 0, 0, 0)
        } else {
            let m = &self.mobjs[t1 as usize];
            (m.x, m.y, m.z, m.height)
        }
    }

    pub fn aim_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed) -> Fixed {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = NOMOBJ;
        self.path_traverse(x, y, x2, y2, true, true, Trav::Aim);
        if self.linetarget != NOMOBJ {
            self.aimslope
        } else {
            0
        }
    }

    fn ptr_shoot_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                let l = self.level.lines[li];
                if l.special != 0 {
                    let st = self.shootthing;
                    self.shoot_special_line(st, li);
                }
                let mut hit = l.flags & ML_TWOSIDED == 0;
                if !hit {
                    self.line_opening(li);
                    let dist = fixed_mul(self.attackrange, ic.frac);
                    let (fdiff, cdiff) = match l.backsector {
                        None => (true, true),
                        Some(b) => {
                            let f = &self.level.sectors[l.frontsector.unwrap()];
                            let bk = &self.level.sectors[b];
                            (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                        }
                    };
                    if fdiff {
                        let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                        if slope > self.aimslope {
                            hit = true;
                        }
                    }
                    if !hit && cdiff {
                        let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                        if slope < self.aimslope {
                            hit = true;
                        }
                    }
                    if !hit {
                        return true;
                    }
                }
                let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
                let t = self.trace;
                let x = t.x.wrapping_add(fixed_mul(t.dx, frac));
                let y = t.y.wrapping_add(fixed_mul(t.dy, frac));
                let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
                let fs = &self.level.sectors[l.frontsector.unwrap()];
                if fs.ceilingpic == self.gfx.skyflatnum {
                    if z > fs.ceilingheight {
                        return false;
                    }
                    if let Some(b) = l.backsector {
                        if self.level.sectors[b].ceilingpic == self.gfx.skyflatnum {
                            return false;
                        }
                    }
                }
                self.spawn_puff(x, y, z);
                false
            }
            InterceptKind::Thing(th) => {
                if th == self.shootthing {
                    return true;
                }
                let m = &self.mobjs[th as usize];
                if m.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let thingtopslope = fixed_div(m.z.wrapping_add(m.height).wrapping_sub(self.shootz), dist);
                if thingtopslope < self.aimslope {
                    return true;
                }
                let thingbottomslope = fixed_div(m.z.wrapping_sub(self.shootz), dist);
                if thingbottomslope > self.aimslope {
                    return true;
                }
                let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.attackrange));
                let t = self.trace;
                let x = t.x.wrapping_add(fixed_mul(t.dx, frac));
                let y = t.y.wrapping_add(fixed_mul(t.dy, frac));
                let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
                let noblood = m.flags & MF_NO_BLOOD != 0;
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
        }
    }

    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, true, true, Trav::Shoot);
    }

    // ---------- use ----------

    fn ptr_use_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        if self.level.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                let u = self.usething;
                self.start_sound(SoundOrigin::Mobj(u), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let (x, y) = (self.mobjs[self.usething as usize].x, self.mobjs[self.usething as usize].y);
        let side = if self.line_side(x, y, li) == 1 { 1 } else { 0 };
        let u = self.usething;
        self.use_special_line(u, li, side);
        false
    }

    pub fn use_lines(&mut self, p: usize) {
        let mo = self.players[p].mo;
        self.usething = mo;
        let m = &self.mobjs[mo as usize];
        let a = (m.angle >> ANGLETOFINESHIFT) as usize;
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, true, false, Trav::Use);
    }

    // ---------- blasts ----------

    fn pit_radius_attack(&mut self, thing: MobjId) -> bool {
        let th = &self.mobjs[thing as usize];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if th.type_ == MT_CYBERDEMON || th.type_ == MT_SPIDER_MASTERMIND {
            return true;
        }
        let bs = &self.mobjs[self.bombspot as usize];
        let dx = th.x.wrapping_sub(bs.x).wrapping_abs();
        let dy = th.y.wrapping_sub(bs.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(th.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return true;
        }
        let spot = self.bombspot;
        if self.check_sight(thing, spot) {
            let (src, dmg) = (self.bombsource, self.bombdamage - dist);
            self.damage_mobj(thing, spot, src, dmg);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: MobjId, source: MobjId, damage: i32) {
        let dist = damage << FRACBITS;
        let (x, y) = (self.mobjs[spot as usize].x, self.mobjs[spot as usize].y);
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let yh = y.wrapping_add(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yl = y.wrapping_sub(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let xh = x.wrapping_add(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xl = x.wrapping_sub(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for by in yl..=yh {
            for bx in xl..=xh {
                self.block_things_iterator(bx, by, BlockFn::RadiusAttack);
            }
        }
    }

    // ---------- arch-vile corpse search ----------

    fn pit_vile_check(&mut self, thing: MobjId) -> bool {
        let th = self.mobjs[thing as usize].clone();
        if th.flags & MF_CORPSE == 0 {
            return true;
        }
        if th.tics != -1 {
            return true;
        }
        if self.defs.mobjinfo[th.type_].raisestate == 0 {
            return true;
        }
        let maxdist = self.defs.mobjinfo[th.type_].radius + self.defs.mobjinfo[MT_ARCH_VILE].radius;
        if th.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || th.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        self.corpsehit = thing;
        {
            let m = &mut self.mobjs[thing as usize];
            m.momx = 0;
            m.momy = 0;
            m.height <<= 2;
        }
        let check = self.check_position(thing, th.x, th.y);
        self.mobjs[thing as usize].height >>= 2;
        if !check {
            return true;
        }
        false
    }

    /// Searches cells around (x, y) for a corpse to raise; returns it.
    pub fn vile_search(&mut self, x: Fixed, y: Fixed) -> Option<MobjId> {
        self.viletryx = x;
        self.viletryy = y;
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = x.wrapping_sub(ox).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let xh = x.wrapping_sub(ox).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yl = y.wrapping_sub(oy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yh = y.wrapping_sub(oy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, BlockFn::VileCheck) {
                    return Some(self.corpsehit);
                }
            }
        }
        None
    }

    // ---------- sight (chapter 05 §13) ----------

    fn sight_div_side(x: Fixed, y: Fixed, n: &DivLine) -> i32 {
        if n.dx == 0 {
            if x == n.x {
                return 2;
            }
            if x <= n.x {
                return (n.dy > 0) as i32;
            }
            return (n.dy < 0) as i32;
        }
        if n.dy == 0 {
            if x == n.y {
                return 2;
            }
            if y <= n.y {
                return (n.dx < 0) as i32;
            }
            return (n.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(n.x);
        let dy = y.wrapping_sub(n.y);
        let left = (n.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
        let right = (dy >> FRACBITS).wrapping_mul(n.dx >> FRACBITS);
        if right < left {
            0
        } else if left == right {
            2
        } else {
            1
        }
    }

    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.level.subsectors[num];
        for i in 0..ss.numlines {
            let seg = self.level.segs[ss.firstline + i];
            let li = seg.linedef;
            if self.level.lines[li].validcount == self.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.validcount;
            let l = self.level.lines[li];
            let v1 = self.level.vertexes[l.v1];
            let v2 = self.level.vertexes[l.v2];
            let s1 = Self::sight_div_side(v1.x, v1.y, &self.strace);
            let s2 = Self::sight_div_side(v2.x, v2.y, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = Self::sight_div_side(self.strace.x, self.strace.y, &divl);
            let s2 = Self::sight_div_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if l.flags & ML_TWOSIDED == 0 || l.sidenum[1] == -1 {
                return false;
            }
            let front = &self.level.sectors[seg.frontsector];
            let back = &self.level.sectors[seg.backsector.unwrap_or(l.backsector.unwrap())];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.sbottomslope {
                    self.sbottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.stopslope {
                    self.stopslope = slope;
                }
            }
            if self.stopslope <= self.sbottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: u16) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff {
                return self.cross_subsector(0);
            }
            return self.cross_subsector((bspnum & !NF_SUBSECTOR) as usize);
        }
        let n = self.level.nodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let mut side = Self::sight_div_side(self.strace.x, self.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(n.children[side as usize]) {
            return false;
        }
        if side == Self::sight_div_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(n.children[(side ^ 1) as usize])
    }

    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let a = self.mobjs[t1 as usize].clone();
        let b = self.mobjs[t2 as usize].clone();
        let s1 = self.level.subsectors[a.subsector].sector;
        let s2 = self.level.subsectors[b.subsector].sector;
        let pnum = s1 * self.level.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        let rb = if bytenum < self.level.rejectmatrix.len() { self.level.rejectmatrix[bytenum] } else { 0 };
        if rb & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.stopslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.sbottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        let root = if self.level.nodes.is_empty() { 0xffff } else { (self.level.nodes.len() - 1) as u16 };
        self.cross_bsp_node(root)
    }
}
