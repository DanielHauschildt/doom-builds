//! Position check, moves, sliding, aiming, shots, using, blasts, moving planes (chapter 05).
use super::*;
use super::maputl::*;
use super::mobj::*;
use crate::data::tables::*;

pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const USERANGE: i32 = 64 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;

impl Game {
    /// §3 position check.
    pub fn check_position(&mut self, id: Id, x: Fixed, y: Fixed) -> bool {
        self.g.tmthing = id;
        self.g.tmflags = self.mo(id).flags;
        self.g.tmx = x;
        self.g.tmy = y;
        let r = self.mo(id).radius;
        self.g.tmbbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let ss = self.point_in_subsector(x, y);
        let sec = self.level.m.subsectors[ss].sector;
        self.g.ceilingline = None;
        self.g.tmfloorz = self.level.m.sectors[sec].floorheight;
        self.g.tmdropoffz = self.g.tmfloorz;
        self.g.tmceilingz = self.level.m.sectors[sec].ceilingheight;
        self.g.validcount = self.g.validcount.wrapping_add(1);
        self.g.numspechit = 0;
        self.g.spechit.clear();
        if self.g.tmflags & MF_NO_CLIPPING != 0 { return true; }
        let m = &self.level.m;
        let (ox, oy) = (m.bmaporgx, m.bmaporgy);
        let bb = self.g.tmbbox;
        let xl = (bb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> 23;
        let xh = (bb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> 23;
        let yl = (bb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> 23;
        let yh = (bb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, |g, t| g.pit_check_thing(t)) { return false; }
            }
        }
        let bb = self.g.tmbbox;
        let xl = (bb[BOXLEFT].wrapping_sub(ox)) >> 23;
        let xh = (bb[BOXRIGHT].wrapping_sub(ox)) >> 23;
        let yl = (bb[BOXBOTTOM].wrapping_sub(oy)) >> 23;
        let yh = (bb[BOXTOP].wrapping_sub(oy)) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                for ln in self.block_lines(bx, by) {
                    if !self.pit_check_line(ln) { return false; }
                }
            }
        }
        true
    }

    fn pit_check_line(&mut self, ln: usize) -> bool {
        let line = &self.level.m.lines[ln];
        let bb = self.g.tmbbox;
        if bb[BOXRIGHT] <= line.bbox[BOXLEFT] || bb[BOXLEFT] >= line.bbox[BOXRIGHT] || bb[BOXTOP] <= line.bbox[BOXBOTTOM] || bb[BOXBOTTOM] >= line.bbox[BOXTOP] {
            return true;
        }
        let v1 = self.level.m.vertexes[line.v1];
        if box_on_line_side(&bb, line, v1) != -1 { return true; }
        if line.backsector.is_none() { return false; }
        let tm = self.g.tmthing;
        if self.g.tmflags & MF_MISSILE == 0 {
            if line.flags & ML_BLOCKING != 0 { return false; }
            if line.flags & ML_BLOCKMONSTERS != 0 && self.mo(tm).player.is_none() { return false; }
        }
        self.line_opening(ln);
        if self.g.opentop < self.g.tmceilingz {
            self.g.tmceilingz = self.g.opentop;
            self.g.ceilingline = Some(ln);
        }
        if self.g.openbottom > self.g.tmfloorz { self.g.tmfloorz = self.g.openbottom; }
        if self.g.lowfloor < self.g.tmdropoffz { self.g.tmdropoffz = self.g.lowfloor; }
        if self.level.m.lines[ln].special != 0 {
            self.g.spechit.push(ln);
            self.g.numspechit += 1;
            let n = self.g.spechit.len();
            if n > 8 {
                let v = 0x01C09C98i32.wrapping_add((ln as i32).wrapping_mul(62));
                match n {
                    9 => self.g.tmbbox[BOXTOP] = v,
                    10 => self.g.tmbbox[BOXBOTTOM] = v,
                    11 => self.g.tmbbox[BOXLEFT] = v,
                    12 => self.g.tmbbox[BOXRIGHT] = v,
                    13 => if self.g.in_sector_change { self.g.crushchange = true; },
                    14 => if self.g.in_sector_change { self.g.nofit = false; },
                    _ => {}
                }
            }
        }
        true
    }

    fn pit_check_thing(&mut self, thing: Id) -> bool {
        let tm = self.g.tmthing;
        let t = self.mo(thing);
        if t.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 { return true; }
        let blockdist = t.radius.wrapping_add(self.mo(tm).radius);
        if (t.x.wrapping_sub(self.g.tmx)).wrapping_abs() >= blockdist || (t.y.wrapping_sub(self.g.tmy)).wrapping_abs() >= blockdist { return true; }
        if thing == tm { return true; }
        let tmflags = self.mo(tm).flags;
        if tmflags & MF_CHARGING != 0 {
            let damage = (self.rng.p() % 8 + 1) * self.info.things[self.mo(tm).kind].damage;
            self.damage_mobj(thing, Some(tm), Some(tm), damage);
            let tm2 = self.g.tmthing;
            let m = self.mo_mut(tm2);
            m.flags &= !MF_CHARGING;
            m.momx = 0; m.momy = 0; m.momz = 0;
            let s = self.info.things[self.mo(tm2).kind].spawnstate as usize;
            self.set_mobj_state(tm2, s);
            return false;
        }
        if tmflags & MF_MISSILE != 0 {
            let (tz, th) = (self.mo(tm).z, self.mo(tm).height);
            let t = self.mo(thing);
            if tz > t.z.wrapping_add(t.height) { return true; }
            if tz.wrapping_add(th) < t.z { return true; }
            if let Some(src) = self.mo(tm).target {
                let sk = self.mo(src).kind;
                let tk = t.kind;
                if sk == tk || (sk == MT_KNIGHT && tk == MT_BRUISER) || (sk == MT_BRUISER && tk == MT_KNIGHT) {
                    if thing == src { return true; }
                    // VARIANT §5: no friends of its kind if the shooter or the object hit is a host.
                    let host_involved = self.mo(src).possessor.is_some() || t.possessor.is_some();
                    if tk != MT_PLAYER && !host_involved { return false; }
                }
            }
            let t = self.mo(thing);
            if t.flags & MF_SHOOTABLE == 0 { return t.flags & MF_SOLID == 0; }
            let damage = (self.rng.p() % 8 + 1) * self.info.things[self.mo(tm).kind].damage;
            let src = self.mo(tm).target;
            self.damage_mobj(thing, Some(tm), src, damage);
            return false;
        }
        if t.flags & MF_PICKUP != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if self.g.tmflags & MF_PICKS_UP_ITEMS != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        t.flags & MF_SOLID == 0
    }

    /// §4 attempted move.
    pub fn try_move(&mut self, id: Id, x: Fixed, y: Fixed) -> bool {
        self.g.floatok = false;
        if !self.check_position(id, x, y) { return false; }
        let flags = self.mo(id).flags;
        if flags & MF_NO_CLIPPING == 0 {
            let (h, z) = (self.mo(id).height, self.mo(id).z);
            if self.g.tmceilingz.wrapping_sub(self.g.tmfloorz) < h { return false; }
            self.g.floatok = true;
            if flags & MF_TELEPORTING == 0 && self.g.tmceilingz.wrapping_sub(z) < h { return false; }
            if flags & MF_TELEPORTING == 0 && self.g.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT { return false; }
            if flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.g.tmfloorz.wrapping_sub(self.g.tmdropoffz) > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(id);
        let (oldx, oldy) = (self.mo(id).x, self.mo(id).y);
        {
            let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
            let m = self.mo_mut(id);
            m.floorz = fz;
            m.ceilingz = cz;
        }
        let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
        { let m = self.mo_mut(id); m.floorz = fz; m.ceilingz = cz; m.x = x; m.y = y; }
        self.set_thing_position(id);
        if self.mo(id).flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            while self.g.numspechit > 0 {
                self.g.numspechit -= 1;
                let ld = self.g.spechit[self.g.numspechit as usize];
                let (nx, ny) = (self.mo(id).x, self.mo(id).y);
                let side = self.line_side(nx, ny, ld);
                let oldside = self.line_side(oldx, oldy, ld);
                if side != oldside && self.level.m.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, id);
                }
            }
            self.g.numspechit -= 1;
        }
        true
    }

    /// §6 sliding.
    pub fn slide_move(&mut self, mo: Id) {
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 { self.stairstep(mo); return; }
            let m = self.mo(mo).clone();
            let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
            let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
            let mut bestfrac = FRACUNIT + 1;
            let mut bestline: Option<usize> = None;
            for (sx, sy) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                let (_, ics) = self.path_traverse(sx, sy, sx.wrapping_add(m.momx), sy.wrapping_add(m.momy), false);
                for ic in ics {
                    let InterceptKind::Line(li) = ic.kind else { continue };
                    if self.slide_blocks(mo, li) {
                        if ic.frac < bestfrac { bestfrac = ic.frac; bestline = Some(li); }
                        break;
                    }
                }
            }
            let Some(bl) = bestline else { self.stairstep(mo); return };
            if bestfrac == FRACUNIT + 1 { self.stairstep(mo); return; }
            bestfrac -= 0x800;
            if bestfrac > 0 {
                let m = self.mo(mo);
                let newx = fmul(m.momx, bestfrac);
                let newy = fmul(m.momy, bestfrac);
                let (x, y) = (m.x, m.y);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) { self.stairstep(mo); return; }
            }
            bestfrac = FRACUNIT - (bestfrac + 0x800);
            if bestfrac > FRACUNIT { bestfrac = FRACUNIT; }
            if bestfrac <= 0 { return; }
            let m = self.mo(mo);
            let mut tmxmove = fmul(m.momx, bestfrac);
            let mut tmymove = fmul(m.momy, bestfrac);
            self.hit_slide_line(mo, bl, &mut tmxmove, &mut tmymove);
            { let m = self.mo_mut(mo); m.momx = tmxmove; m.momy = tmymove; }
            let (x, y) = (self.mo(mo).x, self.mo(mo).y);
            if self.try_move(mo, x.wrapping_add(tmxmove), y.wrapping_add(tmymove)) { return; }
        }
    }

    fn stairstep(&mut self, mo: Id) {
        let m = self.mo(mo);
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    fn slide_blocks(&mut self, mo: Id, li: usize) -> bool {
        let line = &self.level.m.lines[li];
        if line.flags & ML_TWOSIDED == 0 {
            let (x, y) = (self.mo(mo).x, self.mo(mo).y);
            return self.line_side(x, y, li) == 0;
        }
        self.line_opening(li);
        let m = self.mo(mo);
        if self.g.openrange < m.height { return true; }
        if self.g.opentop.wrapping_sub(m.z) < m.height { return true; }
        if self.g.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT { return true; }
        false
    }

    fn hit_slide_line(&mut self, mo: Id, ld: usize, xm: &mut Fixed, ym: &mut Fixed) {
        let line = &self.level.m.lines[ld];
        if line.slopetype == Slope::Horizontal { *ym = 0; return; }
        if line.slopetype == Slope::Vertical { *xm = 0; return; }
        let (x, y) = (self.mo(mo).x, self.mo(mo).y);
        let side = self.line_side(x, y, ld);
        let mut lineangle = point_to_angle2(0, 0, line.dx, line.dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle2(0, 0, *xm, *ym);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 { deltaangle = deltaangle.wrapping_add(ANG180); }
        let la = fine(lineangle);
        let da = fine(deltaangle);
        let movelen = approx_distance(*xm, *ym);
        let newlen = fmul(movelen, finecosine(da));
        *xm = fmul(newlen, finecosine(la));
        *ym = fmul(newlen, finesine(la));
    }

    /// §8 aiming.
    pub fn aim_line_attack(&mut self, t1: Id, angle: Angle, distance: Fixed) -> Fixed {
        let f = fine(angle);
        let (x, y, z, h) = { let m = self.mo(t1); (m.x, m.y, m.z, m.height) };
        self.aim_from(Some(t1), x, y, z, h, angle, distance, f)
    }

    pub fn aim_from(&mut self, shooter: Option<Id>, x: Fixed, y: Fixed, z: Fixed, h: Fixed, _angle: Angle, distance: Fixed, f: usize) -> Fixed {
        let d = distance >> FRACBITS;
        let x2 = x.wrapping_add(d.wrapping_mul(finecosine(f)));
        let y2 = y.wrapping_add(d.wrapping_mul(finesine(f)));
        let shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        let mut topslope = 100 * FRACUNIT / 160;
        let mut bottomslope = -100 * FRACUNIT / 160;
        self.g.attackrange = distance;
        self.g.linetarget = None;
        let (_, ics) = self.path_traverse(x, y, x2, y2, true);
        let mut aimslope = 0;
        for ic in ics {
            match ic.kind {
                InterceptKind::Line(li) => {
                    let line = &self.level.m.lines[li];
                    if line.flags & ML_TWOSIDED == 0 { break; }
                    self.line_opening(li);
                    if self.g.openbottom >= self.g.opentop { break; }
                    let dist = fmul(self.g.attackrange, ic.frac);
                    let line = &self.level.m.lines[li];
                    let (ff, bf, fc, bc) = match line.backsector {
                        Some(b) => {
                            let fs = &self.level.m.sectors[line.frontsector];
                            let bs = &self.level.m.sectors[b];
                            (fs.floorheight, bs.floorheight, fs.ceilingheight, bs.ceilingheight)
                        }
                        None => (0, 1, 0, 1),
                    };
                    if ff != bf {
                        let slope = fdiv(self.g.openbottom.wrapping_sub(shootz), dist);
                        if slope > bottomslope { bottomslope = slope; }
                    }
                    if fc != bc {
                        let slope = fdiv(self.g.opentop.wrapping_sub(shootz), dist);
                        if slope < topslope { topslope = slope; }
                    }
                    if topslope <= bottomslope { break; }
                }
                InterceptKind::Thing(th) => {
                    if Some(th) == shooter { continue; }
                    let t = self.mo(th);
                    if t.flags & MF_SHOOTABLE == 0 { continue; }
                    let dist = fmul(self.g.attackrange, ic.frac);
                    let mut thingtopslope = fdiv(t.z.wrapping_add(t.height).wrapping_sub(shootz), dist);
                    if thingtopslope < bottomslope { continue; }
                    let mut thingbottomslope = fdiv(t.z.wrapping_sub(shootz), dist);
                    if thingbottomslope > topslope { continue; }
                    if thingtopslope > topslope { thingtopslope = topslope; }
                    if thingbottomslope < bottomslope { thingbottomslope = bottomslope; }
                    aimslope = (thingtopslope.wrapping_add(thingbottomslope)) / 2;
                    self.g.linetarget = Some(th);
                    return aimslope;
                }
            }
        }
        aimslope
    }

    /// §9 shots.
    pub fn line_attack(&mut self, t1: Id, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let f = fine(angle);
        let (x, y, z, h) = { let m = self.mo(t1); (m.x, m.y, m.z, m.height) };
        let d = distance >> FRACBITS;
        let x2 = x.wrapping_add(d.wrapping_mul(finecosine(f)));
        let y2 = y.wrapping_add(d.wrapping_mul(finesine(f)));
        let shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.g.attackrange = distance;
        let (trace, ics) = self.path_traverse(x, y, x2, y2, true);
        for ic in ics {
            match ic.kind {
                InterceptKind::Line(li) => {
                    if self.level.m.lines[li].special != 0 { self.shoot_special_line(t1, li); }
                    let line = &self.level.m.lines[li];
                    let mut hit = line.flags & ML_TWOSIDED == 0;
                    if !hit {
                        self.line_opening(li);
                        let dist = fmul(self.g.attackrange, ic.frac);
                        let line = &self.level.m.lines[li];
                        let (ff, bf, fc, bc) = match line.backsector {
                            Some(b) => {
                                let fs = &self.level.m.sectors[line.frontsector];
                                let bs = &self.level.m.sectors[b];
                                (fs.floorheight, bs.floorheight, fs.ceilingheight, bs.ceilingheight)
                            }
                            None => (0, 1, 0, 1),
                        };
                        if ff != bf {
                            let s = fdiv(self.g.openbottom.wrapping_sub(shootz), dist);
                            if s > slope { hit = true; }
                        }
                        if !hit && fc != bc {
                            let s = fdiv(self.g.opentop.wrapping_sub(shootz), dist);
                            if s < slope { hit = true; }
                        }
                    }
                    if !hit { continue; }
                    let frac = ic.frac.wrapping_sub(fdiv(4 * FRACUNIT, self.g.attackrange));
                    let px = trace.x.wrapping_add(fmul(trace.dx, frac));
                    let py = trace.y.wrapping_add(fmul(trace.dy, frac));
                    let pz = shootz.wrapping_add(fmul(slope, fmul(frac, self.g.attackrange)));
                    let line = &self.level.m.lines[li];
                    let fs = &self.level.m.sectors[line.frontsector];
                    if fs.ceilingpic == self.level.sky_flat {
                        if pz > fs.ceilingheight { return; }
                        if let Some(b) = line.backsector {
                            if self.level.m.sectors[b].ceilingpic == self.level.sky_flat { return; }
                        }
                    }
                    self.spawn_puff(px, py, pz);
                    return;
                }
                InterceptKind::Thing(th) => {
                    if th == t1 { continue; }
                    let t = self.mo(th);
                    if t.flags & MF_SHOOTABLE == 0 { continue; }
                    let dist = fmul(self.g.attackrange, ic.frac);
                    let thingtopslope = fdiv(t.z.wrapping_add(t.height).wrapping_sub(shootz), dist);
                    if thingtopslope < slope { continue; }
                    let thingbottomslope = fdiv(t.z.wrapping_sub(shootz), dist);
                    if thingbottomslope > slope { continue; }
                    let frac = ic.frac.wrapping_sub(fdiv(10 * FRACUNIT, self.g.attackrange));
                    let px = trace.x.wrapping_add(fmul(trace.dx, frac));
                    let py = trace.y.wrapping_add(fmul(trace.dy, frac));
                    let pz = shootz.wrapping_add(fmul(slope, fmul(frac, self.g.attackrange)));
                    if self.mo(th).flags & MF_NO_BLOOD != 0 { self.spawn_puff(px, py, pz); }
                    else { self.spawn_blood(px, py, pz, damage); }
                    if damage != 0 { self.damage_mobj(th, Some(t1), Some(t1), damage); }
                    return;
                }
            }
        }
    }

    /// §10 using, from an object's place and angle. `user` is the object that uses (body or host).
    pub fn use_lines(&mut self, user: Id) {
        let m = self.mo(user);
        let f = fine(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(f)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(f)));
        let (_, ics) = self.path_traverse(x1, y1, x2, y2, false);
        for ic in ics {
            let InterceptKind::Line(li) = ic.kind else { continue };
            if self.level.m.lines[li].special == 0 {
                self.line_opening(li);
                if self.g.openrange <= 0 {
                    self.start_sound(Some(user), SFX_NOWAY);
                    return;
                }
                continue;
            }
            let (x, y) = (self.mo(user).x, self.mo(user).y);
            let side = self.line_side(x, y, li);
            self.use_special_line(user, li, side);
            return;
        }
    }

    /// §11 blasts.
    pub fn radius_attack(&mut self, spot: Id, source: Option<Id>, damage: i32) {
        let dist = (damage + (MAXRADIUS >> FRACBITS)) << FRACBITS;
        let _ = dist;
        let dist = damage << FRACBITS;
        let (sx, sy) = (self.mo(spot).x, self.mo(spot).y);
        let (ox, oy) = (self.level.m.bmaporgx, self.level.m.bmaporgy);
        let yh = (sy.wrapping_add(dist).wrapping_sub(oy)) >> 23;
        let yl = (sy.wrapping_sub(dist).wrapping_sub(oy)) >> 23;
        let xh = (sx.wrapping_add(dist).wrapping_sub(ox)) >> 23;
        let xl = (sx.wrapping_sub(dist).wrapping_sub(ox)) >> 23;
        self.g.bombspot = spot;
        self.g.bombsource = source;
        self.g.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things(x, y, |g, t| g.pit_radius_attack(t));
            }
        }
    }

    fn pit_radius_attack(&mut self, thing: Id) -> bool {
        let t = self.mo(thing);
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        if t.kind == MT_CYBORG || t.kind == MT_SPIDER { return true; }
        let spot = self.g.bombspot;
        let s = self.mo(spot);
        let dx = (t.x.wrapping_sub(s.x)).wrapping_abs();
        let dy = (t.y.wrapping_sub(s.y)).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = (dist.wrapping_sub(t.radius)) >> FRACBITS;
        if dist < 0 { dist = 0; }
        if dist >= self.g.bombdamage { return true; }
        if self.check_sight(thing, spot) {
            let dmg = self.g.bombdamage - dist;
            let src = self.g.bombsource;
            self.damage_mobj(thing, Some(spot), src, dmg);
        }
        true
    }

    /// §12 squeeze check for a sector. Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.g.nofit = false;
        self.g.crushchange = crunch;
        let prev = self.g.in_sector_change;
        self.g.in_sector_change = true;
        let bb = self.level.m.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things(x, y, |g, t| g.pit_change_sector(t));
            }
        }
        self.g.in_sector_change = prev;
        self.g.nofit
    }

    fn pit_change_sector(&mut self, thing: Id) -> bool {
        // height clip
        let onfloor = self.mo(thing).floorz == self.mo(thing).z;
        let (x, y) = (self.mo(thing).x, self.mo(thing).y);
        self.check_position(thing, x, y);
        let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
        {
            let m = self.mo_mut(thing);
            m.floorz = fz;
            m.ceilingz = cz;
            if onfloor { m.z = m.floorz; }
            else if m.z.wrapping_add(m.height) > m.ceilingz { m.z = m.ceilingz.wrapping_sub(m.height); }
        }
        let m = self.mo(thing);
        if m.ceilingz.wrapping_sub(m.floorz) >= m.height { return true; }
        if m.health <= 0 {
            self.set_mobj_state(thing, 895);
            let m = self.mo_mut(thing);
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if m.flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if m.flags & MF_SHOOTABLE == 0 { return true; }
        self.g.nofit = true;
        if self.g.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = self.mo(thing);
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, MT_BLOOD);
            let a = self.rng.spread(12);
            self.mo_mut(mo).momx = a;
            let b = self.rng.spread(12);
            self.mo_mut(mo).momy = b;
        }
        true
    }

    /// §5 teleport placement.
    pub fn teleport_move(&mut self, thing: Id, x: Fixed, y: Fixed) -> bool {
        self.g.tmthing = thing;
        self.g.tmflags = self.mo(thing).flags;
        self.g.tmx = x;
        self.g.tmy = y;
        let r = self.mo(thing).radius;
        self.g.tmbbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let ss = self.point_in_subsector(x, y);
        let sec = self.level.m.subsectors[ss].sector;
        self.g.ceilingline = None;
        self.g.tmfloorz = self.level.m.sectors[sec].floorheight;
        self.g.tmdropoffz = self.g.tmfloorz;
        self.g.tmceilingz = self.level.m.sectors[sec].ceilingheight;
        self.g.validcount = self.g.validcount.wrapping_add(1);
        self.g.numspechit = 0;
        self.g.spechit.clear();
        let (ox, oy) = (self.level.m.bmaporgx, self.level.m.bmaporgy);
        let bb = self.g.tmbbox;
        let xl = (bb[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> 23;
        let xh = (bb[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> 23;
        let yl = (bb[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> 23;
        let yh = (bb[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> 23;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, |g, t| g.pit_stomp_thing(t)) { return false; }
            }
        }
        self.unset_thing_position(thing);
        let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
        { let m = self.mo_mut(thing); m.floorz = fz; m.ceilingz = cz; m.x = x; m.y = y; }
        self.set_thing_position(thing);
        true
    }

    fn pit_stomp_thing(&mut self, thing: Id) -> bool {
        let t = self.mo(thing);
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let tm = self.g.tmthing;
        let blockdist = t.radius.wrapping_add(self.mo(tm).radius);
        if (t.x.wrapping_sub(self.g.tmx)).wrapping_abs() >= blockdist || (t.y.wrapping_sub(self.g.tmy)).wrapping_abs() >= blockdist { return true; }
        if thing == tm { return true; }
        if self.mo(tm).player.is_none() && self.map != 30 { return false; }
        self.damage_mobj(thing, Some(tm), Some(tm), 10000);
        true
    }
}
