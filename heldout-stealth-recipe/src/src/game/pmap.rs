//! Movement, collision, traces, shots, sight, blasts and crushing (chapter 05).
use crate::fixed::*;
use crate::game::level::*;
use crate::game::types::*;
use crate::game::Game;
use crate::tables::*;

pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;

/// Results that later rules read (05 §0.2).
#[derive(Clone, Default, Debug)]
pub struct Globals {
    pub tmthing: Option<MobjId>,
    pub tmflags: i32,
    pub tmx: Fixed, pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed, pub tmceilingz: Fixed, pub tmdropoff: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed, pub openbottom: Fixed, pub openrange: Fixed, pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: Option<MobjId>,
    pub onground: bool,
    pub crushchange: bool,
    pub nofit: bool,
    pub bulletslope: Fixed,
    pub validcount: i32,
    // shooting / aiming state
    pub shootthing: Option<MobjId>,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub aimslope: Fixed,
    pub topslope: Fixed, pub bottomslope: Fixed,
    pub trace: DivLine,
    pub intercepts: Vec<Intercept>,
    // slide
    pub slidemo: Option<MobjId>,
    pub bestslidefrac: Fixed, pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>, pub secondslideline: Option<usize>,
    pub tmxmove: Fixed, pub tmymove: Fixed,
    // use
    pub usething: Option<MobjId>,
    // blast
    pub bombsource: Option<MobjId>, pub bombspot: Option<MobjId>, pub bombdamage: i32,
    // sight
    pub sightzstart: Fixed, pub s_topslope: Fixed, pub s_bottomslope: Fixed,
    pub strace: DivLine, pub t2x: Fixed, pub t2y: Fixed,
    /// spechit overflow (05 §14.1): during a squeeze check
    pub in_change_sector: bool,
    pub soundtarget_tmp: Option<MobjId>,
    /// arch-vile corpse search
    pub corpsehit: Option<MobjId>, pub viletryx: Fixed, pub viletryy: Fixed,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

#[derive(Clone, Copy, Debug)]
pub enum InterceptKind { Line(usize), Thing(MobjId) }
#[derive(Clone, Copy, Debug)]
pub struct Intercept { pub frac: Fixed, pub kind: InterceptKind }

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TraverseFn { Slide, Aim, Shoot, Use }

/// Side of a point relative to a map line (05 §1.1): 0 front, 1 back.
pub fn point_on_line_side(x: Fixed, y: Fixed, map: &Map, li: usize) -> i32 {
    let line = &map.lines[li];
    let v1 = map.vertexes[line.v1];
    if line.dx == 0 { return if x <= v1.x { (line.dy > 0) as i32 } else { (line.dy < 0) as i32 }; }
    if line.dy == 0 { return if y <= v1.y { (line.dx < 0) as i32 } else { (line.dx > 0) as i32 }; }
    let dx = x.wrapping_sub(v1.x); let dy = y.wrapping_sub(v1.y);
    let left = fixed_mul(line.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, line.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Side of a point relative to a trace line (05 §1.2).
pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &DivLine) -> i32 {
    if line.dx == 0 { return if x <= line.x { (line.dy > 0) as i32 } else { (line.dy < 0) as i32 }; }
    if line.dy == 0 { return if y <= line.y { (line.dx < 0) as i32 } else { (line.dx > 0) as i32 }; }
    let dx = x.wrapping_sub(line.x); let dy = y.wrapping_sub(line.y);
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        return if ((line.dy ^ dx) as u32) & 0x8000_0000 != 0 { 1 } else { 0 };
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

pub fn make_divline(map: &Map, li: usize) -> DivLine {
    let l = &map.lines[li]; let v1 = map.vertexes[l.v1];
    DivLine { x: v1.x, y: v1.y, dx: l.dx, dy: l.dy }
}

/// Crossing fraction (05 §1.4).
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 { return 0; }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

/// Which side of the line the box is on: 0, 1, or -1 if it crosses (05 §3.3).
pub fn box_on_line_side(tmbox: &[Fixed; 4], map: &Map, li: usize) -> i32 {
    let ld = &map.lines[li];
    let v1 = map.vertexes[ld.v1];
    let (p1, p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            p1 = (tmbox[BOXTOP] > v1.y) as i32; p2 = (tmbox[BOXBOTTOM] > v1.y) as i32;
            if ld.dx < 0 { return if p1 == p2 { p1 ^ 1 } else { -1 }; }
        }
        SlopeType::Vertical => {
            p1 = (tmbox[BOXRIGHT] < v1.x) as i32; p2 = (tmbox[BOXLEFT] < v1.x) as i32;
            if ld.dy < 0 { return if p1 == p2 { p1 ^ 1 } else { -1 }; }
        }
        SlopeType::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], map, li);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], map, li);
        }
        SlopeType::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], map, li);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], map, li);
        }
    }
    if p1 == p2 { p1 } else { -1 }
}

impl Game {
    #[inline] pub fn mo(&self, id: MobjId) -> &Mobj { &self.level.as_ref().unwrap().mobjs[id as usize] }
    #[inline] pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj { &mut self.level.as_mut().unwrap().mobjs[id as usize] }
    #[inline] pub fn map(&self) -> &Map { &self.level.as_ref().unwrap().map }
    #[inline] pub fn map_mut(&mut self) -> &mut Map { &mut self.level.as_mut().unwrap().map }

    /// Opening of a line (05 §1.5); sets the last opening for lines with a back side.
    pub fn line_opening(&mut self, li: usize) {
        let map = self.map();
        let line = &map.lines[li];
        if line.sidenum[1] == -1 { self.g.openrange = 0; return; }
        let front = &map.sectors[line.frontsector];
        let back = &map.sectors[line.backsector.unwrap()];
        let opentop = front.ceilingheight.min(back.ceilingheight);
        let (openbottom, lowfloor) = if front.floorheight > back.floorheight { (front.floorheight, back.floorheight) } else { (back.floorheight, front.floorheight) };
        self.g.opentop = opentop; self.g.openbottom = openbottom; self.g.lowfloor = lowfloor;
        self.g.openrange = opentop.wrapping_sub(openbottom);
    }

    // ---- linking (05 §2) ----

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let (flags, snext, sprev, bnext, bprev, ss, x, y) = { let m = self.mo(id); (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.subsector, m.x, m.y) };
        let l = self.level.as_mut().unwrap();
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            if let Some(n) = snext { l.mobjs[n as usize].sprev = sprev; }
            if let Some(p) = sprev { l.mobjs[p as usize].snext = snext; } else {
                let sec = l.map.subsectors[ss].sector;
                l.map.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            if let Some(n) = bnext { l.mobjs[n as usize].bprev = bprev; }
            if let Some(p) = bprev { l.mobjs[p as usize].bnext = bnext; } else {
                let bx = (x.wrapping_sub(l.map.bmaporgx)) >> MAPBLOCKSHIFT;
                let by = (y.wrapping_sub(l.map.bmaporgy)) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < l.map.bmapwidth && by < l.map.bmapheight {
                    let idx = (by * l.map.bmapwidth + bx) as usize;
                    if idx < l.map.blocklinks.len() { l.map.blocklinks[idx] = bnext; }
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        let (x, y, flags) = { let m = self.mo(id); (m.x, m.y, m.flags) };
        let l = self.level.as_mut().unwrap();
        let ss = l.map.point_in_subsector(x, y);
        l.mobjs[id as usize].subsector = ss;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let sec = l.map.subsectors[ss].sector;
            let head = l.map.sectors[sec].thinglist;
            l.mobjs[id as usize].sprev = None;
            l.mobjs[id as usize].snext = head;
            if let Some(h) = head { l.mobjs[h as usize].sprev = Some(id); }
            l.map.sectors[sec].thinglist = Some(id);
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            let bx = (x.wrapping_sub(l.map.bmaporgx)) >> MAPBLOCKSHIFT;
            let by = (y.wrapping_sub(l.map.bmaporgy)) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < l.map.bmapwidth && by < l.map.bmapheight {
                let idx = (by * l.map.bmapwidth + bx) as usize;
                if idx < l.map.blocklinks.len() {
                    let head = l.map.blocklinks[idx];
                    l.mobjs[id as usize].bprev = None;
                    l.mobjs[id as usize].bnext = head;
                    if let Some(h) = head { l.mobjs[h as usize].bprev = Some(id); }
                    l.map.blocklinks[idx] = Some(id);
                    return;
                }
            }
            l.mobjs[id as usize].bnext = None;
            l.mobjs[id as usize].bprev = None;
        }
    }

    fn blocklinks_head(&self, x: i32, y: i32) -> Option<MobjId> {
        let map = self.map();
        if x < 0 || y < 0 || x >= map.bmapwidth || y >= map.bmapheight { return None; }
        map.blocklinks.get((y * map.bmapwidth + x) as usize).copied().flatten()
    }

    /// Lines of a cell, as stored (including the leading 0).
    pub fn block_lines(&self, x: i32, y: i32) -> Vec<usize> {
        let map = self.map();
        let mut v = Vec::new();
        if x < 0 || y < 0 || x >= map.bmapwidth || y >= map.bmapheight { return v; }
        let offset = (y * map.bmapwidth + x) as usize;
        let Some(&start) = map.blockmap.get(4 + offset) else { return v };
        let mut p = start as u16 as usize;
        while p < map.blockmap.len() && map.blockmap[p] != -1 {
            v.push(map.blockmap[p] as u16 as usize);
            p += 1;
        }
        v
    }

    // ---- position check (05 §3) ----

    /// Returns false if blocked (PIT_CheckThing).
    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let tm = self.g.tmthing.unwrap();
        let (tflags, tx, ty, tradius) = { let t = self.mo(thing); (t.flags, t.x, t.y, t.radius) };
        if tflags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 { return true; }
        let tmr = self.mo(tm).radius;
        let blockdist = tradius.wrapping_add(tmr);
        if (tx.wrapping_sub(self.g.tmx)).wrapping_abs() >= blockdist || (ty.wrapping_sub(self.g.tmy)).wrapping_abs() >= blockdist { return true; }
        if thing == tm { return true; }
        let tmflags = self.mo(tm).flags;
        if tmflags & MF_CHARGING != 0 {
            let dmg = ((self.rng.p() % 8) + 1) * self.info.mobjinfo[self.mo(tm).typ].damage;
            self.damage_mobj(thing, Some(tm), Some(tm), dmg);
            let tm2 = self.g.tmthing.unwrap();
            let st = { let m = self.mo_mut(tm2); m.flags &= !MF_CHARGING; m.momx = 0; m.momy = 0; m.momz = 0; m.typ };
            let s = self.info.mobjinfo[st].spawnstate;
            self.set_mobj_state(tm2, s);
            return false;
        }
        if tmflags & MF_MISSILE != 0 {
            let (mz, mh, mtarget, mtyp) = { let m = self.mo(tm); (m.z, m.height, m.target, m.typ) };
            let (tz, th, ttyp, tplayer) = { let t = self.mo(thing); (t.z, t.height, t.typ, t.player) };
            if mz > tz.wrapping_add(th) { return true; }
            if mz.wrapping_add(mh) < tz { return true; }
            if let Some(tg) = mtarget {
                let tgtyp = self.mo(tg).typ;
                if tgtyp == ttyp || (tgtyp == MT_HELL_KNIGHT && ttyp == MT_BARON) || (tgtyp == MT_BARON && ttyp == MT_HELL_KNIGHT) {
                    if thing == tg { return true; }
                    if tplayer.is_none() { return false; }
                }
            }
            if tflags & MF_SHOOTABLE == 0 { return tflags & MF_SOLID == 0; }
            let damage = ((self.rng.p() % 8) + 1) * self.info.mobjinfo[mtyp].damage;
            self.damage_mobj(thing, Some(tm), mtarget, damage);
            return false;
        }
        if tflags & MF_PICKUP != 0 {
            let solid = tflags & MF_SOLID != 0;
            if self.g.tmflags & MF_PICKS_UP_ITEMS != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        tflags & MF_SOLID == 0
    }

    fn add_spechit(&mut self, li: usize) {
        let n = self.g.numspechit;
        if (n as usize) < self.g.spechit.len() { self.g.spechit[n as usize] = li; } else { self.g.spechit.push(li); }
        self.g.numspechit = n + 1;
        if n >= 8 {
            let val = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(li as i32));
            match n + 1 {
                9 => self.g.tmbbox[BOXTOP] = val,
                10 => self.g.tmbbox[BOXBOTTOM] = val,
                11 => self.g.tmbbox[BOXLEFT] = val,
                12 => self.g.tmbbox[BOXRIGHT] = val,
                13 => if self.g.in_change_sector { self.g.crushchange = true; },
                14 => if self.g.in_change_sector { self.g.nofit = false; },
                _ => {}
            }
        }
    }

    /// PIT_CheckLine: false if blocked.
    fn pit_check_line(&mut self, li: usize) -> bool {
        let bb = self.g.tmbbox;
        {
            let ld = &self.map().lines[li];
            if bb[BOXRIGHT] <= ld.bbox[BOXLEFT] || bb[BOXLEFT] >= ld.bbox[BOXRIGHT] || bb[BOXTOP] <= ld.bbox[BOXBOTTOM] || bb[BOXBOTTOM] >= ld.bbox[BOXTOP] { return true; }
        }
        if box_on_line_side(&bb, self.map(), li) != -1 { return true; }
        let (back, flags, special) = { let ld = &self.map().lines[li]; (ld.backsector, ld.flags, ld.special) };
        if back.is_none() { return false; }
        let tm = self.g.tmthing.unwrap();
        let (tmflags, tmplayer) = { let m = self.mo(tm); (m.flags, m.player) };
        if tmflags & MF_MISSILE == 0 {
            if flags & ML_BLOCKING != 0 { return false; }
            if tmplayer.is_none() && flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        self.line_opening(li);
        if self.g.opentop < self.g.tmceilingz { self.g.tmceilingz = self.g.opentop; self.g.ceilingline = Some(li); }
        if self.g.openbottom > self.g.tmfloorz { self.g.tmfloorz = self.g.openbottom; }
        if self.g.lowfloor < self.g.tmdropoff { self.g.tmdropoff = self.g.lowfloor; }
        if special != 0 { self.add_spechit(li); }
        true
    }

    /// Iterate the objects of a cell; f returns false to stop. Returns false if stopped.
    fn block_things_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, MobjId) -> bool) -> bool {
        let mut cur = self.blocklinks_head(x, y);
        while let Some(id) = cur {
            if !f(self, id) { return false; }
            cur = self.mo(id).bnext;
        }
        true
    }

    fn block_lines_iterator(&mut self, x: i32, y: i32, f: &mut dyn FnMut(&mut Game, usize) -> bool) -> bool {
        let lines = self.block_lines(x, y);
        for li in lines {
            let vc = self.g.validcount;
            if self.map().lines[li].validcount == vc { continue; }
            self.map_mut().lines[li].validcount = vc;
            if !f(self, li) { return false; }
        }
        true
    }

    /// Position check (05 §3). Returns true if the place is free.
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.g.tmthing = Some(thing);
        let (flags, radius) = { let m = self.mo(thing); (m.flags, m.radius) };
        self.g.tmflags = flags;
        self.g.tmx = x; self.g.tmy = y;
        self.g.tmbbox = [y.wrapping_add(radius), y.wrapping_sub(radius), x.wrapping_sub(radius), x.wrapping_add(radius)];
        let sec = self.map().sector_at(x, y);
        self.g.ceilingline = None;
        let (f, c) = { let s = &self.map().sectors[sec]; (s.floorheight, s.ceilingheight) };
        self.g.tmfloorz = f; self.g.tmdropoff = f; self.g.tmceilingz = c;
        self.g.validcount = self.g.validcount.wrapping_add(1);
        self.g.numspechit = 0;
        if flags & MF_NO_CLIPPING != 0 { return true; }
        let (ox, oy) = (self.map().bmaporgx, self.map().bmaporgy);
        let bb = self.g.tmbbox;
        let xl = (bb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (bb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (bb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (bb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_check_thing(t)) { return false; }
            }
        }
        let xl = (bb[BOXLEFT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let xh = (bb[BOXRIGHT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let yl = (bb[BOXBOTTOM].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let yh = (bb[BOXTOP].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, l| g.pit_check_line(l)) { return false; }
            }
        }
        true
    }

    /// Attempt to move (05 §4). Returns true on success.
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.g.floatok = false;
        if !self.check_position(thing, x, y) { return false; }
        let (flags, height, z) = { let m = self.mo(thing); (m.flags, m.height, m.z) };
        if flags & MF_NO_CLIPPING == 0 {
            if self.g.tmceilingz.wrapping_sub(self.g.tmfloorz) < height { return false; }
            self.g.floatok = true;
            if flags & MF_TELEPORTING == 0 && self.g.tmceilingz.wrapping_sub(z) < height { return false; }
            if flags & MF_TELEPORTING == 0 && self.g.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT { return false; }
            if flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.g.tmfloorz.wrapping_sub(self.g.tmdropoff) > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = { let m = self.mo(thing); (m.x, m.y) };
        {
            let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
            let m = self.mo_mut(thing);
            m.floorz = fz; m.ceilingz = cz; m.x = x; m.y = y;
        }
        self.set_thing_position(thing);
        if flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            loop {
                let n = self.g.numspechit;
                self.g.numspechit = n - 1;
                if n <= 0 { break; }
                let li = self.g.spechit[(n - 1) as usize];
                let (tx, ty) = { let m = self.mo(thing); (m.x, m.y) };
                let side = point_on_line_side(tx, ty, self.map(), li);
                let oldside = point_on_line_side(oldx, oldy, self.map(), li);
                if side != oldside && self.map().lines[li].special != 0 {
                    self.cross_special_line(li, oldside, thing);
                }
            }
        }
        true
    }

    // ---- teleport placement (05 §5) ----
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.g.tmthing = Some(thing);
        let (flags, radius) = { let m = self.mo(thing); (m.flags, m.radius) };
        self.g.tmflags = flags;
        self.g.tmx = x; self.g.tmy = y;
        self.g.tmbbox = [y.wrapping_add(radius), y.wrapping_sub(radius), x.wrapping_sub(radius), x.wrapping_add(radius)];
        let sec = self.map().sector_at(x, y);
        self.g.ceilingline = None;
        let (f, c) = { let s = &self.map().sectors[sec]; (s.floorheight, s.ceilingheight) };
        self.g.tmfloorz = f; self.g.tmdropoff = f; self.g.tmceilingz = c;
        self.g.validcount = self.g.validcount.wrapping_add(1);
        self.g.numspechit = 0;
        let (ox, oy) = (self.map().bmaporgx, self.map().bmaporgy);
        let bb = self.g.tmbbox;
        let xl = (bb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (bb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (bb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (bb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.block_things_iterator(bx, by, &mut |g, t| {
                    let tm = g.g.tmthing.unwrap();
                    let (tf, tx, ty, tr) = { let m = g.mo(t); (m.flags, m.x, m.y, m.radius) };
                    if tf & MF_SHOOTABLE == 0 { return true; }
                    let blockdist = tr.wrapping_add(g.mo(tm).radius);
                    if (tx.wrapping_sub(g.g.tmx)).wrapping_abs() >= blockdist || (ty.wrapping_sub(g.g.tmy)).wrapping_abs() >= blockdist { return true; }
                    if t == tm { return true; }
                    if g.mo(tm).player.is_none() && g.gamemap != 30 { return false; }
                    g.damage_mobj(t, Some(tm), Some(tm), 10000);
                    true
                });
                if !ok { return false; }
            }
        }
        self.unset_thing_position(thing);
        let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
        { let m = self.mo_mut(thing); m.floorz = fz; m.ceilingz = cz; m.x = x; m.y = y; }
        self.set_thing_position(thing);
        true
    }

    // ---- traces (05 §7) ----

    fn add_intercept(&mut self, frac: Fixed, kind: InterceptKind) {
        self.g.intercepts.push(Intercept { frac, kind });
        let n = self.g.intercepts.len();
        if n > 130 {
            let k = match kind { InterceptKind::Line(_) => 1, InterceptKind::Thing(_) => 0 };
            let low = (frac as u32 & 0xffff) as i16 as i16;
            let high = ((frac as u32) >> 16) as i16;
            match n {
                131 => self.g.openbottom = k,
                143 => self.g.bulletslope = k,
                145 => {
                    self.playerstarts[0].angle = low; self.playerstarts[0].typ = high; self.playerstarts[0].options = k as i16;
                    self.playerstarts[1].x = 0;
                }
                146 => {
                    self.playerstarts[1].typ = low; self.playerstarts[1].options = high;
                    self.playerstarts[2].x = k as i16; self.playerstarts[2].y = 0;
                }
                147 => {
                    self.playerstarts[2].options = low;
                    self.playerstarts[3].x = high; self.playerstarts[3].y = k as i16; self.playerstarts[3].angle = 0;
                }
                148 => self.map_mut().bmapwidth = k,
                149 => { self.map_mut().bmaporgx = frac; self.map_mut().bmaporgy = k; }
                150 => self.map_mut().bmapheight = frac,
                _ => {}
            }
        }
    }

    fn pit_add_line_intercepts(&mut self, li: usize) -> bool {
        let trace = self.g.trace;
        let (s1, s2);
        {
            let map = self.map();
            let ld = &map.lines[li];
            if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
                let v1 = map.vertexes[ld.v1]; let v2 = map.vertexes[ld.v2];
                s1 = point_on_divline_side(v1.x, v1.y, &trace);
                s2 = point_on_divline_side(v2.x, v2.y, &trace);
            } else {
                s1 = point_on_line_side(trace.x, trace.y, map, li);
                s2 = point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), map, li);
            }
        }
        if s1 == s2 { return true; }
        let dl = make_divline(self.map(), li);
        let frac = intercept_vector(&trace, &dl);
        if frac < 0 { return true; }
        self.add_intercept(frac, InterceptKind::Line(li));
        true
    }

    fn pit_add_thing_intercepts(&mut self, t: MobjId) -> bool {
        let trace = self.g.trace;
        let (x, y, r) = { let m = self.mo(t); (m.x, m.y, m.radius) };
        let tracepositive = (trace.dx ^ trace.dy) > 0;
        let (x1, y1, x2, y2) = if tracepositive {
            (x.wrapping_sub(r), y.wrapping_add(r), x.wrapping_add(r), y.wrapping_sub(r))
        } else {
            (x.wrapping_sub(r), y.wrapping_sub(r), x.wrapping_add(r), y.wrapping_add(r))
        };
        let s1 = point_on_divline_side(x1, y1, &trace);
        let s2 = point_on_divline_side(x2, y2, &trace);
        if s1 == s2 { return true; }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&trace, &dl);
        if frac < 0 { return true; }
        self.add_intercept(frac, InterceptKind::Thing(t));
        true
    }

    fn traverse_intercepts(&mut self, func: TraverseFn, maxfrac: Fixed) -> bool {
        let count = self.g.intercepts.len();
        for _ in 0..count {
            let mut dist = i32::MAX;
            let mut best = None;
            for (i, ic) in self.g.intercepts.iter().enumerate() {
                if ic.frac < dist { dist = ic.frac; best = Some(i); }
            }
            if dist > maxfrac { return true; }
            let Some(bi) = best else { return true };
            let ic = self.g.intercepts[bi];
            let cont = match func {
                TraverseFn::Slide => self.ptr_slide_traverse(ic),
                TraverseFn::Aim => self.ptr_aim_traverse(ic),
                TraverseFn::Shoot => self.ptr_shoot_traverse(ic),
                TraverseFn::Use => self.ptr_use_traverse(ic),
            };
            if !cont { return false; }
            self.g.intercepts[bi].frac = i32::MAX;
        }
        true
    }

    /// Trace from (x1,y1) to (x2,y2) (05 §7).
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, x2: Fixed, y2: Fixed, flags: i32, func: TraverseFn) -> bool {
        self.g.validcount = self.g.validcount.wrapping_add(1);
        self.g.intercepts.clear();
        let (ox, oy) = (self.map().bmaporgx, self.map().bmaporgy);
        if (x1.wrapping_sub(ox)) & (128 * FRACUNIT - 1) == 0 { x1 = x1.wrapping_add(FRACUNIT); }
        if (y1.wrapping_sub(oy)) & (128 * FRACUNIT - 1) == 0 { y1 = y1.wrapping_add(FRACUNIT); }
        self.g.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(ox); let y1 = y1.wrapping_sub(oy);
        let xt1 = x1 >> MAPBLOCKSHIFT; let yt1 = y1 >> MAPBLOCKSHIFT;
        let x2 = x2.wrapping_sub(ox); let y2 = y2.wrapping_sub(oy);
        let xt2 = x2 >> MAPBLOCKSHIFT; let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial_x, ystep);
        if xt2 > xt1 {
            mapxstep = 1; partial_x = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1; partial_x = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else { mapxstep = 0; partial_x = FRACUNIT; ystep = 256 * FRACUNIT; }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial_x, ystep));
        let (mapystep, partial_y, xstep);
        if yt2 > yt1 {
            mapystep = 1; partial_y = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1; partial_y = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else { mapystep = 0; partial_y = FRACUNIT; xstep = 256 * FRACUNIT; }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial_y, xstep));
        let mut mapx = xt1; let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_iterator(mapx, mapy, &mut |g, l| g.pit_add_line_intercepts(l)) { return false; }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, &mut |g, t| g.pit_add_thing_intercepts(t)) { return false; }
            }
            if mapx == xt2 && mapy == yt2 { break; }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        self.traverse_intercepts(func, FRACUNIT)
    }

    // ---- sliding (05 §6) ----

    fn hit_slide_line(&mut self, li: usize) {
        let mo = self.g.slidemo.unwrap();
        let st = self.map().lines[li].slopetype;
        if st == SlopeType::Horizontal { self.g.tmymove = 0; return; }
        if st == SlopeType::Vertical { self.g.tmxmove = 0; return; }
        let (mx, my) = { let m = self.mo(mo); (m.x, m.y) };
        let side = point_on_line_side(mx, my, self.map(), li);
        let (dx, dy) = { let l = &self.map().lines[li]; (l.dx, l.dy) };
        let mut lineangle = point_to_angle2(0, 0, dx, dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle2(0, 0, self.g.tmxmove, self.g.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 { deltaangle = deltaangle.wrapping_add(ANG180); }
        let la = fine(lineangle); let da = fine(deltaangle);
        let movelen = approx_distance(self.g.tmxmove, self.g.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.g.tmxmove = fixed_mul(newlen, finecosine(la));
        self.g.tmymove = fixed_mul(newlen, finesine(la));
    }

    fn ptr_slide_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { crate::fatal("PTR_SlideTraverse: not a line?") };
        let mo = self.g.slidemo.unwrap();
        let isblocking;
        if self.map().lines[li].flags & ML_TWOSIDED == 0 {
            let (mx, my) = { let m = self.mo(mo); (m.x, m.y) };
            if point_on_line_side(mx, my, self.map(), li) != 0 { return true; }
            isblocking = true;
        } else {
            self.line_opening(li);
            let (h, z) = { let m = self.mo(mo); (m.height, m.z) };
            isblocking = self.g.openrange < h || self.g.opentop.wrapping_sub(z) < h || self.g.openbottom.wrapping_sub(z) > 24 * FRACUNIT;
            if !isblocking { return true; }
        }
        if ic.frac < self.g.bestslidefrac {
            self.g.secondslidefrac = self.g.bestslidefrac;
            self.g.secondslideline = self.g.bestslideline;
            self.g.bestslidefrac = ic.frac;
            self.g.bestslideline = Some(li);
        }
        false
    }

    pub fn slide_move(&mut self, mo: MobjId) {
        self.g.slidemo = Some(mo);
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 { self.stairstep(mo); return; }
            let (x, y, r, momx, momy) = { let m = self.mo(mo); (m.x, m.y, m.radius, m.momx, m.momy) };
            let (leadx, trailx) = if momx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if momy > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.g.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, TraverseFn::Slide);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, TraverseFn::Slide);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), PT_ADDLINES, TraverseFn::Slide);
            if self.g.bestslidefrac == FRACUNIT + 1 { self.stairstep(mo); return; }
            self.g.bestslidefrac = self.g.bestslidefrac.wrapping_sub(0x800);
            if self.g.bestslidefrac > 0 {
                let newx = fixed_mul(momx, self.g.bestslidefrac);
                let newy = fixed_mul(momy, self.g.bestslidefrac);
                let (x, y) = { let m = self.mo(mo); (m.x, m.y) };
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) { self.stairstep(mo); return; }
            }
            self.g.bestslidefrac = FRACUNIT - (self.g.bestslidefrac.wrapping_add(0x800));
            if self.g.bestslidefrac > FRACUNIT { self.g.bestslidefrac = FRACUNIT; }
            if self.g.bestslidefrac <= 0 { return; }
            let (momx, momy) = { let m = self.mo(mo); (m.momx, m.momy) };
            self.g.tmxmove = fixed_mul(momx, self.g.bestslidefrac);
            self.g.tmymove = fixed_mul(momy, self.g.bestslidefrac);
            let bl = self.g.bestslideline.unwrap();
            self.hit_slide_line(bl);
            let (tx, ty) = (self.g.tmxmove, self.g.tmymove);
            { let m = self.mo_mut(mo); m.momx = tx; m.momy = ty; }
            let (x, y) = { let m = self.mo(mo); (m.x, m.y) };
            if !self.try_move(mo, x.wrapping_add(tx), y.wrapping_add(ty)) { continue; }
            return;
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let (x, y, momx, momy) = { let m = self.mo(mo); (m.x, m.y, m.momx, m.momy) };
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = { let m = self.mo(mo); (m.x, m.y) };
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    // ---- aiming and shooting (05 §8, §9) ----

    fn ptr_aim_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                if self.map().lines[li].flags & ML_TWOSIDED == 0 { return false; }
                self.line_opening(li);
                if self.g.openbottom >= self.g.opentop { return false; }
                let dist = fixed_mul(self.g.attackrange, ic.frac);
                let (front, back) = { let l = &self.map().lines[li]; (l.frontsector, l.backsector) };
                let (ff, fc) = { let s = &self.map().sectors[front]; (s.floorheight, s.ceilingheight) };
                let (bf, bc) = match back { Some(b) => { let s = &self.map().sectors[b]; (s.floorheight, s.ceilingheight) } None => (ff.wrapping_add(1), fc.wrapping_add(1)) };
                if back.is_none() || ff != bf {
                    let slope = fixed_div(self.g.openbottom.wrapping_sub(self.g.shootz), dist);
                    if slope > self.g.bottomslope { self.g.bottomslope = slope; }
                }
                if back.is_none() || fc != bc {
                    let slope = fixed_div(self.g.opentop.wrapping_sub(self.g.shootz), dist);
                    if slope < self.g.topslope { self.g.topslope = slope; }
                }
                if self.g.topslope <= self.g.bottomslope { return false; }
                true
            }
            InterceptKind::Thing(th) => {
                if Some(th) == self.g.shootthing { return true; }
                let (flags, z, h) = { let m = self.mo(th); (m.flags, m.z, m.height) };
                if flags & MF_SHOOTABLE == 0 { return true; }
                let dist = fixed_mul(self.g.attackrange, ic.frac);
                let mut thingtopslope = fixed_div(z.wrapping_add(h).wrapping_sub(self.g.shootz), dist);
                if thingtopslope < self.g.bottomslope { return true; }
                let mut thingbottomslope = fixed_div(z.wrapping_sub(self.g.shootz), dist);
                if thingbottomslope > self.g.topslope { return true; }
                if thingtopslope > self.g.topslope { thingtopslope = self.g.topslope; }
                if thingbottomslope < self.g.bottomslope { thingbottomslope = self.g.bottomslope; }
                self.g.aimslope = (thingtopslope.wrapping_add(thingbottomslope)) / 2;
                self.g.linetarget = Some(th);
                false
            }
        }
    }

    fn shooter_vals(&self, t1: Option<MobjId>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 { Some(t) => { let m = self.mo(t); (m.x, m.y, m.z, m.height) } None => (0, 0, 0, 0) }
    }

    /// Aim (05 §8). Returns the slope.
    pub fn aim_line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let a = fine(angle);
        self.g.shootthing = t1;
        let (x, y, z, h) = self.shooter_vals(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.g.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.g.topslope = 100 * FRACUNIT / 160;
        self.g.bottomslope = -100 * FRACUNIT / 160;
        self.g.attackrange = distance;
        self.g.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TraverseFn::Aim);
        if self.g.linetarget.is_some() { self.g.aimslope } else { 0 }
    }

    fn ptr_shoot_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                let special = self.map().lines[li].special;
                if special != 0 { if let Some(st) = self.g.shootthing { self.shoot_special_line(st, li); } }
                let mut hit = self.map().lines[li].flags & ML_TWOSIDED == 0;
                if !hit {
                    self.line_opening(li);
                    let dist = fixed_mul(self.g.attackrange, ic.frac);
                    let (front, back) = { let l = &self.map().lines[li]; (l.frontsector, l.backsector) };
                    let (ff, fc) = { let s = &self.map().sectors[front]; (s.floorheight, s.ceilingheight) };
                    let (bf, bc, nb) = match back { Some(b) => { let s = &self.map().sectors[b]; (s.floorheight, s.ceilingheight, false) } None => (0, 0, true) };
                    if nb || ff != bf {
                        let slope = fixed_div(self.g.openbottom.wrapping_sub(self.g.shootz), dist);
                        if slope > self.g.aimslope { hit = true; }
                    }
                    if !hit && (nb || fc != bc) {
                        let slope = fixed_div(self.g.opentop.wrapping_sub(self.g.shootz), dist);
                        if slope < self.g.aimslope { hit = true; }
                    }
                    if !hit { return true; }
                }
                // hit line
                let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.g.attackrange));
                let t = self.g.trace;
                let x = t.x.wrapping_add(fixed_mul(t.dx, frac));
                let y = t.y.wrapping_add(fixed_mul(t.dy, frac));
                let z = self.g.shootz.wrapping_add(fixed_mul(self.g.aimslope, fixed_mul(frac, self.g.attackrange)));
                let skyflat = self.assets.skyflatnum;
                let (front, back) = { let l = &self.map().lines[li]; (l.frontsector, l.backsector) };
                let fs = &self.map().sectors[front];
                if fs.ceilingpic == skyflat {
                    if z > fs.ceilingheight { return false; }
                    if let Some(b) = back { if self.map().sectors[b].ceilingpic == skyflat { return false; } }
                }
                self.spawn_puff(x, y, z);
                false
            }
            InterceptKind::Thing(th) => {
                if Some(th) == self.g.shootthing { return true; }
                let (flags, tz, th_h) = { let m = self.mo(th); (m.flags, m.z, m.height) };
                if flags & MF_SHOOTABLE == 0 { return true; }
                let dist = fixed_mul(self.g.attackrange, ic.frac);
                let thingtopslope = fixed_div(tz.wrapping_add(th_h).wrapping_sub(self.g.shootz), dist);
                if thingtopslope < self.g.aimslope { return true; }
                let thingbottomslope = fixed_div(tz.wrapping_sub(self.g.shootz), dist);
                if thingbottomslope > self.g.aimslope { return true; }
                let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.g.attackrange));
                let t = self.g.trace;
                let x = t.x.wrapping_add(fixed_mul(t.dx, frac));
                let y = t.y.wrapping_add(fixed_mul(t.dy, frac));
                let z = self.g.shootz.wrapping_add(fixed_mul(self.g.aimslope, fixed_mul(frac, self.g.attackrange)));
                let dmg = self.g.la_damage;
                if flags & MF_NO_BLOOD != 0 { self.spawn_puff(x, y, z); } else { self.spawn_blood(x, y, z, dmg); }
                if dmg != 0 { let st = self.g.shootthing; self.damage_mobj(th, st, st, dmg); }
                false
            }
        }
    }

    /// Shot (05 §9).
    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = fine(angle);
        self.g.shootthing = Some(t1);
        self.g.la_damage = damage;
        let (x, y, z, h) = { let m = self.mo(t1); (m.x, m.y, m.z, m.height) };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.g.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.g.attackrange = distance;
        self.g.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TraverseFn::Shoot);
    }

    // ---- using (05 §10) ----
    fn ptr_use_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        let user = self.g.usething.unwrap();
        if self.map().lines[li].special == 0 {
            self.line_opening(li);
            if self.g.openrange <= 0 {
                self.start_sound(Some(user), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let (x, y) = { let m = self.mo(user); (m.x, m.y) };
        let side = point_on_line_side(x, y, self.map(), li);
        self.use_special_line(user, li, side);
        false
    }

    pub fn use_lines(&mut self, player: usize) {
        let mo = self.players[player].mo.unwrap();
        self.g.usething = Some(mo);
        let (x, y, angle) = { let m = self.mo(mo); (m.x, m.y, m.angle) };
        let a = fine(angle);
        let x2 = x.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x, y, x2, y2, PT_ADDLINES, TraverseFn::Use);
    }

    // ---- blasts (05 §11) ----
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = (damage + (MAXRADIUS >> FRACBITS)) << FRACBITS;
        let _ = dist;
        let dist = damage << FRACBITS; // 13 §2 decision 6: no margin for the victims' size
        let (sx, sy) = { let m = self.mo(spot); (m.x, m.y) };
        let (ox, oy) = (self.map().bmaporgx, self.map().bmaporgy);
        let yh = (sy.wrapping_add(dist).wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let yl = (sy.wrapping_sub(dist).wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let xh = (sx.wrapping_add(dist).wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let xl = (sx.wrapping_sub(dist).wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        self.g.bombspot = Some(spot); self.g.bombsource = source; self.g.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, thing| {
                    let (flags, typ, tx, ty, tr) = { let m = g.mo(thing); (m.flags, m.typ, m.x, m.y, m.radius) };
                    if flags & MF_SHOOTABLE == 0 { return true; }
                    if typ == MT_CYBERDEMON || typ == MT_SPIDER_MASTERMIND { return true; }
                    let spot = g.g.bombspot.unwrap();
                    let (bx, by) = { let m = g.mo(spot); (m.x, m.y) };
                    let dx = (tx.wrapping_sub(bx)).wrapping_abs();
                    let dy = (ty.wrapping_sub(by)).wrapping_abs();
                    let mut d = if dx > dy { dx } else { dy };
                    d = (d.wrapping_sub(tr)) >> FRACBITS;
                    if d < 0 { d = 0; }
                    if d >= g.g.bombdamage { return true; }
                    if g.check_sight(thing, spot) {
                        let dmg = g.g.bombdamage - d;
                        let src = g.g.bombsource;
                        g.damage_mobj(thing, Some(spot), src, dmg);
                    }
                    true
                });
            }
        }
    }

    // ---- floors and ceilings that move (05 §12) ----
    fn pit_change_sector(&mut self, thing: MobjId) -> bool {
        // height clip
        let onfloor = { let m = self.mo(thing); m.z == m.floorz };
        let (x, y) = { let m = self.mo(thing); (m.x, m.y) };
        self.check_position(thing, x, y);
        let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
        let fits = {
            let m = self.mo_mut(thing);
            m.floorz = fz; m.ceilingz = cz;
            if onfloor { m.z = m.floorz; } else if m.z.wrapping_add(m.height) > m.ceilingz { m.z = m.ceilingz.wrapping_sub(m.height); }
            m.ceilingz.wrapping_sub(m.floorz) >= m.height
        };
        if fits { return true; }
        let (health, flags) = { let m = self.mo(thing); (m.health, m.flags) };
        if health <= 0 {
            self.set_mobj_state(thing, crate::game::mobj::S_GIBS);
            let m = self.mo_mut(thing);
            m.flags &= !MF_SOLID; m.height = 0; m.radius = 0;
            return true;
        }
        if flags & MF_DROPPED != 0 { self.remove_mobj(thing); return true; }
        if flags & MF_SHOOTABLE == 0 { return true; }
        self.g.nofit = true;
        if self.g.crushchange && self.lvl().leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let (x, y, z, h) = { let m = self.mo(thing); (m.x, m.y, m.z, m.height) };
            let mo = self.spawn_mobj(x, y, z.wrapping_add(h / 2), MT_BLOOD);
            let a = self.rng.spread(12);
            self.mo_mut(mo).momx = a;
            let b = self.rng.spread(12);
            self.mo_mut(mo).momy = b;
        }
        true
    }

    /// Squeeze check for a sector (05 §12). Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.g.nofit = false;
        self.g.crushchange = crunch;
        let prev = self.g.in_change_sector;
        self.g.in_change_sector = true;
        let bb = self.map().sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_change_sector(t));
            }
        }
        self.g.in_change_sector = prev;
        self.g.nofit
    }

    // ---- sight (05 §13) ----
    fn sight_divline_side(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
        if node.dx == 0 {
            if x == node.x { return 2; }
            return if x <= node.x { (node.dy > 0) as i32 } else { (node.dy < 0) as i32 };
        }
        if node.dy == 0 {
            if x == node.y { return 2; }
            return if y <= node.y { (node.dx < 0) as i32 } else { (node.dx > 0) as i32 };
        }
        let dx = x.wrapping_sub(node.x); let dy = y.wrapping_sub(node.y);
        let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
        let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
        if right < left { 0 } else if left == right { 2 } else { 1 }
    }

    fn cross_subsector(&mut self, num: usize) -> bool {
        let (first, count) = { let s = &self.map().subsectors[num]; (s.firstline, s.numlines) };
        for i in 0..count {
            let seg = &self.map().segs[first + i];
            let li = seg.linedef;
            let vc = self.g.validcount;
            if self.map().lines[li].validcount == vc { continue; }
            self.map_mut().lines[li].validcount = vc;
            let map = self.map();
            let line = &map.lines[li];
            let v1 = map.vertexes[line.v1]; let v2 = map.vertexes[line.v2];
            let strace = self.g.strace;
            let s1 = Self::sight_divline_side(v1.x, v1.y, &strace);
            let s2 = Self::sight_divline_side(v2.x, v2.y, &strace);
            if s1 == s2 { continue; }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = Self::sight_divline_side(strace.x, strace.y, &divl);
            let s2 = Self::sight_divline_side(self.g.t2x, self.g.t2y, &divl);
            if s1 == s2 { continue; }
            if line.backsector.is_none() { return false; }
            if line.flags & ML_TWOSIDED == 0 { return false; }
            let (ffh, fch) = (map.sectors[line.frontsector].floorheight, map.sectors[line.frontsector].ceilingheight);
            let bs = line.backsector.unwrap();
            let (bfh, bch) = (map.sectors[bs].floorheight, map.sectors[bs].ceilingheight);
            struct H { floorheight: Fixed, ceilingheight: Fixed }
            let front = H { floorheight: ffh, ceilingheight: fch };
            let back = H { floorheight: bfh, ceilingheight: bch };
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight { continue; }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop { return false; }
            let frac = intercept_vector(&strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.g.sightzstart), frac);
                if slope > self.g.s_bottomslope { self.g.s_bottomslope = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.g.sightzstart), frac);
                if slope < self.g.s_topslope { self.g.s_topslope = slope; }
            }
            if self.g.s_topslope <= self.g.s_bottomslope { return false; }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: u16) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xffff { return self.cross_subsector(0); }
            return self.cross_subsector((bspnum & !NF_SUBSECTOR) as usize);
        }
        let (nd, children) = { let n = &self.map().nodes[bspnum as usize]; (DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy }, n.children) };
        let strace = self.g.strace;
        let mut side = Self::sight_divline_side(strace.x, strace.y, &nd);
        if side == 2 { side = 0; }
        if !self.cross_bsp_node(children[side as usize]) { return false; }
        if side == Self::sight_divline_side(self.g.t2x, self.g.t2y, &nd) { return true; }
        self.cross_bsp_node(children[(side ^ 1) as usize])
    }

    /// Can t1 see t2 (05 §13)?
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let (s1, s2) = {
            let map = self.map();
            (map.subsectors[self.mo(t1).subsector].sector, map.subsectors[self.mo(t2).subsector].sector)
        };
        let ns = self.map().numsectors();
        let pnum = s1 * ns + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1 << (pnum & 7);
        let rej = self.map().reject.get(bytenum).copied().unwrap_or(0);
        if rej & bitnum != 0 { return false; }
        self.g.validcount = self.g.validcount.wrapping_add(1);
        let (x1, y1, z1, h1) = { let m = self.mo(t1); (m.x, m.y, m.z, m.height) };
        let (x2, y2, z2, h2) = { let m = self.mo(t2); (m.x, m.y, m.z, m.height) };
        self.g.sightzstart = z1.wrapping_add(h1).wrapping_sub(h1 >> 2);
        self.g.s_topslope = z2.wrapping_add(h2).wrapping_sub(self.g.sightzstart);
        self.g.s_bottomslope = z2.wrapping_sub(self.g.sightzstart);
        self.g.strace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        self.g.t2x = x2; self.g.t2y = y2;
        if self.map().nodes.is_empty() { return self.cross_subsector(0); }
        let root = (self.map().nodes.len() - 1) as u16;
        self.cross_bsp_node(root)
    }
}
