//! Position checks, moves, sliding, aiming, shots, using, blasts, moving planes (chapter 05).

use super::data::mt;
use super::fixed::*;
use super::level::*;
use super::maputl::*;
use super::mobj::*;
use super::*;

pub const USERANGE: i32 = 64 * FRACUNIT;
pub const S_GIBS: i32 = 895;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThingFunc {
    CheckThing,
    StompThing,
    RadiusAttack,
    ChangeSector,
    VileCheck,
}

impl Game {
    /// Visits the objects of a cell (chapter 05 §2).
    pub fn block_things_iterator(&mut self, x: i32, y: i32, func: ThingFunc) -> bool {
        let mut mo = self.block_first_thing(x, y);
        while let Some(m) = mo {
            let cont = match func {
                ThingFunc::CheckThing => self.pit_check_thing(m),
                ThingFunc::StompThing => self.pit_stomp_thing(m),
                ThingFunc::RadiusAttack => self.pit_radius_attack(m),
                ThingFunc::ChangeSector => self.pit_change_sector(m),
                ThingFunc::VileCheck => self.pit_vile_check(m),
            };
            if !cont {
                return false;
            }
            mo = self.mobjs[m].bnext;
        }
        true
    }

    fn block_lines_check(&mut self, x: i32, y: i32) -> bool {
        for ld in self.block_lines(x, y) {
            if ld >= self.level.lines.len() {
                continue;
            }
            if self.level.lines[ld].validcount == self.validcount {
                continue;
            }
            self.level.lines[ld].validcount = self.validcount;
            if !self.pit_check_line(ld) {
                return false;
            }
        }
        true
    }

    fn pit_stomp_thing(&mut self, thing: MobjId) -> bool {
        let tm = self.tmthing.unwrap();
        let t = &self.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let blockdist = t.radius.wrapping_add(self.mobjs[tm].radius);
        if t.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        if self.mobjs[tm].player.is_none() && self.gamemap != 30 {
            return false;
        }
        self.damage_mobj(thing, Some(tm), Some(tm), 10000);
        true
    }

    /// Teleport placement (chapter 05 §5).
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let ss = self.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let (xl, xh, yl, yh) = self.block_range(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingFunc::StompThing) {
                    return false;
                }
            }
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

    fn block_range(&self, widen: Fixed) -> (i32, i32, i32, i32) {
        let lv = &self.level;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(widen) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(widen) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(widen) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(widen) >> MAPBLOCKSHIFT;
        (xl, xh, yl, yh)
    }

    fn add_spechit(&mut self, ld: usize) {
        let n = self.numspechit;
        if n >= 0 {
            let n = n as usize;
            if n < self.spechit.len() {
                self.spechit[n] = ld;
                self.spechit.truncate(n + 1);
            } else {
                self.spechit.push(ld);
            }
        }
        self.numspechit += 1;
        let count = self.numspechit;
        if count > 8 {
            let v = 0x01C09C98i32.wrapping_add((ld as i32).wrapping_mul(62));
            match count {
                9 => self.tmbbox[BOXTOP] = v,
                10 => self.tmbbox[BOXBOTTOM] = v,
                11 => self.tmbbox[BOXLEFT] = v,
                12 => self.tmbbox[BOXRIGHT] = v,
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
    }

    pub fn spechit_at(&self, i: i32) -> Option<usize> {
        if i < 0 {
            return None;
        }
        self.spechit.get(i as usize).cloned()
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = &self.level.lines[ld];
        let b = &self.tmbbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        let tb = self.tmbbox;
        if self.box_on_line_side(&tb, ld) != -1 {
            return true;
        }
        let l = &self.level.lines[ld];
        if l.backsector.is_none() {
            return false;
        }
        let tm = self.tmthing.unwrap();
        if self.mobjs[tm].flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if self.mobjs[tm].player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = l.special;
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
        if special != 0 {
            self.add_spechit(ld);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let tm = self.tmthing.unwrap();
        let t = &self.mobjs[thing];
        if t.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = t.radius.wrapping_add(self.mobjs[tm].radius);
        if t.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        let tmf = self.mobjs[tm].flags;
        if tmf & MF_SKULLFLY != 0 {
            let dmg = ((self.rng.p_random() % 8) + 1) * self.info.mobjinfo[self.mobjs[tm].type_].damage;
            self.damage_mobj(thing, Some(tm), Some(tm), dmg);
            let tm2 = self.tmthing.unwrap();
            let m = &mut self.mobjs[tm2];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let s = self.info.mobjinfo[m.type_].spawnstate;
            self.set_mobj_state(tm2, s);
            return false;
        }
        if tmf & MF_MISSILE != 0 {
            let (tz, th) = (self.mobjs[tm].z, self.mobjs[tm].height);
            let t = &self.mobjs[thing];
            if tz > t.z.wrapping_add(t.height) {
                return true;
            }
            if tz.wrapping_add(th) < t.z {
                return true;
            }
            if let Some(src) = self.mobjs[tm].target {
                let st = self.mobjs[src].type_;
                let tt = t.type_;
                if st == tt || (st == mt::HELL_KNIGHT && tt == mt::BARON) || (st == mt::BARON && tt == mt::HELL_KNIGHT) {
                    if thing == src {
                        return true;
                    }
                    if tt != mt::PLAYER {
                        return false;
                    }
                }
            }
            let t = &self.mobjs[thing];
            if t.flags & MF_SHOOTABLE == 0 {
                return t.flags & MF_SOLID == 0;
            }
            let dmg = ((self.rng.p_random() % 8) + 1) * self.info.mobjinfo[self.mobjs[tm].type_].damage;
            let src = self.mobjs[tm].target;
            self.damage_mobj(thing, Some(tm), src, dmg);
            return false;
        }
        let t = &self.mobjs[thing];
        if t.flags & MF_SPECIAL != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        t.flags & MF_SOLID == 0
    }

    /// Position check (chapter 05 §3).
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let ss = self.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let (xl, xh, yl, yh) = self.block_range(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingFunc::CheckThing) {
                    return false;
                }
            }
        }
        let (xl, xh, yl, yh) = self.block_range(0);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_check(bx, by) {
                    return false;
                }
            }
        }
        true
    }

    /// An attempted move (chapter 05 §4).
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing];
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
        let oldx = self.mobjs[thing].x;
        let oldy = self.mobjs[thing].y;
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let ld = match self.spechit_at(self.numspechit) {
                    Some(l) => l,
                    None => break,
                };
                let side = self.point_on_line_side(self.mobjs[thing].x, self.mobjs[thing].y, ld);
                let oldside = self.point_on_line_side(oldx, oldy, ld);
                if side != oldside && self.level.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    /// Height adjustment for a moving plane (chapter 05 §12 steps 1-3).
    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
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

    fn pit_change_sector(&mut self, thing: MobjId) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        if self.mobjs[thing].health <= 0 {
            self.set_mobj_state(thing, S_GIBS);
            let m = &mut self.mobjs[thing];
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[thing].flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if self.mobjs[thing].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        if self.crushchange && (self.leveltime & 3) == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, mt::BLOOD);
            let a = self.rng.p_sub_random() << 12;
            self.mobjs[mo].momx = a;
            let b = self.rng.p_sub_random() << 12;
            self.mobjs[mo].momy = b;
        }
        true
    }

    /// The squeeze check (chapter 05 §12). Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        let save_in = self.in_change_sector;
        self.in_change_sector = true;
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, ThingFunc::ChangeSector);
            }
        }
        self.in_change_sector = save_in;
        self.nofit
    }

    // ---------------- sliding ----------------

    pub fn ptr_slide_traverse(&mut self, ic: Intercept) -> bool {
        let li = match ic.d {
            InterceptD::Line(l) => l,
            _ => fatal("PTR_SlideTraverse: not a line?"),
        };
        let sm = self.slidemo.unwrap();
        let blocking;
        if self.level.lines[li].flags & ML_TWOSIDED == 0 {
            if self.point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, li) != 0 {
                return true;
            }
            blocking = true;
        } else {
            self.line_opening(li);
            let m = &self.mobjs[sm];
            blocking = self.openrange < m.height
                || self.opentop.wrapping_sub(m.z) < m.height
                || self.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
            if !blocking {
                return true;
            }
        }
        if ic.frac < self.bestslidefrac {
            self.secondslidefrac = self.bestslidefrac;
            self.secondslideline = self.bestslideline;
            self.bestslidefrac = ic.frac;
            self.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let l = &self.level.lines[ld];
        if l.slopetype == ST_HORIZONTAL {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == ST_VERTICAL {
            self.tmxmove = 0;
            return;
        }
        let sm = self.slidemo.unwrap();
        let side = self.point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, ld);
        let l = &self.level.lines[ld];
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 {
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

    /// Sliding along a wall (chapter 05 §6).
    pub fn slide_move(&mut self, mo: MobjId) {
        self.slidemo = Some(mo);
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
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES, Traverser::Slide);
            self.path_traverse(trailx, leady, trailx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES, Traverser::Slide);
            self.path_traverse(leadx, traily, leadx.wrapping_add(mx), traily.wrapping_add(my), PT_ADDLINES, Traverser::Slide);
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
            if self.bestslidefrac > FRACUNIT {
                self.bestslidefrac = FRACUNIT;
            }
            if self.bestslidefrac <= 0 {
                return;
            }
            self.tmxmove = fixed_mul(self.mobjs[mo].momx, self.bestslidefrac);
            self.tmymove = fixed_mul(self.mobjs[mo].momy, self.bestslidefrac);
            let bl = self.bestslideline.unwrap();
            self.hit_slide_line(bl);
            let m = &mut self.mobjs[mo];
            m.momx = self.tmxmove;
            m.momy = self.tmymove;
            let (tx, ty) = (m.x.wrapping_add(self.tmxmove), m.y.wrapping_add(self.tmymove));
            if self.try_move(mo, tx, ty) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let m = &self.mobjs[mo];
            let (x, y) = (m.x, m.y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    // ---------------- aiming and shooting ----------------

    pub fn ptr_aim_traverse(&mut self, ic: Intercept) -> bool {
        match ic.d {
            InterceptD::Line(li) => {
                if self.level.lines[li].flags & ML_TWOSIDED == 0 {
                    return false;
                }
                self.line_opening(li);
                if self.openbottom >= self.opentop {
                    return false;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let l = &self.level.lines[li];
                let (fdiff, cdiff) = match l.backsector {
                    None => (true, true),
                    Some(b) => {
                        let f = &self.level.sectors[l.frontsector];
                        let bs = &self.level.sectors[b];
                        (f.floorheight != bs.floorheight, f.ceilingheight != bs.ceilingheight)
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
            InterceptD::Thing(th) => {
                if Some(th) == self.shootthing {
                    return true;
                }
                let t = &self.mobjs[th];
                if t.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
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
                self.linetarget = Some(th);
                false
            }
        }
    }

    fn shooter_pos(&self, t1: Option<MobjId>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => {
                let m = &self.mobjs[t];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        }
    }

    /// Aiming (chapter 05 §8).
    pub fn aim_line_attack_opt(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let a = fine(angle);
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Traverser::Aim);
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    pub fn aim_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed) -> Fixed {
        self.aim_line_attack_opt(Some(t1), angle, distance)
    }

    fn hit_point(&self, frac: Fixed) -> (Fixed, Fixed, Fixed) {
        let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        (x, y, z)
    }

    pub fn ptr_shoot_traverse(&mut self, ic: Intercept) -> bool {
        match ic.d {
            InterceptD::Line(li) => {
                if self.level.lines[li].special != 0 {
                    if let Some(st) = self.shootthing {
                        self.shoot_special_line(st, li);
                    }
                }
                let mut hit = false;
                if self.level.lines[li].flags & ML_TWOSIDED == 0 {
                    hit = true;
                } else {
                    self.line_opening(li);
                    let dist = fixed_mul(self.attackrange, ic.frac);
                    let l = &self.level.lines[li];
                    match l.backsector {
                        None => {
                            let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                            if slope > self.aimslope {
                                hit = true;
                            } else {
                                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                                if slope < self.aimslope {
                                    hit = true;
                                }
                            }
                        }
                        Some(b) => {
                            let f = &self.level.sectors[l.frontsector];
                            let bs = &self.level.sectors[b];
                            if f.floorheight != bs.floorheight {
                                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                                if slope > self.aimslope {
                                    hit = true;
                                }
                            }
                            if !hit && f.ceilingheight != bs.ceilingheight {
                                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                                if slope < self.aimslope {
                                    hit = true;
                                }
                            }
                        }
                    }
                }
                if !hit {
                    return true;
                }
                let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
                let (x, y, z) = self.hit_point(frac);
                let l = &self.level.lines[li];
                let fs = &self.level.sectors[l.frontsector];
                if fs.ceilingpic == self.skyflatnum {
                    if z > fs.ceilingheight {
                        return false;
                    }
                    if let Some(b) = l.backsector {
                        if self.level.sectors[b].ceilingpic == self.skyflatnum {
                            return false;
                        }
                    }
                }
                self.spawn_puff(x, y, z);
                false
            }
            InterceptD::Thing(th) => {
                if Some(th) == self.shootthing {
                    return true;
                }
                let t = &self.mobjs[th];
                if t.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(self.shootz), dist);
                if thingtopslope < self.aimslope {
                    return true;
                }
                let thingbottomslope = fixed_div(t.z.wrapping_sub(self.shootz), dist);
                if thingbottomslope > self.aimslope {
                    return true;
                }
                let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.attackrange));
                let (x, y, z) = self.hit_point(frac);
                if self.mobjs[th].flags & MF_NOBLOOD != 0 {
                    self.spawn_puff(x, y, z);
                } else {
                    self.spawn_blood(x, y, z, self.la_damage);
                }
                if self.la_damage != 0 {
                    let st = self.shootthing;
                    self.damage_mobj(th, st, st, self.la_damage);
                }
                false
            }
        }
    }

    /// A shot (chapter 05 §9).
    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = fine(angle);
        self.shootthing = Some(t1);
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(Some(t1));
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Traverser::Shoot);
    }

    // ---------------- using ----------------

    pub fn ptr_use_traverse(&mut self, ic: Intercept) -> bool {
        let li = match ic.d {
            InterceptD::Line(l) => l,
            _ => return true,
        };
        let ut = self.usething.unwrap();
        if self.level.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                self.start_sound(SoundOrigin::Mobj(ut), sfx::NOWAY);
                return false;
            }
            return true;
        }
        let side = if self.point_on_line_side(self.mobjs[ut].x, self.mobjs[ut].y, li) == 1 { 1 } else { 0 };
        self.use_special_line(ut, li, side);
        false
    }

    /// Using (chapter 05 §10).
    pub fn use_lines(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.usething = Some(mo);
        let a = fine(self.mobjs[mo].angle);
        let x1 = self.mobjs[mo].x;
        let y1 = self.mobjs[mo].y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, Traverser::Use);
    }

    // ---------------- blasts ----------------

    fn pit_radius_attack(&mut self, thing: MobjId) -> bool {
        let t = &self.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if t.type_ == mt::CYBERDEMON || t.type_ == mt::SPIDER_MASTERMIND {
            return true;
        }
        let spot = self.bombspot.unwrap();
        let s = &self.mobjs[spot];
        let dx = t.x.wrapping_sub(s.x).wrapping_abs();
        let dy = t.y.wrapping_sub(s.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(t.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return true;
        }
        if self.check_sight(thing, spot) {
            let (src, dmg) = (self.bombsource, self.bombdamage - dist);
            self.damage_mobj(thing, Some(spot), src, dmg);
        }
        true
    }

    /// A blast (chapter 05 §11).
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage.wrapping_add(MAXRADIUS) << FRACBITS;
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let lv = &self.level;
        let yh = sy.wrapping_add(dist).wrapping_sub(lv.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(lv.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(lv.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(lv.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = Some(spot);
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, ThingFunc::RadiusAttack);
            }
        }
    }
}
