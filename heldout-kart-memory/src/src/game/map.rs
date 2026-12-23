//! Movement, collision and interaction (chapter 05).
use super::*;

pub const MAPBLOCKSIZE: Fixed = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;

#[derive(Default, Clone)]
pub struct TmState {
    pub thing: usize,
    pub flags: u32,
    pub x: Fixed,
    pub y: Fixed,
    pub bbox: [Fixed; 4],
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub dropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub block_thing: Option<usize>,
    pub floatok: bool,
    // slide
    pub bestslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub xmove: Fixed,
    pub ymove: Fixed,
    // line opening
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    // change sector
    pub nofit: bool,
    pub crushchange: bool,
    // traverse
    pub trace: DivLine,
    pub intercepts: Vec<Intercept>,
    /// racer-overlap exemption: ignore racers overlapping at the start
    pub kart_check: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub line: Option<usize>,
    pub thing: Option<usize>,
}

pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> usize {
    if l.dx == 0 {
        return if x <= l.v1.x { (l.dy > 0) as usize } else { (l.dy < 0) as usize };
    }
    if l.dy == 0 {
        return if y <= l.v1.y { (l.dx < 0) as usize } else { (l.dx > 0) as usize };
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &DivLine) -> usize {
    if l.dx == 0 {
        return if x <= l.x { (l.dy > 0) as usize } else { (l.dy < 0) as usize };
    }
    if l.dy == 0 {
        return if y <= l.y { (l.dx < 0) as usize } else { (l.dx > 0) as usize };
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if (l.dy ^ l.dx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
        return if (l.dy ^ dx) as u32 & 0x8000_0000 != 0 { 1 } else { 0 };
    }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

pub fn box_on_line_side(b: &[Fixed; 4], ld: &Line) -> i32 {
    let (mut p1, mut p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            p1 = (b[BOXTOP] > ld.v1.y) as i32;
            p2 = (b[BOXBOTTOM] > ld.v1.y) as i32;
            if ld.dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        SlopeType::Vertical => {
            p1 = (b[BOXRIGHT] < ld.v1.x) as i32;
            p2 = (b[BOXLEFT] < ld.v1.x) as i32;
            if ld.dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        SlopeType::Positive => {
            p1 = point_on_line_side(b[BOXLEFT], b[BOXTOP], ld) as i32;
            p2 = point_on_line_side(b[BOXRIGHT], b[BOXBOTTOM], ld) as i32;
        }
        SlopeType::Negative => {
            p1 = point_on_line_side(b[BOXRIGHT], b[BOXTOP], ld) as i32;
            p2 = point_on_line_side(b[BOXLEFT], b[BOXBOTTOM], ld) as i32;
        }
    }
    if p1 == p2 { p1 } else { -1 }
}

pub fn make_divline(l: &Line) -> DivLine {
    DivLine { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy }
}

/// P_InterceptVector(v2 = trace, v1 = line)
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trav {
    Slide,
    Use,
}

impl Game {
    // ---------------- positions ----------------
    pub fn unset_thing_position(&mut self, id: usize) {
        let (sec, blk) = {
            let m = self.mo(id);
            (m.in_sector, m.block)
        };
        if let Some(s) = sec {
            let l = &mut self.level.sectors[s].thinglist;
            if let Some(p) = l.iter().position(|&x| x == id) {
                l.remove(p);
            }
        }
        if let Some(b) = blk {
            let l = &mut self.level.blocklinks[b];
            if let Some(p) = l.iter().position(|&x| x == id) {
                l.remove(p);
            }
        }
        let m = self.mo_mut(id);
        m.in_sector = None;
        m.block = None;
    }

    pub fn set_thing_position(&mut self, id: usize) {
        let (x, y, flags) = {
            let m = self.mo(id);
            (m.x, m.y, m.flags)
        };
        let ss = self.level.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        let mut insec = None;
        let mut blk = None;
        if flags & MF_NOSECTOR == 0 {
            self.level.sectors[sec].thinglist.push(id);
            insec = Some(sec);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = (x - self.level.bmaporgx) >> MAPBLOCKSHIFT;
            let by = (y - self.level.bmaporgy) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < self.level.bmapwidth && by < self.level.bmapheight {
                let b = (by * self.level.bmapwidth + bx) as usize;
                self.level.blocklinks[b].push(id);
                blk = Some(b);
            }
        }
        let m = self.mo_mut(id);
        m.subsector = ss;
        m.in_sector = insec;
        m.block = blk;
    }

    /// Things of a block, newest first (snapshot).
    pub fn block_things(&self, bx: i32, by: i32) -> Vec<usize> {
        if bx < 0 || by < 0 || bx >= self.level.bmapwidth || by >= self.level.bmapheight {
            return Vec::new();
        }
        let b = (by * self.level.bmapwidth + bx) as usize;
        self.level.blocklinks[b].iter().rev().copied().collect()
    }
    /// Lines of a block not yet seen this validcount.
    pub fn block_lines(&mut self, bx: i32, by: i32) -> Vec<usize> {
        if bx < 0 || by < 0 || bx >= self.level.bmapwidth || by >= self.level.bmapheight {
            return Vec::new();
        }
        let b = (by * self.level.bmapwidth + bx) as usize;
        let mut out = Vec::new();
        for &l in &self.level.blockmap_lines[b] {
            if self.level.lines[l].validcount == self.validcount {
                continue;
            }
            self.level.lines[l].validcount = self.validcount;
            out.push(l);
        }
        out
    }

    pub fn line_opening(&mut self, li: usize) {
        let l = &self.level.lines[li];
        if l.sidenum[1] == -1 || l.backsector.is_none() || l.frontsector.is_none() {
            self.tm.openrange = 0;
            return;
        }
        let f = &self.level.sectors[l.frontsector.unwrap()];
        let b = &self.level.sectors[l.backsector.unwrap()];
        self.tm.opentop = f.ceilingheight.min(b.ceilingheight);
        if f.floorheight > b.floorheight {
            self.tm.openbottom = f.floorheight;
            self.tm.lowfloor = b.floorheight;
        } else {
            self.tm.openbottom = b.floorheight;
            self.tm.lowfloor = f.floorheight;
        }
        self.tm.openrange = self.tm.opentop - self.tm.openbottom;
    }

    // ---------------- position check ----------------
    fn pit_check_line(&mut self, li: usize) -> bool {
        let ld = &self.level.lines[li];
        let b = &self.tm.bbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT] || b[BOXLEFT] >= ld.bbox[BOXRIGHT] || b[BOXTOP] <= ld.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= ld.bbox[BOXTOP] {
            return true;
        }
        if box_on_line_side(b, ld) != -1 {
            return true;
        }
        if ld.backsector.is_none() {
            return false;
        }
        if self.tm.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if self.mo(self.tm.thing).player.is_none() && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = ld.special;
        self.line_opening(li);
        if self.tm.opentop < self.tm.ceilingz {
            self.tm.ceilingz = self.tm.opentop;
            self.tm.ceilingline = Some(li);
        }
        if self.tm.openbottom > self.tm.floorz {
            self.tm.floorz = self.tm.openbottom;
        }
        if self.tm.lowfloor < self.tm.dropoffz {
            self.tm.dropoffz = self.tm.lowfloor;
        }
        if special != 0 {
            self.tm.spechit.push(li);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: usize) -> bool {
        if !self.mobj_alive(thing) {
            return true;
        }
        let tmid = self.tm.thing;
        if self.mo(thing).flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let th = self.mo(thing).clone();
        let tm = self.mo(tmid).clone();
        let blockdist = th.radius + tm.radius;
        if (th.x - self.tm.x).abs() >= blockdist || (th.y - self.tm.y).abs() >= blockdist {
            return true;
        }
        if thing == tmid {
            return true;
        }
        // racers overlapping at the start of a move don't block each other
        if th.racer.is_some() && tm.racer.is_some() && (th.x - tm.x).abs() < blockdist && (th.y - tm.y).abs() < blockdist {
            return true;
        }
        if self.tm.flags & MF_SKULLFLY != 0 {
            let damage = ((self.rng.p_random() % 8) + 1) * self.mobjinfo[tm.typ].damage;
            self.damage_mobj(thing, Some(tmid), Some(tmid), damage);
            let m = self.mo_mut(tmid);
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let st = self.mobjinfo[tm.typ].spawnstate;
            self.set_mobj_state(tmid, st);
            return false;
        }
        if self.tm.flags & MF_MISSILE != 0 {
            if tm.z > th.z + th.height {
                return true;
            }
            if tm.z + tm.height < th.z {
                return true;
            }
            if let Some(src) = self.try_mo(tm.target) {
                let st = src.typ;
                if st == th.typ || (st == MT_KNIGHT && th.typ == MT_BRUISER) || (st == MT_BRUISER && th.typ == MT_KNIGHT) {
                    if Some(thing) == tm.target {
                        return true;
                    }
                    if th.typ != MT_PLAYER {
                        return false;
                    }
                }
            } else if tm.target.is_some() && Some(thing) == tm.target {
                return true;
            }
            if th.flags & MF_SHOOTABLE == 0 {
                return th.flags & MF_SOLID == 0;
            }
            let damage = ((self.rng.p_random() % 8) + 1) * self.mobjinfo[tm.typ].damage;
            let target = tm.target;
            self.kart.direct_hit = true;
            self.damage_mobj(thing, Some(tmid), target, damage);
            self.kart.direct_hit = false;
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.tm.flags & MF_PICKUP != 0 {
                self.touch_special_thing(thing, tmid);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    /// P_CheckPosition
    pub fn check_position(&mut self, id: usize, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = {
            let m = self.mo(id);
            (m.flags, m.radius)
        };
        self.tm.thing = id;
        self.tm.flags = flags;
        self.tm.x = x;
        self.tm.y = y;
        self.tm.bbox = [y + radius, y - radius, x - radius, x + radius];
        self.tm.block_thing = None;
        let sec = self.level.sector_at(x, y);
        self.tm.ceilingline = None;
        self.tm.floorz = self.level.sectors[sec].floorheight;
        self.tm.dropoffz = self.tm.floorz;
        self.tm.ceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.tm.spechit.clear();
        if flags & MF_NOCLIP != 0 {
            return true;
        }
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = (self.tm.bbox[BOXLEFT] - ox - MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = (self.tm.bbox[BOXRIGHT] - ox + MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = (self.tm.bbox[BOXBOTTOM] - oy - MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = (self.tm.bbox[BOXTOP] - oy + MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                for th in self.block_things(bx, by) {
                    if !self.pit_check_thing(th) {
                        self.tm.block_thing = Some(th);
                        return false;
                    }
                }
            }
        }
        let xl = (self.tm.bbox[BOXLEFT] - ox) >> MAPBLOCKSHIFT;
        let xh = (self.tm.bbox[BOXRIGHT] - ox) >> MAPBLOCKSHIFT;
        let yl = (self.tm.bbox[BOXBOTTOM] - oy) >> MAPBLOCKSHIFT;
        let yh = (self.tm.bbox[BOXTOP] - oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                for li in self.block_lines(bx, by) {
                    if !self.pit_check_line(li) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// P_TryMove
    pub fn try_move(&mut self, id: usize, x: Fixed, y: Fixed) -> bool {
        self.tm.floatok = false;
        if !self.check_position(id, x, y) {
            return false;
        }
        if !self.mobj_alive(id) {
            return false;
        }
        let m = self.mo(id).clone();
        if m.flags & MF_NOCLIP == 0 {
            if self.tm.ceilingz - self.tm.floorz < m.height {
                return false;
            }
            self.tm.floatok = true;
            if m.flags & MF_TELEPORT == 0 && self.tm.ceilingz - m.z < m.height {
                return false;
            }
            if m.flags & MF_TELEPORT == 0 && self.tm.floorz - m.z > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tm.floorz - self.tm.dropoffz > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(id);
        let (oldx, oldy) = (self.mo(id).x, self.mo(id).y);
        {
            let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
            let m = self.mo_mut(id);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(id);
        if self.mo(id).flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            let hits: Vec<usize> = self.tm.spechit.clone();
            for &li in hits.iter().rev() {
                if !self.mobj_alive(id) {
                    break;
                }
                let (mx, my) = (self.mo(id).x, self.mo(id).y);
                let l = &self.level.lines[li];
                let side = point_on_line_side(mx, my, l);
                let oldside = point_on_line_side(oldx, oldy, l);
                if side != oldside && l.special != 0 {
                    self.cross_special_line(li, oldside, id);
                }
            }
        }
        true
    }

    /// P_ThingHeightClip
    pub fn thing_height_clip(&mut self, id: usize) -> bool {
        let onfloor = self.mo(id).z == self.mo(id).floorz;
        let (x, y) = (self.mo(id).x, self.mo(id).y);
        self.check_position(id, x, y);
        if !self.mobj_alive(id) {
            return true;
        }
        let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
        let m = self.mo_mut(id);
        m.floorz = fz;
        m.ceilingz = cz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z + m.height > m.ceilingz {
            m.z = m.ceilingz - m.height;
        }
        m.ceilingz - m.floorz >= m.height
    }

    // ---------------- path traverse ----------------
    fn add_line_intercepts(&mut self, li: usize) -> bool {
        let tr = self.tm.trace;
        let ld = &self.level.lines[li];
        let (s1, s2);
        if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(ld.v1.x, ld.v1.y, &tr);
            s2 = point_on_divline_side(ld.v2.x, ld.v2.y, &tr);
        } else {
            s1 = point_on_line_side(tr.x, tr.y, ld);
            s2 = point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = make_divline(ld);
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        self.tm.intercepts.push(Intercept { frac, line: Some(li), thing: None });
        true
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, trav: Trav) -> bool {
        self.validcount += 1;
        self.tm.intercepts.clear();
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        if (x1.wrapping_sub(ox)) & (MAPBLOCKSIZE - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(oy)) & (MAPBLOCKSIZE - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.tm.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(ox);
        y1 = y1.wrapping_sub(oy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(ox);
        y2 = y2.wrapping_sub(oy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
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
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            for li in self.block_lines(mapx, mapy) {
                if !self.add_line_intercepts(li) {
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
        // traverse intercepts
        let mut list = std::mem::take(&mut self.tm.intercepts);
        let mut count = list.len();
        let mut result = true;
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            let mut best = 0;
            for (i, ic) in list.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    best = i;
                }
            }
            if dist > FRACUNIT {
                break;
            }
            let ic = list[best];
            let cont = match trav {
                Trav::Slide => self.ptr_slide_traverse(&ic),
                Trav::Use => self.ptr_use_traverse(&ic),
            };
            if !cont {
                result = false;
                break;
            }
            list[best].frac = MAXINT;
        }
        self.tm.intercepts = list;
        result
    }

    // ---------------- sliding ----------------
    fn ptr_slide_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.line.unwrap();
        let slidemo = self.tm.thing;
        let (mx, my, mz, mh) = {
            let m = self.mo(slidemo);
            (m.x, m.y, m.z, m.height)
        };
        let blocking = if self.level.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(mx, my, &self.level.lines[li]) != 0 {
                return true;
            }
            true
        } else {
            self.line_opening(li);
            self.tm.openrange < mh || self.tm.opentop - mz < mh || self.tm.openbottom - mz > 24 * FRACUNIT
        };
        if !blocking {
            return true;
        }
        if ic.frac < self.tm.bestslidefrac {
            self.tm.bestslidefrac = ic.frac;
            self.tm.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, li: usize, slidemo: usize) {
        let ld = &self.level.lines[li];
        if ld.slopetype == SlopeType::Horizontal {
            self.tm.ymove = 0;
            return;
        }
        if ld.slopetype == SlopeType::Vertical {
            self.tm.xmove = 0;
            return;
        }
        let (mx, my) = (self.mo(slidemo).x, self.mo(slidemo).y);
        let side = point_on_line_side(mx, my, ld);
        let mut lineangle = t().point_to_angle(0, 0, ld.dx, ld.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = t().point_to_angle(0, 0, self.tm.xmove, self.tm.ymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = (lineangle >> ANGLETOFINESHIFT) as usize;
        let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let movelen = approx_distance(self.tm.xmove, self.tm.ymove);
        let newlen = fixed_mul(movelen, t().cos(da));
        self.tm.xmove = fixed_mul(newlen, t().cos(la));
        self.tm.ymove = fixed_mul(newlen, t().sin(la));
    }

    /// P_SlideMove
    pub fn slide_move(&mut self, id: usize) {
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            let stairstep;
            if hitcount == 3 {
                stairstep = true;
            } else {
                let (x, y, r, momx, momy) = {
                    let m = self.mo(id);
                    (m.x, m.y, m.radius, m.momx, m.momy)
                };
                let (leadx, trailx) = if momx > 0 { (x + r, x - r) } else { (x - r, x + r) };
                let (leady, traily) = if momy > 0 { (y + r, y - r) } else { (y - r, y + r) };
                self.tm.bestslidefrac = FRACUNIT + 1;
                self.tm.bestslideline = None;
                self.tm.thing = id;
                self.path_traverse(leadx, leady, leadx + momx, leady + momy, Trav::Slide);
                self.tm.thing = id;
                self.path_traverse(trailx, leady, trailx + momx, leady + momy, Trav::Slide);
                self.tm.thing = id;
                self.path_traverse(leadx, traily, leadx + momx, traily + momy, Trav::Slide);
                if self.tm.bestslidefrac == FRACUNIT + 1 {
                    stairstep = true;
                } else {
                    let mut frac = self.tm.bestslidefrac - 0x800;
                    let line = self.tm.bestslideline;
                    let mut ok = true;
                    if frac > 0 {
                        let newx = fixed_mul(momx, frac);
                        let newy = fixed_mul(momy, frac);
                        if !self.try_move(id, x + newx, y + newy) {
                            ok = false;
                        }
                    }
                    if !self.mobj_alive(id) {
                        return;
                    }
                    if !ok {
                        stairstep = true;
                    } else {
                        frac = FRACUNIT - (frac + 0x800);
                        if frac > FRACUNIT {
                            frac = FRACUNIT;
                        }
                        if frac <= 0 {
                            return;
                        }
                        let (momx, momy) = (self.mo(id).momx, self.mo(id).momy);
                        self.tm.xmove = fixed_mul(momx, frac);
                        self.tm.ymove = fixed_mul(momy, frac);
                        if let Some(l) = line {
                            self.hit_slide_line(l, id);
                        }
                        let (xm, ym) = (self.tm.xmove, self.tm.ymove);
                        {
                            let m = self.mo_mut(id);
                            m.momx = xm;
                            m.momy = ym;
                        }
                        let (x, y) = (self.mo(id).x, self.mo(id).y);
                        if !self.try_move(id, x + xm, y + ym) {
                            if !self.mobj_alive(id) {
                                return;
                            }
                            continue;
                        }
                        return;
                    }
                }
            }
            if stairstep {
                let m = self.mo(id);
                let (x, y, momx, momy) = (m.x, m.y, m.momx, m.momy);
                if !self.try_move(id, x, y + momy) && self.mobj_alive(id) {
                    self.try_move(id, x + momx, y);
                }
                return;
            }
        }
    }

    // ---------------- using ----------------
    fn ptr_use_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.line.unwrap();
        let usething = self.tm.thing;
        if self.level.lines[li].special == 0 {
            self.line_opening(li);
            if self.tm.openrange <= 0 {
                self.start_sound(Some(usething), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let (x, y) = (self.mo(usething).x, self.mo(usething).y);
        let side = point_on_line_side(x, y, &self.level.lines[li]);
        self.use_special_line(usething, li, side);
        false
    }

    /// P_UseLines
    pub fn use_lines(&mut self, id: usize) {
        let m = self.mo(id);
        let angle = (m.angle >> ANGLETOFINESHIFT) as usize;
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(t().cos(angle)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(t().sin(angle)));
        self.tm.thing = id;
        self.path_traverse(x1, y1, x2, y2, Trav::Use);
    }

    // ---------------- blasts ----------------
    /// P_RadiusAttack
    pub fn radius_attack(&mut self, spot: usize, source: Option<usize>, damage: i32) {
        let dist = (damage + (MAXRADIUS >> FRACBITS)) << FRACBITS;
        let (sx, sy) = (self.mo(spot).x, self.mo(spot).y);
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let yh = (sy + dist - oy) >> MAPBLOCKSHIFT;
        let yl = (sy - dist - oy) >> MAPBLOCKSHIFT;
        let xh = (sx + dist - ox) >> MAPBLOCKSHIFT;
        let xl = (sx - dist - ox) >> MAPBLOCKSHIFT;
        for y in yl..=yh {
            for x in xl..=xh {
                for th in self.block_things(x, y) {
                    if !self.mobj_alive(th) || !self.mobj_alive(spot) {
                        continue;
                    }
                    let m = self.mo(th);
                    if m.flags & MF_SHOOTABLE == 0 {
                        continue;
                    }
                    if m.typ == MT_CYBORG || m.typ == MT_SPIDER {
                        continue;
                    }
                    let (sx, sy) = (self.mo(spot).x, self.mo(spot).y);
                    let dx = (m.x - sx).abs();
                    let dy = (m.y - sy).abs();
                    let mut d = dx.max(dy);
                    d = (d - m.radius) >> FRACBITS;
                    if d < 0 {
                        d = 0;
                    }
                    if d >= damage {
                        continue;
                    }
                    if self.check_sight(th, spot) {
                        self.damage_mobj(th, Some(spot), source, damage - d);
                    }
                }
            }
        }
    }

    /// P_ChangeSector
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.tm.nofit = false;
        self.tm.crushchange = crunch;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                for th in self.block_things(x, y) {
                    if self.mobj_alive(th) {
                        self.pit_change_sector(th);
                    }
                }
            }
        }
        self.tm.nofit
    }

    fn pit_change_sector(&mut self, th: usize) {
        if self.thing_height_clip(th) {
            return;
        }
        if !self.mobj_alive(th) {
            return;
        }
        if self.mo(th).health <= 0 {
            self.set_mobj_state(th, S_GIBS);
            if self.mobj_alive(th) {
                let m = self.mo_mut(th);
                m.flags &= !MF_SOLID;
                m.height = 0;
                m.radius = 0;
            }
            return;
        }
        if self.mo(th).flags & MF_DROPPED != 0 {
            self.remove_mobj(th);
            return;
        }
        if self.mo(th).flags & MF_SHOOTABLE == 0 {
            return;
        }
        self.tm.nofit = true;
        if self.tm.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(th, None, None, 10);
            let m = self.mo(th);
            let (x, y, z) = (m.x, m.y, m.z + m.height / 2);
            let b = self.spawn_mobj(x, y, z, MT_BLOOD);
            let r1 = self.rng.p_random();
            let r2 = self.rng.p_random();
            self.mo_mut(b).momx = (r1 - r2) << 12;
            let r1 = self.rng.p_random();
            let r2 = self.rng.p_random();
            self.mo_mut(b).momy = (r1 - r2) << 12;
        }
    }

    /// P_TeleportMove
    pub fn teleport_move(&mut self, id: usize, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = (self.mo(id).flags, self.mo(id).radius);
        self.tm.thing = id;
        self.tm.flags = flags;
        self.tm.x = x;
        self.tm.y = y;
        self.tm.bbox = [y + radius, y - radius, x - radius, x + radius];
        let sec = self.level.sector_at(x, y);
        self.tm.ceilingline = None;
        self.tm.floorz = self.level.sectors[sec].floorheight;
        self.tm.dropoffz = self.tm.floorz;
        self.tm.ceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.tm.spechit.clear();
        let (ox, oy) = (self.level.bmaporgx, self.level.bmaporgy);
        let xl = (self.tm.bbox[BOXLEFT] - ox - MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = (self.tm.bbox[BOXRIGHT] - ox + MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = (self.tm.bbox[BOXBOTTOM] - oy - MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = (self.tm.bbox[BOXTOP] - oy + MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                for th in self.block_things(bx, by) {
                    if !self.mobj_alive(th) || th == id {
                        continue;
                    }
                    let m = self.mo(th);
                    if m.flags & MF_SHOOTABLE == 0 {
                        continue;
                    }
                    let blockdist = m.radius + radius;
                    if (m.x - x).abs() >= blockdist || (m.y - y).abs() >= blockdist {
                        continue;
                    }
                    if self.mo(id).player.is_none() && self.gamemap != 30 {
                        return false;
                    }
                    self.damage_mobj(th, Some(id), Some(id), 10000);
                }
            }
        }
        let (fz, cz) = (self.tm.floorz, self.tm.ceilingz);
        self.unset_thing_position(id);
        {
            let m = self.mo_mut(id);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(id);
        true
    }

    // ---------------- damage ----------------
    /// P_DamageMobj, with the racer rule of §3.4.
    pub fn damage_mobj(&mut self, target: usize, inflictor: Option<usize>, source: Option<usize>, mut damage: i32) {
        if !self.mobj_alive(target) {
            return;
        }
        let tg = self.mo(target);
        if tg.flags & MF_SHOOTABLE == 0 {
            return;
        }
        if tg.health <= 0 {
            return;
        }
        if let Some(r) = tg.racer {
            let direct = self.kart.direct_hit;
            self.racer_hit(r, direct);
            return;
        }
        if tg.flags & MF_SKULLFLY != 0 {
            let m = self.mo_mut(target);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let player = self.mo(target).player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor.filter(|&i| self.mobj_alive(i)) {
            if self.mo(target).flags & MF_NOCLIP == 0 {
                let (ix, iy, iz) = (self.mo(inf).x, self.mo(inf).y, self.mo(inf).z);
                let tg = self.mo(target);
                let mut ang = t().point_to_angle(ix, iy, tg.x, tg.y);
                let mass = self.mobjinfo[tg.typ].mass.max(1);
                let mut thrust = (damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100)) / mass;
                if damage < 40 && damage > tg.health && tg.z - iz > 64 * FRACUNIT && self.rng.p_random() & 1 != 0 {
                    ang = ang.wrapping_add(ANG180);
                    thrust *= 4;
                }
                let a = (ang >> ANGLETOFINESHIFT) as usize;
                let m = self.mo_mut(target);
                m.momx = m.momx.wrapping_add(fixed_mul(thrust, t().cos(a)));
                m.momy = m.momy.wrapping_add(fixed_mul(thrust, t().sin(a)));
            }
        }
        self.mo_mut(target).health -= damage;
        if self.mo(target).health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let pc = self.mobjinfo[self.mo(target).typ].painchance;
        if self.rng.p_random() < pc && self.mo(target).flags & MF_SKULLFLY == 0 {
            self.mo_mut(target).flags |= MF_JUSTHIT;
            let ps = self.mobjinfo[self.mo(target).typ].painstate;
            if !self.set_mobj_state(target, ps) {
                return;
            }
        }
        self.mo_mut(target).reactiontime = 0;
        let typ = self.mo(target).typ;
        if (self.mo(target).threshold == 0 || typ == MT_VILE) && source.is_some() && source != Some(target) {
            let s = source.unwrap();
            if self.mobj_alive(s) && self.mo(s).typ != MT_VILE {
                self.mo_mut(target).target = source;
                self.mo_mut(target).threshold = 100;
                let info = self.mobjinfo[typ];
                if self.mo(target).state == info.spawnstate && info.seestate != S_NULL {
                    self.set_mobj_state(target, info.seestate);
                }
            }
        }
    }

    /// P_KillMobj
    pub fn kill_mobj(&mut self, source: Option<usize>, target: usize) {
        {
            let m = self.mo_mut(target);
            m.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if m.typ != MT_SKULL {
                m.flags &= !MF_NOGRAVITY;
            }
            m.flags |= MF_CORPSE | MF_DROPOFF;
            m.height >>= 2;
        }
        if let Some(s) = source.filter(|&s| self.mobj_alive(s)) {
            if let Some(p) = self.mo(s).player {
                if self.mo(target).flags & MF_COUNTKILL != 0 {
                    self.players[p].killcount += 1;
                }
            }
        }
        let info = self.mobjinfo[self.mo(target).typ];
        let st = if self.mo(target).health < -info.spawnhealth && info.xdeathstate != 0 { info.xdeathstate } else { info.deathstate };
        if !self.set_mobj_state(target, st) {
            return;
        }
        let r = self.rng.p_random() & 3;
        let m = self.mo_mut(target);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }
}
