//! Movement, collision, hitscan, use and radius attacks (p_map.c).
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::p_maputl::*;
use crate::tables::*;

const MAXRADIUS: i32 = 32 * FU;
const USERANGE: i32 = 64 * FU;
const DEFAULT_SPECHIT_MAGIC: u32 = 0x01C0_9C98;

#[inline]
fn block(v: i32, org: i32, r: i32) -> i32 {
    v.wrapping_sub(org).wrapping_add(r) >> 23
}

impl Game {
    fn stomp_thing(&mut self, t: usize) -> bool {
        let tm = self.tmthing;
        if self.m[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let bd = self.m[t].radius + self.m[tm].radius;
        if (self.m[t].x - self.tmx).abs() >= bd || (self.m[t].y - self.tmy).abs() >= bd || t == tm {
            return true;
        }
        // monsters don't stomp things except on boss level
        if self.m[tm].player < 0 && self.gamemap != 30 {
            return false;
        }
        self.damage_mobj(t, tm, tm, 10000);
        true
    }

    fn set_tm(&mut self, t: usize, x: i32, y: i32) {
        self.tmthing = t;
        self.tmflags = self.m[t].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.m[t].radius;
        self.tmbbox = [y + r, y - r, x - r, x + r];
        let ss = self.point_in_subsector(x, y);
        let s = &self.sectors[self.subsectors[ss].sector];
        self.ceilingline = NIL;
        // the base floor / ceiling is from the subsector that contains the point
        self.tmfloorz = s.floorheight;
        self.tmdropoffz = s.floorheight;
        self.tmceilingz = s.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }

    fn tm_things(&mut self, f: fn(&mut Game, usize) -> bool) -> bool {
        let b = self.tmbbox;
        let (xl, xh) = (block(b[BOXLEFT], self.bmaporgx, -MAXRADIUS), block(b[BOXRIGHT], self.bmaporgx, MAXRADIUS));
        let (yl, yh) = (block(b[BOXBOTTOM], self.bmaporgy, -MAXRADIUS), block(b[BOXTOP], self.bmaporgy, MAXRADIUS));
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, f) {
                    return false;
                }
            }
        }
        true
    }

    pub fn teleport_move(&mut self, t: usize, x: i32, y: i32) -> bool {
        // kill anything occupying the position
        self.set_tm(t, x, y);
        if !self.tm_things(Game::stomp_thing) {
            return false;
        }
        self.unset_thing_position(t);
        let m = &mut self.m[t];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        m.x = x;
        m.y = y;
        self.set_thing_position(t);
        true
    }

    fn check_line(&mut self, l: usize) -> bool {
        let ld = &self.lines[l];
        let b = &self.tmbbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || b[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || b[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || b[BOXBOTTOM] >= ld.bbox[BOXTOP]
            || box_on_line_side(b, ld) != -1
        {
            return true;
        }
        // A line has been hit
        if ld.back == NIL {
            return false; // one sided line
        }
        let tm = &self.m[self.tmthing];
        if tm.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false; // explicitly blocking everything
            }
            if tm.player < 0 && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = ld.special;
        self.line_opening(l);
        // adjust floor / ceiling heights
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = l;
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoffz {
            self.tmdropoffz = self.lowfloor;
        }
        // if contacted a special line, add it to the list
        if special != 0 {
            self.spechit[self.numspechit as usize] = l;
            self.numspechit += 1;
            if self.numspechit > 8 {
                self.spechit_overrun(l);
            }
        }
        true
    }

    /// The original list has room for 8 lines; more overwrite other variables.
    fn spechit_overrun(&mut self, l: usize) {
        let addr = DEFAULT_SPECHIT_MAGIC.wrapping_add(l as u32 * 0x3E) as i32;
        match self.numspechit {
            n @ 9..=12 => self.tmbbox[n as usize - 9] = addr,
            13 => self.crushchange = addr,
            14 => self.nofit = addr != 0,
            n => eprintln!("SpechitOverrun: unable to emulate an overrun where numspechit={n}"),
        }
    }

    fn check_thing(&mut self, t: usize) -> bool {
        let tm = self.tmthing;
        if self.m[t].flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let bd = self.m[t].radius + self.m[tm].radius;
        if (self.m[t].x - self.tmx).abs() >= bd || (self.m[t].y - self.tmy).abs() >= bd {
            return true; // didn't hit it
        }
        if t == tm {
            return true;
        }
        let tinfo = self.res.mobjinfo[self.m[tm].typ as usize];
        // check for skulls slamming into things
        if self.m[tm].flags & MF_SKULLFLY != 0 {
            let damage = (self.random() % 8 + 1) * tinfo.damage;
            self.damage_mobj(t, tm, tm, damage);
            let m = &mut self.m[tm];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            self.set_mobj_state(tm, tinfo.spawnstate);
            return false; // stop moving
        }
        // missiles can hit other things
        if self.m[tm].flags & MF_MISSILE != 0 {
            let (a, b) = (&self.m[tm], &self.m[t]);
            if a.z > b.z.wrapping_add(b.height) || a.z.wrapping_add(a.height) < b.z {
                return true; // over / underneath
            }
            let tg = a.target;
            if tg != NIL {
                let (tt, ot) = (self.m[tg].typ, b.typ);
                if tt == ot || (tt == MT_KNIGHT && ot == MT_BRUISER) || (tt == MT_BRUISER && ot == MT_KNIGHT) {
                    // don't hit same species as originator
                    if t == tg {
                        return true;
                    }
                    if ot != MT_PLAYER {
                        return false; // explode, but do no damage
                    }
                }
            }
            if self.m[t].flags & MF_SHOOTABLE == 0 {
                return self.m[t].flags & MF_SOLID == 0; // didn't do any damage
            }
            let damage = (self.random() % 8 + 1) * tinfo.damage;
            self.damage_mobj(t, tm, tg, damage);
            return false;
        }
        // check for special pickup
        if self.m[t].flags & MF_SPECIAL != 0 {
            let solid = self.m[t].flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.touch_special_thing(t, tm); // can remove thing
            }
            return !solid;
        }
        self.m[t].flags & MF_SOLID == 0
    }

    pub fn check_position(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.set_tm(t, x, y);
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        if !self.tm_things(Game::check_thing) {
            return false;
        }
        // check lines
        let b = self.tmbbox;
        let (xl, xh) = (block(b[BOXLEFT], self.bmaporgx, 0), block(b[BOXRIGHT], self.bmaporgx, 0));
        let (yl, yh) = (block(b[BOXBOTTOM], self.bmaporgy, 0), block(b[BOXTOP], self.bmaporgy, 0));
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines(bx, by, Game::check_line) {
                    return false;
                }
            }
        }
        true
    }

    pub fn try_move(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.check_position(t, x, y) {
            return false; // solid wall or thing
        }
        let m = &self.m[t];
        if m.flags & MF_NOCLIP == 0 {
            if self.tmceilingz - self.tmfloorz < m.height {
                return false; // doesn't fit
            }
            self.floatok = true;
            if m.flags & MF_TELEPORT == 0 {
                if self.tmceilingz - m.z < m.height {
                    return false; // mobj must lower itself to fit
                }
                if self.tmfloorz - m.z > 24 * FU {
                    return false; // too big a step up
                }
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz - self.tmdropoffz > 24 * FU {
                return false; // don't stand over a dropoff
            }
        }
        // the move is ok, so link the thing into its new position
        self.unset_thing_position(t);
        let m = &mut self.m[t];
        let (oldx, oldy) = (m.x, m.y);
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        m.x = x;
        m.y = y;
        self.set_thing_position(t);
        // if any special lines were hit, do the effect
        if self.m[t].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            while self.next_spechit() {
                let l = self.spechit[self.numspechit as usize];
                let side = point_on_line_side(self.m[t].x, self.m[t].y, &self.lines[l]);
                let oldside = point_on_line_side(oldx, oldy, &self.lines[l]);
                if side != oldside && self.lines[l].special != 0 {
                    self.cross_special_line(l, oldside, t);
                }
            }
        }
        true
    }

    /// `while (numspechit--)`: leaves the counter at -1 when exhausted.
    pub fn next_spechit(&mut self) -> bool {
        self.numspechit -= 1;
        self.numspechit != -1
    }

    fn thing_height_clip(&mut self, t: usize) -> bool {
        let onfloor = self.m[t].z == self.m[t].floorz;
        let (x, y) = (self.m[t].x, self.m[t].y);
        self.check_position(t, x, y);
        let m = &mut self.m[t];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        if onfloor {
            m.z = m.floorz; // walking monsters rise and fall with the floor
        } else if m.z + m.height > m.ceilingz {
            m.z = m.ceilingz - m.height; // don't adjust a floating monster unless forced to
        }
        m.ceilingz - m.floorz >= m.height
    }

    // ---- sliding along walls ----

    fn hit_slide_line(&mut self, l: usize) {
        let ld = &self.lines[l];
        match ld.slopetype {
            Slope::Horizontal => {
                self.tmymove = 0;
                return;
            }
            Slope::Vertical => {
                self.tmxmove = 0;
                return;
            }
            _ => {}
        }
        let side = point_on_line_side(self.m[self.slidemo].x, self.m[self.slidemo].y, ld);
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut delta = moveangle.wrapping_sub(lineangle);
        if delta > ANG180 {
            delta = delta.wrapping_add(ANG180);
        }
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fmul(movelen, fcos(fa(delta)));
        self.tmxmove = fmul(newlen, fcos(fa(lineangle)));
        self.tmymove = fmul(newlen, fsin(fa(lineangle)));
    }

    fn ptr_slide(&mut self, i: Intercept) -> bool {
        let l = i.d;
        let z = self.m[self.slidemo].z;
        let h = self.m[self.slidemo].height;
        if self.lines[l].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(self.m[self.slidemo].x, self.m[self.slidemo].y, &self.lines[l]) != 0 {
                return true; // don't hit the back side
            }
        } else {
            self.line_opening(l);
            if self.openrange >= h && self.opentop - z >= h && self.openbottom - z <= 24 * FU {
                return true; // this line doesn't block movement
            }
        }
        // the line does block movement, see if it is closer than best so far
        if i.frac < self.bestslidefrac {
            self.bestslidefrac = i.frac;
            self.bestslideline = l;
        }
        false // stop
    }

    pub fn slide_move(&mut self, mo: usize) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                break; // don't loop forever
            }
            // trace along the three leading corners
            let m = &self.m[mo];
            let (momx, momy, r) = (m.momx, m.momy, m.radius);
            let (leadx, trailx) = if momx > 0 { (m.x + r, m.x - r) } else { (m.x - r, m.x + r) };
            let (leady, traily) = if momy > 0 { (m.y + r, m.y - r) } else { (m.y - r, m.y + r) };
            self.bestslidefrac = FU + 1;
            for (x, y) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                self.path_traverse(x, y, x.wrapping_add(momx), y.wrapping_add(momy), PT_ADDLINES, Game::ptr_slide);
            }
            // move up to the wall
            if self.bestslidefrac == FU + 1 {
                break; // the move must have hit the middle, so stairstep
            }
            // fudge a bit to make sure it doesn't hit
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let nx = fmul(momx, self.bestslidefrac);
                let ny = fmul(momy, self.bestslidefrac);
                let (x, y) = (self.m[mo].x, self.m[mo].y);
                if !self.try_move(mo, x.wrapping_add(nx), y.wrapping_add(ny)) {
                    break;
                }
            }
            // now continue along the wall: first calculate the remainder
            self.bestslidefrac = (FU - (self.bestslidefrac + 0x800)).min(FU);
            if self.bestslidefrac <= 0 {
                return;
            }
            let m = &self.m[mo];
            self.tmxmove = fmul(m.momx, self.bestslidefrac);
            self.tmymove = fmul(m.momy, self.bestslidefrac);
            self.hit_slide_line(self.bestslideline); // clip the moves
            let m = &mut self.m[mo];
            m.momx = self.tmxmove;
            m.momy = self.tmymove;
            let (x, y) = (m.x.wrapping_add(self.tmxmove), m.y.wrapping_add(self.tmymove));
            if self.try_move(mo, x, y) {
                return;
            }
        }
        // stairstep
        let m = &self.m[mo];
        let (x, y, momx, momy) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = (self.m[mo].x, self.m[mo].y);
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    // ---- hitscan ----

    fn ptr_aim(&mut self, i: Intercept) -> bool {
        if i.isaline {
            let l = i.d;
            if self.lines[l].flags & ML_TWOSIDED == 0 {
                return false; // stop
            }
            // a two sided line will restrict the possible target ranges
            self.line_opening(l);
            if self.openbottom >= self.opentop {
                return false;
            }
            let dist = fmul(self.attackrange, i.frac);
            let (f, b) = (self.lines[l].front, self.lines[l].back);
            let (ff, fc) = (self.sectors[f].floorheight, self.sectors[f].ceilingheight);
            let back = (b != NIL).then(|| (self.sectors[b].floorheight, self.sectors[b].ceilingheight));
            if back.map_or(true, |b| b.0 != ff) {
                let slope = fdiv(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if back.map_or(true, |b| b.1 != fc) {
                let slope = fdiv(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            return self.topslope > self.bottomslope;
        }
        // shoot a thing
        let t = i.d;
        if t == self.shootthing || self.m[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        // check angles to see if the thing can be aimed at
        let dist = fmul(self.attackrange, i.frac);
        let m = &self.m[t];
        let top = fdiv(m.z.wrapping_add(m.height).wrapping_sub(self.shootz), dist);
        if top < self.bottomslope {
            return true; // shot over the thing
        }
        let bottom = fdiv(m.z.wrapping_sub(self.shootz), dist);
        if bottom > self.topslope {
            return true; // shot under the thing
        }
        // this thing can be hit!
        self.aimslope = (top.min(self.topslope) + bottom.max(self.bottomslope)) / 2;
        self.linetarget = t;
        false
    }

    fn shot_hits_line(&mut self, i: Intercept) -> bool {
        let l = i.d;
        self.line_opening(l);
        let dist = fmul(self.attackrange, i.frac);
        let (f, b) = (self.lines[l].front, self.lines[l].back);
        let (ff, fc) = (self.sectors[f].floorheight, self.sectors[f].ceilingheight);
        let back = (b != NIL).then(|| (self.sectors[b].floorheight, self.sectors[b].ceilingheight));
        (back.map_or(true, |b| b.0 != ff) && fdiv(self.openbottom.wrapping_sub(self.shootz), dist) > self.aimslope)
            || (back.map_or(true, |b| b.1 != fc) && fdiv(self.opentop.wrapping_sub(self.shootz), dist) < self.aimslope)
    }

    fn ptr_shoot(&mut self, i: Intercept) -> bool {
        if i.isaline {
            let l = i.d;
            if self.lines[l].special != 0 {
                self.shoot_special_line(self.shootthing, l);
            }
            if self.lines[l].flags & ML_TWOSIDED != 0 && !self.shot_hits_line(i) {
                return true; // shot continues
            }
            // hit line: position a bit closer
            let frac = i.frac - fdiv(4 * FU, self.attackrange);
            let x = self.trace.x.wrapping_add(fmul(self.trace.dx, frac));
            let y = self.trace.y.wrapping_add(fmul(self.trace.dy, frac));
            let z = self.shootz.wrapping_add(fmul(self.aimslope, fmul(frac, self.attackrange)));
            let (f, b) = (&self.sectors[self.lines[l].front], self.lines[l].back);
            if f.ceilingpic == self.res.skyflat {
                if z > f.ceilingheight {
                    return false; // don't shoot the sky!
                }
                if b != NIL && self.sectors[b].ceilingpic == self.res.skyflat {
                    return false; // it's a sky hack wall
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let t = i.d;
        if t == self.shootthing || self.m[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fmul(self.attackrange, i.frac);
        let m = &self.m[t];
        if fdiv(m.z.wrapping_add(m.height).wrapping_sub(self.shootz), dist) < self.aimslope {
            return true; // shot over the thing
        }
        if fdiv(m.z.wrapping_sub(self.shootz), dist) > self.aimslope {
            return true; // shot under the thing
        }
        // hit thing: position a bit closer
        let noblood = m.flags & MF_NOBLOOD != 0;
        let frac = i.frac - fdiv(10 * FU, self.attackrange);
        let x = self.trace.x.wrapping_add(fmul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fmul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fmul(self.aimslope, fmul(frac, self.attackrange)));
        if noblood {
            self.spawn_puff(x, y, z);
        } else {
            self.spawn_blood(x, y, z, self.la_damage);
        }
        if self.la_damage != 0 {
            self.damage_mobj(t, self.shootthing, self.shootthing, self.la_damage);
        }
        false
    }

    fn line_attack_setup(&mut self, t1: usize, angle: u32, distance: i32) -> (i32, i32, i32, i32) {
        let a = fa(angle);
        self.shootthing = t1;
        let m = &self.m[t1];
        self.shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FU);
        self.attackrange = distance;
        let d = distance >> 16;
        (m.x, m.y, m.x.wrapping_add(d.wrapping_mul(fcos(a))), m.y.wrapping_add(d.wrapping_mul(fsin(a))))
    }

    pub fn aim_line_attack(&mut self, t1: usize, angle: u32, distance: i32) -> i32 {
        // a null shooter behaves like a zeroed mobj
        let t1 = if t1 == NIL { 0 } else { t1 };
        let (x, y, x2, y2) = self.line_attack_setup(t1, angle, distance);
        // can't shoot outside view angles
        self.topslope = 100 * FU / 160;
        self.bottomslope = -100 * FU / 160;
        self.linetarget = NIL;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim);
        if self.linetarget != NIL { self.aimslope } else { 0 }
    }

    pub fn line_attack(&mut self, t1: usize, angle: u32, distance: i32, slope: i32, damage: i32) {
        self.la_damage = damage;
        let (x, y, x2, y2) = self.line_attack_setup(t1, angle, distance);
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot);
    }

    // ---- use lines ----

    fn ptr_use(&mut self, i: Intercept) -> bool {
        let l = i.d;
        let u = self.usething;
        if self.lines[l].special == 0 {
            self.line_opening(l);
            if self.openrange <= 0 {
                self.sound_mo(u, sfx_noway);
                return false; // can't use through a wall
            }
            return true; // not a special line, but keep checking
        }
        let side = point_on_line_side(self.m[u].x, self.m[u].y, &self.lines[l]);
        self.use_special_line(u, l, side);
        false // can't use more than one special line in a row
    }

    pub fn use_lines(&mut self, n: usize) {
        let mo = self.players[n].mo;
        self.usething = mo;
        let m = &self.m[mo];
        let a = fa(m.angle);
        let (x, y) = (m.x, m.y);
        let d = USERANGE >> 16;
        self.path_traverse(
            x, y, x.wrapping_add(d * fcos(a)), y.wrapping_add(d * fsin(a)), PT_ADDLINES, Game::ptr_use,
        );
    }

    // ---- radius attack ----

    fn radius_thing(&mut self, t: usize) -> bool {
        let m = &self.m[t];
        // boss spider and cyborg take no damage from concussion
        if m.flags & MF_SHOOTABLE == 0 || m.typ == MT_CYBORG || m.typ == MT_SPIDER {
            return true;
        }
        let s = &self.m[self.bombspot];
        let dx = m.x.wrapping_sub(s.x).wrapping_abs();
        let dy = m.y.wrapping_sub(s.y).wrapping_abs();
        let dist = (dx.max(dy).wrapping_sub(m.radius) >> 16).max(0);
        if dist >= self.bombdamage {
            return true; // out of range
        }
        if self.check_sight(t, self.bombspot) {
            // must be in direct path
            self.damage_mobj(t, self.bombspot, self.bombsource, self.bombdamage - dist);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: usize, source: usize, damage: i32) {
        let dist = damage.wrapping_add(MAXRADIUS).wrapping_shl(16);
        let (x, y) = (self.m[spot].x, self.m[spot].y);
        let (yh, yl) = (block(y, self.bmaporgy, dist), block(y, self.bmaporgy, dist.wrapping_neg()));
        let (xh, xl) = (block(x, self.bmaporgx, dist), block(x, self.bmaporgx, dist.wrapping_neg()));
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for by in yl..=yh {
            for bx in xl..=xh {
                self.block_things(bx, by, Game::radius_thing);
            }
        }
    }

    // ---- sector height changing ----

    fn change_sector_thing(&mut self, t: usize) -> bool {
        if self.thing_height_clip(t) {
            return true;
        }
        // crunch bodies to giblets
        if self.m[t].health <= 0 {
            self.set_mobj_state(t, S_GIBS);
            let m = &mut self.m[t];
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        // crunch dropped items
        if self.m[t].flags & MF_DROPPED != 0 {
            self.remove_mobj(t);
            return true;
        }
        if self.m[t].flags & MF_SHOOTABLE == 0 {
            return true; // assume it is bloody gibs or something
        }
        self.nofit = true;
        if self.crushchange != 0 && self.leveltime & 3 == 0 {
            self.damage_mobj(t, NIL, NIL, 10);
            // spray blood in a random direction
            let m = &self.m[t];
            let (x, y, z) = (m.x, m.y, m.z + m.height / 2);
            let b = self.spawn_mobj(x, y, z, MT_BLOOD);
            self.m[b].momx = self.subrandom() << 12;
            self.m[b].momy = self.subrandom() << 12;
        }
        true
    }

    pub fn change_sector(&mut self, sec: usize, crunch: i32) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        // re-check heights for all things near the moving sector
        let b = self.sectors[sec].blockbox;
        for x in b[BOXLEFT]..=b[BOXRIGHT] {
            for y in b[BOXBOTTOM]..=b[BOXTOP] {
                self.block_things(x, y, Game::change_sector_thing);
            }
        }
        self.nofit
    }
}
