// Position checks, moves, sliding, shots, use, blasts, crushing (chapter 05).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::maputl::*;
use crate::tables::*;

pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const USERANGE: i32 = 64 * FRACUNIT;

impl Game {
    pub fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = &self.lines[ld];
        if self.tmbbox[BOXRIGHT] <= l.bbox[BOXLEFT]
            || self.tmbbox[BOXLEFT] >= l.bbox[BOXRIGHT]
            || self.tmbbox[BOXTOP] <= l.bbox[BOXBOTTOM]
            || self.tmbbox[BOXBOTTOM] >= l.bbox[BOXTOP]
        {
            return true;
        }
        let bb = self.tmbbox;
        if self.box_on_line_side(&bb, ld) != -1 {
            return true;
        }
        let l = &self.lines[ld];
        if l.backsector < 0 {
            return false;
        }
        let tm = self.tmthing as usize;
        if self.mobjs[tm].flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if self.mobjs[tm].player < 0 && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = l.special;
        self.line_opening(ld);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = ld as i32;
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoffz {
            self.tmdropoffz = self.lowfloor;
        }
        if special != 0 {
            let idx = self.numspechit as usize;
            if idx < self.spechit.len() {
                self.spechit[idx] = ld as i32;
            } else {
                self.spechit.push(ld as i32);
            }
            self.numspechit += 1;
            let n = self.numspechit;
            if n >= 9 {
                let v = 0x01C0_9C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
                match n {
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
        true
    }

    pub fn pit_check_thing(&mut self, th: i32) -> bool {
        let t = th as usize;
        let tm = self.tmthing as usize;
        let tflags = self.mobjs[t].flags;
        if tflags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = self.mobjs[t].radius.wrapping_add(self.mobjs[tm].radius);
        if self.mobjs[t].x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist
            || self.mobjs[t].y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist
        {
            return true;
        }
        if th == self.tmthing {
            return true;
        }
        if self.mobjs[tm].flags & MF_CHARGING != 0 {
            let r = self.rng.p();
            let damage = ((r % 8) + 1) * self.mobjinfo[self.mobjs[tm].type_ as usize].damage;
            let tmt = self.tmthing;
            self.damage_mobj(th, tmt, tmt, damage);
            let tm = self.tmthing as usize;
            self.mobjs[tm].flags &= !MF_CHARGING;
            self.mobjs[tm].momx = 0;
            self.mobjs[tm].momy = 0;
            self.mobjs[tm].momz = 0;
            let ss = self.mobjinfo[self.mobjs[tm].type_ as usize].spawnstate;
            self.set_mobj_state(tm as i32, ss);
            return false;
        }
        if self.mobjs[tm].flags & MF_MISSILE != 0 {
            let (mz, mh) = (self.mobjs[tm].z, self.mobjs[tm].height);
            let (tz, thh) = (self.mobjs[t].z, self.mobjs[t].height);
            if mz > tz.wrapping_add(thh) {
                return true;
            }
            if mz.wrapping_add(mh) < tz {
                return true;
            }
            let src = self.mobjs[tm].target;
            if src >= 0 {
                let st = self.mobjs[src as usize].type_;
                let tt = self.mobjs[t].type_;
                if st == tt || (st == MT_HELL_KNIGHT && tt == MT_BARON) || (st == MT_BARON && tt == MT_HELL_KNIGHT) {
                    if th == src {
                        return true;
                    }
                    if tt != MT_PLAYER {
                        return false;
                    }
                }
            }
            if tflags & MF_SHOOTABLE == 0 {
                return tflags & MF_SOLID == 0;
            }
            let r = self.rng.p();
            let damage = ((r % 8) + 1) * self.mobjinfo[self.mobjs[tm].type_ as usize].damage;
            let tmt = self.tmthing;
            self.damage_mobj(th, tmt, src, damage);
            return false;
        }
        if tflags & MF_PICKUP != 0 {
            let solid = tflags & MF_SOLID != 0;
            if self.tmflags & MF_PICKS_UP_ITEMS != 0 {
                let tmt = self.tmthing;
                self.touch_special_thing(th, tmt);
            }
            return !solid;
        }
        tflags & MF_SOLID == 0
    }

    pub fn check_position(&mut self, thing: i32, x: i32, y: i32) -> bool {
        let t = thing as usize;
        self.tmthing = thing;
        self.tmflags = self.mobjs[t].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[t].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = self.subsectors[ss].sector as usize;
        self.ceilingline = -1;
        self.tmfloorz = self.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.sectors[sec].ceilingheight;
        self.validcount = self.validcount.wrapping_add(1);
        self.numspechit = 0;
        if self.tmflags & MF_NO_CLIPPING != 0 {
            return true;
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let mut bx = xl;
        while bx <= xh {
            let mut by = yl;
            while by <= yh {
                if !self.block_things_iterator(bx, by, ThingFn::CheckThing) {
                    return false;
                }
                by += 1;
            }
            bx += 1;
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let mut bx = xl;
        while bx <= xh {
            let mut by = yl;
            while by <= yh {
                if !self.block_lines_iterator(bx, by, LineFn::CheckLine) {
                    return false;
                }
                by += 1;
            }
            bx += 1;
        }
        true
    }

    pub fn try_move(&mut self, thing: i32, x: i32, y: i32) -> bool {
        let t = thing as usize;
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let flags = self.mobjs[t].flags;
        if flags & MF_NO_CLIPPING == 0 {
            let h = self.mobjs[t].height;
            let z = self.mobjs[t].z;
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < h {
                return false;
            }
            self.floatok = true;
            if flags & MF_TELEPORTING == 0 && self.tmceilingz.wrapping_sub(z) < h {
                return false;
            }
            if flags & MF_TELEPORTING == 0 && self.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT {
                return false;
            }
            if flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let oldx = self.mobjs[t].x;
        let oldy = self.mobjs[t].y;
        self.mobjs[t].floorz = self.tmfloorz;
        self.mobjs[t].ceilingz = self.tmceilingz;
        self.mobjs[t].x = x;
        self.mobjs[t].y = y;
        self.set_thing_position(thing);
        if self.mobjs[t].flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit = n - 1;
                if n <= 0 {
                    break;
                }
                let idx = (n - 1) as usize;
                if idx >= self.spechit.len() {
                    continue;
                }
                let ld = self.spechit[idx] as usize;
                let side = self.point_on_line_side(self.mobjs[t].x, self.mobjs[t].y, ld);
                let oldside = self.point_on_line_side(oldx, oldy, ld);
                if side != oldside {
                    if self.lines[ld].special != 0 {
                        self.cross_special_line(ld, oldside, thing);
                    }
                }
            }
        }
        true
    }

    pub fn thing_height_clip(&mut self, thing: i32) -> bool {
        let t = thing as usize;
        let onfloor = self.mobjs[t].z == self.mobjs[t].floorz;
        let (x, y) = (self.mobjs[t].x, self.mobjs[t].y);
        self.check_position(thing, x, y);
        self.mobjs[t].floorz = self.tmfloorz;
        self.mobjs[t].ceilingz = self.tmceilingz;
        if onfloor {
            self.mobjs[t].z = self.mobjs[t].floorz;
        } else if self.mobjs[t].z.wrapping_add(self.mobjs[t].height) > self.mobjs[t].ceilingz {
            self.mobjs[t].z = self.mobjs[t].ceilingz.wrapping_sub(self.mobjs[t].height);
        }
        if self.mobjs[t].ceilingz.wrapping_sub(self.mobjs[t].floorz) < self.mobjs[t].height {
            return false;
        }
        true
    }

    // ---- sliding ----
    pub fn ptr_slide_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.d as usize;
        let sm = self.slidemo as usize;
        let blocking;
        if self.lines[li].flags & ML_TWOSIDED == 0 {
            if self.point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, li) != 0 {
                return true;
            }
            blocking = true;
        } else {
            self.line_opening(li);
            let h = self.mobjs[sm].height;
            let z = self.mobjs[sm].z;
            blocking = self.openrange < h || self.opentop.wrapping_sub(z) < h || self.openbottom.wrapping_sub(z) > 24 * FRACUNIT;
        }
        if !blocking {
            return true;
        }
        if ic.frac < self.bestslidefrac {
            self.bestslidefrac = ic.frac;
            self.bestslideline = li as i32;
        }
        false
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let l = &self.lines[ld];
        if l.slopetype == ST_HORIZONTAL {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == ST_VERTICAL {
            self.tmxmove = 0;
            return;
        }
        let sm = self.slidemo as usize;
        let side = self.point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, ld);
        let l = &self.lines[ld];
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = fine_of(lineangle);
        let da = fine_of(deltaangle);
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn slide_move(&mut self, mo: i32) {
        let m = mo as usize;
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let (x, y, r, momx, momy) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].radius, self.mobjs[m].momx, self.mobjs[m].momy);
            let (leadx, trailx) = if momx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if momy > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, TravFn::Slide);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, TravFn::Slide);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), PT_ADDLINES, TravFn::Slide);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let newx = fixed_mul(self.mobjs[m].momx, self.bestslidefrac);
                let newy = fixed_mul(self.mobjs[m].momy, self.bestslidefrac);
                let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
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
            self.tmxmove = fixed_mul(self.mobjs[m].momx, self.bestslidefrac);
            self.tmymove = fixed_mul(self.mobjs[m].momy, self.bestslidefrac);
            let bl = self.bestslideline as usize;
            self.hit_slide_line(bl);
            self.mobjs[m].momx = self.tmxmove;
            self.mobjs[m].momy = self.tmymove;
            let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
            if self.try_move(mo, x.wrapping_add(self.tmxmove), y.wrapping_add(self.tmymove)) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: i32) {
        let m = mo as usize;
        let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
        if !self.try_move(mo, x, y.wrapping_add(self.mobjs[m].momy)) {
            let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
            self.try_move(mo, x.wrapping_add(self.mobjs[m].momx), y);
        }
    }

    // ---- aiming and shooting ----
    pub fn ptr_aim_traverse(&mut self, ic: &Intercept) -> bool {
        if ic.isaline {
            let li = ic.d as usize;
            if self.lines[li].flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.line_opening(li);
            if self.openbottom >= self.opentop {
                return false;
            }
            let dist = fixed_mul(self.attackrange, ic.frac);
            let l = &self.lines[li];
            let (ff, bf, fc, bc) = if l.backsector >= 0 {
                let f = &self.sectors[l.frontsector as usize];
                let b = &self.sectors[l.backsector as usize];
                (f.floorheight, b.floorheight, f.ceilingheight, b.ceilingheight)
            } else {
                (0, 1, 0, 1)
            };
            if ff != bf {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if fc != bc {
                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
            return true;
        }
        let th = ic.d;
        if th == self.shootthing {
            return true;
        }
        let t = th as usize;
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.attackrange, ic.frac);
        let mut thingtopslope = fixed_div(self.mobjs[t].z.wrapping_add(self.mobjs[t].height).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.bottomslope {
            return true;
        }
        let mut thingbottomslope = fixed_div(self.mobjs[t].z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.topslope {
            return true;
        }
        if thingtopslope > self.topslope {
            thingtopslope = self.topslope;
        }
        if thingbottomslope < self.bottomslope {
            thingbottomslope = self.bottomslope;
        }
        self.aimslope = (thingtopslope.wrapping_add(thingbottomslope)) / 2;
        self.linetarget = th;
        false
    }

    fn shooter_pos(&self, t1: i32) -> (i32, i32, i32, i32) {
        if t1 >= 0 {
            let m = &self.mobjs[t1 as usize];
            (m.x, m.y, m.z, m.height)
        } else {
            (0, 0, 0, 0)
        }
    }

    pub fn aim_line_attack(&mut self, t1: i32, angle: u32, distance: i32) -> i32 {
        let an = fine_of(angle);
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = -1;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFn::Aim);
        if self.linetarget >= 0 {
            return self.aimslope;
        }
        0
    }

    pub fn ptr_shoot_traverse(&mut self, ic: &Intercept) -> bool {
        if ic.isaline {
            let li = ic.d as usize;
            if self.lines[li].special != 0 {
                let st = self.shootthing;
                self.shoot_special_line(st, li);
            }
            let mut hit = false;
            if self.lines[li].flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                self.line_opening(li);
                let dist = fixed_mul(self.attackrange, ic.frac);
                let l = &self.lines[li];
                let (ff, bf, fc, bc) = if l.backsector >= 0 {
                    let f = &self.sectors[l.frontsector as usize];
                    let b = &self.sectors[l.backsector as usize];
                    (f.floorheight, b.floorheight, f.ceilingheight, b.ceilingheight)
                } else {
                    (0, 1, 0, 1)
                };
                if ff != bf {
                    let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                    if slope > self.aimslope {
                        hit = true;
                    }
                }
                if !hit && fc != bc {
                    let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                    if slope < self.aimslope {
                        hit = true;
                    }
                }
            }
            if !hit {
                return true;
            }
            let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
            let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
            let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
            let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
            let l = &self.lines[li];
            let fs = &self.sectors[l.frontsector as usize];
            if fs.ceilingpic == self.skyflatnum {
                if z > fs.ceilingheight {
                    return false;
                }
                if l.backsector >= 0 && self.sectors[l.backsector as usize].ceilingpic == self.skyflatnum {
                    return false;
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = ic.d;
        if th == self.shootthing {
            return true;
        }
        let t = th as usize;
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.attackrange, ic.frac);
        let thingtopslope = fixed_div(self.mobjs[t].z.wrapping_add(self.mobjs[t].height).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.aimslope {
            return true;
        }
        let thingbottomslope = fixed_div(self.mobjs[t].z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.aimslope {
            return true;
        }
        let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.attackrange));
        let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        if self.mobjs[t].flags & MF_NO_BLOOD != 0 {
            self.spawn_puff(x, y, z);
        } else {
            let d = self.la_damage;
            self.spawn_blood(x, y, z, d);
        }
        if self.la_damage != 0 {
            let st = self.shootthing;
            let d = self.la_damage;
            self.damage_mobj(th, st, st, d);
        }
        false
    }

    pub fn line_attack(&mut self, t1: i32, angle: u32, distance: i32, slope: i32, damage: i32) {
        let an = fine_of(angle);
        self.shootthing = t1;
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFn::Shoot);
    }

    // ---- use ----
    pub fn ptr_use_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.d as usize;
        if self.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                let u = self.usething;
                self.start_sound_mobj(u, SFX_NOWAY);
                return false;
            }
            return true;
        }
        let u = self.usething as usize;
        let side = if self.point_on_line_side(self.mobjs[u].x, self.mobjs[u].y, li) == 1 { 1 } else { 0 };
        self.use_special_line(u as i32, li, side);
        false
    }

    pub fn use_lines(&mut self, player: usize) {
        let mo = self.players[player].mo;
        self.usething = mo;
        let m = mo as usize;
        let an = fine_of(self.mobjs[m].angle);
        let x1 = self.mobjs[m].x;
        let y1 = self.mobjs[m].y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, TravFn::Use);
    }

    // ---- blasts ----
    pub fn pit_radius_attack(&mut self, th: i32) -> bool {
        let t = th as usize;
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let ty = self.mobjs[t].type_;
        if ty == MT_CYBERDEMON || ty == MT_SPIDER_MASTERMIND {
            return true;
        }
        let bs = self.bombspot as usize;
        let dx = self.mobjs[t].x.wrapping_sub(self.mobjs[bs].x).wrapping_abs();
        let dy = self.mobjs[t].y.wrapping_sub(self.mobjs[bs].y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(self.mobjs[t].radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return true;
        }
        let bspot = self.bombspot;
        if self.check_sight(th, bspot) {
            let src = self.bombsource;
            let d = self.bombdamage - dist;
            self.damage_mobj(th, bspot, src, d);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: i32, source: i32, damage: i32) {
        let s = spot as usize;
        let dist = damage.wrapping_shl(FRACBITS as u32);
        let (x, y) = (self.mobjs[s].x, self.mobjs[s].y);
        let yh = y.wrapping_add(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = y.wrapping_sub(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = x.wrapping_add(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = x.wrapping_sub(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        let mut by = yl;
        while by <= yh {
            let mut bx = xl;
            while bx <= xh {
                self.block_things_iterator(bx, by, ThingFn::RadiusAttack);
                bx += 1;
            }
            by += 1;
        }
    }

    // ---- sector height changes ----
    pub fn pit_change_sector(&mut self, th: i32) -> bool {
        if self.thing_height_clip(th) {
            return true;
        }
        let t = th as usize;
        if self.mobjs[t].health <= 0 {
            self.set_mobj_state(th, S_CRUSHED_REMAINS);
            if self.gameversion != EXE_1_2 {
                self.mobjs[t].flags &= !MF_SOLID;
            }
            self.mobjs[t].height = 0;
            self.mobjs[t].radius = 0;
            return true;
        }
        if self.mobjs[t].flags & MF_DROPPED != 0 {
            self.remove_mobj(th);
            return true;
        }
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        if self.crushchange && (self.leveltime & 3) == 0 {
            self.damage_mobj(th, -1, -1, 10);
            let (x, y, z, h) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].z, self.mobjs[t].height);
            let mo = self.spawn_mobj(x, y, z.wrapping_add(h / 2), MT_BLOOD);
            let a = self.rng.sub_random();
            self.mobjs[mo as usize].momx = a << 12;
            let b = self.rng.sub_random();
            self.mobjs[mo as usize].momy = b << 12;
        }
        true
    }

    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        self.in_change_sector = true;
        let bb = self.sectors[sector].blockbox;
        let mut x = bb[BOXLEFT];
        while x <= bb[BOXRIGHT] {
            let mut y = bb[BOXBOTTOM];
            while y <= bb[BOXTOP] {
                self.block_things_iterator(x, y, ThingFn::ChangeSector);
                y += 1;
            }
            x += 1;
        }
        self.in_change_sector = false;
        self.nofit
    }

    // ---- teleport placement ----
    pub fn pit_stomp_thing(&mut self, th: i32) -> bool {
        let t = th as usize;
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = self.tmthing as usize;
        let blockdist = self.mobjs[t].radius.wrapping_add(self.mobjs[tm].radius);
        if self.mobjs[t].x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist
            || self.mobjs[t].y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist
        {
            return true;
        }
        if th == self.tmthing {
            return true;
        }
        if self.mobjs[tm].player < 0 && self.gamemap != 30 {
            return false;
        }
        let tmt = self.tmthing;
        self.damage_mobj(th, tmt, tmt, 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: i32, x: i32, y: i32) -> bool {
        let t = thing as usize;
        self.tmthing = thing;
        self.tmflags = self.mobjs[t].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[t].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = self.subsectors[ss].sector as usize;
        self.ceilingline = -1;
        self.tmfloorz = self.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.sectors[sec].ceilingheight;
        self.validcount = self.validcount.wrapping_add(1);
        self.numspechit = 0;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let mut bx = xl;
        while bx <= xh {
            let mut by = yl;
            while by <= yh {
                if !self.block_things_iterator(bx, by, ThingFn::StompThing) {
                    return false;
                }
                by += 1;
            }
            bx += 1;
        }
        self.unset_thing_position(thing);
        self.mobjs[t].floorz = self.tmfloorz;
        self.mobjs[t].ceilingz = self.tmceilingz;
        self.mobjs[t].x = x;
        self.mobjs[t].y = y;
        self.set_thing_position(thing);
        true
    }
}
