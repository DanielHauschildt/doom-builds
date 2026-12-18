// Position checks, moves, sliding, aiming, shooting, using, blasts, squeezing, sight (spec chapter 05).
use crate::data::sfx;
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::info::*;
use crate::level::*;
use crate::maputl::*;

impl Game {
    fn pit_check_line(g: &mut Game, li: usize) -> bool {
        {
            let ld = &g.level.lines[li];
            if g.tmbbox[BOXRIGHT] <= ld.bbox[BOXLEFT]
                || g.tmbbox[BOXLEFT] >= ld.bbox[BOXRIGHT]
                || g.tmbbox[BOXTOP] <= ld.bbox[BOXBOTTOM]
                || g.tmbbox[BOXBOTTOM] >= ld.bbox[BOXTOP]
            {
                return true;
            }
        }
        if box_on_line_side(&g.tmbbox, &g.level, li) != -1 {
            return true;
        }
        let (backsector, flags, special) = {
            let ld = &g.level.lines[li];
            (ld.backsector, ld.flags, ld.special)
        };
        if backsector.is_none() {
            return false;
        }
        let tm = g.tmthing.unwrap() as usize;
        if g.mobjs[tm].flags & MF_MISSILE == 0 {
            if flags & ML_BLOCKING != 0 {
                return false;
            }
            if g.mobjs[tm].player.is_none() && flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        g.line_opening(li);
        if g.opentop < g.tmceilingz {
            g.tmceilingz = g.opentop;
            g.ceilingline = Some(li);
        }
        if g.openbottom > g.tmfloorz {
            g.tmfloorz = g.openbottom;
        }
        if g.lowfloor < g.tmdropoffz {
            g.tmdropoffz = g.lowfloor;
        }
        if special != 0 {
            let n = g.numspechit as usize;
            if n < g.spechit.len() {
                g.spechit[n] = li;
            } else {
                g.spechit.push(li);
            }
            g.numspechit += 1;
            let cnt = g.numspechit;
            if cnt > 8 {
                let val = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(li as i32));
                match cnt {
                    9 => g.tmbbox[0] = val,
                    10 => g.tmbbox[1] = val,
                    11 => g.tmbbox[2] = val,
                    12 => g.tmbbox[3] = val,
                    13 => g.crushchange = true,
                    14 => g.nofit = false,
                    _ => {}
                }
            }
        }
        true
    }

    fn pit_check_thing(g: &mut Game, th: MobjId) -> bool {
        let tm = g.tmthing.unwrap();
        let (tflags, tx, ty, trad, ttype) = {
            let t = &g.mobjs[th as usize];
            (t.flags, t.x, t.y, t.radius, t.typ)
        };
        if tflags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = trad.wrapping_add(g.mobjs[tm as usize].radius);
        if tx.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || ty.wrapping_sub(g.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if th == tm {
            return true;
        }
        let tmflags_now = g.mobjs[tm as usize].flags;
        if tmflags_now & MF_SKULLFLY != 0 {
            let damage = ((g.rng.p_random() % 8) + 1) * g.mobjinfo[g.mobjs[tm as usize].typ as usize].damage;
            g.damage_mobj(th, Some(tm), Some(tm), damage);
            let t2 = g.tmthing.unwrap();
            let m = &mut g.mobjs[t2 as usize];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let ss = g.mobjinfo[m.typ as usize].spawnstate;
            g.set_mobj_state(t2, ss);
            return false;
        }
        if tmflags_now & MF_MISSILE != 0 {
            let (mz, mh, mtarget, mtyp) = {
                let m = &g.mobjs[tm as usize];
                (m.z, m.height, m.target, m.typ)
            };
            let (thz, thh) = (g.mobjs[th as usize].z, g.mobjs[th as usize].height);
            if mz > thz.wrapping_add(thh) {
                return true;
            }
            if mz.wrapping_add(mh) < thz {
                return true;
            }
            if let Some(tg) = mtarget {
                let tgt = g.mobjs[tg as usize].typ;
                if tgt == ttype || (tgt == mt::KNIGHT && ttype == mt::BRUISER) || (tgt == mt::BRUISER && ttype == mt::KNIGHT) {
                    if th == tg {
                        return true;
                    }
                    if ttype != mt::PLAYER {
                        return false;
                    }
                }
            }
            if tflags & MF_SHOOTABLE == 0 {
                return tflags & MF_SOLID == 0;
            }
            let damage = ((g.rng.p_random() % 8) + 1) * g.mobjinfo[mtyp as usize].damage;
            g.damage_mobj(th, Some(tm), mtarget, damage);
            return false;
        }
        if tflags & MF_SPECIAL != 0 {
            let solid = tflags & MF_SOLID;
            if g.tmflags & MF_PICKUP != 0 {
                g.touch_special_thing(th, tm);
            }
            return solid == 0;
        }
        tflags & MF_SOLID == 0
    }

    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        let (flags, radius) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.radius)
        };
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = point_in_subsector(&self.level, x, y);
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
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(orgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(orgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(orgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(orgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, Game::pit_check_thing) {
                    return false;
                }
            }
        }
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, Game::pit_check_line) {
                    return false;
                }
            }
        }
        true
    }

    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let (flags, height, z) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.height, m.z)
        };
        if flags & MF_NOCLIP == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < height {
                return false;
            }
            self.floatok = true;
            if flags & MF_TELEPORT == 0 && self.tmceilingz.wrapping_sub(z) < height {
                return false;
            }
            if flags & MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT {
                return false;
            }
            if flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let oldx = self.mobjs[thing as usize].x;
        let oldy = self.mobjs[thing as usize].y;
        {
            let m = &mut self.mobjs[thing as usize];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing as usize].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let li = self.spechit[self.numspechit as usize];
                let (tx, ty) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
                let side = point_on_line_side(tx, ty, &self.level, li);
                let oldside = point_on_line_side(oldx, oldy, &self.level, li);
                if side != oldside && self.level.lines[li].special != 0 {
                    self.cross_special_line(li, oldside, thing);
                }
            }
        }
        true
    }

    pub fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let onfloor = self.mobjs[thing as usize].z == self.mobjs[thing as usize].floorz;
        let (x, y) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
        self.check_position(thing, x, y);
        let m = &mut self.mobjs[thing as usize];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    // ---- sliding ----
    fn ptr_slide_traverse(g: &mut Game, ic: Intercept) -> bool {
        let li = match ic.d {
            InterceptD::Line(l) => l,
            _ => fatal("PTR_SlideTraverse: not a line?"),
        };
        let smo = g.slidemo.unwrap() as usize;
        let mut blocking = false;
        if g.level.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(g.mobjs[smo].x, g.mobjs[smo].y, &g.level, li) != 0 {
                return true;
            }
            blocking = true;
        } else {
            g.line_opening(li);
            let (z, h) = (g.mobjs[smo].z, g.mobjs[smo].height);
            if g.openrange < h || g.opentop.wrapping_sub(z) < h || g.openbottom.wrapping_sub(z) > 24 * FRACUNIT {
                blocking = true;
            }
        }
        if !blocking {
            return true;
        }
        if ic.frac < g.bestslidefrac {
            g.bestslidefrac = ic.frac;
            g.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, li: usize) {
        let st = self.level.lines[li].slopetype;
        if st == SlopeType::Horizontal {
            self.tmymove = 0;
            return;
        }
        if st == SlopeType::Vertical {
            self.tmxmove = 0;
            return;
        }
        let smo = self.slidemo.unwrap() as usize;
        let side = point_on_line_side(self.mobjs[smo].x, self.mobjs[smo].y, &self.level, li);
        let (dx, dy) = (self.level.lines[li].dx, self.level.lines[li].dy);
        let mut lineangle = point_to_angle2(0, 0, dx, dy);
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
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn slide_move(&mut self, mo: MobjId) {
        self.slidemo = Some(mo);
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let (x, y, r, momx, momy) = {
                let m = &self.mobjs[mo as usize];
                (m.x, m.y, m.radius, m.momx, m.momy)
            };
            let (leadx, trailx) = if momx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if momy > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, Game::ptr_slide_traverse);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, Game::ptr_slide_traverse);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), PT_ADDLINES, Game::ptr_slide_traverse);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let (momx, momy) = (self.mobjs[mo as usize].momx, self.mobjs[mo as usize].momy);
                let newx = fixed_mul(momx, self.bestslidefrac);
                let newy = fixed_mul(momy, self.bestslidefrac);
                let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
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
            let (momx, momy) = (self.mobjs[mo as usize].momx, self.mobjs[mo as usize].momy);
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            let bl = self.bestslideline.unwrap();
            self.hit_slide_line(bl);
            self.mobjs[mo as usize].momx = self.tmxmove;
            self.mobjs[mo as usize].momy = self.tmymove;
            let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            if self.try_move(mo, x.wrapping_add(self.tmxmove), y.wrapping_add(self.tmymove)) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let (x, y, momx, momy) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.momx, m.momy)
        };
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    // ---- aiming and shooting ----
    fn ptr_aim_traverse(g: &mut Game, ic: Intercept) -> bool {
        match ic.d {
            InterceptD::Line(li) => {
                if g.level.lines[li].flags & ML_TWOSIDED == 0 {
                    return false;
                }
                g.line_opening(li);
                if g.openbottom >= g.opentop {
                    return false;
                }
                let dist = fixed_mul(g.attackrange, ic.frac);
                let l = &g.level.lines[li];
                let front = &g.level.sectors[l.frontsector];
                let (fdiff, cdiff) = match l.backsector {
                    None => (true, true),
                    Some(b) => {
                        let back = &g.level.sectors[b];
                        (front.floorheight != back.floorheight, front.ceilingheight != back.ceilingheight)
                    }
                };
                if fdiff {
                    let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
                    if slope > g.bottomslope {
                        g.bottomslope = slope;
                    }
                }
                if cdiff {
                    let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
                    if slope < g.topslope {
                        g.topslope = slope;
                    }
                }
                if g.topslope <= g.bottomslope {
                    return false;
                }
                true
            }
            InterceptD::Thing(th) => {
                if Some(th) == g.shootthing {
                    return true;
                }
                let (flags, z, h) = {
                    let t = &g.mobjs[th as usize];
                    (t.flags, t.z, t.height)
                };
                if flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(g.attackrange, ic.frac);
                let mut thingtopslope = fixed_div(z.wrapping_add(h).wrapping_sub(g.shootz), dist);
                if thingtopslope < g.bottomslope {
                    return true;
                }
                let mut thingbottomslope = fixed_div(z.wrapping_sub(g.shootz), dist);
                if thingbottomslope > g.topslope {
                    return true;
                }
                if thingtopslope > g.topslope {
                    thingtopslope = g.topslope;
                }
                if thingbottomslope < g.bottomslope {
                    thingbottomslope = g.bottomslope;
                }
                g.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
                g.linetarget = Some(th);
                false
            }
        }
    }

    fn shooter_pos(&self, t1: Option<MobjId>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(id) => {
                let m = &self.mobjs[id as usize];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        }
    }

    pub fn aim_line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim_traverse);
        if self.linetarget.is_some() {
            self.aimslope
        } else {
            0
        }
    }

    fn ptr_shoot_traverse(g: &mut Game, ic: Intercept) -> bool {
        match ic.d {
            InterceptD::Line(li) => {
                if g.level.lines[li].special != 0 {
                    let st = g.shootthing;
                    g.shoot_special_line(st.unwrap(), li);
                }
                let mut hit = false;
                if g.level.lines[li].flags & ML_TWOSIDED == 0 {
                    hit = true;
                } else {
                    g.line_opening(li);
                    let dist = fixed_mul(g.attackrange, ic.frac);
                    let l = &g.level.lines[li];
                    let front = &g.level.sectors[l.frontsector];
                    let (fdiff, cdiff) = match l.backsector {
                        None => (true, true),
                        Some(b) => {
                            let back = &g.level.sectors[b];
                            (front.floorheight != back.floorheight, front.ceilingheight != back.ceilingheight)
                        }
                    };
                    if fdiff {
                        let slope = fixed_div(g.openbottom.wrapping_sub(g.shootz), dist);
                        if slope > g.aimslope {
                            hit = true;
                        }
                    }
                    if !hit && cdiff {
                        let slope = fixed_div(g.opentop.wrapping_sub(g.shootz), dist);
                        if slope < g.aimslope {
                            hit = true;
                        }
                    }
                }
                if !hit {
                    return true;
                }
                let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, g.attackrange));
                let x = g.trace.x.wrapping_add(fixed_mul(g.trace.dx, frac));
                let y = g.trace.y.wrapping_add(fixed_mul(g.trace.dy, frac));
                let z = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
                let l = &g.level.lines[li];
                let front = &g.level.sectors[l.frontsector];
                if front.ceilingpic == g.gfx.skyflatnum {
                    if z > front.ceilingheight {
                        return false;
                    }
                    if let Some(b) = l.backsector {
                        if g.level.sectors[b].ceilingpic == g.gfx.skyflatnum {
                            return false;
                        }
                    }
                }
                g.spawn_puff(x, y, z);
                false
            }
            InterceptD::Thing(th) => {
                if Some(th) == g.shootthing {
                    return true;
                }
                let (flags, z, h) = {
                    let t = &g.mobjs[th as usize];
                    (t.flags, t.z, t.height)
                };
                if flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(g.attackrange, ic.frac);
                let thingtopslope = fixed_div(z.wrapping_add(h).wrapping_sub(g.shootz), dist);
                if thingtopslope < g.aimslope {
                    return true;
                }
                let thingbottomslope = fixed_div(z.wrapping_sub(g.shootz), dist);
                if thingbottomslope > g.aimslope {
                    return true;
                }
                let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, g.attackrange));
                let x = g.trace.x.wrapping_add(fixed_mul(g.trace.dx, frac));
                let y = g.trace.y.wrapping_add(fixed_mul(g.trace.dy, frac));
                let zz = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
                if flags & MF_NOBLOOD != 0 {
                    g.spawn_puff(x, y, zz);
                } else {
                    let d = g.la_damage;
                    g.spawn_blood(x, y, zz, d);
                }
                if g.la_damage != 0 {
                    let st = g.shootthing;
                    let d = g.la_damage;
                    g.damage_mobj(th, st, st, d);
                }
                false
            }
        }
    }

    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = Some(t1);
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(Some(t1));
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot_traverse);
    }

    // ---- using ----
    fn ptr_use_traverse(g: &mut Game, ic: Intercept) -> bool {
        let li = match ic.d {
            InterceptD::Line(l) => l,
            _ => return true,
        };
        let ut = g.usething.unwrap();
        if g.level.lines[li].special == 0 {
            g.line_opening(li);
            if g.openrange <= 0 {
                g.start_sound_mobj(Some(ut), sfx::NOWAY);
                return false;
            }
            return true;
        }
        let side = if point_on_line_side(g.mobjs[ut as usize].x, g.mobjs[ut as usize].y, &g.level, li) == 1 { 1 } else { 0 };
        g.use_special_line(ut, li, side);
        false
    }

    pub fn use_lines(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        self.usething = Some(mo);
        let m = &self.mobjs[mo as usize];
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add(64i32.wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add(64i32.wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, Game::ptr_use_traverse);
    }

    // ---- blasts ----
    fn pit_radius_attack(g: &mut Game, th: MobjId) -> bool {
        let (flags, typ, x, y, r) = {
            let t = &g.mobjs[th as usize];
            (t.flags, t.typ, t.x, t.y, t.radius)
        };
        if flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if typ == mt::CYBORG || typ == mt::SPIDER {
            return true;
        }
        let spot = g.bombspot.unwrap() as usize;
        let dx = x.wrapping_sub(g.mobjs[spot].x).wrapping_abs();
        let dy = y.wrapping_sub(g.mobjs[spot].y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(r) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= g.bombdamage {
            return true;
        }
        if g.check_sight(th, spot as MobjId) {
            let (bs, bsrc, bd) = (g.bombspot, g.bombsource, g.bombdamage);
            g.damage_mobj(th, bs, bsrc, bd - dist);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage.wrapping_add(MAXRADIUS) << FRACBITS;
        let (sx, sy) = (self.mobjs[spot as usize].x, self.mobjs[spot as usize].y);
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        let yh = (sy.wrapping_add(dist).wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        let yl = (sy.wrapping_sub(dist).wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        let xh = (sx.wrapping_add(dist).wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        let xl = (sx.wrapping_sub(dist).wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        self.bombspot = Some(spot);
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, Game::pit_radius_attack);
            }
        }
    }

    // ---- squeeze ----
    fn pit_change_sector(g: &mut Game, th: MobjId) -> bool {
        if g.thing_height_clip(th) {
            return true;
        }
        if g.mobjs[th as usize].health <= 0 {
            g.set_mobj_state(th, crate::game::S_GIBS);
            let m = &mut g.mobjs[th as usize];
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if g.mobjs[th as usize].flags & MF_DROPPED != 0 {
            g.remove_mobj(th);
            return true;
        }
        if g.mobjs[th as usize].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        g.nofit = true;
        if g.crushchange && (g.leveltime & 3) == 0 {
            g.damage_mobj(th, None, None, 10);
            let (x, y, z, h) = {
                let m = &g.mobjs[th as usize];
                (m.x, m.y, m.z, m.height)
            };
            let mo = g.spawn_mobj(x, y, z.wrapping_add(h / 2), mt::BLOOD);
            let a = g.rng.p_random();
            let b = g.rng.p_random();
            g.mobjs[mo as usize].momx = (a - b) << 12;
            let a = g.rng.p_random();
            let b = g.rng.p_random();
            g.mobjs[mo as usize].momy = (a - b) << 12;
        }
        true
    }

    pub fn change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.level.sectors[sec].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, Game::pit_change_sector);
            }
        }
        self.nofit
    }

    // ---- teleport placement ----
    fn pit_stomp_thing(g: &mut Game, th: MobjId) -> bool {
        let tm = g.tmthing.unwrap();
        let (flags, x, y, r) = {
            let t = &g.mobjs[th as usize];
            (t.flags, t.x, t.y, t.radius)
        };
        if flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let blockdist = r.wrapping_add(g.mobjs[tm as usize].radius);
        if x.wrapping_sub(g.tmx).wrapping_abs() >= blockdist || y.wrapping_sub(g.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if th == tm {
            return true;
        }
        if g.mobjs[tm as usize].player.is_none() && g.gamemap != 30 {
            return false;
        }
        g.damage_mobj(th, Some(tm), Some(tm), 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        let (flags, radius) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.radius)
        };
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = point_in_subsector(&self.level, x, y);
        let sec = self.level.subsectors[ss].sector;
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(orgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(orgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(orgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(orgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, Game::pit_stomp_thing) {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.mobjs[thing as usize];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ---- sight ----
    fn divline_side(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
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

    fn cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.level.subsectors[num];
        for k in 0..ss.numlines {
            let seg = &self.level.segs[ss.firstline + k];
            let li = seg.linedef;
            if self.level.lines[li].validcount == self.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.validcount;
            let line = &self.level.lines[li];
            let v1 = self.level.vertexes[line.v1];
            let v2 = self.level.vertexes[line.v2];
            let s1 = Self::divline_side(v1.x, v1.y, &self.strace);
            let s2 = Self::divline_side(v2.x, v2.y, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = Self::divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = Self::divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 || line.backsector.is_none() {
                return false;
            }
            let seg = &self.level.segs[ss.firstline + k];
            let front = &self.level.sectors[seg.frontsector];
            let back = &self.level.sectors[seg.backsector.unwrap()];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.sbottomslope {
                    self.sbottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.stopslope {
                    self.stopslope = slope;
                }
            }
            if self.stopslope <= self.sbottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: i32) -> bool {
        if bspnum & NF_SUBSECTOR as i32 != 0 {
            if bspnum == -1 {
                return self.cross_subsector(0);
            }
            return self.cross_subsector((bspnum & !(NF_SUBSECTOR as i32)) as usize);
        }
        let n = self.level.nodes[bspnum as usize];
        let dl = DivLine { x: n.x, y: n.y, dx: n.dx, dy: n.dy };
        let mut side = Self::divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(n.children[side as usize] as i32) {
            return false;
        }
        if side == Self::divline_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(n.children[(side ^ 1) as usize] as i32)
    }

    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let (s1, s2) = {
            let a = &self.mobjs[t1 as usize];
            let b = &self.mobjs[t2 as usize];
            (self.level.subsectors[a.subsector].sector, self.level.subsectors[b.subsector].sector)
        };
        let pnum = s1 * self.level.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if self.level.rejectmatrix.get(bytenum).copied().unwrap_or(0) & bitnum != 0 {
            return false;
        }
        self.validcount += 1;
        let a = self.mobjs[t1 as usize].clone();
        let b = &self.mobjs[t2 as usize];
        self.sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        self.stopslope = b.z.wrapping_add(b.height).wrapping_sub(self.sightzstart);
        self.sbottomslope = b.z.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) };
        self.t2x = b.x;
        self.t2y = b.y;
        let root = self.level.nodes.len() as i32 - 1;
        self.cross_bsp_node(root)
    }
}

pub use crate::wad::fatal;
