//! Position checks, moves, sliding, aiming, shots, use, blasts, crushing, teleport placement (chapter 05).
use super::fixed::*;
use super::info::{mf, mt};
use super::level::*;
use super::maputl::*;
use super::*;

pub const S_GIBS: i32 = 895;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;

#[derive(Default, Clone)]
pub struct SlideState {
    pub mo: usize,
    pub bestslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub xmove: Fixed,
    pub ymove: Fixed,
}

impl Game {
    fn add_spechit(&mut self, ld: usize) {
        let idx = self.tm.numspechit;
        if idx >= 0 && (idx as usize) < self.tm.spechit.len() {
            self.tm.spechit[idx as usize] = ld;
        } else {
            self.tm.spechit.push(ld);
        }
        self.tm.numspechit += 1;
        let n = self.tm.numspechit;
        if n > 8 {
            let v = 0x01C0_9C98i32.wrapping_add(62i32.wrapping_mul(ld as i32));
            match n {
                9 => self.tm.bbox[BOXTOP] = v,
                10 => self.tm.bbox[BOXBOTTOM] = v,
                11 => self.tm.bbox[BOXLEFT] = v,
                12 => self.tm.bbox[BOXRIGHT] = v,
                13 => {
                    if self.tm.in_sector_change {
                        self.tm.crushchange = true;
                    }
                }
                14 => {
                    if self.tm.in_sector_change {
                        self.tm.nofit = false;
                    }
                }
                _ => {}
            }
        }
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let l = &self.lvl.lines[ld];
        let b = self.tm.bbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if box_on_line_side(&b, l, &self.lvl.vertexes) != -1 {
            return true;
        }
        if l.backsector.is_none() {
            return false;
        }
        let Some(tt) = self.tm.thing else { return true };
        let thing = &self.lvl.mobjs[tt];
        if thing.flags & mf::MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if thing.player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = l.special;
        self.line_opening(ld);
        if self.tm.opentop < self.tm.ceilingz {
            self.tm.ceilingz = self.tm.opentop;
            self.tm.ceilingline = Some(ld);
        }
        if self.tm.openbottom > self.tm.floorz {
            self.tm.floorz = self.tm.openbottom;
        }
        if self.tm.lowfloor < self.tm.dropoff {
            self.tm.dropoff = self.tm.lowfloor;
        }
        if special != 0 {
            self.add_spechit(ld);
        }
        true
    }

    fn pit_check_thing(&mut self, thing: usize) -> bool {
        let Some(tt) = self.tm.thing else { return true };
        let (tflags, tx, ty, tr) = {
            let t = &self.lvl.mobjs[thing];
            (t.flags, t.x, t.y, t.radius)
        };
        if tflags & (mf::SOLID | mf::SPECIAL | mf::SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = tr.wrapping_add(self.lvl.mobjs[tt].radius);
        if tx.wrapping_sub(self.tm.x).wrapping_abs() >= blockdist || ty.wrapping_sub(self.tm.y).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tt {
            return true;
        }
        let me = self.lvl.mobjs[tt].clone();
        if me.flags & mf::SKULLFLY != 0 {
            let damage = ((self.p_random() % 8) + 1) * self.info.mobjinfo[me.type_].damage;
            self.damage_mobj(thing, Some(tt), Some(tt), damage);
            if let Some(cur) = self.tm.thing {
                let st = self.info.mobjinfo[self.lvl.mobjs[cur].type_].spawnstate;
                let m = &mut self.lvl.mobjs[cur];
                m.flags &= !mf::SKULLFLY;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                self.set_mobj_state(cur, st);
            }
            return false;
        }
        if me.flags & mf::MISSILE != 0 {
            let t = &self.lvl.mobjs[thing];
            if me.z > t.z.wrapping_add(t.height) {
                return true;
            }
            if me.z.wrapping_add(me.height) < t.z {
                return true;
            }
            if let Some(src) = me.target {
                let st = self.lvl.mobjs[src].type_;
                let ty = t.type_;
                if st == ty || (st == mt::KNIGHT && ty == mt::BRUISER) || (st == mt::BRUISER && ty == mt::KNIGHT) {
                    if thing == src {
                        return true;
                    }
                    if ty != mt::PLAYER {
                        return false;
                    }
                }
            }
            if tflags & mf::SHOOTABLE == 0 {
                return tflags & mf::SOLID == 0;
            }
            let damage = ((self.p_random() % 8) + 1) * self.info.mobjinfo[me.type_].damage;
            self.damage_mobj(thing, Some(tt), me.target, damage);
            return false;
        }
        if tflags & mf::SPECIAL != 0 {
            let solid = tflags & mf::SOLID != 0;
            if self.tm.flags & mf::PICKUP != 0 {
                self.touch_special_thing(thing, tt);
            }
            return !solid;
        }
        tflags & mf::SOLID == 0
    }

    /// §3
    pub fn check_position(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tm.thing = Some(thing);
        self.tm.flags = self.lvl.mobjs[thing].flags;
        self.tm.x = x;
        self.tm.y = y;
        let r = self.lvl.mobjs[thing].radius;
        self.tm.bbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let sec = self.lvl.sector_at(x, y);
        self.tm.ceilingline = None;
        self.tm.floorz = self.lvl.sectors[sec].floorheight;
        self.tm.dropoff = self.tm.floorz;
        self.tm.ceilingz = self.lvl.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.tm.numspechit = 0;
        self.tm.spechit.clear();
        if self.tm.flags & mf::NOCLIP != 0 {
            return true;
        }
        let (ox, oy) = (self.lvl.bmaporgx, self.lvl.bmaporgy);
        let b = self.tm.bbox;
        let xl = b[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_check_thing(t)) {
                    return false;
                }
            }
        }
        let xl = b[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, l| g.pit_check_line(l)) {
                    return false;
                }
            }
        }
        true
    }

    /// §4
    pub fn try_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tm.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.lvl.mobjs[thing];
        if m.flags & mf::NOCLIP == 0 {
            if self.tm.ceilingz.wrapping_sub(self.tm.floorz) < m.height {
                return false;
            }
            self.tm.floatok = true;
            if m.flags & mf::TELEPORT == 0 && self.tm.ceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & mf::TELEPORT == 0 && self.tm.floorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (mf::DROPOFF | mf::FLOAT) == 0 && self.tm.floorz.wrapping_sub(self.tm.dropoff) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.lvl.mobjs[thing].x, self.lvl.mobjs[thing].y);
        {
            let m = &mut self.lvl.mobjs[thing];
            m.floorz = self.tm.floorz;
            m.ceilingz = self.tm.ceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.lvl.mobjs[thing].flags & (mf::TELEPORT | mf::NOCLIP) == 0 {
            loop {
                let n = self.tm.numspechit;
                self.tm.numspechit -= 1;
                if n <= 0 {
                    break;
                }
                let idx = (n - 1) as usize;
                let Some(&ld) = self.tm.spechit.get(idx) else { continue };
                let (tx, ty) = (self.lvl.mobjs[thing].x, self.lvl.mobjs[thing].y);
                let side = point_on_line_side(tx, ty, &self.lvl.lines[ld], &self.lvl.vertexes);
                let oldside = point_on_line_side(oldx, oldy, &self.lvl.lines[ld], &self.lvl.vertexes);
                if side != oldside && self.lvl.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    /// §12 one object
    fn thing_height_clip(&mut self, thing: usize) -> bool {
        let onfloor = self.lvl.mobjs[thing].z == self.lvl.mobjs[thing].floorz;
        let (x, y) = (self.lvl.mobjs[thing].x, self.lvl.mobjs[thing].y);
        self.check_position(thing, x, y);
        let m = &mut self.lvl.mobjs[thing];
        m.floorz = self.tm.floorz;
        m.ceilingz = self.tm.ceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    fn pit_change_sector(&mut self, thing: usize) -> bool {
        if self.thing_height_clip(thing) {
            return true;
        }
        if self.lvl.mobjs[thing].health <= 0 {
            self.set_mobj_state(thing, S_GIBS);
            let m = &mut self.lvl.mobjs[thing];
            if self.version != Version::V12 {
                m.flags &= !mf::SOLID;
            }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.lvl.mobjs[thing].flags & mf::DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if self.lvl.mobjs[thing].flags & mf::SHOOTABLE == 0 {
            return true;
        }
        self.tm.nofit = true;
        if self.tm.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let (x, y, z, h) = {
                let m = &self.lvl.mobjs[thing];
                (m.x, m.y, m.z, m.height)
            };
            let mo = self.spawn_mobj(x, y, z.wrapping_add(h / 2), mt::BLOOD);
            let a = self.rng.sub() << 12;
            self.lvl.mobjs[mo].momx = a;
            let b = self.rng.sub() << 12;
            self.lvl.mobjs[mo].momy = b;
        }
        true
    }

    /// §12: returns true if something doesn't fit
    pub fn change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        self.tm.nofit = false;
        self.tm.crushchange = crunch;
        let prev = self.tm.in_sector_change;
        self.tm.in_sector_change = true;
        let bb = self.lvl.sectors[sec].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_change_sector(t));
            }
        }
        self.tm.in_sector_change = prev;
        self.tm.nofit
    }

    // ---- sliding (§6)
    fn ptr_slide_traverse(&mut self, ss: &mut SlideState, ic: &Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        let blocking;
        let m = self.lvl.mobjs[ss.mo].clone();
        if self.lvl.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(m.x, m.y, &self.lvl.lines[li], &self.lvl.vertexes) != 0 {
                return true;
            }
            blocking = true;
        } else {
            self.line_opening(li);
            blocking = self.tm.openrange < m.height
                || self.tm.opentop.wrapping_sub(m.z) < m.height
                || self.tm.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
        }
        if !blocking {
            return true;
        }
        if ic.frac < ss.bestslidefrac {
            ss.bestslidefrac = ic.frac;
            ss.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, ss: &mut SlideState, ld: usize) {
        let l = &self.lvl.lines[ld];
        if l.slopetype == Slope::Horizontal {
            ss.ymove = 0;
            return;
        }
        if l.slopetype == Slope::Vertical {
            ss.xmove = 0;
            return;
        }
        let m = &self.lvl.mobjs[ss.mo];
        let side = point_on_line_side(m.x, m.y, l, &self.lvl.vertexes);
        let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, ss.xmove, ss.ymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = fine(lineangle);
        let da = fine(deltaangle);
        let movelen = approx_dist(ss.xmove, ss.ymove);
        let newlen = fmul(movelen, finecosine(da));
        ss.xmove = fmul(newlen, finecosine(la));
        ss.ymove = fmul(newlen, finesine(la));
    }

    pub fn slide_move(&mut self, mo: usize) {
        let mut ss = SlideState { mo, ..Default::default() };
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let m = self.lvl.mobjs[mo].clone();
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
            ss.bestslidefrac = FRACUNIT + 1;
            for (sx, sy) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                self.path_traverse(sx, sy, sx.wrapping_add(m.momx), sy.wrapping_add(m.momy), PT_ADDLINES, &mut |g, ic| g.ptr_slide_traverse(&mut ss, ic));
            }
            if ss.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            ss.bestslidefrac -= 0x800;
            if ss.bestslidefrac > 0 {
                let m = &self.lvl.mobjs[mo];
                let newx = fmul(m.momx, ss.bestslidefrac);
                let newy = fmul(m.momy, ss.bestslidefrac);
                let (x, y) = (m.x, m.y);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
                    self.stairstep(mo);
                    return;
                }
            }
            ss.bestslidefrac = FRACUNIT - (ss.bestslidefrac + 0x800);
            if ss.bestslidefrac > FRACUNIT {
                ss.bestslidefrac = FRACUNIT;
            }
            if ss.bestslidefrac <= 0 {
                return;
            }
            let m = &self.lvl.mobjs[mo];
            ss.xmove = fmul(m.momx, ss.bestslidefrac);
            ss.ymove = fmul(m.momy, ss.bestslidefrac);
            let bl = ss.bestslideline.unwrap();
            self.hit_slide_line(&mut ss, bl);
            let m = &mut self.lvl.mobjs[mo];
            m.momx = ss.xmove;
            m.momy = ss.ymove;
            let (x, y) = (m.x, m.y);
            if self.try_move(mo, x.wrapping_add(ss.xmove), y.wrapping_add(ss.ymove)) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: usize) {
        let m = &self.lvl.mobjs[mo];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let m = &self.lvl.mobjs[mo];
            let (x, y) = (m.x, m.y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    // ---- aiming and shooting (§8, §9)
    fn ptr_aim_traverse(&mut self, ic: &Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                if self.lvl.lines[li].flags & ML_TWOSIDED == 0 {
                    return false;
                }
                self.line_opening(li);
                if self.tm.openbottom >= self.tm.opentop {
                    return false;
                }
                let dist = fmul(self.tm.attackrange, ic.frac);
                let l = &self.lvl.lines[li];
                let (fdiff, cdiff) = match l.backsector {
                    Some(b) => {
                        let f = &self.lvl.sectors[l.frontsector];
                        let bk = &self.lvl.sectors[b];
                        (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                    }
                    None => (true, true),
                };
                if fdiff {
                    let slope = fdiv(self.tm.openbottom.wrapping_sub(self.tm.shootz), dist);
                    if slope > self.tm.bottomslope {
                        self.tm.bottomslope = slope;
                    }
                }
                if cdiff {
                    let slope = fdiv(self.tm.opentop.wrapping_sub(self.tm.shootz), dist);
                    if slope < self.tm.topslope {
                        self.tm.topslope = slope;
                    }
                }
                self.tm.topslope > self.tm.bottomslope
            }
            InterceptKind::Thing(th) => {
                if Some(th) == self.tm.shootthing {
                    return true;
                }
                let t = &self.lvl.mobjs[th];
                if t.flags & mf::SHOOTABLE == 0 {
                    return true;
                }
                let dist = fmul(self.tm.attackrange, ic.frac);
                let mut tts = fdiv(t.z.wrapping_add(t.height).wrapping_sub(self.tm.shootz), dist);
                if tts < self.tm.bottomslope {
                    return true;
                }
                let mut tbs = fdiv(t.z.wrapping_sub(self.tm.shootz), dist);
                if tbs > self.tm.topslope {
                    return true;
                }
                if tts > self.tm.topslope {
                    tts = self.tm.topslope;
                }
                if tbs < self.tm.bottomslope {
                    tbs = self.tm.bottomslope;
                }
                self.tm.aimslope = tts.wrapping_add(tbs) / 2;
                self.tm.linetarget = Some(th);
                false
            }
        }
    }

    fn shooter_pos(&self, t1: Option<usize>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => {
                let m = &self.lvl.mobjs[t];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        }
    }

    pub fn aim_line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed) -> Fixed {
        self.aim_line_attack_opt(Some(t1), angle, distance)
    }

    pub fn aim_line_attack_opt(&mut self, t1: Option<usize>, angle: Angle, distance: Fixed) -> Fixed {
        let f = fine(angle);
        self.tm.shootthing = t1;
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(f)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(f)));
        self.tm.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.tm.topslope = 100 * FRACUNIT / 160;
        self.tm.bottomslope = -100 * FRACUNIT / 160;
        self.tm.attackrange = distance;
        self.tm.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.ptr_aim_traverse(ic));
        if self.tm.linetarget.is_some() {
            self.tm.aimslope
        } else {
            0
        }
    }

    fn hit_point(&self, frac: Fixed) -> (Fixed, Fixed, Fixed) {
        let tr = self.tm.trace;
        let x = tr.x.wrapping_add(fmul(tr.dx, frac));
        let y = tr.y.wrapping_add(fmul(tr.dy, frac));
        let z = self.tm.shootz.wrapping_add(fmul(self.tm.aimslope, fmul(frac, self.tm.attackrange)));
        (x, y, z)
    }

    fn ptr_shoot_traverse(&mut self, ic: &Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                if self.lvl.lines[li].special != 0 {
                    if let Some(st) = self.tm.shootthing {
                        self.shoot_special_line(st, li);
                    }
                }
                let mut hit = false;
                if self.lvl.lines[li].flags & ML_TWOSIDED == 0 {
                    hit = true;
                } else {
                    self.line_opening(li);
                    let dist = fmul(self.tm.attackrange, ic.frac);
                    let l = &self.lvl.lines[li];
                    let (fdiff, cdiff) = match l.backsector {
                        Some(b) => {
                            let f = &self.lvl.sectors[l.frontsector];
                            let bk = &self.lvl.sectors[b];
                            (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                        }
                        None => (true, true),
                    };
                    if fdiff {
                        let slope = fdiv(self.tm.openbottom.wrapping_sub(self.tm.shootz), dist);
                        if slope > self.tm.aimslope {
                            hit = true;
                        }
                    }
                    if !hit && cdiff {
                        let slope = fdiv(self.tm.opentop.wrapping_sub(self.tm.shootz), dist);
                        if slope < self.tm.aimslope {
                            hit = true;
                        }
                    }
                }
                if !hit {
                    return true;
                }
                let frac = ic.frac.wrapping_sub(fdiv(4 * FRACUNIT, self.tm.attackrange));
                let (x, y, z) = self.hit_point(frac);
                let l = &self.lvl.lines[li];
                let fs = &self.lvl.sectors[l.frontsector];
                if fs.ceilingpic == self.skyflatnum {
                    if z > fs.ceilingheight {
                        return false;
                    }
                    if let Some(b) = l.backsector {
                        if self.lvl.sectors[b].ceilingpic == self.skyflatnum {
                            return false;
                        }
                    }
                }
                self.spawn_puff(x, y, z);
                false
            }
            InterceptKind::Thing(th) => {
                if Some(th) == self.tm.shootthing {
                    return true;
                }
                let t = &self.lvl.mobjs[th];
                if t.flags & mf::SHOOTABLE == 0 {
                    return true;
                }
                let dist = fmul(self.tm.attackrange, ic.frac);
                let tts = fdiv(t.z.wrapping_add(t.height).wrapping_sub(self.tm.shootz), dist);
                if tts < self.tm.aimslope {
                    return true;
                }
                let tbs = fdiv(t.z.wrapping_sub(self.tm.shootz), dist);
                if tbs > self.tm.aimslope {
                    return true;
                }
                let noblood = t.flags & mf::NOBLOOD != 0;
                let frac = ic.frac.wrapping_sub(fdiv(10 * FRACUNIT, self.tm.attackrange));
                let (x, y, z) = self.hit_point(frac);
                let dmg = self.tm.la_damage;
                if noblood {
                    self.spawn_puff(x, y, z);
                } else {
                    self.spawn_blood(x, y, z, dmg);
                }
                if dmg != 0 {
                    let st = self.tm.shootthing;
                    self.damage_mobj(th, st, st, dmg);
                }
                false
            }
        }
    }

    pub fn line_attack(&mut self, t1: usize, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let f = fine(angle);
        self.tm.shootthing = Some(t1);
        self.tm.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(Some(t1));
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(f)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(f)));
        self.tm.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.tm.attackrange = distance;
        self.tm.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.ptr_shoot_traverse(ic));
    }

    // ---- use (§10)
    fn ptr_use_traverse(&mut self, ic: &Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        let Some(ut) = self.tm.usething else { return false };
        if self.lvl.lines[li].special == 0 {
            self.line_opening(li);
            if self.tm.openrange <= 0 {
                self.s_start_sound(SndOrigin::Mobj(ut), self.info.sfx_num("noway") as i32);
                return false;
            }
            return true;
        }
        let m = &self.lvl.mobjs[ut];
        let side = point_on_line_side(m.x, m.y, &self.lvl.lines[li], &self.lvl.vertexes);
        self.use_special_line(ut, li, side);
        false
    }

    pub fn use_lines(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        self.tm.usething = Some(mo);
        let m = &self.lvl.mobjs[mo];
        let f = fine(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(f)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(f)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut |g, ic| g.ptr_use_traverse(ic));
    }

    // ---- blasts (§11)
    fn pit_radius_attack(&mut self, thing: usize) -> bool {
        let t = &self.lvl.mobjs[thing];
        if t.flags & mf::SHOOTABLE == 0 {
            return true;
        }
        if t.type_ == mt::CYBORG || t.type_ == mt::SPIDER {
            return true;
        }
        let spot = &self.lvl.mobjs[self.tm.bombspot];
        let dx = t.x.wrapping_sub(spot.x).wrapping_abs();
        let dy = t.y.wrapping_sub(spot.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(t.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.tm.bombdamage {
            return true;
        }
        let spot = self.tm.bombspot;
        if self.check_sight(thing, spot) {
            let (src, dmg) = (self.tm.bombsource, self.tm.bombdamage);
            self.damage_mobj(thing, Some(spot), src, dmg - dist);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: usize, source: Option<usize>, damage: i32) {
        let dist = damage << FRACBITS;
        let (sx, sy) = (self.lvl.mobjs[spot].x, self.lvl.mobjs[spot].y);
        let (ox, oy) = (self.lvl.bmaporgx, self.lvl.bmaporgy);
        let yh = sy.wrapping_add(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(ox) >> MAPBLOCKSHIFT;
        self.tm.bombspot = spot;
        self.tm.bombsource = source;
        self.tm.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_radius_attack(t));
            }
        }
    }

    // ---- teleport placement (§5)
    fn pit_stomp_thing(&mut self, thing: usize) -> bool {
        let Some(tt) = self.tm.thing else { return true };
        let t = &self.lvl.mobjs[thing];
        if t.flags & mf::SHOOTABLE == 0 {
            return true;
        }
        let blockdist = t.radius.wrapping_add(self.lvl.mobjs[tt].radius);
        if t.x.wrapping_sub(self.tm.x).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tm.y).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tt {
            return true;
        }
        if self.lvl.mobjs[tt].player.is_none() && self.gamemap != 30 {
            return false;
        }
        self.damage_mobj(thing, Some(tt), Some(tt), 10000);
        true
    }

    pub fn teleport_move(&mut self, thing: usize, x: Fixed, y: Fixed) -> bool {
        self.tm.thing = Some(thing);
        self.tm.flags = self.lvl.mobjs[thing].flags;
        self.tm.x = x;
        self.tm.y = y;
        let r = self.lvl.mobjs[thing].radius;
        self.tm.bbox = [y.wrapping_add(r), y.wrapping_sub(r), x.wrapping_sub(r), x.wrapping_add(r)];
        let sec = self.lvl.sector_at(x, y);
        self.tm.ceilingline = None;
        self.tm.floorz = self.lvl.sectors[sec].floorheight;
        self.tm.dropoff = self.tm.floorz;
        self.tm.ceilingz = self.lvl.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.tm.numspechit = 0;
        self.tm.spechit.clear();
        let (ox, oy) = (self.lvl.bmaporgx, self.lvl.bmaporgy);
        let b = self.tm.bbox;
        let xl = b[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_stomp_thing(t)) {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.lvl.mobjs[thing];
            m.floorz = self.tm.floorz;
            m.ceilingz = self.tm.ceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }
}
