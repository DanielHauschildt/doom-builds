// Position checks, moves, sliding, aiming, shooting, using, blasts, sector changes (chapter 05).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::maputl::*;
use crate::math::*;
use crate::tables::{mt, sfx, st};

impl Game {
    fn add_spechit(&mut self, ld: usize) {
        let n = self.numspechit.max(0) as usize;
        if self.spechit.len() <= n {
            self.spechit.resize(n + 1, 0);
        }
        self.spechit[n] = ld;
        self.numspechit += 1;
        let count = self.numspechit;
        if count >= 9 {
            let val = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match count {
                9 => self.tmbbox[BOXTOP] = val,
                10 => self.tmbbox[BOXBOTTOM] = val,
                11 => self.tmbbox[BOXLEFT] = val,
                12 => self.tmbbox[BOXRIGHT] = val,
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

    fn box_on_line_side(&self, ld: usize) -> i32 {
        let l = &self.level.lines[ld];
        let v1 = self.level.vertexes[l.v1];
        let b = &self.tmbbox;
        let (mut p1, mut p2);
        match l.slopetype {
            SlopeType::Horizontal => {
                p1 = (b[BOXTOP] > v1.y) as i32;
                p2 = (b[BOXBOTTOM] > v1.y) as i32;
                if l.dx < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            SlopeType::Vertical => {
                p1 = (b[BOXRIGHT] < v1.x) as i32;
                p2 = (b[BOXLEFT] < v1.x) as i32;
                if l.dy < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            SlopeType::Positive => {
                p1 = point_on_line_side(&self.level, b[BOXLEFT], b[BOXTOP], ld);
                p2 = point_on_line_side(&self.level, b[BOXRIGHT], b[BOXBOTTOM], ld);
            }
            SlopeType::Negative => {
                p1 = point_on_line_side(&self.level, b[BOXRIGHT], b[BOXTOP], ld);
                p2 = point_on_line_side(&self.level, b[BOXLEFT], b[BOXBOTTOM], ld);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = self.level.lines[ld];
        if self.tmbbox[BOXRIGHT] <= l.bbox[BOXLEFT] || self.tmbbox[BOXLEFT] >= l.bbox[BOXRIGHT] || self.tmbbox[BOXTOP] <= l.bbox[BOXBOTTOM] || self.tmbbox[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if self.box_on_line_side(ld) != -1 {
            return true;
        }
        if l.backsector.is_none() {
            return false;
        }
        let tm = self.tmthing.unwrap();
        let (tflags, tplayer) = (self.mobjs[tm as usize].flags, self.mobjs[tm as usize].player);
        if tflags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tplayer.is_none() && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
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
        if l.special != 0 {
            self.add_spechit(ld);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let tm = self.tmthing.unwrap();
        let th = &self.mobjs[thing as usize];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = th.radius.wrapping_add(self.mobjs[tm as usize].radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        let tmf = self.mobjs[tm as usize].flags;
        if tmf & MF_SKULLFLY != 0 {
            let dmg = self.mobjinfo[self.mobjs[tm as usize].type_].damage;
            let damage = ((self.p_random() % 8) + 1) * dmg;
            self.damage_mobj(thing, Some(tm), Some(tm), damage);
            let tm2 = self.tmthing.unwrap();
            let m = &mut self.mobjs[tm2 as usize];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let ss = self.mobjinfo[m.type_].spawnstate;
            self.set_mobj_state(tm2, ss);
            return false;
        }
        if tmf & MF_MISSILE != 0 {
            let t = &self.mobjs[tm as usize];
            let th = &self.mobjs[thing as usize];
            if t.z > th.z.wrapping_add(th.height) {
                return true;
            }
            if t.z.wrapping_add(t.height) < th.z {
                return true;
            }
            if let Some(src) = t.target {
                let st_ = self.mobjs[src as usize].type_;
                let tt = th.type_;
                if st_ == tt || (st_ == mt::MT_HELL_KNIGHT && tt == mt::MT_BARON) || (st_ == mt::MT_BARON && tt == mt::MT_HELL_KNIGHT) {
                    if thing == src {
                        return true;
                    }
                    if tt != mt::MT_PLAYER {
                        return false;
                    }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 {
                return th.flags & MF_SOLID == 0;
            }
            let dmg = self.mobjinfo[t.type_].damage;
            let target = t.target;
            let damage = ((self.p_random() % 8) + 1) * dmg;
            self.damage_mobj(thing, Some(tm), target, damage);
            return false;
        }
        let thf = self.mobjs[thing as usize].flags;
        if thf & MF_SPECIAL != 0 {
            let solid = thf & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        thf & MF_SOLID == 0
    }

    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        let (flags, radius) = (self.mobjs[thing as usize].flags, self.mobjs[thing as usize].radius);
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let sec = self.sector_of_point(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if flags & MF_NOCLIP != 0 {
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
                if !self.block_things_iterator(bx, by, &mut |g: &mut Game, t| g.pit_check_thing(t)) {
                    return false;
                }
            }
        }
        let ox = self.level.bmaporgx;
        let oy = self.level.bmaporgy;
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g: &mut Game, l| g.pit_check_line(l)) {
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
        let m = &self.mobjs[thing as usize];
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
        let (oldx, oldy) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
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
                if n <= 0 {
                    break;
                }
                let idx = self.numspechit as usize;
                let ld = self.spechit[idx];
                let (tx, ty) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
                let side = point_on_line_side(&self.level, tx, ty, ld);
                let oldside = point_on_line_side(&self.level, oldx, oldy, ld);
                if side != oldside && self.level.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    fn pit_stomp_thing(&mut self, thing: MobjId) -> bool {
        let tm = self.tmthing.unwrap();
        let th = &self.mobjs[thing as usize];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let blockdist = th.radius.wrapping_add(self.mobjs[tm as usize].radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        if self.mobjs[tm as usize].player.is_none() && self.gamemap != 30 {
            return false;
        }
        self.damage_mobj(thing, Some(tm), Some(tm), 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        let (flags, radius) = (self.mobjs[thing as usize].flags, self.mobjs[thing as usize].radius);
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let sec = self.sector_of_point(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.level.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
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
                if !self.block_things_iterator(bx, by, &mut |g: &mut Game, t| g.pit_stomp_thing(t)) {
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

    // ---------------- sliding ----------------
    fn ptr_slide_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.line;
        let sm = self.slidemo.unwrap();
        let (sx, sy, sz, sh) = {
            let m = &self.mobjs[sm as usize];
            (m.x, m.y, m.z, m.height)
        };
        let blocking;
        if self.level.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(&self.level, sx, sy, li) != 0 {
                return true;
            }
            blocking = true;
        } else {
            self.line_opening(li);
            blocking = self.openrange < sh || self.opentop.wrapping_sub(sz) < sh || self.openbottom.wrapping_sub(sz) > 24 * FRACUNIT;
        }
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

    fn hit_slide_line(&mut self, ld: usize) {
        let l = self.level.lines[ld];
        if l.slopetype == SlopeType::Horizontal {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == SlopeType::Vertical {
            self.tmxmove = 0;
            return;
        }
        let sm = self.slidemo.unwrap();
        let side = point_on_line_side(&self.level, self.mobjs[sm as usize].x, self.mobjs[sm as usize].y, ld);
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

    pub fn slide_move(&mut self, mo: MobjId) {
        self.slidemo = Some(mo);
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            let mut stairstep = hitcount == 3;
            if !stairstep {
                let m = &self.mobjs[mo as usize];
                let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
                let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
                let (momx, momy) = (m.momx, m.momy);
                self.bestslidefrac = FRACUNIT + 1;
                let mut f = |g: &mut Game, ic: &Intercept| g.ptr_slide_traverse(ic);
                self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, &mut f);
                self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, &mut f);
                self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), PT_ADDLINES, &mut f);
                if self.bestslidefrac == FRACUNIT + 1 {
                    stairstep = true;
                } else {
                    self.bestslidefrac -= 0x800;
                    if self.bestslidefrac > 0 {
                        let m = &self.mobjs[mo as usize];
                        let newx = fixed_mul(m.momx, self.bestslidefrac);
                        let newy = fixed_mul(m.momy, self.bestslidefrac);
                        let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                        if !self.try_move(mo, tx, ty) {
                            stairstep = true;
                        }
                    }
                }
            }
            if stairstep {
                let m = &self.mobjs[mo as usize];
                let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
                if !self.try_move(mo, x, y.wrapping_add(my)) {
                    let x2 = self.mobjs[mo as usize].x;
                    let y2 = self.mobjs[mo as usize].y;
                    let _ = (x, y);
                    self.try_move(mo, x2.wrapping_add(mx), y2);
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
            let (momx, momy) = (self.mobjs[mo as usize].momx, self.mobjs[mo as usize].momy);
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            let bl = self.bestslideline.unwrap();
            self.hit_slide_line(bl);
            let m = &mut self.mobjs[mo as usize];
            m.momx = self.tmxmove;
            m.momy = self.tmymove;
            let (tx, ty) = (m.x.wrapping_add(self.tmxmove), m.y.wrapping_add(self.tmymove));
            if self.try_move(mo, tx, ty) {
                return;
            }
        }
    }

    // ---------------- aiming and shooting ----------------
    fn ptr_aim_traverse(&mut self, ic: &Intercept) -> bool {
        if ic.isaline {
            let li = ic.line;
            let l = self.level.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.line_opening(li);
            if self.openbottom >= self.opentop {
                return false;
            }
            let dist = fixed_mul(self.attackrange, ic.frac);
            let (floordiff, ceildiff) = match l.backsector {
                Some(b) => {
                    let f = &self.level.sectors[l.frontsector];
                    let bk = &self.level.sectors[b];
                    (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                }
                None => (true, true),
            };
            if floordiff {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if ceildiff {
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
        let th = ic.thing;
        if Some(th) == self.shootthing {
            return true;
        }
        let t = &self.mobjs[th as usize];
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

    /// Aim from an object (or from x 0, y 0, z 0, height 0 when None).
    pub fn aim_line_attack_opt(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let a = fine(angle);
        self.shootthing = t1;
        let (x, y, z, h) = match t1 {
            Some(t) => {
                let m = &self.mobjs[t as usize];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g: &mut Game, ic: &Intercept| g.ptr_aim_traverse(ic));
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    pub fn aim_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed) -> Fixed {
        self.aim_line_attack_opt(Some(t1), angle, distance)
    }

    fn ptr_shoot_traverse(&mut self, ic: &Intercept) -> bool {
        if ic.isaline {
            let li = ic.line;
            if self.level.lines[li].special != 0 {
                if let Some(st) = self.shootthing {
                    self.shoot_special_line(st, li);
                }
            }
            let l = self.level.lines[li];
            let mut hit = l.flags & ML_TWOSIDED == 0;
            if !hit {
                self.line_opening(li);
                let dist = fixed_mul(self.attackrange, ic.frac);
                let (floordiff, ceildiff) = match l.backsector {
                    Some(b) => {
                        let f = &self.level.sectors[l.frontsector];
                        let bk = &self.level.sectors[b];
                        (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                    }
                    None => (true, true),
                };
                if floordiff {
                    let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                    if slope > self.aimslope {
                        hit = true;
                    }
                }
                if !hit && ceildiff {
                    let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                    if slope < self.aimslope {
                        hit = true;
                    }
                }
                if !hit {
                    return true;
                }
            }
            let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
            let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
            let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
            let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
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
            return false;
        }
        let th = ic.thing;
        if Some(th) == self.shootthing {
            return true;
        }
        let t = &self.mobjs[th as usize];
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
            self.spawn_puff(x, y, z);
        } else {
            let d = self.la_damage;
            self.spawn_blood(x, y, z, d);
        }
        if self.la_damage != 0 {
            let s = self.shootthing;
            let d = self.la_damage;
            self.damage_mobj(th, s, s, d);
        }
        false
    }

    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = fine(angle);
        self.shootthing = Some(t1);
        self.la_damage = damage;
        let m = &self.mobjs[t1 as usize];
        let (x, y) = (m.x, m.y);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g: &mut Game, ic: &Intercept| g.ptr_shoot_traverse(ic));
    }

    // ---------------- using ----------------
    fn ptr_use_traverse(&mut self, ic: &Intercept) -> bool {
        let li = ic.line;
        let ut = self.usething.unwrap();
        if self.level.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                self.start_sound(SoundOrigin::Mobj(ut), sfx::NOWAY);
                return false;
            }
            return true;
        }
        let (ux, uy) = (self.mobjs[ut as usize].x, self.mobjs[ut as usize].y);
        let side = if point_on_line_side(&self.level, ux, uy, li) == 1 { 1 } else { 0 };
        self.use_special_line(ut, li, side);
        false
    }

    pub fn use_lines(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        self.usething = Some(mo);
        let m = &self.mobjs[mo as usize];
        let a = fine(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut |g: &mut Game, ic: &Intercept| g.ptr_use_traverse(ic));
    }

    // ---------------- blasts ----------------
    fn pit_radius_attack(&mut self, thing: MobjId) -> bool {
        let t = &self.mobjs[thing as usize];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if t.type_ == mt::MT_CYBERDEMON || t.type_ == mt::MT_SPIDER_MASTERMIND {
            return true;
        }
        let spot = self.bombspot.unwrap();
        let s = &self.mobjs[spot as usize];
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
            let src = self.bombsource;
            let d = self.bombdamage - dist;
            self.damage_mobj(thing, Some(spot), src, d);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage << FRACBITS;
        let (sx, sy) = (self.mobjs[spot as usize].x, self.mobjs[spot as usize].y);
        let ox = self.level.bmaporgx;
        let oy = self.level.bmaporgy;
        let yh = sy.wrapping_add(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        self.bombspot = Some(spot);
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g: &mut Game, t| g.pit_radius_attack(t));
            }
        }
    }

    // ---------------- sector height changes ----------------
    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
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

    fn pit_change_sector(&mut self, thing: MobjId) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        if self.mobjs[thing as usize].health <= 0 {
            self.set_mobj_state(thing, st::S_CRUSHED_REMAINS);
            let m = &mut self.mobjs[thing as usize];
            if self.version != GameVersion::V1_2 {
                m.flags &= !MF_SOLID;
            }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[thing as usize].flags & MF_DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if self.mobjs[thing as usize].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing as usize];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, mt::MT_BLOOD);
            let a = self.p_subrandom() << 12;
            self.mobjs[mo as usize].momx = a;
            let b = self.p_subrandom() << 12;
            self.mobjs[mo as usize].momy = b;
        }
        true
    }

    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let was = self.in_change_sector;
        self.in_change_sector = true;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g: &mut Game, t| g.pit_change_sector(t));
            }
        }
        self.in_change_sector = was;
        self.nofit
    }
}
