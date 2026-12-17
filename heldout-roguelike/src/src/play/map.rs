//! Position checks, moves, sliding, aiming, shots, use, blasts, sector changes (chapter 05).
use super::maputl::*;
use super::world::*;
use crate::fixed::*;
use crate::level::*;

impl World {
    fn spechit_add(&mut self, ln: usize) {
        let n = self.numspechit as usize;
        if self.spechit.len() <= n {
            self.spechit.resize(n + 1, 0);
        }
        self.spechit[n] = ln;
        self.numspechit += 1;
        let k = self.numspechit;
        if k > 8 {
            let addr = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(ln as i32));
            match k {
                9 => self.tmbbox[BOXTOP] = addr,
                10 => self.tmbbox[BOXBOTTOM] = addr,
                11 => self.tmbbox[BOXLEFT] = addr,
                12 => self.tmbbox[BOXRIGHT] = addr,
                13 => self.crushchange = 1,
                14 => self.nofit = false,
                _ => {}
            }
        }
    }

    fn pit_check_line(&mut self, ln: usize) -> bool {
        let ld = self.level.lines[ln];
        if self.tmbbox[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || self.tmbbox[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || self.tmbbox[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || self.tmbbox[BOXBOTTOM] >= ld.bbox[BOXTOP]
        {
            return true;
        }
        if box_on_line_side(&self.tmbbox, &ld) != -1 {
            return true;
        }
        if ld.backsector.is_none() {
            return false;
        }
        let tm = self.tmthing.unwrap();
        let (tflags, tplayer) = {
            let t = self.mo(tm);
            (t.flags, t.player)
        };
        if tflags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tplayer.is_none() && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.line_opening(ln);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = Some(ln);
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoff {
            self.tmdropoff = self.lowfloor;
        }
        if ld.special != 0 {
            self.spechit_add(ln);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let th = self.mo(thing).clone();
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = self.tmthing.unwrap();
        let tmo = self.mo(tm).clone();
        let blockdist = th.radius.wrapping_add(tmo.radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        if tmo.flags & MF_SKULLFLY != 0 {
            let damage = ((self.p_random() % 8) + 1) * self.info.mobjinfo[tmo.ty].damage;
            self.damage_mobj(thing, Some(tm), Some(tm), damage);
            let t2 = self.tmthing.unwrap();
            let m = self.mom(t2);
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let ss = self.info.mobjinfo[self.mo(t2).ty].spawnstate;
            self.set_mobj_state(t2, ss);
            return false;
        }
        if tmo.flags & MF_MISSILE != 0 {
            if tmo.z > th.z.wrapping_add(th.height) {
                return true;
            }
            if tmo.z.wrapping_add(tmo.height) < th.z {
                return true;
            }
            if let Some(tg) = tmo.target {
                let tt = self.mo(tg).ty;
                if tt == th.ty || (tt == mt::KNIGHT && th.ty == mt::BRUISER) || (tt == mt::BRUISER && th.ty == mt::KNIGHT) {
                    if thing == tg {
                        return true;
                    }
                    if th.ty != mt::PLAYER {
                        return false;
                    }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 {
                return th.flags & MF_SOLID == 0;
            }
            let damage = ((self.p_random() % 8) + 1) * self.info.mobjinfo[tmo.ty].damage;
            self.damage_mobj(thing, Some(tm), tmo.target, damage);
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    /// P_CheckPosition (§3)
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        let (flags, radius) = {
            let t = self.mo(thing);
            (t.flags, t.radius)
        };
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let sec = self.sector_at(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoff = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let ox = self.level.bmaporgx;
        let oy = self.level.bmaporgy;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |w, t| w.pit_check_thing(t)) {
                    return false;
                }
            }
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |w, l| w.pit_check_line(l)) {
                    return false;
                }
            }
        }
        true
    }

    /// P_TryMove (§4)
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let t = self.mo(thing).clone();
        if t.flags & MF_NOCLIP == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < t.height {
                return false;
            }
            self.floatok = true;
            if t.flags & MF_TELEPORT == 0 && self.tmceilingz.wrapping_sub(t.z) < t.height {
                return false;
            }
            if t.flags & MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(t.z) > 24 * FRACUNIT {
                return false;
            }
            if t.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoff) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let oldx = t.x;
        let oldy = t.y;
        {
            let m = self.mom(thing);
            m.floorz = 0;
        }
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        {
            let m = self.mom(thing);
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
                if n == 0 {
                    break;
                }
                let ln = self.spechit[self.numspechit as usize];
                let (mx, my) = (self.mo(thing).x, self.mo(thing).y);
                let side = point_on_line_side(mx, my, &self.level.lines[ln]);
                let oldside = point_on_line_side(oldx, oldy, &self.level.lines[ln]);
                if side != oldside && self.level.lines[ln].special != 0 {
                    self.cross_special_line(ln, oldside as i32, thing);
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
        let m = self.mom(thing);
        m.floorz = fz;
        m.ceilingz = cz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    // ------------------------------------------------------------ sliding (§6)

    fn hit_slide_line(&self, slidemo: MobjId, ld: usize, tmxmove: &mut Fixed, tmymove: &mut Fixed) {
        let l = &self.level.lines[ld];
        if l.slopetype == SlopeType::Horizontal {
            *tmymove = 0;
            return;
        }
        if l.slopetype == SlopeType::Vertical {
            *tmxmove = 0;
            return;
        }
        let m = self.mo(slidemo);
        let side = point_on_line_side(m.x, m.y, l);
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, *tmxmove, *tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = fine(lineangle);
        let da = fine(deltaangle);
        let movelen = approx_distance(*tmxmove, *tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        *tmxmove = fixed_mul(newlen, finecosine(la));
        *tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn slide_move(&mut self, mo: MobjId) {
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            let mut stairstep = hitcount == 3;
            let mut bestslidefrac = FRACUNIT + 1;
            let mut bestslideline: Option<usize> = None;
            if !stairstep {
                let m = self.mo(mo).clone();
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
                let mut trav = |w: &mut World, ic: &Intercept, _t: &Divline| -> bool {
                    let InterceptD::Line(li) = ic.d else { return true };
                    let l = w.level.lines[li];
                    let s = w.mo(mo).clone();
                    let blocking;
                    if l.flags & ML_TWOSIDED == 0 {
                        if point_on_line_side(s.x, s.y, &l) != 0 {
                            return true;
                        }
                        blocking = true;
                    } else {
                        w.line_opening(li);
                        blocking = w.openrange < s.height
                            || w.opentop.wrapping_sub(s.z) < s.height
                            || w.openbottom.wrapping_sub(s.z) > 24 * FRACUNIT;
                    }
                    if !blocking {
                        return true;
                    }
                    if ic.frac < bestslidefrac {
                        bestslidefrac = ic.frac;
                        bestslideline = Some(li);
                    }
                    false
                };
                self.path_traverse(leadx, leady, leadx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, &mut trav);
                self.path_traverse(trailx, leady, trailx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, &mut trav);
                self.path_traverse(leadx, traily, leadx.wrapping_add(m.momx), traily.wrapping_add(m.momy), PT_ADDLINES, &mut trav);
                if bestslidefrac == FRACUNIT + 1 {
                    stairstep = true;
                }
            }
            if !stairstep {
                bestslidefrac -= 0x800;
                if bestslidefrac > 0 {
                    let m = self.mo(mo).clone();
                    let newx = fixed_mul(m.momx, bestslidefrac);
                    let newy = fixed_mul(m.momy, bestslidefrac);
                    if !self.try_move(mo, m.x.wrapping_add(newx), m.y.wrapping_add(newy)) {
                        stairstep = true;
                    }
                }
            }
            if stairstep {
                let m = self.mo(mo).clone();
                if !self.try_move(mo, m.x, m.y.wrapping_add(m.momy)) {
                    let m = self.mo(mo).clone();
                    self.try_move(mo, m.x.wrapping_add(m.momx), m.y);
                }
                return;
            }
            bestslidefrac = FRACUNIT - (bestslidefrac + 0x800);
            if bestslidefrac > FRACUNIT {
                bestslidefrac = FRACUNIT;
            }
            if bestslidefrac <= 0 {
                return;
            }
            let m = self.mo(mo).clone();
            let mut tmxmove = fixed_mul(m.momx, bestslidefrac);
            let mut tmymove = fixed_mul(m.momy, bestslidefrac);
            self.hit_slide_line(mo, bestslideline.unwrap(), &mut tmxmove, &mut tmymove);
            {
                let m = self.mom(mo);
                m.momx = tmxmove;
                m.momy = tmymove;
            }
            let m = self.mo(mo).clone();
            if self.try_move(mo, m.x.wrapping_add(tmxmove), m.y.wrapping_add(tmymove)) {
                return;
            }
        }
    }

    // ------------------------------------------------------------ aiming and shots (§8, §9)

    pub fn aim_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed) -> Fixed {
        let an = fine(angle);
        let m = self.mo(t1).clone();
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        let shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        let mut topslope: Fixed = 100 * FRACUNIT / 160;
        let mut bottomslope: Fixed = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        let mut aimslope = 0;
        let mut trav = |w: &mut World, ic: &Intercept, _t: &Divline| -> bool {
            match ic.d {
                InterceptD::Line(li) => {
                    let l = w.level.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        return false;
                    }
                    w.line_opening(li);
                    if w.openbottom >= w.opentop {
                        return false;
                    }
                    let dist = fixed_mul(w.attackrange, ic.frac);
                    let front = &w.level.sectors[l.frontsector];
                    let back = l.backsector.map(|b| &w.level.sectors[b]);
                    if back.map_or(true, |b| b.floorheight != front.floorheight) {
                        let slope = fixed_div(w.openbottom.wrapping_sub(shootz), dist);
                        if slope > bottomslope {
                            bottomslope = slope;
                        }
                    }
                    if back.map_or(true, |b| b.ceilingheight != front.ceilingheight) {
                        let slope = fixed_div(w.opentop.wrapping_sub(shootz), dist);
                        if slope < topslope {
                            topslope = slope;
                        }
                    }
                    topslope > bottomslope
                }
                InterceptD::Thing(th) => {
                    if th == t1 {
                        return true;
                    }
                    let t = w.mo(th);
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let dist = fixed_mul(w.attackrange, ic.frac);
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
                    aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
                    w.linetarget = Some(th);
                    false
                }
            }
        };
        self.path_traverse(m.x, m.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut trav);
        if self.linetarget.is_some() {
            aimslope
        } else {
            0
        }
    }

    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = fine(angle);
        let m = self.mo(t1).clone();
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        let shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        let aimslope = slope;
        let mut trav = |w: &mut World, ic: &Intercept, trace: &Divline| -> bool {
            match ic.d {
                InterceptD::Line(li) => {
                    if w.level.lines[li].special != 0 {
                        w.shoot_special_line(t1, li);
                    }
                    let l = w.level.lines[li];
                    let mut hit = false;
                    if l.flags & ML_TWOSIDED == 0 {
                        hit = true;
                    } else {
                        w.line_opening(li);
                        let dist = fixed_mul(w.attackrange, ic.frac);
                        let front = w.level.sectors[l.frontsector].clone();
                        match l.backsector {
                            None => {
                                if fixed_div(w.openbottom.wrapping_sub(shootz), dist) > aimslope {
                                    hit = true;
                                } else if fixed_div(w.opentop.wrapping_sub(shootz), dist) < aimslope {
                                    hit = true;
                                }
                            }
                            Some(b) => {
                                let back = &w.level.sectors[b];
                                if front.floorheight != back.floorheight && fixed_div(w.openbottom.wrapping_sub(shootz), dist) > aimslope {
                                    hit = true;
                                } else if front.ceilingheight != back.ceilingheight
                                    && fixed_div(w.opentop.wrapping_sub(shootz), dist) < aimslope
                                {
                                    hit = true;
                                }
                            }
                        }
                    }
                    if !hit {
                        return true;
                    }
                    let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, w.attackrange));
                    let x = trace.x.wrapping_add(fixed_mul(trace.dx, frac));
                    let y = trace.y.wrapping_add(fixed_mul(trace.dy, frac));
                    let z = shootz.wrapping_add(fixed_mul(aimslope, fixed_mul(frac, w.attackrange)));
                    let fs = &w.level.sectors[l.frontsector];
                    if fs.ceilingpic == w.skyflatnum {
                        if z > fs.ceilingheight {
                            return false;
                        }
                        if let Some(b) = l.backsector {
                            if w.level.sectors[b].ceilingpic == w.skyflatnum {
                                return false;
                            }
                        }
                    }
                    w.spawn_puff(x, y, z);
                    false
                }
                InterceptD::Thing(th) => {
                    if th == t1 {
                        return true;
                    }
                    let t = w.mo(th).clone();
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let dist = fixed_mul(w.attackrange, ic.frac);
                    let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(shootz), dist);
                    if thingtopslope < aimslope {
                        return true;
                    }
                    let thingbottomslope = fixed_div(t.z.wrapping_sub(shootz), dist);
                    if thingbottomslope > aimslope {
                        return true;
                    }
                    let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, w.attackrange));
                    let x = trace.x.wrapping_add(fixed_mul(trace.dx, frac));
                    let y = trace.y.wrapping_add(fixed_mul(trace.dy, frac));
                    let z = shootz.wrapping_add(fixed_mul(aimslope, fixed_mul(frac, w.attackrange)));
                    if t.flags & MF_NOBLOOD != 0 {
                        w.spawn_puff(x, y, z);
                    } else {
                        w.spawn_blood(x, y, z, damage);
                    }
                    if damage != 0 {
                        w.damage_mobj(th, Some(t1), Some(t1), damage);
                    }
                    false
                }
            }
        };
        self.path_traverse(m.x, m.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut trav);
    }

    // ------------------------------------------------------------ use (§10)

    pub fn use_lines(&mut self, player: usize) {
        let usething = self.players[player].mo.unwrap();
        let m = self.mo(usething).clone();
        let an = fine(m.angle);
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        let mut trav = |w: &mut World, ic: &Intercept, _t: &Divline| -> bool {
            let InterceptD::Line(li) = ic.d else { return true };
            if w.level.lines[li].special == 0 {
                w.line_opening(li);
                if w.openrange <= 0 {
                    w.start_sound(SoundOrigin::Mobj(usething), sfx::NOWAY);
                    return false;
                }
                return true;
            }
            let u = w.mo(usething);
            let side = point_on_line_side(u.x, u.y, &w.level.lines[li]);
            w.use_special_line(usething, li, side as i32);
            false
        };
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut trav);
    }

    // ------------------------------------------------------------ blast (§11)

    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage.wrapping_add(MAXRADIUS).wrapping_shl(FRACBITS as u32);
        let s = self.mo(spot).clone();
        let yh = s.y.wrapping_add(dist).wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = s.y.wrapping_sub(dist).wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = s.x.wrapping_add(dist).wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = s.x.wrapping_sub(dist).wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |w, th| {
                    let t = w.mo(th).clone();
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    if t.ty == mt::CYBORG || t.ty == mt::SPIDER {
                        return true;
                    }
                    let sp = w.mo(spot);
                    let dx = t.x.wrapping_sub(sp.x).wrapping_abs();
                    let dy = t.y.wrapping_sub(sp.y).wrapping_abs();
                    let mut d = if dx > dy { dx } else { dy };
                    d = d.wrapping_sub(t.radius) >> FRACBITS;
                    if d < 0 {
                        d = 0;
                    }
                    if d >= damage {
                        return true;
                    }
                    if w.check_sight(th, spot) {
                        w.damage_mobj(th, Some(spot), source, damage - d);
                    }
                    true
                });
            }
        }
    }

    // ------------------------------------------------------------ sector changes (§12)

    fn pit_change_sector(&mut self, thing: MobjId) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        if self.mo(thing).health <= 0 {
            self.set_mobj_state(thing, 895);
            let m = self.mom(thing);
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
        if self.crushchange != 0 && (self.leveltime & 3) == 0 {
            self.damage_mobj(thing, None, None, 10);
            let t = self.mo(thing).clone();
            let mo = self.spawn_mobj(t.x, t.y, t.z.wrapping_add(t.height / 2), mt::BLOOD);
            let a = self.rng.p_subrandom();
            self.mom(mo).momx = a << 12;
            let b = self.rng.p_subrandom();
            self.mom(mo).momy = b << 12;
        }
        true
    }

    pub fn change_sector(&mut self, sector: usize, crunch: i32) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |w, t| w.pit_change_sector(t));
            }
        }
        self.nofit
    }

    /// P_TeleportMove (§5)
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mo(thing).flags;
        self.tmx = x;
        self.tmy = y;
        let radius = self.mo(thing).radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let sec = self.sector_at(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoff = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let ox = self.level.bmaporgx;
        let oy = self.level.bmaporgy;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.block_things_iterator(bx, by, &mut |w, th| {
                    let t = w.mo(th).clone();
                    if t.flags & MF_SHOOTABLE == 0 {
                        return true;
                    }
                    let tm = w.tmthing.unwrap();
                    let blockdist = t.radius.wrapping_add(w.mo(tm).radius);
                    if t.x.wrapping_sub(w.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(w.tmy).wrapping_abs() >= blockdist {
                        return true;
                    }
                    if th == tm {
                        return true;
                    }
                    if w.mo(tm).player.is_none() && w.gamemap != 30 {
                        return false;
                    }
                    w.damage_mobj(th, Some(tm), Some(tm), 10000);
                    true
                });
                if !ok {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        let (fz, cz) = (self.tmfloorz, self.tmceilingz);
        {
            let m = self.mom(thing);
            m.floorz = fz;
            m.ceilingz = cz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }
}

/// Sound numbers used by the game rules (sounds.json order).
pub mod sfx {
    pub const PISTOL: i32 = 1;
    pub const SHOTGN: i32 = 2;
    pub const SGCOCK: i32 = 3;
    pub const DSHTGN: i32 = 4;
    pub const DBOPN: i32 = 5;
    pub const DBCLS: i32 = 6;
    pub const DBLOAD: i32 = 7;
    pub const PLASMA: i32 = 8;
    pub const BFG: i32 = 9;
    pub const SAWUP: i32 = 10;
    pub const SAWIDL: i32 = 11;
    pub const SAWFUL: i32 = 12;
    pub const SAWHIT: i32 = 13;
    pub const RLAUNC: i32 = 14;
    pub const RXPLOD: i32 = 15;
    pub const FIRSHT: i32 = 16;
    pub const FIRXPL: i32 = 17;
    pub const PSTART: i32 = 18;
    pub const PSTOP: i32 = 19;
    pub const DOROPN: i32 = 20;
    pub const DORCLS: i32 = 21;
    pub const STNMOV: i32 = 22;
    pub const SWTCHN: i32 = 23;
    pub const SWTCHX: i32 = 24;
    pub const PLPAIN: i32 = 25;
    pub const DMPAIN: i32 = 26;
    pub const POPAIN: i32 = 27;
    pub const VIPAIN: i32 = 28;
    pub const MNPAIN: i32 = 29;
    pub const PEPAIN: i32 = 30;
    pub const SLOP: i32 = 31;
    pub const ITEMUP: i32 = 32;
    pub const WPNUP: i32 = 33;
    pub const OOF: i32 = 34;
    pub const TELEPT: i32 = 35;
    pub const POSIT1: i32 = 36;
    pub const POSIT2: i32 = 37;
    pub const POSIT3: i32 = 38;
    pub const BGSIT1: i32 = 39;
    pub const BGSIT2: i32 = 40;
    pub const SGTSIT: i32 = 41;
    pub const CACSIT: i32 = 42;
    pub const BRSSIT: i32 = 43;
    pub const CYBSIT: i32 = 44;
    pub const SPISIT: i32 = 45;
    pub const BSPSIT: i32 = 46;
    pub const KNTSIT: i32 = 47;
    pub const VILSIT: i32 = 48;
    pub const MANSIT: i32 = 49;
    pub const PESIT: i32 = 50;
    pub const SKLATK: i32 = 51;
    pub const SGTATK: i32 = 52;
    pub const SKEPCH: i32 = 53;
    pub const VILATK: i32 = 54;
    pub const CLAW: i32 = 55;
    pub const SKESWG: i32 = 56;
    pub const PLDETH: i32 = 57;
    pub const PDIEHI: i32 = 58;
    pub const PODTH1: i32 = 59;
    pub const PODTH2: i32 = 60;
    pub const PODTH3: i32 = 61;
    pub const BGDTH1: i32 = 62;
    pub const BGDTH2: i32 = 63;
    pub const SGTDTH: i32 = 64;
    pub const CACDTH: i32 = 65;
    pub const SKLDTH: i32 = 66;
    pub const BRSDTH: i32 = 67;
    pub const CYBDTH: i32 = 68;
    pub const SPIDTH: i32 = 69;
    pub const BSPDTH: i32 = 70;
    pub const VILDTH: i32 = 71;
    pub const KNTDTH: i32 = 72;
    pub const PEDTH: i32 = 73;
    pub const SKEDTH: i32 = 74;
    pub const POSACT: i32 = 75;
    pub const BGACT: i32 = 76;
    pub const DMACT: i32 = 77;
    pub const BSPACT: i32 = 78;
    pub const BSPWLK: i32 = 79;
    pub const VILACT: i32 = 80;
    pub const NOWAY: i32 = 81;
    pub const BAREXP: i32 = 82;
    pub const PUNCH: i32 = 83;
    pub const HOOF: i32 = 84;
    pub const METAL: i32 = 85;
    pub const CHGUN: i32 = 86;
    pub const TINK: i32 = 87;
    pub const BDOPN: i32 = 88;
    pub const BDCLS: i32 = 89;
    pub const ITMBK: i32 = 90;
    pub const FLAME: i32 = 91;
    pub const FLAMST: i32 = 92;
    pub const GETPOW: i32 = 93;
    pub const BOSPIT: i32 = 94;
    pub const BOSCUB: i32 = 95;
    pub const BOSSIT: i32 = 96;
    pub const BOSPN: i32 = 97;
    pub const BOSDTH: i32 = 98;
    pub const MANATK: i32 = 99;
    pub const MANDTH: i32 = 100;
    pub const SSSIT: i32 = 101;
    pub const SSDTH: i32 = 102;
    pub const KEENPN: i32 = 103;
    pub const KEENDT: i32 = 104;
    pub const SKEACT: i32 = 105;
    pub const SKESIT: i32 = 106;
    pub const SKEATK: i32 = 107;
    pub const RADIO: i32 = 108;
}
