//! Collision, moves, sliding, aiming, shots, using, blasts, crushing (chapter 05).
use super::maputl::*;
use super::mobj::*;
use super::setup::{MAPBLOCKSHIFT, MAXRADIUS};
use super::*;
use crate::tables::*;

pub const USERANGE: Fixed = 64 * FRACUNIT;

impl Game {
    /// Time loop §3.4: are a and b bodies of two different players?
    #[inline]
    pub fn different_player_bodies(&self, a: usize, b: usize) -> bool {
        if !self.timeloop.active {
            return false;
        }
        match (self.mobjs[a].player, self.mobjs[b].player) {
            (Some(p), Some(q)) => p != q,
            _ => false,
        }
    }

    fn add_spechit(&mut self, ld: usize) {
        let n = self.numspechit as usize;
        if n < self.spechit.len() {
            self.spechit[n] = ld;
        } else {
            self.spechit.push(ld);
        }
        self.numspechit += 1;
        let k = self.numspechit; // 1-based number of this touched line
        if k >= 9 {
            let v = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match k {
                9 => self.tmbbox[BOXTOP] = v,
                10 => self.tmbbox[BOXBOTTOM] = v,
                11 => self.tmbbox[BOXLEFT] = v,
                12 => self.tmbbox[BOXRIGHT] = v,
                13 => {
                    if self.in_change_sector() {
                        self.crushchange = true;
                    }
                }
                14 => {
                    if self.in_change_sector() {
                        self.nofit = false;
                    }
                }
                _ => {}
            }
        }
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = self.lev.lines[ld];
        let b = self.tmbbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if box_on_line_side(&self.tmbbox, &l) != -1 {
            return true;
        }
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

    fn pit_check_thing(&mut self, thing: usize) -> bool {
        let tm = self.tmthing.unwrap();
        let th = &self.mobjs[thing];
        if th.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = th.radius.wrapping_add(self.mobjs[tm].radius);
        if th.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        // time loop §3.4: walking through each other
        if self.different_player_bodies(tm, thing) {
            return true;
        }
        if self.mobjs[tm].flags & MF_CHARGING != 0 {
            let dmg = ((self.rng.p_random() % 8) + 1) * self.info.mobjinfo[self.mobjs[tm].type_].damage;
            self.damage_mobj(thing, Some(tm), Some(tm), dmg);
            let tm2 = self.tmthing.unwrap();
            let m = &mut self.mobjs[tm2];
            m.flags &= !MF_CHARGING;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let ss = self.info.mobjinfo[m.type_].spawnstate;
            self.set_mobj_state(tm2, ss);
            return false;
        }
        if self.mobjs[tm].flags & MF_MISSILE != 0 {
            // time loop §3.4: a missile of one player ignores another player's body
            if let Some(src) = self.mobjs[tm].target {
                if self.different_player_bodies(src, thing) {
                    return true;
                }
            }
            let (tz, th_) = (self.mobjs[tm].z, self.mobjs[tm].height);
            let o = &self.mobjs[thing];
            if tz > o.z.wrapping_add(o.height) {
                return true;
            }
            if tz.wrapping_add(th_) < o.z {
                return true;
            }
            if let Some(src) = self.mobjs[tm].target {
                let st = self.mobjs[src].type_;
                let ot = self.mobjs[thing].type_;
                if st == ot || (st == MT_HELLKNIGHT && ot == MT_BARON) || (st == MT_BARON && ot == MT_HELLKNIGHT) {
                    if thing == src {
                        return true;
                    }
                    if ot != MT_PLAYER {
                        return false;
                    }
                }
            }
            if self.mobjs[thing].flags & MF_SHOOTABLE == 0 {
                return self.mobjs[thing].flags & MF_SOLID == 0;
            }
            let dmg = ((self.rng.p_random() % 8) + 1) * self.info.mobjinfo[self.mobjs[tm].type_].damage;
            let src = self.mobjs[tm].target;
            self.damage_mobj(thing, Some(tm), src, dmg);
            return false;
        }
        if self.mobjs[thing].flags & MF_PICKUP != 0 {
            let solid = self.mobjs[thing].flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKSUPITEMS != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        self.mobjs[thing].flags & MF_SOLID == 0
    }

    /// Position check (§3).
    pub fn check_position(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = self.lev.subsectors[ss].sector;
        self.ceilingline = None;
        self.tmfloorz = self.lev.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.lev.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if self.tmflags & MF_NOCLIPPING != 0 {
            return true;
        }
        let (ox, oy) = (self.lev.bmaporgx, self.lev.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_check_thing(t)) {
                    return false;
                }
            }
        }
        let (ox, oy) = (self.lev.bmaporgx, self.lev.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, l| g.pit_check_line(l)) {
                    return false;
                }
            }
        }
        true
    }

    /// Attempt to move (§4).
    pub fn try_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing];
        if m.flags & MF_NOCLIPPING == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < m.height {
                return false;
            }
            self.floatok = true;
            if m.flags & MF_TELEPORTING == 0 && self.tmceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & MF_TELEPORTING == 0 && self.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_CROSSESLEDGES | MF_FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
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
        if self.mobjs[thing].flags & (MF_TELEPORTING | MF_NOCLIPPING) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let idx = self.numspechit as usize;
                let ld = if idx < self.spechit.len() { self.spechit[idx] } else { break };
                let l = self.lev.lines[ld];
                let side = point_on_line_side(self.mobjs[thing].x, self.mobjs[thing].y, &l);
                let oldside = point_on_line_side(oldx, oldy, &l);
                if side != oldside && self.lev.lines[ld].special != 0 {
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

    fn in_change_sector(&self) -> bool {
        self.change_sector_depth > 0
    }

    fn pit_change_sector(&mut self, thing: usize) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        if self.mobjs[thing].health <= 0 {
            self.set_mobj_state(thing, S_CRUSHEDREMAINS);
            let m = &mut self.mobjs[thing];
            if self.version != Version::V12 {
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
        self.nofit = true;
        if self.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, MT_BLOOD);
            let a = self.rng.p_random();
            let b = self.rng.p_random();
            self.mobjs[mo].momx = (a - b) << 12;
            let a = self.rng.p_random();
            let b = self.rng.p_random();
            self.mobjs[mo].momy = (a - b) << 12;
        }
        true
    }

    /// Squeeze check (§12). Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        self.change_sector_depth += 1;
        let bb = self.lev.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_change_sector(t));
            }
        }
        self.change_sector_depth -= 1;
        self.nofit
    }

    // ---- sliding (§6)
    fn ptr_slide_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { crate::fatal("PTR_SlideTraverse: not a line?") };
        let sm = self.slidemo.unwrap();
        let l = self.lev.lines[li];
        let blocking = if l.flags & ML_TWOSIDED == 0 {
            if point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, &l) != 0 {
                return true;
            }
            true
        } else {
            self.line_opening(li);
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

    fn hit_slide_line(&mut self, ld: usize) {
        let l = self.lev.lines[ld];
        if l.slopetype == SlopeType::Horizontal {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == SlopeType::Vertical {
            self.tmxmove = 0;
            return;
        }
        let sm = self.slidemo.unwrap();
        let side = point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, &l);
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
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    pub fn slide_move(&mut self, mo: usize) {
        self.slidemo = Some(mo);
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            let stairstep = |g: &mut Game| {
                let (x, y, mx, my) = (g.mobjs[mo].x, g.mobjs[mo].y, g.mobjs[mo].momx, g.mobjs[mo].momy);
                if !g.try_move(mo, x, y.wrapping_add(my)) {
                    g.try_move(mo, x.wrapping_add(mx), y);
                }
            };
            if hitcount == 3 {
                stairstep(self);
                return;
            }
            let m = &self.mobjs[mo];
            let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
            let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
            let (mx, my) = (m.momx, m.momy);
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES, &mut |g, ic| g.ptr_slide_traverse(ic));
            self.path_traverse(trailx, leady, trailx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES, &mut |g, ic| g.ptr_slide_traverse(ic));
            self.path_traverse(leadx, traily, leadx.wrapping_add(mx), traily.wrapping_add(my), PT_ADDLINES, &mut |g, ic| g.ptr_slide_traverse(ic));
            if self.bestslidefrac == FRACUNIT + 1 {
                stairstep(self);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let newx = fixed_mul(self.mobjs[mo].momx, self.bestslidefrac);
                let newy = fixed_mul(self.mobjs[mo].momy, self.bestslidefrac);
                let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
                    stairstep(self);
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
            self.mobjs[mo].momx = self.tmxmove;
            self.mobjs[mo].momy = self.tmymove;
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            if self.try_move(mo, x.wrapping_add(self.tmxmove), y.wrapping_add(self.tmymove)) {
                return;
            }
        }
    }

    // ---- aiming and shots (§8, §9)
    fn ptr_aim_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                let l = self.lev.lines[li];
                if l.flags & ML_TWOSIDED == 0 {
                    return false;
                }
                self.line_opening(li);
                if self.openbottom >= self.opentop {
                    return false;
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let (fdiff, cdiff) = match l.backsector {
                    Some(b) => {
                        let f = &self.lev.sectors[l.frontsector];
                        let bk = &self.lev.sectors[b];
                        (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                    }
                    None => (true, true),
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
            InterceptKind::Thing(th) => {
                if Some(th) == self.shootthing {
                    return true;
                }
                if self.mobjs[th].flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                if let Some(s) = self.shootthing {
                    if self.different_player_bodies(s, th) {
                        return true;
                    }
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let t = &self.mobjs[th];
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

    fn shooter_pos(&self, t1: MRef) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => {
                let m = &self.mobjs[t];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        }
    }

    pub fn aim_line_attack(&mut self, t1: MRef, angle: Angle, distance: Fixed) -> Fixed {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.ptr_aim_traverse(ic));
        if self.linetarget.is_some() {
            self.aimslope
        } else {
            0
        }
    }

    fn ptr_shoot_traverse(&mut self, ic: Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                let l = self.lev.lines[li];
                if l.special != 0 {
                    self.shoot_special_line(self.shootthing, li);
                }
                let mut hit = l.flags & ML_TWOSIDED == 0;
                if !hit {
                    self.line_opening(li);
                    let dist = fixed_mul(self.attackrange, ic.frac);
                    let (fdiff, cdiff) = match l.backsector {
                        Some(b) => {
                            let f = &self.lev.sectors[l.frontsector];
                            let bk = &self.lev.sectors[b];
                            (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                        }
                        None => (true, true),
                    };
                    if fdiff {
                        let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                        if slope > self.aimslope {
                            hit = true;
                        }
                    }
                    if !hit && cdiff {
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
                let fs = &self.lev.sectors[l.frontsector];
                if fs.ceilingpic as i32 == self.skyflatnum {
                    if z > fs.ceilingheight {
                        return false;
                    }
                    if let Some(b) = l.backsector {
                        if self.lev.sectors[b].ceilingpic as i32 == self.skyflatnum {
                            return false;
                        }
                    }
                }
                self.spawn_puff(x, y, z);
                false
            }
            InterceptKind::Thing(th) => {
                if Some(th) == self.shootthing {
                    return true;
                }
                if self.mobjs[th].flags & MF_SHOOTABLE == 0 {
                    return true;
                }
                if let Some(s) = self.shootthing {
                    if self.different_player_bodies(s, th) {
                        return true;
                    }
                }
                let dist = fixed_mul(self.attackrange, ic.frac);
                let t = &self.mobjs[th];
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
                if self.mobjs[th].flags & MF_NOBLOOD != 0 {
                    self.spawn_puff(x, y, z);
                } else {
                    self.spawn_blood(x, y, z, self.la_damage);
                }
                if self.la_damage != 0 {
                    let s = self.shootthing;
                    self.damage_mobj(th, s, s, self.la_damage);
                }
                false
            }
        }
    }

    pub fn line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = Some(t1);
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(Some(t1));
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.ptr_shoot_traverse(ic));
    }

    // ---- using (§10)
    fn ptr_use_traverse(&mut self, ic: Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        let ut = self.usething.unwrap();
        if self.lev.lines[li].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                self.start_sound(sound::Origin::Mobj(ut), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let l = self.lev.lines[li];
        let side = if point_on_line_side(self.mobjs[ut].x, self.mobjs[ut].y, &l) == 1 { 1 } else { 0 };
        self.use_special_line(ut, li, side);
        false
    }

    pub fn use_lines(&mut self, player: usize) {
        let mo = self.players[player].mo.unwrap();
        self.usething = Some(mo);
        let a = (self.mobjs[mo].angle >> ANGLETOFINESHIFT) as usize;
        let x1 = self.mobjs[mo].x;
        let y1 = self.mobjs[mo].y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut |g, ic| g.ptr_use_traverse(ic));
    }

    // ---- blasts (§11)
    fn pit_radius_attack(&mut self, thing: usize) -> bool {
        let t = &self.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if t.type_ == MT_CYBERDEMON || t.type_ == MT_SPIDERMASTERMIND {
            return true;
        }
        let spot = self.bombspot.unwrap();
        let dx = t.x.wrapping_sub(self.mobjs[spot].x).wrapping_abs();
        let dy = t.y.wrapping_sub(self.mobjs[spot].y).wrapping_abs();
        let dist = if dx > dy { dx } else { dy };
        let mut dist = dist.wrapping_sub(t.radius) >> FRACBITS;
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

    pub fn radius_attack(&mut self, spot: usize, source: MRef, damage: i32) {
        let dist = damage.wrapping_shl(FRACBITS as u32);
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let yh = sy.wrapping_add(dist).wrapping_sub(self.lev.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(self.lev.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(self.lev.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(self.lev.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = Some(spot);
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_radius_attack(t));
            }
        }
    }

    // ---- teleport placement (§5)
    fn pit_stomp_thing(&mut self, thing: usize) -> bool {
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
        if self.different_player_bodies(tm, thing) {
            return true;
        }
        if self.mobjs[tm].player.is_none() && self.gamemap != 30 {
            return false;
        }
        self.damage_mobj(thing, Some(tm), Some(tm), 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = self.lev.subsectors[ss].sector;
        self.ceilingline = None;
        self.tmfloorz = self.lev.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.lev.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let (ox, oy) = (self.lev.bmaporgx, self.lev.bmaporgy);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_stomp_thing(t)) {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }
}
