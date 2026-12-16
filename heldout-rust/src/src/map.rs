// Movement, collision, hitscan (spec ch. 05 p_map.c)
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::maputl::*;

impl Game {
    pub fn pit_check_thing(&mut self, t: usize) -> bool {
        let tm = self.tmthing;
        let (tflags, tx, ty, tr) = { let o = &self.mobjs[t]; (o.flags, o.x, o.y, o.radius) };
        if tflags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 { return true; }
        let blockdist = tr.wrapping_add(self.mobjs[tm].radius);
        if tx.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || ty.wrapping_sub(self.tmy).wrapping_abs() >= blockdist { return true; }
        if t == tm { return true; }
        let tmflags_now = self.mobjs[tm].flags;
        if tmflags_now & MF_SKULLFLY != 0 {
            let damage = ((self.p_random() % 8) + 1) * self.info(tm).damage;
            self.damage_mobj(t, Some(tm), Some(tm), damage);
            let m = &mut self.mobjs[tm];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0; m.momy = 0; m.momz = 0;
            let ss = self.info(tm).spawnstate;
            self.set_mobj_state(tm, ss);
            return false;
        }
        if tmflags_now & MF_MISSILE != 0 {
            let (mz, mh, mtarget) = { let m = &self.mobjs[tm]; (m.z, m.height, m.target) };
            let (oz, oh, otype) = { let o = &self.mobjs[t]; (o.z, o.height, o.type_) };
            if mz > oz.wrapping_add(oh) { return true; }
            if mz.wrapping_add(mh) < oz { return true; }
            if let Some(tg) = mtarget {
                let tt = self.mobjs[tg].type_;
                if tt == otype || (tt == MT_KNIGHT && otype == MT_BRUISER) || (tt == MT_BRUISER && otype == MT_KNIGHT) {
                    if t == tg { return true; }
                    if otype != MT_PLAYER { return false; }
                }
            }
            if tflags & MF_SHOOTABLE == 0 { return tflags & MF_SOLID == 0; }
            let damage = ((self.p_random() % 8) + 1) * self.info(tm).damage;
            self.damage_mobj(t, Some(tm), mtarget, damage);
            return false;
        }
        if tflags & MF_SPECIAL != 0 {
            let solid = tflags & MF_SOLID;
            if self.tmflags & MF_PICKUP != 0 { self.touch_special_thing(t, tm); }
            return solid == 0;
        }
        tflags & MF_SOLID == 0
    }

    pub fn pit_check_line(&mut self, ld: usize) -> bool {
        let bb = self.lines[ld].bbox;
        if self.tmbbox[BOXRIGHT] <= bb[BOXLEFT] || self.tmbbox[BOXLEFT] >= bb[BOXRIGHT]
            || self.tmbbox[BOXTOP] <= bb[BOXBOTTOM] || self.tmbbox[BOXBOTTOM] >= bb[BOXTOP] {
            return true;
        }
        let tb = self.tmbbox;
        if self.box_on_line_side(&tb, ld) != -1 { return true; }
        if self.lines[ld].backsector.is_none() { return false; }
        let tm = self.tmthing;
        if self.mobjs[tm].flags & MF_MISSILE == 0 {
            if self.lines[ld].flags & ML_BLOCKING != 0 { return false; }
            if self.mobjs[tm].player.is_none() && self.lines[ld].flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        self.line_opening(ld);
        if self.opentop < self.tmceilingz { self.tmceilingz = self.opentop; self.ceilingline = Some(ld); }
        if self.openbottom > self.tmfloorz { self.tmfloorz = self.openbottom; }
        if self.lowfloor < self.tmdropoffz { self.tmdropoffz = self.lowfloor; }
        if self.lines[ld].special != 0 {
            let n = self.numspechit.max(0) as usize;
            if self.spechit.len() > n { self.spechit[n] = ld; } else { self.spechit.push(ld); }
            self.numspechit += 1;
            if self.numspechit > 8 { self.spechit_overrun(ld); }
        }
        true
    }

    fn spechit_overrun(&mut self, ld: usize) {
        let addr = (0x01C09C98u32.wrapping_add((ld as u32).wrapping_mul(0x3E))) as i32;
        match self.numspechit {
            9 | 10 | 11 | 12 => self.tmbbox[(self.numspechit - 9) as usize] = addr,
            13 => self.crushchange = addr,
            14 => self.nofit = addr,
            _ => {}
        }
    }

    fn tm_init(&mut self, thing: usize, x: Fixed, y: Fixed) {
        self.tmthing = thing;
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x; self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.sectors[self.subsectors[ss].sector];
        self.ceilingline = None;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }

    pub fn check_position(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tm_init(thing, x, y);
        if self.tmflags & MF_NOCLIP != 0 { return true; }
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingFunc::CheckThing) { return false; }
            }
        }
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, LineFunc::CheckLine) { return false; }
            }
        }
        true
    }

    pub fn try_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) { return false; }
        let (flags, z, height) = { let t = &self.mobjs[thing]; (t.flags, t.z, t.height) };
        if flags & MF_NOCLIP == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < height { return false; }
            self.floatok = true;
            if flags & MF_TELEPORT == 0 && self.tmceilingz.wrapping_sub(z) < height { return false; }
            if flags & MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT { return false; }
            if flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(thing);
        let oldx = self.mobjs[thing].x;
        let oldy = self.mobjs[thing].y;
        {
            let t = &mut self.mobjs[thing];
            t.floorz = self.tmfloorz;
            t.ceilingz = self.tmceilingz;
            t.x = x; t.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let old = self.numspechit;
                self.numspechit = old - 1;
                if old == 0 { break; }
                if self.numspechit < 0 { break; } // safety (cannot happen)
                let ld = self.spechit[self.numspechit as usize];
                let side = self.point_on_line_side(self.mobjs[thing].x, self.mobjs[thing].y, ld);
                let oldside = self.point_on_line_side(oldx, oldy, ld);
                if side != oldside && self.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    pub fn thing_height_clip(&mut self, thing: usize) -> bool {
        let onfloor = self.mobjs[thing].z == self.mobjs[thing].floorz;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        self.check_position(thing, x, y);
        let t = &mut self.mobjs[thing];
        t.floorz = self.tmfloorz;
        t.ceilingz = self.tmceilingz;
        if onfloor { t.z = t.floorz; }
        else if t.z.wrapping_add(t.height) > t.ceilingz { t.z = t.ceilingz.wrapping_sub(t.height); }
        !(t.ceilingz.wrapping_sub(t.floorz) < t.height)
    }

    pub fn pit_stomp_thing(&mut self, t: usize) -> bool {
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 { return true; }
        let tm = self.tmthing;
        let blockdist = self.mobjs[t].radius.wrapping_add(self.mobjs[tm].radius);
        if self.mobjs[t].x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || self.mobjs[t].y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist { return true; }
        if t == tm { return true; }
        if self.mobjs[tm].player.is_none() && self.gamemap != 30 { return false; }
        self.damage_mobj(t, Some(tm), Some(tm), 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tm_init(thing, x, y);
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingFunc::StompThing) { return false; }
            }
        }
        self.unset_thing_position(thing);
        {
            let t = &mut self.mobjs[thing];
            t.floorz = self.tmfloorz; t.ceilingz = self.tmceilingz;
            t.x = x; t.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ---------------- sliding ----------------
    fn hit_slide_line(&mut self, ld: usize) {
        let st = self.lines[ld].slopetype;
        if st == ST_HORIZONTAL { self.tmymove = 0; return; }
        if st == ST_VERTICAL { self.tmxmove = 0; return; }
        let sm = self.slidemo;
        let side = self.point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, ld);
        let mut lineangle = point_to_angle2(0, 0, self.lines[ld].dx, self.lines[ld].dy);
        if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 { deltaangle = deltaangle.wrapping_add(ANG180); }
        let la = (lineangle >> ANGLETOFINESHIFT) as usize;
        let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn ptr_slide_traverse(&mut self, inter: &Intercept) -> bool {
        if !inter.isaline { crate::fatal("PTR_SlideTraverse: not a line?"); }
        let li = inter.d;
        let sm = self.slidemo;
        let blocking = if self.lines[li].flags & ML_TWOSIDED == 0 {
            if self.point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, li) != 0 { return true; }
            true
        } else {
            self.line_opening(li);
            let m = &self.mobjs[sm];
            self.openrange < m.height || self.opentop.wrapping_sub(m.z) < m.height || self.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT
        };
        if !blocking { return true; }
        if inter.frac < self.bestslidefrac {
            self.secondslidefrac = self.bestslidefrac;
            self.secondslideline = self.bestslideline;
            self.bestslidefrac = inter.frac;
            self.bestslideline = Some(li);
        }
        false
    }

    pub fn slide_move(&mut self, mo: usize) {
        self.slidemo = mo;
        let mut hitcount = 0;
        'retry: loop {
            hitcount += 1;
            let stairstep;
            if hitcount == 3 {
                stairstep = true;
            } else {
                let m = self.mobjs[mo].clone();
                let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
                let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
                self.bestslidefrac = FRACUNIT + 1;
                self.path_traverse(leadx, leady, leadx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, TravFunc::Slide);
                self.path_traverse(trailx, leady, trailx.wrapping_add(m.momx), leady.wrapping_add(m.momy), PT_ADDLINES, TravFunc::Slide);
                self.path_traverse(leadx, traily, leadx.wrapping_add(m.momx), traily.wrapping_add(m.momy), PT_ADDLINES, TravFunc::Slide);
                if self.bestslidefrac == FRACUNIT + 1 {
                    stairstep = true;
                } else {
                    self.bestslidefrac -= 0x800;
                    let mut ss = false;
                    if self.bestslidefrac > 0 {
                        let newx = fixed_mul(self.mobjs[mo].momx, self.bestslidefrac);
                        let newy = fixed_mul(self.mobjs[mo].momy, self.bestslidefrac);
                        let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
                        if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) { ss = true; }
                    }
                    if ss {
                        stairstep = true;
                    } else {
                        self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
                        if self.bestslidefrac > FRACUNIT { self.bestslidefrac = FRACUNIT; }
                        if self.bestslidefrac <= 0 { return; }
                        self.tmxmove = fixed_mul(self.mobjs[mo].momx, self.bestslidefrac);
                        self.tmymove = fixed_mul(self.mobjs[mo].momy, self.bestslidefrac);
                        let bl = self.bestslideline.unwrap();
                        self.hit_slide_line(bl);
                        self.mobjs[mo].momx = self.tmxmove;
                        self.mobjs[mo].momy = self.tmymove;
                        let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
                        if !self.try_move(mo, x.wrapping_add(self.tmxmove), y.wrapping_add(self.tmymove)) { continue 'retry; }
                        return;
                    }
                }
            }
            if stairstep {
                let (x, y, mx, my) = { let m = &self.mobjs[mo]; (m.x, m.y, m.momx, m.momy) };
                if !self.try_move(mo, x, y.wrapping_add(my)) {
                    self.try_move(mo, x.wrapping_add(mx), y);
                }
                return;
            }
        }
    }

    // ---------------- hitscan ----------------
    pub fn ptr_aim_traverse(&mut self, inter: &Intercept) -> bool {
        if inter.isaline {
            let li = inter.d;
            if self.lines[li].flags & ML_TWOSIDED == 0 { return false; }
            self.line_opening(li);
            if self.openbottom >= self.opentop { return false; }
            let dist = fixed_mul(self.attackrange, inter.frac);
            let f = &self.sectors[self.lines[li].frontsector.unwrap()];
            let b = &self.sectors[self.lines[li].backsector.unwrap()];
            let (ff, bf, fc, bc) = (f.floorheight, b.floorheight, f.ceilingheight, b.ceilingheight);
            if ff != bf {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope { self.bottomslope = slope; }
            }
            if fc != bc {
                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope { self.topslope = slope; }
            }
            if self.topslope <= self.bottomslope { return false; }
            return true;
        }
        let th = inter.d;
        if th == self.shootthing { return true; }
        if self.mobjs[th].flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(self.attackrange, inter.frac);
        let (tz, th_h) = (self.mobjs[th].z, self.mobjs[th].height);
        let mut thingtopslope = fixed_div(tz.wrapping_add(th_h).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.bottomslope { return true; }
        let mut thingbottomslope = fixed_div(tz.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.topslope { return true; }
        if thingtopslope > self.topslope { thingtopslope = self.topslope; }
        if thingbottomslope < self.bottomslope { thingbottomslope = self.bottomslope; }
        self.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
        self.linetarget = Some(th);
        false
    }

    pub fn ptr_shoot_traverse(&mut self, inter: &Intercept) -> bool {
        if inter.isaline {
            let li = inter.d;
            if self.lines[li].special != 0 {
                let st = self.shootthing;
                self.shoot_special_line(st, li);
            }
            let mut hit = false;
            if self.lines[li].flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                self.line_opening(li);
                let dist = fixed_mul(self.attackrange, inter.frac);
                let f = &self.sectors[self.lines[li].frontsector.unwrap()];
                let b = &self.sectors[self.lines[li].backsector.unwrap()];
                let (ff, bf, fc, bc) = (f.floorheight, b.floorheight, f.ceilingheight, b.ceilingheight);
                if ff != bf && fixed_div(self.openbottom.wrapping_sub(self.shootz), dist) > self.aimslope { hit = true; }
                if !hit && fc != bc && fixed_div(self.opentop.wrapping_sub(self.shootz), dist) < self.aimslope { hit = true; }
                if !hit { return true; }
            }
            let _ = hit;
            let frac = inter.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
            let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
            let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
            let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
            let fs = self.lines[li].frontsector.unwrap();
            if self.sectors[fs].ceilingpic == self.skyflatnum {
                if z > self.sectors[fs].ceilingheight { return false; }
                if let Some(bs) = self.lines[li].backsector {
                    if self.sectors[bs].ceilingpic == self.skyflatnum { return false; }
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = inter.d;
        if th == self.shootthing { return true; }
        if self.mobjs[th].flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(self.attackrange, inter.frac);
        let (tz, th_h) = (self.mobjs[th].z, self.mobjs[th].height);
        let thingtopslope = fixed_div(tz.wrapping_add(th_h).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.aimslope { return true; }
        let thingbottomslope = fixed_div(tz.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.aimslope { return true; }
        let frac = inter.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.attackrange));
        let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        if self.mobjs[th].flags & MF_NOBLOOD != 0 { self.spawn_puff(x, y, z); }
        else { let d = self.la_damage; self.spawn_blood(x, y, z, d); }
        if self.la_damage != 0 {
            let st = self.shootthing;
            let d = self.la_damage;
            self.damage_mobj(th, Some(st), Some(st), d);
        }
        false
    }

    pub fn aim_line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed) -> Fixed {
        let a = fine(angle);
        self.shootthing = t1;
        let (x, y, z, h) = { let m = &self.mobjs[t1]; (m.x, m.y, m.z, m.height) };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFunc::Aim);
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    pub fn line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = fine(angle);
        self.shootthing = t1;
        self.la_damage = damage;
        let (x, y, z, h) = { let m = &self.mobjs[t1]; (m.x, m.y, m.z, m.height) };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFunc::Shoot);
    }

    // ---------------- use ----------------
    pub fn ptr_use_traverse(&mut self, inter: &Intercept) -> bool {
        let li = inter.d;
        if self.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                let u = self.usething;
                self.mobj_sound(u, sfx_noway);
                return false;
            }
            return true;
        }
        let u = self.usething;
        let side = if self.point_on_line_side(self.mobjs[u].x, self.mobjs[u].y, li) == 1 { 1 } else { 0 };
        self.use_special_line(u, li, side);
        false
    }

    pub fn use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.usething = mo;
        let a = fine(self.mobjs[mo].angle);
        let x1 = self.mobjs[mo].x; let y1 = self.mobjs[mo].y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, TravFunc::Use);
    }

    // ---------------- radius attack ----------------
    pub fn pit_radius_attack(&mut self, t: usize) -> bool {
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 { return true; }
        let ty = self.mobjs[t].type_;
        if ty == MT_CYBORG || ty == MT_SPIDER { return true; }
        let bs = self.bombspot;
        let dx = self.mobjs[t].x.wrapping_sub(self.mobjs[bs].x).wrapping_abs();
        let dy = self.mobjs[t].y.wrapping_sub(self.mobjs[bs].y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = (dist.wrapping_sub(self.mobjs[t].radius)) >> FRACBITS;
        if dist < 0 { dist = 0; }
        if dist >= self.bombdamage { return true; }
        if self.check_sight(t, bs) {
            let src = self.bombsource;
            let d = self.bombdamage - dist;
            self.damage_mobj(t, Some(bs), src, d);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: usize, source: Option<usize>, damage: i32) {
        let dist = (damage.wrapping_add(MAXRADIUS)).wrapping_shl(FRACBITS as u32);
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let yh = (sy.wrapping_add(dist).wrapping_sub(self.bmaporgy)) >> MAPBLOCKSHIFT;
        let yl = (sy.wrapping_sub(dist).wrapping_sub(self.bmaporgy)) >> MAPBLOCKSHIFT;
        let xh = (sx.wrapping_add(dist).wrapping_sub(self.bmaporgx)) >> MAPBLOCKSHIFT;
        let xl = (sx.wrapping_sub(dist).wrapping_sub(self.bmaporgx)) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, ThingFunc::RadiusAttack);
            }
        }
    }

    // ---------------- sector change ----------------
    pub fn pit_change_sector(&mut self, t: usize) -> bool {
        if self.thing_height_clip(t) { return true; }
        if self.mobjs[t].health <= 0 {
            self.set_mobj_state(t, S_GIBS);
            if self.gameversion > EXE_DOOM_1_2 { self.mobjs[t].flags &= !MF_SOLID; }
            self.mobjs[t].height = 0;
            self.mobjs[t].radius = 0;
            return true;
        }
        if self.mobjs[t].flags & MF_DROPPED != 0 {
            self.remove_mobj(t);
            return true;
        }
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 { return true; }
        self.nofit = 1;
        if self.crushchange != 0 && (self.leveltime & 3) == 0 {
            self.damage_mobj(t, None, None, 10);
            let (x, y, z, h) = { let m = &self.mobjs[t]; (m.x, m.y, m.z, m.height) };
            let mo = self.spawn_mobj(x, y, z.wrapping_add(h / 2), MT_BLOOD);
            let r = self.p_subrandom();
            self.mobjs[mo].momx = r.wrapping_shl(12);
            let r = self.p_subrandom();
            self.mobjs[mo].momy = r.wrapping_shl(12);
        }
        true
    }

    pub fn change_sector(&mut self, sec: usize, crunch: i32) -> bool {
        self.nofit = 0;
        self.crushchange = crunch;
        let bb = self.sectors[sec].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, ThingFunc::ChangeSector);
            }
        }
        self.nofit != 0
    }
}
