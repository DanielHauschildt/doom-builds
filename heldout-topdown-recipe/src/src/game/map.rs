//! Movement, collision, traces, aiming, shots, use, blasts and moving sectors (chapter 05).
use super::data::{mt, sfx, st};
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::{Divline, Game, Intercept};

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trav {
    Aim,
    Shoot,
    Use,
    Slide,
}

/// Values of one aim or shot.
#[derive(Clone, Copy, Default)]
pub struct ShotCtx {
    pub shooter: Option<MobjId>,
    pub shootz: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub aimslope: Fixed,
    pub damage: i32,
    pub usething: MobjId,
    pub slidemo: MobjId,
    pub bestslidefrac: Fixed,
    pub bestslideline: Option<usize>,
}

pub fn divline_side(x: Fixed, y: Fixed, line: &Divline) -> i32 {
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

/// Crossing fraction (chapter 05 §1.4): where `v1` crosses the trace `v2`.
pub fn intercept_vector(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    // ---------------------------------------------------------------- helpers
    pub fn line_divline(&self, ld: usize) -> Divline {
        let l = &self.map.lines[ld];
        let v = self.map.vertexes[l.v1];
        Divline { x: v.x, y: v.y, dx: l.dx, dy: l.dy }
    }

    /// The opening of a line (chapter 05 §1.5); sets the last opening.
    pub fn line_opening(&mut self, ld: usize) {
        let l = &self.map.lines[ld];
        if l.sidenum[1] == -1 {
            self.tm.openrange = 0;
            return;
        }
        let front = &self.map.sectors[l.frontsector];
        let back = &self.map.sectors[l.backsector.unwrap_or(l.frontsector)];
        self.tm.opentop = front.ceilingheight.min(back.ceilingheight);
        self.tm.openbottom = front.floorheight.max(back.floorheight);
        self.tm.lowfloor = front.floorheight.min(back.floorheight);
        self.tm.openrange = self.tm.opentop.wrapping_sub(self.tm.openbottom);
    }

    pub fn box_on_line_side(&self, tmbox: &[Fixed; 4], ld: usize) -> i32 {
        let l = &self.map.lines[ld];
        let v1 = self.map.vertexes[l.v1];
        let (mut p1, mut p2);
        match l.slopetype {
            SlopeType::Horizontal => {
                p1 = (tmbox[BOXTOP] > v1.y) as i32;
                p2 = (tmbox[BOXBOTTOM] > v1.y) as i32;
                if l.dx < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            SlopeType::Vertical => {
                p1 = (tmbox[BOXRIGHT] < v1.x) as i32;
                p2 = (tmbox[BOXLEFT] < v1.x) as i32;
                if l.dy < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            SlopeType::Positive => {
                p1 = self.map.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld);
                p2 = self.map.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
            }
            SlopeType::Negative => {
                p1 = self.map.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
                p2 = self.map.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
            }
        }
        if p1 == p2 {
            p1
        } else {
            -1
        }
    }

    /// The lines of a cell, as stored (with the leading 0).
    pub fn cell_lines(&self, x: i32, y: i32) -> Vec<usize> {
        let mut v = Vec::new();
        if x < 0 || y < 0 || x >= self.map.bmapwidth || y >= self.map.bmapheight {
            return v;
        }
        let idx = 4 + (y * self.map.bmapwidth + x) as usize;
        if idx >= self.map.blockmap.len() {
            return v;
        }
        let mut off = self.map.blockmap[idx] as u16 as usize;
        while off < self.map.blockmap.len() {
            let n = self.map.blockmap[off];
            if n == -1 {
                break;
            }
            let li = n as u16 as usize;
            if li < self.map.lines.len() {
                v.push(li);
            }
            off += 1;
        }
        v
    }

    pub fn cell_head(&self, x: i32, y: i32) -> Option<MobjId> {
        if x < 0 || y < 0 || x >= self.map.bmapwidth || y >= self.map.bmapheight {
            return None;
        }
        let idx = (y * self.map.bmapwidth + x) as usize;
        if idx >= self.map.blocklinks.len() {
            return None;
        }
        self.map.blocklinks[idx]
    }

    // ---------------------------------------------------------------- position check
    fn add_spechit(&mut self, ld: usize) {
        let n = self.tm.numspechit;
        if n >= 0 && (n as usize) < self.tm.spechit.len() {
            self.tm.spechit[n as usize] = ld;
        } else {
            self.tm.spechit.push(ld);
        }
        self.tm.numspechit += 1;
        // chapter 05 §14.1
        let k = self.tm.numspechit;
        if k >= 9 {
            let val = 0x01C0_9C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match k {
                9 => self.tm.bbox[BOXTOP] = val,
                10 => self.tm.bbox[BOXBOTTOM] = val,
                11 => self.tm.bbox[BOXLEFT] = val,
                12 => self.tm.bbox[BOXRIGHT] = val,
                13 => {
                    if self.tm.in_change_sector {
                        self.tm.crushchange = true;
                    }
                }
                14 => {
                    if self.tm.in_change_sector {
                        self.tm.nofit = false;
                    }
                }
                _ => {}
            }
        }
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let bb = self.tm.bbox;
        let l = &self.map.lines[ld];
        if bb[BOXRIGHT] <= l.bbox[BOXLEFT]
            || bb[BOXLEFT] >= l.bbox[BOXRIGHT]
            || bb[BOXTOP] <= l.bbox[BOXBOTTOM]
            || bb[BOXBOTTOM] >= l.bbox[BOXTOP]
        {
            return true;
        }
        if self.box_on_line_side(&bb, ld) != -1 {
            return true;
        }
        let l = &self.map.lines[ld];
        if l.backsector.is_none() {
            return false;
        }
        let thing = self.tm.thing.unwrap();
        if self.mobjs[thing].flags & MF_MISSILE == 0 {
            if l.flags as i32 & ML_BLOCKING != 0 {
                return false;
            }
            if self.mobjs[thing].player.is_none() && l.flags as i32 & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = l.special;
        self.line_opening(ld);
        if self.tm.opentop < self.tm.ceilingz {
            self.tm.ceilingz = self.tm.opentop;
            self.tm.ceilingline = Some(ld);
        }
        if self.tm.openbottom > self.tm.floorz {
            self.tm.floorz = self.tm.openbottom;
        }
        if self.tm.lowfloor < self.tm.dropoff {
            self.tm.dropoff = self.tm.lowfloor;
        }
        if special != 0 {
            self.add_spechit(ld);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let tmthing = self.tm.thing.unwrap();
        let t = &self.mobjs[thing];
        if t.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = &self.mobjs[tmthing];
        let blockdist = t.radius.wrapping_add(tm.radius);
        if t.x.wrapping_sub(self.tm.x).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tm.y).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tmthing {
            return true;
        }
        if tm.flags & MF_SKULLFLY != 0 {
            let dmg = (self.rng.p_random() % 8 + 1) * self.mobjinfo[tm.kind].damage;
            self.damage_mobj(thing, Some(tmthing), Some(tmthing), dmg);
            // the checked object may have changed by a check within the check
            let cur = self.tm.thing.unwrap();
            let m = &mut self.mobjs[cur];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let ss = self.mobjinfo[m.kind].spawnstate as usize;
            self.set_mobj_state(cur, ss);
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
                let sk = self.mobjs[src].kind;
                if sk == t.kind
                    || (sk == mt::HELL_KNIGHT && t.kind == mt::BARON)
                    || (sk == mt::BARON && t.kind == mt::HELL_KNIGHT)
                {
                    if thing == src {
                        return true;
                    }
                    if t.kind != mt::PLAYER {
                        return false;
                    }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 {
                return t.flags & MF_SOLID == 0;
            }
            let dmg = (self.rng.p_random() % 8 + 1) * self.mobjinfo[tm.kind].damage;
            let tgt = tm.target;
            self.damage_mobj(thing, Some(tmthing), tgt, dmg);
            return false;
        }
        if t.flags & MF_SPECIAL != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if self.tm.flags & MF_PICKUP != 0 {
                self.touch_special_thing(thing, tmthing);
            }
            return !solid;
        }
        t.flags & MF_SOLID == 0
    }

    /// Position check (chapter 05 §3).
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let r = self.mobjs[thing].radius;
        self.tm.thing = Some(thing);
        self.tm.flags = self.mobjs[thing].flags;
        self.tm.x = x;
        self.tm.y = y;
        self.tm.bbox[BOXTOP] = y.wrapping_add(r);
        self.tm.bbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tm.bbox[BOXRIGHT] = x.wrapping_add(r);
        self.tm.bbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.map.point_in_subsector(x, y);
        let sec = &self.map.sectors[self.map.subsectors[ss].sector];
        self.tm.ceilingline = None;
        self.tm.floorz = sec.floorheight;
        self.tm.dropoff = sec.floorheight;
        self.tm.ceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.tm.numspechit = 0;
        if self.tm.flags & MF_NOCLIP != 0 {
            return true;
        }
        let ox = self.map.bmaporgx;
        let oy = self.map.bmaporgy;
        let bb = self.tm.bbox;
        let xl = bb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> 23;
        let xh = bb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> 23;
        let yl = bb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> 23;
        let yh = bb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                let mut cur = self.cell_head(bx, by);
                while let Some(id) = cur {
                    if !self.pit_check_thing(id) {
                        return false;
                    }
                    cur = self.mobjs[id].bnext;
                }
            }
        }
        let xl = bb[BOXLEFT].wrapping_sub(ox) >> 23;
        let xh = bb[BOXRIGHT].wrapping_sub(ox) >> 23;
        let yl = bb[BOXBOTTOM].wrapping_sub(oy) >> 23;
        let yh = bb[BOXTOP].wrapping_sub(oy) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                for ld in self.cell_lines(bx, by) {
                    if self.map.lines[ld].validcount == self.validcount {
                        continue;
                    }
                    self.map.lines[ld].validcount = self.validcount;
                    if !self.pit_check_line(ld) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// An attempted move (chapter 05 §4).
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tm.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing];
        if m.flags & MF_NOCLIP == 0 {
            if self.tm.ceilingz.wrapping_sub(self.tm.floorz) < m.height {
                return false;
            }
            self.tm.floatok = true;
            if m.flags & MF_TELEPORT == 0 && self.tm.ceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & MF_TELEPORT == 0 && self.tm.floorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tm.floorz.wrapping_sub(self.tm.dropoff) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let oldx = self.mobjs[thing].x;
        let oldy = self.mobjs[thing].y;
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tm.floorz;
            m.ceilingz = self.tm.ceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.tm.numspechit;
                self.tm.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let idx = self.tm.numspechit;
                if idx < 0 || idx as usize >= self.tm.spechit.len() {
                    break;
                }
                let ld = self.tm.spechit[idx as usize];
                let (tx, ty) = (self.mobjs[thing].x, self.mobjs[thing].y);
                let side = self.map.point_on_line_side(tx, ty, ld);
                let oldside = self.map.point_on_line_side(oldx, oldy, ld);
                if side != oldside && self.map.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    /// Teleport placement (chapter 05 §5).
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let r = self.mobjs[thing].radius;
        self.tm.thing = Some(thing);
        self.tm.flags = self.mobjs[thing].flags;
        self.tm.x = x;
        self.tm.y = y;
        self.tm.bbox[BOXTOP] = y.wrapping_add(r);
        self.tm.bbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tm.bbox[BOXRIGHT] = x.wrapping_add(r);
        self.tm.bbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.map.point_in_subsector(x, y);
        let sec = &self.map.sectors[self.map.subsectors[ss].sector];
        self.tm.ceilingline = None;
        self.tm.floorz = sec.floorheight;
        self.tm.dropoff = sec.floorheight;
        self.tm.ceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.tm.numspechit = 0;
        let ox = self.map.bmaporgx;
        let oy = self.map.bmaporgy;
        let bb = self.tm.bbox;
        let xl = bb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> 23;
        let xh = bb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> 23;
        let yl = bb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> 23;
        let yh = bb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                let mut cur = self.cell_head(bx, by);
                while let Some(id) = cur {
                    // PIT_StompThing
                    let tmthing = self.tm.thing.unwrap();
                    let t = &self.mobjs[id];
                    let skip = t.flags & MF_SHOOTABLE == 0 || {
                        let bd = t.radius.wrapping_add(self.mobjs[tmthing].radius);
                        t.x.wrapping_sub(self.tm.x).wrapping_abs() >= bd
                            || t.y.wrapping_sub(self.tm.y).wrapping_abs() >= bd
                            || id == tmthing
                    };
                    if !skip {
                        if self.mobjs[tmthing].player.is_none() && self.gamemap != 30 {
                            return false;
                        }
                        self.damage_mobj(id, Some(tmthing), Some(tmthing), 10000);
                    }
                    cur = self.mobjs[id].bnext;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tm.floorz;
            m.ceilingz = self.tm.ceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ---------------------------------------------------------------- traces
    fn add_intercept(&mut self, ic: Intercept) {
        self.intercept_count += 1;
        let n = self.intercept_count;
        self.intercepts.push(ic);
        if n > 130 && !self.pure_trace {
            self.intercept_overflow(n, ic);
        }
    }

    fn intercept_overflow(&mut self, n: i32, ic: Intercept) {
        let kind = ic.isaline as i32;
        let frac = ic.frac;
        let low = (frac & 0xffff) as i16;
        let high = ((frac >> 16) & 0xffff) as i16;
        match n {
            131 => self.tm.openbottom = kind,
            143 => self.tm.bulletslope = kind,
            145 => {
                self.playerstarts[0].angle = low;
                self.playerstarts[0].kind = high;
                self.playerstarts[0].options = kind as i16;
                self.playerstarts[1].x = 0;
            }
            146 => {
                self.playerstarts[1].kind = low;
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
            148 => self.map.bmapwidth = kind,
            149 => {
                self.map.bmaporgx = frac;
                self.map.bmaporgy = kind;
            }
            150 => self.map.bmapheight = frac,
            _ => {}
        }
    }

    /// Collects the crossings of a trace (chapter 05 §7.1, §7.2) into self.intercepts.
    pub fn path_traverse(&mut self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, flags: i32) {
        self.validcount += 1;
        self.intercepts.clear();
        self.intercept_count = 0;
        let mut x1 = x1;
        let mut y1 = y1;
        let ox = self.map.bmaporgx;
        let oy = self.map.bmaporgy;
        if x1.wrapping_sub(ox) & (128 * FRACUNIT - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if y1.wrapping_sub(oy) & (128 * FRACUNIT - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(ox);
        let y1 = y1.wrapping_sub(oy);
        let xt1 = x1 >> 23;
        let yt1 = y1 >> 23;
        let x2 = x2.wrapping_sub(ox);
        let y2 = y2.wrapping_sub(oy);
        let xt2 = x2 >> 23;
        let yt2 = y2 >> 23;
        let (mapxstep, mut partial, ystep);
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
        let (mapystep, xstep);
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
            if flags & PT_ADDLINES != 0 {
                for ld in self.cell_lines(mapx, mapy) {
                    if self.map.lines[ld].validcount == self.validcount {
                        continue;
                    }
                    self.map.lines[ld].validcount = self.validcount;
                    self.add_line_intercept(ld);
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                let mut cur = self.cell_head(mapx, mapy);
                while let Some(id) = cur {
                    self.add_thing_intercept(id);
                    cur = self.mobjs[id].bnext;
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
    }

    fn add_line_intercept(&mut self, ld: usize) {
        let tr = self.trace;
        let (s1, s2);
        if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
            let l = &self.map.lines[ld];
            let v1 = self.map.vertexes[l.v1];
            let v2 = self.map.vertexes[l.v2];
            s1 = divline_side(v1.x, v1.y, &tr);
            s2 = divline_side(v2.x, v2.y, &tr);
        } else {
            s1 = self.map.point_on_line_side(tr.x, tr.y, ld);
            s2 = self.map.point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
        }
        if s1 == s2 {
            return;
        }
        let dl = self.line_divline(ld);
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return;
        }
        self.add_intercept(Intercept { frac, isaline: true, line: ld, thing: 0 });
    }

    fn add_thing_intercept(&mut self, id: MobjId) {
        let tr = self.trace;
        let t = &self.mobjs[id];
        let tracepositive = (tr.dx ^ tr.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = t.x.wrapping_sub(t.radius);
            y1 = t.y.wrapping_add(t.radius);
            x2 = t.x.wrapping_add(t.radius);
            y2 = t.y.wrapping_sub(t.radius);
        } else {
            x1 = t.x.wrapping_sub(t.radius);
            y1 = t.y.wrapping_sub(t.radius);
            x2 = t.x.wrapping_add(t.radius);
            y2 = t.y.wrapping_add(t.radius);
        }
        let s1 = divline_side(x1, y1, &tr);
        let s2 = divline_side(x2, y2, &tr);
        if s1 == s2 {
            return;
        }
        let dl = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return;
        }
        self.add_intercept(Intercept { frac, isaline: false, line: 0, thing: id });
    }

    /// Hands the crossings over by rising fraction (chapter 05 §7.3).
    fn traverse_intercepts(&mut self, trav: Trav, ctx: &mut ShotCtx) -> bool {
        let mut list = std::mem::take(&mut self.intercepts);
        // stable: equal fractions keep the order of finding
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by_key(|&i| list[i].frac);
        let mut result = true;
        for &i in &order {
            let ic = list[i];
            if ic.frac > FRACUNIT {
                break;
            }
            let go_on = match trav {
                Trav::Aim => self.ptr_aim(&ic, ctx),
                Trav::Shoot => self.ptr_shoot(&ic, ctx),
                Trav::Use => self.ptr_use(&ic, ctx),
                Trav::Slide => self.ptr_slide(&ic, ctx),
            };
            if !go_on {
                result = false;
                break;
            }
        }
        list.clear();
        self.intercepts = list;
        result
    }

    // ---------------------------------------------------------------- sliding
    fn ptr_slide(&mut self, ic: &Intercept, ctx: &mut ShotCtx) -> bool {
        let li = ic.line;
        let mo = ctx.slidemo;
        let blocking;
        if self.map.lines[li].flags as i32 & ML_TWOSIDED == 0 {
            if self.map.point_on_line_side(self.mobjs[mo].x, self.mobjs[mo].y, li) != 0 {
                return true;
            }
            blocking = true;
        } else {
            self.line_opening(li);
            let m = &self.mobjs[mo];
            blocking = self.tm.openrange < m.height
                || self.tm.opentop.wrapping_sub(m.z) < m.height
                || self.tm.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
        }
        if !blocking {
            return true;
        }
        if ic.frac < ctx.bestslidefrac {
            ctx.bestslidefrac = ic.frac;
            ctx.bestslideline = Some(li);
        }
        false
    }

    pub fn slide_move(&mut self, mo: MobjId) {
        let mut ctx = ShotCtx { slidemo: mo, ..Default::default() };
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let m = &self.mobjs[mo];
            let (leadx, trailx) = if m.momx > 0 {
                (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius))
            } else {
                (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius))
            };
            let (leady, traily) = if m.momy > 0 {
                (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius))
            } else {
                (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius))
            };
            let (mx, my) = (m.momx, m.momy);
            ctx.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES);
            self.traverse_intercepts(Trav::Slide, &mut ctx);
            self.path_traverse(trailx, leady, trailx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES);
            self.traverse_intercepts(Trav::Slide, &mut ctx);
            self.path_traverse(leadx, traily, leadx.wrapping_add(mx), traily.wrapping_add(my), PT_ADDLINES);
            self.traverse_intercepts(Trav::Slide, &mut ctx);
            if ctx.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            ctx.bestslidefrac -= 0x800;
            if ctx.bestslidefrac > 0 {
                let m = &self.mobjs[mo];
                let newx = fixed_mul(m.momx, ctx.bestslidefrac);
                let newy = fixed_mul(m.momy, ctx.bestslidefrac);
                let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                if !self.try_move(mo, tx, ty) {
                    self.stairstep(mo);
                    return;
                }
            }
            ctx.bestslidefrac = FRACUNIT - (ctx.bestslidefrac + 0x800);
            if ctx.bestslidefrac > FRACUNIT {
                ctx.bestslidefrac = FRACUNIT;
            }
            if ctx.bestslidefrac <= 0 {
                return;
            }
            let m = &self.mobjs[mo];
            let mut tmxmove = fixed_mul(m.momx, ctx.bestslidefrac);
            let mut tmymove = fixed_mul(m.momy, ctx.bestslidefrac);
            // hit slide line
            let ld = ctx.bestslideline.unwrap();
            let l = &self.map.lines[ld];
            match l.slopetype {
                SlopeType::Horizontal => tmymove = 0,
                SlopeType::Vertical => tmxmove = 0,
                _ => {
                    let side = self.map.point_on_line_side(m.x, m.y, ld);
                    let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
                    if side == 1 {
                        lineangle = lineangle.wrapping_add(ANG180);
                    }
                    let moveangle = point_to_angle2(0, 0, tmxmove, tmymove);
                    let mut deltaangle = moveangle.wrapping_sub(lineangle);
                    if deltaangle > ANG180 {
                        deltaangle = deltaangle.wrapping_add(ANG180);
                    }
                    let la = fine(lineangle);
                    let da = fine(deltaangle);
                    let movelen = approx_distance(tmxmove, tmymove);
                    let newlen = fixed_mul(movelen, finecosine(da));
                    tmxmove = fixed_mul(newlen, finecosine(la));
                    tmymove = fixed_mul(newlen, finesine(la));
                }
            }
            self.mobjs[mo].momx = tmxmove;
            self.mobjs[mo].momy = tmymove;
            let (tx, ty) = (self.mobjs[mo].x.wrapping_add(tmxmove), self.mobjs[mo].y.wrapping_add(tmymove));
            if self.try_move(mo, tx, ty) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    // ---------------------------------------------------------------- aiming and shots
    fn ptr_aim(&mut self, ic: &Intercept, ctx: &mut ShotCtx) -> bool {
        if ic.isaline {
            let li = ic.line;
            if self.map.lines[li].flags as i32 & ML_TWOSIDED == 0 {
                return false;
            }
            self.line_opening(li);
            if self.tm.openbottom >= self.tm.opentop {
                return false;
            }
            let dist = fixed_mul(self.tm.attackrange, ic.frac);
            let l = &self.map.lines[li];
            let front = &self.map.sectors[l.frontsector];
            let (floor_differs, ceil_differs) = match l.backsector {
                None => (true, true),
                Some(b) => {
                    let back = &self.map.sectors[b];
                    (front.floorheight != back.floorheight, front.ceilingheight != back.ceilingheight)
                }
            };
            if floor_differs {
                let slope = fixed_div(self.tm.openbottom.wrapping_sub(ctx.shootz), dist);
                if slope > ctx.bottomslope {
                    ctx.bottomslope = slope;
                }
            }
            if ceil_differs {
                let slope = fixed_div(self.tm.opentop.wrapping_sub(ctx.shootz), dist);
                if slope < ctx.topslope {
                    ctx.topslope = slope;
                }
            }
            if ctx.topslope <= ctx.bottomslope {
                return false;
            }
            return true;
        }
        let th = ic.thing;
        if Some(th) == ctx.shooter {
            return true;
        }
        let t = &self.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.tm.attackrange, ic.frac);
        let mut thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(ctx.shootz), dist);
        if thingtopslope < ctx.bottomslope {
            return true;
        }
        let mut thingbottomslope = fixed_div(t.z.wrapping_sub(ctx.shootz), dist);
        if thingbottomslope > ctx.topslope {
            return true;
        }
        if thingtopslope > ctx.topslope {
            thingtopslope = ctx.topslope;
        }
        if thingbottomslope < ctx.bottomslope {
            thingbottomslope = ctx.bottomslope;
        }
        ctx.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
        self.tm.linetarget = Some(th);
        false
    }

    fn shooter_vals(&self, t1: Option<MobjId>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => {
                let m = &self.mobjs[t];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        }
    }

    /// Aiming (chapter 05 §8). Returns the slope.
    pub fn aim_line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let (x, y, z, h) = self.shooter_vals(t1);
        self.aim_line_attack_from(t1, x, y, z, h, angle, distance)
    }

    pub fn aim_line_attack_from(
        &mut self,
        t1: Option<MobjId>,
        x: Fixed,
        y: Fixed,
        z: Fixed,
        h: Fixed,
        angle: Angle,
        distance: Fixed,
    ) -> Fixed {
        let a = fine(angle);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        let mut ctx = ShotCtx {
            shooter: t1,
            shootz: z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT),
            topslope: 100 * FRACUNIT / 160,
            bottomslope: -100 * FRACUNIT / 160,
            ..Default::default()
        };
        self.tm.attackrange = distance;
        self.tm.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS);
        self.traverse_intercepts(Trav::Aim, &mut ctx);
        if self.tm.linetarget.is_some() {
            ctx.aimslope
        } else {
            0
        }
    }

    fn ptr_shoot(&mut self, ic: &Intercept, ctx: &mut ShotCtx) -> bool {
        if ic.isaline {
            let li = ic.line;
            if self.map.lines[li].special != 0 {
                self.shoot_special_line(ctx.shooter, li);
            }
            let mut hit = false;
            if self.map.lines[li].flags as i32 & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                self.line_opening(li);
                let dist = fixed_mul(self.tm.attackrange, ic.frac);
                let l = &self.map.lines[li];
                let front = &self.map.sectors[l.frontsector];
                let (fd, cd) = match l.backsector {
                    None => (true, true),
                    Some(b) => {
                        let back = &self.map.sectors[b];
                        (front.floorheight != back.floorheight, front.ceilingheight != back.ceilingheight)
                    }
                };
                if fd {
                    let slope = fixed_div(self.tm.openbottom.wrapping_sub(ctx.shootz), dist);
                    if slope > ctx.aimslope {
                        hit = true;
                    }
                }
                if !hit && cd {
                    let slope = fixed_div(self.tm.opentop.wrapping_sub(ctx.shootz), dist);
                    if slope < ctx.aimslope {
                        hit = true;
                    }
                }
            }
            if !hit {
                return true;
            }
            let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.tm.attackrange));
            let tr = self.trace;
            let x = tr.x.wrapping_add(fixed_mul(tr.dx, frac));
            let y = tr.y.wrapping_add(fixed_mul(tr.dy, frac));
            let z = ctx.shootz.wrapping_add(fixed_mul(ctx.aimslope, fixed_mul(frac, self.tm.attackrange)));
            let l = &self.map.lines[li];
            let front = &self.map.sectors[l.frontsector];
            if front.ceilingpic == self.skyflatnum {
                if z > front.ceilingheight {
                    return false;
                }
                if let Some(b) = l.backsector {
                    if self.map.sectors[b].ceilingpic == self.skyflatnum {
                        return false;
                    }
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = ic.thing;
        if Some(th) == ctx.shooter {
            return true;
        }
        let t = &self.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.tm.attackrange, ic.frac);
        let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(ctx.shootz), dist);
        if thingtopslope < ctx.aimslope {
            return true;
        }
        let thingbottomslope = fixed_div(t.z.wrapping_sub(ctx.shootz), dist);
        if thingbottomslope > ctx.aimslope {
            return true;
        }
        let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.tm.attackrange));
        let tr = self.trace;
        let x = tr.x.wrapping_add(fixed_mul(tr.dx, frac));
        let y = tr.y.wrapping_add(fixed_mul(tr.dy, frac));
        let z = ctx.shootz.wrapping_add(fixed_mul(ctx.aimslope, fixed_mul(frac, self.tm.attackrange)));
        if self.mobjs[th].flags & MF_NOBLOOD != 0 {
            self.spawn_puff(x, y, z);
        } else {
            self.spawn_blood(x, y, z, ctx.damage);
        }
        if ctx.damage != 0 {
            self.damage_mobj(th, ctx.shooter, ctx.shooter, ctx.damage);
        }
        false
    }

    /// A shot (chapter 05 §9).
    pub fn line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let (x, y, z, h) = self.shooter_vals(t1);
        let a = fine(angle);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        let mut ctx = ShotCtx {
            shooter: t1,
            shootz: z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT),
            aimslope: slope,
            damage,
            ..Default::default()
        };
        self.tm.attackrange = distance;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS);
        self.traverse_intercepts(Trav::Shoot, &mut ctx);
    }

    // ---------------------------------------------------------------- use
    fn ptr_use(&mut self, ic: &Intercept, ctx: &mut ShotCtx) -> bool {
        let li = ic.line;
        if self.map.lines[li].special == 0 {
            self.line_opening(li);
            if self.tm.openrange <= 0 {
                self.start_sound_mobj(ctx.usething, sfx::NOWAY);
                return false;
            }
            return true;
        }
        let u = &self.mobjs[ctx.usething];
        let side = if self.map.point_on_line_side(u.x, u.y, li) == 1 { 1 } else { 0 };
        self.use_special_line(ctx.usething, li, side);
        false
    }

    pub fn use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let m = &self.mobjs[mo];
        let a = fine(m.angle);
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        let mut ctx = ShotCtx { usething: mo, ..Default::default() };
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES);
        self.traverse_intercepts(Trav::Use, &mut ctx);
    }

    // ---------------------------------------------------------------- blasts
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage.wrapping_add(MAXRADIUS).wrapping_shl(FRACBITS as u32);
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let ox = self.map.bmaporgx;
        let oy = self.map.bmaporgy;
        let yh = sy.wrapping_add(dist).wrapping_sub(oy) >> 23;
        let yl = sy.wrapping_sub(dist).wrapping_sub(oy) >> 23;
        let xh = sx.wrapping_add(dist).wrapping_sub(ox) >> 23;
        let xl = sx.wrapping_sub(dist).wrapping_sub(ox) >> 23;
        for y in yl..=yh {
            for x in xl..=xh {
                let mut cur = self.cell_head(x, y);
                while let Some(id) = cur {
                    let t = &self.mobjs[id];
                    if t.flags & MF_SHOOTABLE != 0 && t.kind != mt::CYBERDEMON && t.kind != mt::SPIDER_MASTERMIND {
                        let sp = &self.mobjs[spot];
                        let dx = t.x.wrapping_sub(sp.x).wrapping_abs();
                        let dy = t.y.wrapping_sub(sp.y).wrapping_abs();
                        let d = if dx > dy { dx } else { dy };
                        let mut d = d.wrapping_sub(t.radius) >> FRACBITS;
                        if d < 0 {
                            d = 0;
                        }
                        if d < damage && self.check_sight(id, spot) {
                            self.damage_mobj(id, Some(spot), source, damage - d);
                        }
                    }
                    cur = self.mobjs[id].bnext;
                }
            }
        }
    }

    // ---------------------------------------------------------------- squeeze check
    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let onfloor = self.mobjs[thing].z == self.mobjs[thing].floorz;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        self.check_position(thing, x, y);
        let m = &mut self.mobjs[thing];
        m.floorz = self.tm.floorz;
        m.ceilingz = self.tm.ceilingz;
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
        if self.mobjs[thing].health <= 0 {
            self.set_mobj_state(thing, st::CRUSHED_REMAINS);
            let m = &mut self.mobjs[thing];
            if self.gameversion != GameVersion::V1_2 {
                m.flags &= !MF_SOLID;
            }
            m.height = 0;
            m.radius = 0;
            return;
        }
        if self.mobjs[thing].flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return;
        }
        if self.mobjs[thing].flags & MF_SHOOTABLE == 0 {
            return;
        }
        self.tm.nofit = true;
        if self.tm.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, mt::BLOOD);
            let a = self.rng.p_spread(12);
            self.mobjs[mo].momx = a;
            let b = self.rng.p_spread(12);
            self.mobjs[mo].momy = b;
        }
    }

    /// The squeeze check (chapter 05 §12). Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        let outer = self.tm.in_change_sector;
        self.tm.nofit = false;
        self.tm.crushchange = crunch;
        self.tm.in_change_sector = true;
        let bb = self.map.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                let mut cur = self.cell_head(x, y);
                while let Some(id) = cur {
                    self.pit_change_sector(id);
                    cur = self.mobjs[id].bnext;
                }
            }
        }
        self.tm.in_change_sector = outer;
        self.tm.nofit
    }
}
