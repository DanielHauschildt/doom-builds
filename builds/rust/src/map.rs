//! Position checking, movement, sliding, hitscan, use, radius attack, crushing, sight (chapter 05).
use crate::fixed::*;
use crate::game::*;
use crate::level::*;
use crate::maputl::*;
use crate::mobj::*;
use crate::tables::*;

pub const USERANGE: i32 = 64 * FRACUNIT;

impl Game {
    pub fn pit_check_thing(&mut self, thing: usize) -> bool {
        let t = &self.mobjs[thing];
        if t.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = &self.mobjs[self.tmthing];
        let blockdist = t.radius.wrapping_add(tm.radius);
        if t.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == self.tmthing {
            return true;
        }
        let tmthing = self.tmthing;
        if tm.flags & MF_SKULLFLY != 0 {
            let dmg = self.mobjinfo[tm.type_].damage;
            let damage = ((self.p_random() % 8) + 1) * dmg;
            self.p_damage_mobj(thing, Some(tmthing), Some(tmthing), damage);
            let m = &mut self.mobjs[tmthing];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let ss = self.mobjinfo[m.type_].spawnstate as usize;
            self.p_set_mobj_state(tmthing, ss);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > t.z.wrapping_add(t.height) {
                return true;
            }
            if tm.z.wrapping_add(tm.height) < t.z {
                return true;
            }
            if let Some(tg) = tm.target {
                let tt = self.mobjs[tg].type_;
                if tt == t.type_ || (tt == MT_KNIGHT && t.type_ == MT_BRUISER) || (tt == MT_BRUISER && t.type_ == MT_KNIGHT) {
                    if thing == tg {
                        return true;
                    }
                    if t.type_ != MT_PLAYER {
                        return false;
                    }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 {
                return t.flags & MF_SOLID == 0;
            }
            let dmg = self.mobjinfo[tm.type_].damage;
            let src = tm.target;
            let damage = ((self.p_random() % 8) + 1) * dmg;
            self.p_damage_mobj(thing, Some(tmthing), src, damage);
            return false;
        }
        if t.flags & MF_SPECIAL != 0 {
            let solid = t.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.p_touch_special_thing(thing, tmthing);
            }
            return !solid;
        }
        t.flags & MF_SOLID == 0
    }

    pub fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = self.lv.lines[ld];
        let b = self.tmbbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if self.p_box_on_line_side(&b, ld) != -1 {
            return true;
        }
        if l.backsector.is_none() {
            return false;
        }
        let tm = &self.mobjs[self.tmthing];
        if tm.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.p_line_opening(ld);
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
            let n = self.numspechit as usize;
            if n < self.spechit.len() {
                self.spechit[n] = ld;
            } else {
                self.spechit.push(ld);
            }
            self.numspechit += 1;
            // spechit overrun emulation (DOS v1.9 memory layout)
            let addr = 0x01C09C98u32.wrapping_add((ld as u32).wrapping_mul(0x3E)) as i32;
            match self.numspechit {
                9..=12 => self.tmbbox[(self.numspechit - 9) as usize] = addr,
                13 => self.crushchange = addr,
                14 => self.nofit = addr,
                _ => {}
            }
        }
        true
    }

    fn tm_setup(&mut self, thing: usize, x: i32, y: i32) {
        self.tmthing = thing;
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.lv.point_in_subsector(x, y);
        let sec = &self.lv.sectors[self.lv.subsectors[ss].sector];
        self.ceilingline = None;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }

    pub fn p_check_position(&mut self, thing: usize, x: i32, y: i32) -> bool {
        self.tm_setup(thing, x, y);
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.p_block_things_iterator(bx, by, ThingFn::CheckThing) {
                    return false;
                }
            }
        }
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.p_block_lines_iterator(bx, by, LineFn::CheckLine) {
                    return false;
                }
            }
        }
        true
    }

    pub fn p_try_move(&mut self, thing: usize, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.p_check_position(thing, x, y) {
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
        self.p_unset_thing_position(thing);
        let oldx = self.mobjs[thing].x;
        let oldy = self.mobjs[thing].y;
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.p_set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            // C: while (numspechit--) -- leaves numspechit at -1 (hashed in T)
            loop {
                let old = self.numspechit;
                self.numspechit -= 1;
                if old <= 0 {
                    // (old < 0 cannot loop in C either: the -1 is truthy, but it is only
                    // reached when a teleport reset the count to 0 inside the loop)
                    break;
                }
                let ld = self.spechit[self.numspechit as usize];
                let side = self.p_point_on_line_side(self.mobjs[thing].x, self.mobjs[thing].y, ld);
                let oldside = self.p_point_on_line_side(oldx, oldy, ld);
                if side != oldside && self.lv.lines[ld].special != 0 {
                    self.p_cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    pub fn p_thing_height_clip(&mut self, thing: usize) -> bool {
        let onfloor = self.mobjs[thing].z == self.mobjs[thing].floorz;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        self.p_check_position(thing, x, y);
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

    pub fn pit_stomp_thing(&mut self, thing: usize) -> bool {
        let t = &self.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = &self.mobjs[self.tmthing];
        let blockdist = t.radius.wrapping_add(tm.radius);
        if t.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == self.tmthing {
            return true;
        }
        if tm.player.is_none() && self.gamemap != 30 {
            return false;
        }
        let tmt = self.tmthing;
        self.p_damage_mobj(thing, Some(tmt), Some(tmt), 10000);
        true
    }

    pub fn p_teleport_move(&mut self, thing: usize, x: i32, y: i32) -> bool {
        self.tm_setup(thing, x, y);
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.p_block_things_iterator(bx, by, ThingFn::StompThing) {
                    return false;
                }
            }
        }
        self.p_unset_thing_position(thing);
        let m = &mut self.mobjs[thing];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        m.x = x;
        m.y = y;
        self.p_set_thing_position(thing);
        true
    }

    // ---------------- sliding ----------------
    fn p_hit_slide_line(&mut self, ld: usize) {
        let l = self.lv.lines[ld];
        if l.slopetype == ST_HORIZONTAL {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == ST_VERTICAL {
            self.tmxmove = 0;
            return;
        }
        let sm = &self.mobjs[self.slidemo];
        let side = self.p_point_on_line_side(sm.x, sm.y, ld);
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
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn ptr_slide_traverse(&mut self, ic: &Intercept) -> bool {
        if !ic.isaline {
            panic!("PTR_SlideTraverse: not a line?");
        }
        let li = ic.line;
        let sm = self.slidemo;
        let blocking = if self.lv.lines[li].flags & ML_TWOSIDED == 0 {
            if self.p_point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, li) != 0 {
                return true;
            }
            true
        } else {
            self.p_line_opening(li);
            let m = &self.mobjs[sm];
            self.openrange < m.height || self.opentop.wrapping_sub(m.z) < m.height || self.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT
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

    pub fn p_slide_move(&mut self, mo: usize) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            // retry:
            hitcount += 1;
            let mut stairstep = hitcount == 3;
            if !stairstep {
                let m = self.mobjs[mo].clone();
                let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
                let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
                self.bestslidefrac = FRACUNIT + 1;
                self.p_path_traverse(leadx, leady, leadx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, TravFn::Slide);
                self.p_path_traverse(trailx, leady, trailx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, TravFn::Slide);
                self.p_path_traverse(leadx, traily, leadx.wrapping_add(m.momx), traily.wrapping_add(m.momy), PT_ADDLINES, TravFn::Slide);
                if self.bestslidefrac == FRACUNIT + 1 {
                    stairstep = true;
                }
            }
            if !stairstep {
                self.bestslidefrac -= 0x800;
                if self.bestslidefrac > 0 {
                    let m = &self.mobjs[mo];
                    let newx = fixed_mul(m.momx, self.bestslidefrac);
                    let newy = fixed_mul(m.momy, self.bestslidefrac);
                    let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                    if !self.p_try_move(mo, tx, ty) {
                        stairstep = true;
                    }
                }
            }
            if stairstep {
                let m = &self.mobjs[mo];
                let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
                if !self.p_try_move(mo, x, y.wrapping_add(my)) {
                    let m = &self.mobjs[mo];
                    let (x, y) = (m.x, m.y);
                    self.p_try_move(mo, x.wrapping_add(mx), y);
                }
                return;
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT {
                self.bestslidefrac = FRACUNIT;
            }
            if self.bestslidefrac <= 0 {
                return;
            }
            let m = &self.mobjs[mo];
            self.tmxmove = fixed_mul(m.momx, self.bestslidefrac);
            self.tmymove = fixed_mul(m.momy, self.bestslidefrac);
            let bl = self.bestslideline.unwrap();
            self.p_hit_slide_line(bl);
            let m = &mut self.mobjs[mo];
            m.momx = self.tmxmove;
            m.momy = self.tmymove;
            let (tx, ty) = (m.x.wrapping_add(self.tmxmove), m.y.wrapping_add(self.tmymove));
            if self.p_try_move(mo, tx, ty) {
                return;
            }
        }
    }

    // ---------------- hitscan ----------------
    pub fn p_aim_line_attack(&mut self, t1: usize, angle: u32, distance: i32) -> i32 {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let m = &self.mobjs[t1];
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        let (x, y) = (m.x, m.y);
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFn::Aim);
        if self.linetarget.is_some() {
            self.aimslope
        } else {
            0
        }
    }

    pub fn ptr_aim_traverse(&mut self, ic: &Intercept) -> bool {
        if ic.isaline {
            let li = ic.line;
            let l = self.lv.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.p_line_opening(li);
            if self.openbottom >= self.opentop {
                return false;
            }
            let dist = fixed_mul(self.attackrange, ic.frac);
            let fs = &self.lv.sectors[l.frontsector.unwrap()];
            let bs = &self.lv.sectors[l.backsector.unwrap()];
            if fs.floorheight != bs.floorheight {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if fs.ceilingheight != bs.ceilingheight {
                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            return self.topslope > self.bottomslope;
        }
        let th = ic.thing;
        if th == self.shootthing {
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

    pub fn p_line_attack(&mut self, t1: usize, angle: u32, distance: i32, slope: i32, damage: i32) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        self.la_damage = damage;
        let m = &self.mobjs[t1];
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        let (x, y) = (m.x, m.y);
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFn::Shoot);
    }

    pub fn ptr_shoot_traverse(&mut self, ic: &Intercept) -> bool {
        if ic.isaline {
            let li = ic.line;
            let l = self.lv.lines[li];
            if l.special != 0 {
                let st = self.shootthing;
                self.p_shoot_special_line(st, li);
            }
            let mut hit = l.flags & ML_TWOSIDED == 0;
            if !hit {
                self.p_line_opening(li);
                let dist = fixed_mul(self.attackrange, ic.frac);
                let fs = &self.lv.sectors[l.frontsector.unwrap()];
                let bs = &self.lv.sectors[l.backsector.unwrap()];
                if fs.floorheight != bs.floorheight && fixed_div(self.openbottom.wrapping_sub(self.shootz), dist) > self.aimslope {
                    hit = true;
                }
                if !hit && fs.ceilingheight != bs.ceilingheight && fixed_div(self.opentop.wrapping_sub(self.shootz), dist) < self.aimslope {
                    hit = true;
                }
                if !hit {
                    return true;
                }
            }
            let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
            let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
            let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
            let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
            let fs = &self.lv.sectors[l.frontsector.unwrap()];
            if fs.ceilingpic == self.skyflatnum {
                if z > fs.ceilingheight {
                    return false;
                }
                if let Some(b) = l.backsector {
                    if self.lv.sectors[b].ceilingpic == self.skyflatnum {
                        return false;
                    }
                }
            }
            self.p_spawn_puff(x, y, z);
            return false;
        }
        let th = ic.thing;
        if th == self.shootthing {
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
        let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        if t.flags & MF_NOBLOOD != 0 {
            self.p_spawn_puff(x, y, z);
        } else {
            let d = self.la_damage;
            self.p_spawn_blood(x, y, z, d);
        }
        if self.la_damage != 0 {
            let st = self.shootthing;
            let d = self.la_damage;
            self.p_damage_mobj(th, Some(st), Some(st), d);
        }
        false
    }

    // ---------------- use ----------------
    pub fn p_use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.usething = mo;
        let m = &self.mobjs[mo];
        let a = (m.angle >> ANGLETOFINESHIFT) as usize;
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.p_path_traverse(x1, y1, x2, y2, PT_ADDLINES, TravFn::Use);
    }

    pub fn ptr_use_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.line;
        if self.lv.lines[li].special == 0 {
            self.p_line_opening(li);
            if self.openrange <= 0 {
                let u = self.usething;
                self.start_sound_mo(u, sfx_noway);
                return false;
            }
            return true;
        }
        let u = self.usething;
        let side = if self.p_point_on_line_side(self.mobjs[u].x, self.mobjs[u].y, li) == 1 { 1 } else { 0 };
        self.p_use_special_line(u, li, side);
        false
    }

    // ---------------- radius attack ----------------
    pub fn p_radius_attack(&mut self, spot: usize, source: Option<usize>, damage: i32) {
        let dist = damage.wrapping_add(MAXRADIUS).wrapping_shl(FRACBITS as u32);
        let s = &self.mobjs[spot];
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let yh = s.y.wrapping_add(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yl = s.y.wrapping_sub(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let xh = s.x.wrapping_add(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xl = s.x.wrapping_sub(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.p_block_things_iterator(x, y, ThingFn::RadiusAttack);
            }
        }
    }

    pub fn pit_radius_attack(&mut self, thing: usize) -> bool {
        let t = &self.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if t.type_ == MT_CYBORG || t.type_ == MT_SPIDER {
            return true;
        }
        let b = &self.mobjs[self.bombspot];
        let dx = t.x.wrapping_sub(b.x).wrapping_abs();
        let dy = t.y.wrapping_sub(b.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(t.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return true;
        }
        let bs = self.bombspot;
        if self.p_check_sight(thing, bs) {
            let src = self.bombsource;
            let d = self.bombdamage - dist;
            self.p_damage_mobj(thing, Some(bs), src, d);
        }
        true
    }

    // ---------------- crushing ----------------
    pub fn p_change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = 0;
        self.crushchange = crunch as i32;
        let bb = self.lv.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.p_block_things_iterator(x, y, ThingFn::ChangeSector);
            }
        }
        self.nofit != 0
    }

    pub fn pit_change_sector(&mut self, thing: usize) -> bool {
        if self.p_thing_height_clip(thing) {
            return true;
        }
        if self.mobjs[thing].health <= 0 {
            self.p_set_mobj_state(thing, S_GIBS);
            let m = &mut self.mobjs[thing];
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[thing].flags & MF_DROPPED != 0 {
            self.p_remove_mobj(thing);
            return true;
        }
        if self.mobjs[thing].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = 1;
        if self.crushchange != 0 && self.leveltime & 3 == 0 {
            self.p_damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.p_spawn_mobj(x, y, z, MT_BLOOD);
            let a = self.p_random_diff() << 12;
            self.mobjs[mo].momx = a;
            let b = self.p_random_diff() << 12;
            self.mobjs[mo].momy = b;
        }
        true
    }

    // ---------------- sight ----------------
    fn p_divline_side(x: i32, y: i32, node: &DivLine) -> i32 {
        if node.dx == 0 {
            if x == node.x {
                return 2;
            }
            if x <= node.x {
                return (node.dy > 0) as i32;
            }
            return (node.dy < 0) as i32;
        }
        if node.dy == 0 {
            if x == node.y {
                return 2;
            }
            if y <= node.y {
                return (node.dx < 0) as i32;
            }
            return (node.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(node.x);
        let dy = y.wrapping_sub(node.y);
        let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
        let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
        if right < left {
            return 0;
        }
        if left == right {
            return 2;
        }
        1
    }

    fn p_cross_subsector(&mut self, num: usize) -> bool {
        let sub = self.lv.subsectors[num];
        for i in sub.firstline..sub.firstline + sub.numlines {
            let seg = self.lv.segs[i];
            let li = seg.linedef;
            if self.lv.lines[li].validcount == self.validcount {
                continue;
            }
            self.lv.lines[li].validcount = self.validcount;
            let line = self.lv.lines[li];
            let v1 = self.lv.vertexes[line.v1];
            let v2 = self.lv.vertexes[line.v2];
            let s1 = Self::p_divline_side(v1.x, v1.y, &self.strace);
            let s2 = Self::p_divline_side(v2.x, v2.y, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = Self::p_divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = Self::p_divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let front = &self.lv.sectors[seg.frontsector];
            let back = &self.lv.sectors[seg.backsector.unwrap()];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = front.ceilingheight.min(back.ceilingheight);
            let openbottom = front.floorheight.max(back.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = Self::p_intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }

    fn p_cross_bsp_node(&mut self, bspnum: u32) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            if bspnum == 0xFFFF_FFFF {
                return self.p_cross_subsector(0);
            }
            return self.p_cross_subsector((bspnum & !NF_SUBSECTOR) as usize);
        }
        let n = self.lv.nodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let mut side = Self::p_divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.p_cross_bsp_node(n.children[side as usize]) {
            return false;
        }
        if side == Self::p_divline_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        self.p_cross_bsp_node(n.children[(side ^ 1) as usize])
    }

    pub fn p_check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let s1 = self.mo_sector(t1);
        let s2 = self.mo_sector(t2);
        let pnum = s1 * self.lv.sectors.len() + s2;
        if self.lv.reject[pnum >> 3] & (1 << (pnum & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.topslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.bottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        let root = if self.lv.nodes.is_empty() { 0xFFFF_FFFF } else { (self.lv.nodes.len() - 1) as u32 };
        self.p_cross_bsp_node(root)
    }
}
