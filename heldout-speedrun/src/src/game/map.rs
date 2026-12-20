//! Position checks, moves, sliding, aiming, shots, using, blasts, moving
//! sectors and teleport placement (chapter 05 §3 to §12).
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::maputl::*;
use super::sound::sfx;
use super::tables::*;
use super::Game;

pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const S_GIBS: i32 = 895;

pub const MT_PLAYER: usize = 0;
pub const MT_KNIGHT: usize = 17;
pub const MT_BRUISER: usize = 15;
pub const MT_CYBORG: usize = 21;
pub const MT_SPIDER: usize = 19;

#[derive(Clone, Copy, Default)]
pub struct ShotState {
    pub shootthing: Option<MobjId>,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub bombspot: Option<MobjId>,
    pub bombsource: Option<MobjId>,
    pub bombdamage: i32,
}

impl Game {
    fn add_spechit(&mut self, ld: usize) {
        if self.ms.numspechit < 0 {
            // stored before the start of the list: lost
            self.ms.numspechit += 1;
            return;
        }
        let n = self.ms.numspechit as usize;
        if n < self.ms.spechit.len() {
            self.ms.spechit[n] = ld;
        } else {
            self.ms.spechit.push(ld);
        }
        self.ms.numspechit = n as i32 + 1;
        let count = n + 1;
        if count > 8 {
            // chapter 05 §14.1
            let v = 0x01C0_9C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match count {
                9 => self.ms.tmbbox[BOXTOP] = v,
                10 => self.ms.tmbbox[BOXBOTTOM] = v,
                11 => self.ms.tmbbox[BOXLEFT] = v,
                12 => self.ms.tmbbox[BOXRIGHT] = v,
                13 => {
                    if self.ms.in_change_sector {
                        self.ms.crushchange = true;
                    }
                }
                14 => {
                    if self.ms.in_change_sector {
                        self.ms.nofit = false;
                    }
                }
                _ => {}
            }
        }
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let bbox = self.lvl.lines[ld].bbox;
        let tb = self.ms.tmbbox;
        if tb[BOXRIGHT] <= bbox[BOXLEFT] || tb[BOXLEFT] >= bbox[BOXRIGHT] || tb[BOXTOP] <= bbox[BOXBOTTOM] || tb[BOXBOTTOM] >= bbox[BOXTOP] {
            return true;
        }
        if self.box_on_line_side(&tb, ld) != -1 {
            return true;
        }
        if self.lvl.lines[ld].backsector.is_none() {
            return false;
        }
        let tm = self.ms.tmthing.unwrap();
        let flags = self.lvl.lines[ld].flags;
        if self.mobjs[tm].flags & MF_MISSILE == 0 {
            if flags & ML_BLOCKING != 0 {
                return false;
            }
            if self.mobjs[tm].player.is_none() && flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.line_opening(ld);
        if self.ms.opentop < self.ms.tmceilingz {
            self.ms.tmceilingz = self.ms.opentop;
            self.ms.ceilingline = Some(ld);
        }
        if self.ms.openbottom > self.ms.tmfloorz {
            self.ms.tmfloorz = self.ms.openbottom;
        }
        if self.ms.lowfloor < self.ms.tmdropoffz {
            self.ms.tmdropoffz = self.ms.lowfloor;
        }
        if self.lvl.lines[ld].special != 0 {
            self.add_spechit(ld);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let tm = self.ms.tmthing.unwrap();
        let t = &self.mobjs[thing];
        if t.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = t.radius.wrapping_add(self.mobjs[tm].radius);
        if t.x.wrapping_sub(self.ms.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.ms.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        let tmf = self.mobjs[tm].flags;
        if tmf & MF_CHARGING != 0 {
            let dmg = ((self.p_random() % 8) + 1) * self.info.mobjinfo[self.mobjs[tm].ty].damage;
            self.damage_mobj(thing, Some(tm), Some(tm), dmg);
            // the checked object may have changed (chapter 05 §0.2)
            let tm = self.ms.tmthing.unwrap();
            self.mobjs[tm].flags &= !MF_CHARGING;
            self.mobjs[tm].momx = 0;
            self.mobjs[tm].momy = 0;
            self.mobjs[tm].momz = 0;
            let st = self.info.mobjinfo[self.mobjs[tm].ty].spawnstate;
            self.set_mobj_state(tm, st);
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
                let st = self.mobjs[src].ty;
                let tt = self.mobjs[thing].ty;
                if st == tt || (st == MT_KNIGHT && tt == MT_BRUISER) || (st == MT_BRUISER && tt == MT_KNIGHT) {
                    if thing == src {
                        return true;
                    }
                    if tt != MT_PLAYER {
                        return false;
                    }
                }
            }
            let tf = self.mobjs[thing].flags;
            if tf & MF_SHOOTABLE == 0 {
                return tf & MF_SOLID == 0;
            }
            let dmg = ((self.p_random() % 8) + 1) * self.info.mobjinfo[self.mobjs[tm].ty].damage;
            let src = self.mobjs[tm].target;
            self.damage_mobj(thing, Some(tm), src, dmg);
            return false;
        }
        let tf = self.mobjs[thing].flags;
        if tf & MF_PICKUP != 0 {
            let solid = tf & MF_SOLID != 0;
            if self.ms.tmflags & MF_PICKS_UP_ITEMS != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        tf & MF_SOLID == 0
    }

    fn tm_setup(&mut self, thing: MobjId, x: Fixed, y: Fixed) {
        self.ms.tmthing = Some(thing);
        self.ms.tmflags = self.mobjs[thing].flags;
        self.ms.tmx = x;
        self.ms.tmy = y;
        let r = self.mobjs[thing].radius;
        self.ms.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.ms.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.ms.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.ms.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.lvl.point_in_subsector(x, y);
        let sec = self.lvl.subsectors[ss].sector;
        self.ms.ceilingline = None;
        self.ms.tmfloorz = self.lvl.sectors[sec].floorheight;
        self.ms.tmdropoffz = self.ms.tmfloorz;
        self.ms.tmceilingz = self.lvl.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.ms.numspechit = 0;
    }

    /// Position check (§3).
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tm_setup(thing, x, y);
        if self.ms.tmflags & MF_NO_CLIPPING != 0 {
            return true;
        }
        let tb = self.ms.tmbbox;
        let ox = self.lvl.bmaporgx;
        let oy = self.lvl.bmaporgy;
        let xl = (tb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (tb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (tb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (tb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, m| g.pit_check_thing(m)) {
                    return false;
                }
            }
        }
        let tb = self.ms.tmbbox;
        let ox = self.lvl.bmaporgx;
        let oy = self.lvl.bmaporgy;
        let xl = (tb[BOXLEFT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let xh = (tb[BOXRIGHT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let yl = (tb[BOXBOTTOM].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let yh = (tb[BOXTOP].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, l| g.pit_check_line(l)) {
                    return false;
                }
            }
        }
        true
    }

    /// Attempted move (§4).
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.ms.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing];
        if m.flags & MF_NO_CLIPPING == 0 {
            if self.ms.tmceilingz.wrapping_sub(self.ms.tmfloorz) < m.height {
                return false;
            }
            self.ms.floatok = true;
            if m.flags & MF_TELEPORTING == 0 && self.ms.tmceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & MF_TELEPORTING == 0 && self.ms.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.ms.tmfloorz.wrapping_sub(self.ms.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let oldx = self.mobjs[thing].x;
        let oldy = self.mobjs[thing].y;
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.ms.tmfloorz;
            m.ceilingz = self.ms.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            loop {
                let n = self.ms.numspechit;
                self.ms.numspechit = n - 1;
                if n == 0 || n < 0 {
                    if n < 0 {
                        // count already below zero: C's while(numspechit--) on a negative value goes on forever;
                        // that state never arises here because the position check set it to 0 or more.
                    }
                    break;
                }
                let ld = self.ms.spechit[(n - 1) as usize];
                let (tx, ty) = (self.mobjs[thing].x, self.mobjs[thing].y);
                let side = self.point_on_line_side(tx, ty, ld);
                let oldside = self.point_on_line_side(oldx, oldy, ld);
                if side != oldside && self.lvl.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    /// Height clip after a sector moved (§12 step 1-3).
    pub fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let onfloor = self.mobjs[thing].z == self.mobjs[thing].floorz;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        self.check_position(thing, x, y);
        let m = &mut self.mobjs[thing];
        m.floorz = self.ms.tmfloorz;
        m.ceilingz = self.ms.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    // ---- sliding (§6) ----

    pub fn slide_move(&mut self, mo: MobjId) {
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
            let (momx, momy) = (m.momx, m.momy);
            let mut best: (Fixed, Option<usize>) = (FRACUNIT + 1, None);
            for (sx, sy) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                self.path_traverse(sx, sy, sx.wrapping_add(momx), sy.wrapping_add(momy), PT_ADDLINES, &mut |g, ic, _| {
                    let li = match ic.d {
                        InterceptTarget::Line(l) => l,
                        _ => return true,
                    };
                    let slm = &g.mobjs[mo];
                    let blocking = if g.lvl.lines[li].flags & ML_TWOSIDED == 0 {
                        if g.point_on_line_side(slm.x, slm.y, li) != 0 {
                            return true;
                        }
                        true
                    } else {
                        let (z, h) = (slm.z, slm.height);
                        g.line_opening(li);
                        g.ms.openrange < h || g.ms.opentop.wrapping_sub(z) < h || g.ms.openbottom.wrapping_sub(z) > 24 * FRACUNIT
                    };
                    if !blocking {
                        return true;
                    }
                    if ic.frac < best.0 {
                        best = (ic.frac, Some(li));
                    }
                    false
                });
            }
            if best.0 == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            let mut bestslidefrac = best.0 - 0x800;
            if bestslidefrac > 0 {
                let m = &self.mobjs[mo];
                let newx = fixed_mul(m.momx, bestslidefrac);
                let newy = fixed_mul(m.momy, bestslidefrac);
                let (x, y) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                if !self.try_move(mo, x, y) {
                    self.stairstep(mo);
                    return;
                }
            }
            bestslidefrac = FRACUNIT - (bestslidefrac + 0x800);
            if bestslidefrac > FRACUNIT {
                bestslidefrac = FRACUNIT;
            }
            if bestslidefrac <= 0 {
                return;
            }
            let m = &self.mobjs[mo];
            let mut tmxmove = fixed_mul(m.momx, bestslidefrac);
            let mut tmymove = fixed_mul(m.momy, bestslidefrac);
            let ld = best.1.unwrap();
            // hit slide line
            match self.lvl.lines[ld].slopetype {
                SlopeType::Horizontal => tmymove = 0,
                SlopeType::Vertical => tmxmove = 0,
                _ => {
                    let side = self.point_on_line_side(m.x, m.y, ld);
                    let line = &self.lvl.lines[ld];
                    let mut lineangle = point_to_angle2(0, 0, line.dx, line.dy);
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
            let (x, y) = (self.mobjs[mo].x.wrapping_add(tmxmove), self.mobjs[mo].y.wrapping_add(tmymove));
            if self.try_move(mo, x, y) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        let (x, y) = (m.x, m.y.wrapping_add(m.momy));
        if !self.try_move(mo, x, y) {
            let m = &self.mobjs[mo];
            let (x, y) = (m.x.wrapping_add(m.momx), m.y);
            self.try_move(mo, x, y);
        }
    }

    // ---- aiming and shots (§8, §9) ----

    fn shot_origin(&self, t1: Option<MobjId>) -> (Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => {
                let m = &self.mobjs[t];
                (m.x, m.y, m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT))
            }
            None => (0, 0, 8 * FRACUNIT),
        }
    }

    pub fn aim_line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let an = fine(angle);
        let (x1, y1, shootz) = self.shot_origin(t1);
        let x2 = x1.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        let mut topslope: Fixed = 100 * FRACUNIT / 160;
        let mut bottomslope: Fixed = -100 * FRACUNIT / 160;
        self.ms.attackrange = distance;
        self.ms.linetarget = None;
        let mut aimslope = 0;
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic, _| {
            match ic.d {
                InterceptTarget::Line(li) => {
                    if g.lvl.lines[li].flags & ML_TWOSIDED == 0 {
                        return false;
                    }
                    g.line_opening(li);
                    if g.ms.openbottom >= g.ms.opentop {
                        return false;
                    }
                    let dist = fixed_mul(g.ms.attackrange, ic.frac);
                    let line = &g.lvl.lines[li];
                    let (fdiff, cdiff) = match line.backsector {
                        None => (true, true),
                        Some(b) => {
                            let f = &g.lvl.sectors[line.frontsector];
                            let bk = &g.lvl.sectors[b];
                            (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                        }
                    };
                    if fdiff {
                        let slope = fixed_div(g.ms.openbottom.wrapping_sub(shootz), dist);
                        if slope > bottomslope {
                            bottomslope = slope;
                        }
                    }
                    if cdiff {
                        let slope = fixed_div(g.ms.opentop.wrapping_sub(shootz), dist);
                        if slope < topslope {
                            topslope = slope;
                        }
                    }
                    topslope > bottomslope
                }
                InterceptTarget::Thing(th) => {
                    if Some(th) == t1 {
                        return true;
                    }
                    let t = &g.mobjs[th];
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let dist = fixed_mul(g.ms.attackrange, ic.frac);
                    let mut thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(shootz), dist);
                    if thingtopslope < bottomslope {
                        return true;
                    }
                    let mut thingbottomslope = fixed_div(t.z.wrapping_sub(shootz), dist);
                    if thingbottomslope > topslope {
                        return true;
                    }
                    if thingtopslope > topslope {
                        thingtopslope = topslope;
                    }
                    if thingbottomslope < bottomslope {
                        thingbottomslope = bottomslope;
                    }
                    aimslope = (thingtopslope.wrapping_add(thingbottomslope)) / 2;
                    g.ms.linetarget = Some(th);
                    false
                }
            }
        });
        if self.ms.linetarget.is_some() { aimslope } else { 0 }
    }

    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = fine(angle);
        let (x1, y1, shootz) = self.shot_origin(Some(t1));
        let x2 = x1.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.ms.attackrange = distance;
        let aimslope = slope;
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic, trace| {
            match ic.d {
                InterceptTarget::Line(li) => {
                    if g.lvl.lines[li].special != 0 {
                        g.shoot_special_line(t1, li);
                    }
                    let mut hit = false;
                    if g.lvl.lines[li].flags & ML_TWOSIDED == 0 {
                        hit = true;
                    } else {
                        g.line_opening(li);
                        let dist = fixed_mul(g.ms.attackrange, ic.frac);
                        let line = &g.lvl.lines[li];
                        let (fdiff, cdiff) = match line.backsector {
                            None => (true, true),
                            Some(b) => {
                                let f = &g.lvl.sectors[line.frontsector];
                                let bk = &g.lvl.sectors[b];
                                (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                            }
                        };
                        if fdiff {
                            let s = fixed_div(g.ms.openbottom.wrapping_sub(shootz), dist);
                            if s > aimslope {
                                hit = true;
                            }
                        }
                        if !hit && cdiff {
                            let s = fixed_div(g.ms.opentop.wrapping_sub(shootz), dist);
                            if s < aimslope {
                                hit = true;
                            }
                        }
                    }
                    if !hit {
                        return true;
                    }
                    let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, g.ms.attackrange));
                    let x = trace.x.wrapping_add(fixed_mul(trace.dx, frac));
                    let y = trace.y.wrapping_add(fixed_mul(trace.dy, frac));
                    let z = shootz.wrapping_add(fixed_mul(aimslope, fixed_mul(frac, g.ms.attackrange)));
                    let line = &g.lvl.lines[li];
                    let fs = &g.lvl.sectors[line.frontsector];
                    if fs.ceilingpic == g.skyflatnum {
                        if z > fs.ceilingheight {
                            return false;
                        }
                        if let Some(b) = line.backsector {
                            if g.lvl.sectors[b].ceilingpic == g.skyflatnum {
                                return false;
                            }
                        }
                    }
                    g.spawn_puff(x, y, z);
                    false
                }
                InterceptTarget::Thing(th) => {
                    if th == t1 {
                        return true;
                    }
                    let t = &g.mobjs[th];
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let dist = fixed_mul(g.ms.attackrange, ic.frac);
                    let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(shootz), dist);
                    if thingtopslope < aimslope {
                        return true;
                    }
                    let thingbottomslope = fixed_div(t.z.wrapping_sub(shootz), dist);
                    if thingbottomslope > aimslope {
                        return true;
                    }
                    let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, g.ms.attackrange));
                    let x = trace.x.wrapping_add(fixed_mul(trace.dx, frac));
                    let y = trace.y.wrapping_add(fixed_mul(trace.dy, frac));
                    let z = shootz.wrapping_add(fixed_mul(aimslope, fixed_mul(frac, g.ms.attackrange)));
                    if g.mobjs[th].flags & MF_NO_BLOOD != 0 {
                        g.spawn_puff(x, y, z);
                    } else {
                        g.spawn_blood(x, y, z, damage);
                    }
                    if damage != 0 {
                        g.damage_mobj(th, Some(t1), Some(t1), damage);
                    }
                    false
                }
            }
        });
    }

    // ---- use (§10) ----

    pub fn use_lines(&mut self, player: usize) {
        let mo = self.players[player].mo.unwrap();
        let m = &self.mobjs[mo];
        let an = fine(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut |g, ic, _| {
            let li = match ic.d {
                InterceptTarget::Line(l) => l,
                _ => return true,
            };
            if g.lvl.lines[li].special == 0 {
                g.line_opening(li);
                if g.ms.openrange <= 0 {
                    g.start_sound(Some(mo), sfx("noway"));
                    return false;
                }
                return true;
            }
            let (x, y) = (g.mobjs[mo].x, g.mobjs[mo].y);
            let side = if g.point_on_line_side(x, y, li) == 1 { 1 } else { 0 };
            g.use_special_line(mo, li, side);
            false
        });
    }

    // ---- blasts (§11) ----

    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage << FRACBITS;
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let yh = (sy.wrapping_add(dist).wrapping_sub(self.lvl.bmaporgy)) >> MAPBLOCKSHIFT;
        let yl = (sy.wrapping_sub(dist).wrapping_sub(self.lvl.bmaporgy)) >> MAPBLOCKSHIFT;
        let xh = (sx.wrapping_add(dist).wrapping_sub(self.lvl.bmaporgx)) >> MAPBLOCKSHIFT;
        let xl = (sx.wrapping_sub(dist).wrapping_sub(self.lvl.bmaporgx)) >> MAPBLOCKSHIFT;
        self.shot.bombspot = Some(spot);
        self.shot.bombsource = source;
        self.shot.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, th| {
                    let t = &g.mobjs[th];
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    if t.ty == MT_CYBORG || t.ty == MT_SPIDER {
                        return true;
                    }
                    let bs = g.shot.bombspot.unwrap();
                    let b = &g.mobjs[bs];
                    let dx = t.x.wrapping_sub(b.x).wrapping_abs();
                    let dy = t.y.wrapping_sub(b.y).wrapping_abs();
                    let mut dist = if dx > dy { dx } else { dy };
                    dist = (dist.wrapping_sub(t.radius)) >> FRACBITS;
                    if dist < 0 {
                        dist = 0;
                    }
                    if dist >= g.shot.bombdamage {
                        return true;
                    }
                    if g.check_sight(th, bs) {
                        let (src, dmg) = (g.shot.bombsource, g.shot.bombdamage - dist);
                        g.damage_mobj(th, Some(bs), src, dmg);
                    }
                    true
                });
            }
        }
    }

    // ---- moving sectors (§12) ----

    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        let was = self.ms.in_change_sector;
        self.ms.in_change_sector = true;
        self.ms.nofit = false;
        self.ms.crushchange = crunch;
        let bb = self.lvl.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, th| g.pit_change_sector(th));
            }
        }
        self.ms.in_change_sector = was;
        self.ms.nofit
    }

    fn pit_change_sector(&mut self, thing: MobjId) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        if self.mobjs[thing].health <= 0 {
            self.set_mobj_state(thing, S_GIBS);
            let m = &mut self.mobjs[thing];
            if self.version != GameVersion::V12 {
                m.flags &= !MF_SOLID;
            }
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
        self.ms.nofit = true;
        if self.ms.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, super::mobj::MT_BLOOD);
            let a = self.p_subrandom();
            self.mobjs[mo].momx = a << 12;
            let b = self.p_subrandom();
            self.mobjs[mo].momy = b << 12;
        }
        true
    }

    // ---- teleport placement (§5) ----

    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tm_setup(thing, x, y);
        let tb = self.ms.tmbbox;
        let ox = self.lvl.bmaporgx;
        let oy = self.lvl.bmaporgy;
        let xl = (tb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (tb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (tb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (tb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.block_things_iterator(bx, by, &mut |g, th| {
                    let t = &g.mobjs[th];
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let tm = g.ms.tmthing.unwrap();
                    let blockdist = t.radius.wrapping_add(g.mobjs[tm].radius);
                    if t.x.wrapping_sub(g.ms.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(g.ms.tmy).wrapping_abs() >= blockdist {
                        return true;
                    }
                    if th == tm {
                        return true;
                    }
                    if g.mobjs[tm].player.is_none() && g.gamemap != 30 {
                        return false;
                    }
                    g.damage_mobj(th, Some(tm), Some(tm), 10000);
                    true
                });
                if !ok {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.ms.tmfloorz;
            m.ceilingz = self.ms.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }
}

#[allow(dead_code)]
fn _t() -> usize {
    FINESINE.len()
}
