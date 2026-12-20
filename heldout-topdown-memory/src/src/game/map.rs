//! Movement, collision, shooting, using and radius damage (p_map).

use super::maputl::*;
use super::*;

impl Game {
    fn set_tm(&mut self, thing: MobjId, x: Fixed, y: Fixed) {
        let r = self.mo(thing).radius;
        self.tmthing = thing;
        self.tmflags = self.mo(thing).flags;
        self.tmx = x;
        self.tmy = y;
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
        self.spechit.clear();
    }

    fn block_range(&self, extra: Fixed) -> (i32, i32, i32, i32) {
        let lv = &self.level;
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(extra)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(extra)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(extra)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(extra)) >> MAPBLOCKSHIFT;
        (xl, xh, yl, yh)
    }

    fn pit_stomp_thing(&mut self, thing: MobjId) -> bool {
        let t = self.mo(thing);
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = self.mo(self.tmthing);
        let blockdist = t.radius + tm.radius;
        if (t.x - self.tmx).abs() >= blockdist || (t.y - self.tmy).abs() >= blockdist {
            return true;
        }
        if thing == self.tmthing {
            return true;
        }
        if tm.player.is_none() && self.gamemap != 30 {
            return false;
        }
        let tmt = self.tmthing;
        self.damage_mobj(thing, Some(tmt), Some(tmt), 10000);
        true
    }

    /// P_TeleportMove
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.set_tm(thing, x, y);
        let (xl, xh, yl, yh) = self.block_range(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_stomp_thing(t)) {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        let m = self.mo_mut(thing);
        m.floorz = fz;
        m.ceilingz = cz;
        m.x = x;
        m.y = y;
        self.set_thing_position(thing);
        true
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = &self.level.lines[ld];
        let bb = &self.tmbbox;
        if bb[BOXRIGHT] <= l.bbox[BOXLEFT]
            || bb[BOXLEFT] >= l.bbox[BOXRIGHT]
            || bb[BOXTOP] <= l.bbox[BOXBOTTOM]
            || bb[BOXBOTTOM] >= l.bbox[BOXTOP]
        {
            return true;
        }
        if box_on_line_side(&self.tmbbox, &self.level, ld) != -1 {
            return true;
        }
        if l.backsector.is_none() {
            return false;
        }
        let tm = self.mo(self.tmthing);
        if tm.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = l.special;
        self.line_opening(ld);
        if self.opening.top < self.tmceilingz {
            self.tmceilingz = self.opening.top;
            self.ceilingline = Some(ld);
        }
        if self.opening.bottom > self.tmfloorz {
            self.tmfloorz = self.opening.bottom;
        }
        if self.opening.lowfloor < self.tmdropoffz {
            self.tmdropoffz = self.opening.lowfloor;
        }
        if special != 0 {
            self.spechit.push(ld);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let t = self.mo(thing).clone();
        if t.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tmid = self.tmthing;
        let tm = self.mo(tmid).clone();
        let blockdist = t.radius + tm.radius;
        if (t.x - self.tmx).abs() >= blockdist || (t.y - self.tmy).abs() >= blockdist {
            return true;
        }
        if thing == tmid {
            return true;
        }
        if tm.flags & MF_SKULLFLY != 0 {
            let damage = ((self.p_random() % 8) + 1) * self.info.mobjinfo[tm.kind].damage;
            self.damage_mobj(thing, Some(tmid), Some(tmid), damage);
            let ss = self.info.mobjinfo[tm.kind].spawnstate;
            let m = self.mo_mut(tmid);
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            self.set_mobj_state(tmid, ss);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > t.z + t.height {
                return true;
            }
            if tm.z + tm.height < t.z {
                return true;
            }
            if let Some(tg) = tm.target {
                let tk = self.mo(tg).kind;
                if tk == t.kind || (tk == MT_KNIGHT && t.kind == MT_BRUISER) || (tk == MT_BRUISER && t.kind == MT_KNIGHT) {
                    if thing == tg {
                        return true;
                    }
                    if t.kind != MT_PLAYER {
                        return false;
                    }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 {
                return t.flags & MF_SOLID == 0;
            }
            let damage = ((self.p_random() % 8) + 1) * self.info.mobjinfo[tm.kind].damage;
            self.damage_mobj(thing, Some(tmid), tm.target, damage);
            return false;
        }
        if t.flags & MF_SPECIAL != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.touch_special_thing(thing, tmid);
            }
            return !solid;
        }
        t.flags & MF_SOLID == 0
    }

    /// P_CheckPosition
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.set_tm(thing, x, y);
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let (xl, xh, yl, yh) = self.block_range(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_check_thing(t)) {
                    return false;
                }
            }
        }
        let (xl, xh, yl, yh) = self.block_range(0);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, l| g.pit_check_line(l)) {
                    return false;
                }
            }
        }
        true
    }

    /// P_TryMove
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = self.mo(thing).clone();
        if m.flags & MF_NOCLIP == 0 {
            if self.tmceilingz - self.tmfloorz < m.height {
                return false;
            }
            self.floatok = true;
            if m.flags & MF_TELEPORT == 0 && self.tmceilingz - m.z < m.height {
                return false;
            }
            if m.flags & MF_TELEPORT == 0 && self.tmfloorz - m.z > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz - self.tmdropoffz > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (m.x, m.y);
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        {
            let m = self.mo_mut(thing);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mo(thing).flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            while let Some(ld) = self.spechit.pop() {
                let (tx, ty) = (self.mo(thing).x, self.mo(thing).y);
                let side = point_on_line_side(tx, ty, &self.level, ld);
                let oldside = point_on_line_side(oldx, oldy, &self.level, ld);
                if side != oldside && self.level.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    /// P_ThingHeightClip
    pub fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let onfloor = self.mo(thing).z == self.mo(thing).floorz;
        let (x, y) = (self.mo(thing).x, self.mo(thing).y);
        self.check_position(thing, x, y);
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        let m = self.mo_mut(thing);
        m.floorz = fz;
        m.ceilingz = cz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z + m.height > m.ceilingz {
            m.z = m.ceilingz - m.height;
        }
        m.ceilingz - m.floorz >= m.height
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let l = &self.level.lines[ld];
        if l.slopetype == SlopeType::Horizontal {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == SlopeType::Vertical {
            self.tmxmove = 0;
            return;
        }
        let sm = self.mo(self.slidemo);
        let side = point_on_line_side(sm.x, sm.y, &self.level, ld);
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
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    fn ptr_slide_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        let sm = self.mo(self.slidemo).clone();
        let blocking = if self.level.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(sm.x, sm.y, &self.level, li) != 0 {
                return true;
            }
            true
        } else {
            self.line_opening(li);
            self.opening.range < sm.height || self.opening.top - sm.z < sm.height || self.opening.bottom - sm.z > 24 * FRACUNIT
        };
        if !blocking {
            return true;
        }
        if ic.frac < self.bestslidefrac {
            self.secondslidefrac = self.bestslidefrac;
            self.secondslideline = self.bestslideline;
            self.bestslidefrac = ic.frac;
            self.bestslideline = Some(li);
        }
        false
    }

    /// P_SlideMove
    pub fn slide_move(&mut self, mo: MobjId) {
        self.slidemo = mo;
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
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx + m.momx, leady + m.momy, PT_ADDLINES, &mut |g, ic| g.ptr_slide_traverse(ic));
            self.path_traverse(trailx, leady, trailx + m.momx, leady + m.momy, PT_ADDLINES, &mut |g, ic| g.ptr_slide_traverse(ic));
            self.path_traverse(leadx, traily, leadx + m.momx, traily + m.momy, PT_ADDLINES, &mut |g, ic| g.ptr_slide_traverse(ic));
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let newx = fixed_mul(m.momx, self.bestslidefrac);
                let newy = fixed_mul(m.momy, self.bestslidefrac);
                if !self.try_move(mo, m.x + newx, m.y + newy) {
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
            let m = self.mo(mo).clone();
            self.tmxmove = fixed_mul(m.momx, self.bestslidefrac);
            self.tmymove = fixed_mul(m.momy, self.bestslidefrac);
            if let Some(bl) = self.bestslideline {
                self.hit_slide_line(bl);
            }
            let (tx, ty) = (self.tmxmove, self.tmymove);
            {
                let mm = self.mo_mut(mo);
                mm.momx = tx;
                mm.momy = ty;
            }
            if self.try_move(mo, m.x + tx, m.y + ty) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let m = self.mo(mo).clone();
        if !self.try_move(mo, m.x, m.y + m.momy) {
            let m = self.mo(mo).clone();
            self.try_move(mo, m.x + m.momx, m.y);
        }
    }

    fn ptr_aim_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                let l = &self.level.lines[li];
                if l.flags & ML_TWOSIDED == 0 {
                    return false;
                }
                let (fs, bs) = (l.frontsector.unwrap(), l.backsector);
                let Some(bs) = bs else { return false };
                self.line_opening(li);
                if self.opening.bottom >= self.opening.top {
                    return false;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let (f, b) = (&self.level.sectors[fs], &self.level.sectors[bs]);
                if f.floorheight != b.floorheight {
                    let slope = fixed_div(self.opening.bottom - self.shootz, dist);
                    if slope > self.bottomslope {
                        self.bottomslope = slope;
                    }
                }
                if f.ceilingheight != b.ceilingheight {
                    let slope = fixed_div(self.opening.top - self.shootz, dist);
                    if slope < self.topslope {
                        self.topslope = slope;
                    }
                }
                self.topslope > self.bottomslope
            }
            InterceptKind::Thing(th) => {
                if th == self.shootthing {
                    return true;
                }
                let t = self.mo(th);
                if t.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let mut thingtopslope = fixed_div(t.z + t.height - self.shootz, dist);
                if thingtopslope < self.bottomslope {
                    return true;
                }
                let mut thingbottomslope = fixed_div(t.z - self.shootz, dist);
                if thingbottomslope > self.topslope {
                    return true;
                }
                if thingtopslope > self.topslope {
                    thingtopslope = self.topslope;
                }
                if thingbottomslope < self.bottomslope {
                    thingbottomslope = self.bottomslope;
                }
                self.aimslope = (thingtopslope + thingbottomslope) / 2;
                self.linetarget = Some(th);
                false
            }
        }
    }

    fn ptr_shoot_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                if self.level.lines[li].special != 0 {
                    let st = self.shootthing;
                    self.shoot_special_line(st, li);
                }
                let l = &self.level.lines[li];
                let mut hit = l.flags & ML_TWOSIDED == 0 || l.backsector.is_none();
                if !hit {
                    let (fs, bs) = (l.frontsector.unwrap(), l.backsector.unwrap());
                    self.line_opening(li);
                    let dist = fixed_mul(self.attackrange, ic.frac);
                    let (f, b) = (&self.level.sectors[fs], &self.level.sectors[bs]);
                    if f.floorheight != b.floorheight {
                        let slope = fixed_div(self.opening.bottom - self.shootz, dist);
                        if slope > self.aimslope {
                            hit = true;
                        }
                    }
                    if !hit && f.ceilingheight != b.ceilingheight {
                        let slope = fixed_div(self.opening.top - self.shootz, dist);
                        if slope < self.aimslope {
                            hit = true;
                        }
                    }
                    if !hit {
                        return true;
                    }
                }
                let frac = ic.frac - fixed_div(4 * FRACUNIT, self.attackrange);
                let x = self.trace.x + fixed_mul(self.trace.dx, frac);
                let y = self.trace.y + fixed_mul(self.trace.dy, frac);
                let z = self.shootz + fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange));
                let l = &self.level.lines[li];
                let f = &self.level.sectors[l.frontsector.unwrap()];
                if f.ceilingpic == self.skyflatnum {
                    if z > f.ceilingheight {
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
            InterceptKind::Thing(th) => {
                if th == self.shootthing {
                    return true;
                }
                let t = self.mo(th).clone();
                if t.flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let thingtopslope = fixed_div(t.z + t.height - self.shootz, dist);
                if thingtopslope < self.aimslope {
                    return true;
                }
                let thingbottomslope = fixed_div(t.z - self.shootz, dist);
                if thingbottomslope > self.aimslope {
                    return true;
                }
                let frac = ic.frac - fixed_div(10 * FRACUNIT, self.attackrange);
                let x = self.trace.x + fixed_mul(self.trace.dx, frac);
                let y = self.trace.y + fixed_mul(self.trace.dy, frac);
                let z = self.shootz + fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange));
                if t.flags & MF_NOBLOOD != 0 {
                    self.spawn_puff(x, y, z);
                } else {
                    let d = self.la_damage;
                    self.spawn_blood(x, y, z, d);
                }
                if self.la_damage != 0 {
                    let st = self.shootthing;
                    let d = self.la_damage;
                    self.damage_mobj(th, Some(st), Some(st), d);
                }
                false
            }
        }
    }

    /// P_AimLineAttack
    pub fn aim_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed) -> Fixed {
        let an = fine(angle);
        self.shootthing = t1;
        let m = self.mo(t1).clone();
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        let (x1, y1) = (m.x, m.y);
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.ptr_aim_traverse(ic));
        if self.linetarget.is_some() {
            self.aimslope
        } else {
            0
        }
    }

    /// P_LineAttack
    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = fine(angle);
        self.shootthing = t1;
        self.la_damage = damage;
        let m = self.mo(t1).clone();
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        self.attackrange = distance;
        self.aimslope = slope;
        let (x1, y1) = (m.x, m.y);
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.ptr_shoot_traverse(ic));
    }

    /// The object that a bullet aim of the player would find, without changing the game
    /// (for the target mark). Restores every variable that the game reads later.
    pub fn player_aim_target(&mut self, player: usize) -> Option<MobjId> {
        let mo = self.players[player].mo?;
        if self.players[player].health <= 0 || self.mo(mo).health <= 0 {
            return None;
        }
        let saved = (
            self.shootthing,
            self.shootz,
            self.topslope,
            self.bottomslope,
            self.attackrange,
            self.linetarget,
            self.aimslope,
            self.trace,
            self.earlyout,
            self.opening,
        );
        let angle = self.mo(mo).angle;
        self.aim_line_attack(mo, angle, 16 * 64 * FRACUNIT);
        let t = self.linetarget;
        self.intercepts.clear();
        (
            self.shootthing,
            self.shootz,
            self.topslope,
            self.bottomslope,
            self.attackrange,
            self.linetarget,
            self.aimslope,
            self.trace,
            self.earlyout,
            self.opening,
        ) = saved;
        t
    }

    fn ptr_use_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        if self.level.lines[li].special == 0 {
            self.line_opening(li);
            if self.opening.range <= 0 {
                let u = self.usething;
                self.mobj_sound(u, SFX_NOWAY);
                return false;
            }
            return true;
        }
        let u = self.mo(self.usething);
        let side = if point_on_line_side(u.x, u.y, &self.level, li) == 1 { 1 } else { 0 };
        let ut = self.usething;
        self.use_special_line(ut, li, side);
        false
    }

    /// P_UseLines
    pub fn use_lines(&mut self, player: usize) {
        let Some(mo) = self.players[player].mo else { return };
        self.usething = mo;
        let m = self.mo(mo);
        let an = fine(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1 + (USERANGE >> FRACBITS) * finecosine(an);
        let y2 = y1 + (USERANGE >> FRACBITS) * finesine(an);
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut |g, ic| g.ptr_use_traverse(ic));
    }

    fn pit_radius_attack(&mut self, thing: MobjId) -> bool {
        let t = self.mo(thing);
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if t.kind == MT_CYBORG || t.kind == MT_SPIDER {
            return true;
        }
        let bs = self.mo(self.bombspot);
        let dx = (t.x - bs.x).abs();
        let dy = (t.y - bs.y).abs();
        let mut dist = dx.max(dy);
        dist = (dist - t.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return true;
        }
        let spot = self.bombspot;
        if self.check_sight(thing, spot) {
            let (src, dmg) = (self.bombsource, self.bombdamage - dist);
            self.damage_mobj(thing, Some(spot), src, dmg);
        }
        true
    }

    /// P_RadiusAttack
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        // as in the original: (damage + MAXRADIUS) << FRACBITS, where MAXRADIUS vanishes in the overflow
        let dist = damage.wrapping_add(MAXRADIUS).wrapping_shl(FRACBITS as u32);
        let s = self.mo(spot);
        let lv = &self.level;
        let yh = (s.y + dist - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = (s.y - dist - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = (s.x + dist - lv.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = (s.x - dist - lv.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_radius_attack(t));
            }
        }
    }

    fn pit_change_sector(&mut self, thing: MobjId) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        let t = self.mo(thing);
        if t.health <= 0 {
            self.set_mobj_state(thing, S_GIBS);
            let m = self.mo_mut(thing);
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if t.flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let t = self.mo(thing);
            let (x, y, z) = (t.x, t.y, t.z + t.height / 2);
            let mo = self.spawn_mobj(x, y, z, MT_BLOOD);
            let a = self.p_random();
            let b = self.p_random();
            self.mo_mut(mo).momx = (a - b) << 12;
            let a = self.p_random();
            let b = self.p_random();
            self.mo_mut(mo).momy = (a - b) << 12;
        }
        true
    }

    /// P_ChangeSector
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_change_sector(t));
            }
        }
        self.nofit
    }
}
