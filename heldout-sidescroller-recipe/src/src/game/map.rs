//! Position checks, moves, sliding, aiming, shots, blasts, sector changes (chapter 05).
#![allow(dead_code)]
use super::*;
use super::maputl::*;

pub const S_GIBS: usize = 895;

impl Game {
    pub fn iter_block_things(&mut self, bx: i32, by: i32, f: &mut dyn FnMut(&mut Game, Mid) -> bool) -> bool {
        let mut cur = self.block_first_thing(bx, by);
        while let Some(t) = cur {
            if !f(self, t) { return false; }
            cur = self.mobjs[t].bnext;
        }
        true
    }

    fn pit_check_thing(&mut self, thing: Mid) -> bool {
        let tm = match self.m.tmthing { Some(t) => t, None => return true };
        let th = &self.mobjs[thing];
        if th.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 { return true; }
        let blockdist = th.radius.wrapping_add(self.mobjs[tm].radius);
        if th.x.wrapping_sub(self.m.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(self.m.tmy).wrapping_abs() >= blockdist { return true; }
        if thing == tm { return true; }
        if self.m.ignore_players && th.player.is_some() { return true; }
        let tmflags_now = self.mobjs[tm].flags;
        if tmflags_now & MF_SKULLFLY != 0 {
            let damage = ((self.rng.p() % 8) + 1) * self.info(tm).damage;
            self.damage_mobj(thing, Some(tm), Some(tm), damage);
            // the checked object may have changed (chapter 05 §3.2)
            let cur = self.m.tmthing.unwrap_or(tm);
            let st = self.info(cur).spawnstate as usize;
            let c = &mut self.mobjs[cur];
            c.flags &= !MF_SKULLFLY;
            c.momx = 0; c.momy = 0; c.momz = 0;
            self.set_mobj_state(cur, st);
            return false;
        }
        if tmflags_now & MF_MISSILE != 0 {
            let t = &self.mobjs[tm];
            let th = &self.mobjs[thing];
            if t.z > th.z.wrapping_add(th.height) { return true; }
            if t.z.wrapping_add(t.height) < th.z { return true; }
            if let Some(src) = t.target {
                let st = self.mobjs[src].typ;
                let tt = th.typ;
                if st == tt || (st == MT_KNIGHT && tt == MT_BRUISER) || (st == MT_BRUISER && tt == MT_KNIGHT) {
                    if thing == src { return true; }
                    if tt != MT_PLAYER { return false; }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 { return th.flags & MF_SOLID == 0; }
            let damage = ((self.rng.p() % 8) + 1) * self.info(tm).damage;
            let src = self.mobjs[tm].target;
            self.damage_mobj(thing, Some(tm), src, damage);
            return false;
        }
        if th.flags & MF_PICKUP != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.m.tmflags & MF_PICKUPITEMS != 0 { self.touch_special_thing(thing, tm); }
            return !solid;
        }
        self.mobjs[thing].flags & MF_SOLID == 0
    }

    fn pit_check_line(&mut self, li: usize) -> bool {
        let tm = match self.m.tmthing { Some(t) => t, None => return true };
        let ld = &self.lv.lines[li];
        let b = &self.m.tmbbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT] || b[BOXLEFT] >= ld.bbox[BOXRIGHT] || b[BOXTOP] <= ld.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= ld.bbox[BOXTOP] { return true; }
        if box_on_line_side(b, ld) != -1 { return true; }
        if ld.backsector.is_none() { return false; }
        let t = &self.mobjs[tm];
        if t.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 { return false; }
            if t.player.is_none() && ld.flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        let special = ld.special;
        self.line_opening(li);
        if self.m.opentop < self.m.tmceilingz { self.m.tmceilingz = self.m.opentop; self.m.ceilingline = Some(li); }
        if self.m.openbottom > self.m.tmfloorz { self.m.tmfloorz = self.m.openbottom; }
        if self.m.lowfloor < self.m.tmdropoff { self.m.tmdropoff = self.m.lowfloor; }
        if special != 0 {
            let n = self.m.numspechit.max(0) as usize;
            if n < self.m.spechit.len() { self.m.spechit[n] = li; } else { self.m.spechit.push(li); }
            // chapter 05 §14.1
            if n >= 8 {
                let v = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(li as i32));
                match n {
                    8 => self.m.tmbbox[BOXTOP] = v,
                    9 => self.m.tmbbox[BOXBOTTOM] = v,
                    10 => self.m.tmbbox[BOXLEFT] = v,
                    11 => self.m.tmbbox[BOXRIGHT] = v,
                    12 => self.m.crushchange = true,
                    13 => self.m.nofit = false,
                    _ => {}
                }
            }
            self.m.numspechit += 1;
        }
        true
    }

    pub fn check_position(&mut self, thing: Mid, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = { let t = &self.mobjs[thing]; (t.flags, t.radius) };
        self.m.tmthing = Some(thing);
        self.m.tmflags = flags;
        self.m.tmx = x;
        self.m.tmy = y;
        self.m.tmbbox = [y.wrapping_add(radius), y.wrapping_sub(radius), x.wrapping_sub(radius), x.wrapping_add(radius)];
        let sec = self.sector_at(x, y);
        self.m.ceilingline = None;
        self.m.tmfloorz = self.lv.sectors[sec].floorheight;
        self.m.tmdropoff = self.m.tmfloorz;
        self.m.tmceilingz = self.lv.sectors[sec].ceilingheight;
        self.m.validcount += 1;
        self.m.numspechit = 0;
        if flags & MF_NOCLIP != 0 { return true; }
        let ox = self.lv.bmaporgx;
        let oy = self.lv.bmaporgy;
        let b = self.m.tmbbox;
        let xl = b[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.iter_block_things(bx, by, &mut |g, t| g.pit_check_thing(t)) { return false; }
            }
        }
        let b = self.m.tmbbox;
        let xl = b[BOXLEFT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(ox) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(oy) >> MAPBLOCKSHIFT;
        let mut lines = Vec::new();
        for bx in xl..=xh {
            for by in yl..=yh {
                self.block_lines(bx, by, &mut lines);
                for &li in &lines.clone() {
                    if !self.pit_check_line(li) { return false; }
                }
            }
        }
        true
    }

    pub fn try_move(&mut self, thing: Mid, x: Fixed, y: Fixed) -> bool {
        self.m.floatok = false;
        if !self.check_position(thing, x, y) { return false; }
        let t = &self.mobjs[thing];
        if t.flags & MF_NOCLIP == 0 {
            if self.m.tmceilingz.wrapping_sub(self.m.tmfloorz) < t.height { return false; }
            self.m.floatok = true;
            if t.flags & MF_TELEPORT == 0 && self.m.tmceilingz.wrapping_sub(t.z) < t.height { return false; }
            if t.flags & MF_TELEPORT == 0 && self.m.tmfloorz.wrapping_sub(t.z) > 24 * FRACUNIT { return false; }
            if t.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.m.tmfloorz.wrapping_sub(self.m.tmdropoff) > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mobjs[thing].x, self.mobjs[thing].y);
        {
            let t = &mut self.mobjs[thing];
            t.floorz = self.m.tmfloorz;
            t.ceilingz = self.m.tmceilingz;
            t.x = x;
            t.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.m.numspechit;
                self.m.numspechit -= 1;
                if n == 0 { break; }
                let idx = self.m.numspechit;
                if idx < 0 || idx as usize >= self.m.spechit.len() { break; }
                let li = self.m.spechit[idx as usize];
                let (tx, ty) = (self.mobjs[thing].x, self.mobjs[thing].y);
                let side = point_on_line_side(tx, ty, &self.lv.lines[li]);
                let oldside = point_on_line_side(oldx, oldy, &self.lv.lines[li]);
                if side != oldside && self.lv.lines[li].special != 0 {
                    self.cross_special_line(li, oldside, thing);
                }
            }
        }
        true
    }

    pub fn teleport_move(&mut self, thing: Mid, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = { let t = &self.mobjs[thing]; (t.flags, t.radius) };
        self.m.tmthing = Some(thing);
        self.m.tmflags = flags;
        self.m.tmx = x;
        self.m.tmy = y;
        self.m.tmbbox = [y.wrapping_add(radius), y.wrapping_sub(radius), x.wrapping_sub(radius), x.wrapping_add(radius)];
        let sec = self.sector_at(x, y);
        self.m.ceilingline = None;
        self.m.tmfloorz = self.lv.sectors[sec].floorheight;
        self.m.tmdropoff = self.m.tmfloorz;
        self.m.tmceilingz = self.lv.sectors[sec].ceilingheight;
        self.m.validcount += 1;
        self.m.numspechit = 0;
        let ox = self.lv.bmaporgx;
        let oy = self.lv.bmaporgy;
        let b = self.m.tmbbox;
        let xl = b[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.iter_block_things(bx, by, &mut |g, th| {
                    let tm = g.m.tmthing.unwrap_or(thing);
                    let o = &g.mobjs[th];
                    if o.flags & MF_SHOOTABLE == 0 { return true; }
                    let bd = o.radius.wrapping_add(g.mobjs[tm].radius);
                    if o.x.wrapping_sub(g.m.tmx).wrapping_abs() >= bd || o.y.wrapping_sub(g.m.tmy).wrapping_abs() >= bd { return true; }
                    if th == tm { return true; }
                    if g.mobjs[tm].player.is_none() && g.gamemap != 30 { return false; }
                    g.damage_mobj(th, Some(tm), Some(tm), 10000);
                    true
                });
                if !ok { return false; }
            }
        }
        self.unset_thing_position(thing);
        {
            let t = &mut self.mobjs[thing];
            t.floorz = self.m.tmfloorz;
            t.ceilingz = self.m.tmceilingz;
            t.x = x;
            t.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ---------------- sliding (chapter 05 §6) ----------------
    fn slide_traverse(&mut self, ic: &Intercept) -> bool {
        let li = match ic.line { Some(l) => l, None => return true };
        let mo = self.m.slidemo.unwrap();
        let blocking;
        if self.lv.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(self.mobjs[mo].x, self.mobjs[mo].y, &self.lv.lines[li]) != 0 { return true; }
            blocking = true;
        } else {
            self.line_opening(li);
            let m = &self.mobjs[mo];
            blocking = self.m.openrange < m.height || self.m.opentop.wrapping_sub(m.z) < m.height || self.m.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
        }
        if !blocking { return true; }
        if ic.frac < self.m.bestslidefrac {
            self.m.bestslidefrac = ic.frac;
            self.m.bestslideline = Some(li);
        }
        false
    }

    pub fn slide_move(&mut self, mo: Mid) {
        self.m.slidemo = Some(mo);
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 { self.stairstep(mo); return; }
            let m = &self.mobjs[mo];
            let (leadx, trailx) = if m.momx > 0 { (m.x.wrapping_add(m.radius), m.x.wrapping_sub(m.radius)) } else { (m.x.wrapping_sub(m.radius), m.x.wrapping_add(m.radius)) };
            let (leady, traily) = if m.momy > 0 { (m.y.wrapping_add(m.radius), m.y.wrapping_sub(m.radius)) } else { (m.y.wrapping_sub(m.radius), m.y.wrapping_add(m.radius)) };
            let (mx, my) = (m.momx, m.momy);
            self.m.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(mx), leady.wrapping_add(my), 1, &mut |g, ic, _| g.slide_traverse(ic));
            self.path_traverse(trailx, leady, trailx.wrapping_add(mx), leady.wrapping_add(my), 1, &mut |g, ic, _| g.slide_traverse(ic));
            self.path_traverse(leadx, traily, leadx.wrapping_add(mx), traily.wrapping_add(my), 1, &mut |g, ic, _| g.slide_traverse(ic));
            if self.m.bestslidefrac == FRACUNIT + 1 { self.stairstep(mo); return; }
            let mut bsf = self.m.bestslidefrac - 0x800;
            if bsf > 0 {
                let m = &self.mobjs[mo];
                let nx = fmul(m.momx, bsf);
                let ny = fmul(m.momy, bsf);
                let (x, y) = (m.x, m.y);
                if !self.try_move(mo, x.wrapping_add(nx), y.wrapping_add(ny)) { self.stairstep(mo); return; }
            }
            bsf = FRACUNIT - (bsf + 0x800);
            if bsf > FRACUNIT { bsf = FRACUNIT; }
            if bsf <= 0 { return; }
            let m = &self.mobjs[mo];
            let mut tmx = fmul(m.momx, bsf);
            let mut tmy = fmul(m.momy, bsf);
            let ld = &self.lv.lines[self.m.bestslideline.unwrap()];
            if ld.slopetype == ST_HORIZONTAL { tmy = 0; } else if ld.slopetype == ST_VERTICAL { tmx = 0; } else {
                let side = point_on_line_side(m.x, m.y, ld);
                let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
                if side == 1 { lineangle = lineangle.wrapping_add(ANG180); }
                let moveangle = point_to_angle2(0, 0, tmx, tmy);
                let mut delta = moveangle.wrapping_sub(lineangle);
                if delta > ANG180 { delta = delta.wrapping_add(ANG180); }
                let movelen = approx_distance(tmx, tmy);
                let newlen = fmul(movelen, cos_a(delta));
                tmx = fmul(newlen, cos_a(lineangle));
                tmy = fmul(newlen, sin_a(lineangle));
            }
            self.mobjs[mo].momx = tmx;
            self.mobjs[mo].momy = tmy;
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            if self.try_move(mo, x.wrapping_add(tmx), y.wrapping_add(tmy)) { return; }
        }
    }

    fn stairstep(&mut self, mo: Mid) {
        let m = &self.mobjs[mo];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    // ---------------- aiming and shooting (§8, §9) ----------------
    pub fn aim_line_attack(&mut self, t1: Option<Mid>, angle: Angle, distance: Fixed) -> Fixed {
        let (x, y, z, h) = match t1 { Some(t) => { let m = &self.mobjs[t]; (m.x, m.y, m.z, m.height) } None => (0, 0, 0, 0) };
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.m.shootthing = t1;
        self.m.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.m.topslope = 100 * FRACUNIT / 160;
        self.m.bottomslope = -100 * FRACUNIT / 160;
        self.m.attackrange = distance;
        self.m.linetarget = None;
        self.path_traverse(x, y, x2, y2, 3, &mut |g, ic, _| g.aim_traverse(ic));
        if self.m.linetarget.is_some() { self.m.aimslope } else { 0 }
    }

    fn aim_traverse(&mut self, ic: &Intercept) -> bool {
        if let Some(li) = ic.line {
            if self.lv.lines[li].flags & ML_TWOSIDED == 0 { return false; }
            self.line_opening(li);
            if self.m.openbottom >= self.m.opentop { return false; }
            let dist = fmul(self.m.attackrange, ic.frac);
            let l = &self.lv.lines[li];
            let (ff, fc) = (self.lv.sectors[l.frontsector].floorheight, self.lv.sectors[l.frontsector].ceilingheight);
            let (bf, bc, has_back) = match l.backsector { Some(b) => (self.lv.sectors[b].floorheight, self.lv.sectors[b].ceilingheight, true), None => (0, 0, false) };
            if !has_back || ff != bf {
                let slope = fdiv(self.m.openbottom.wrapping_sub(self.m.shootz), dist);
                if slope > self.m.bottomslope { self.m.bottomslope = slope; }
            }
            if !has_back || fc != bc {
                let slope = fdiv(self.m.opentop.wrapping_sub(self.m.shootz), dist);
                if slope < self.m.topslope { self.m.topslope = slope; }
            }
            if self.m.topslope <= self.m.bottomslope { return false; }
            return true;
        }
        let th = ic.thing.unwrap();
        if Some(th) == self.m.shootthing { return true; }
        let t = &self.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fmul(self.m.attackrange, ic.frac);
        let mut top = fdiv(t.z.wrapping_add(t.height).wrapping_sub(self.m.shootz), dist);
        if top < self.m.bottomslope { return true; }
        let mut bot = fdiv(t.z.wrapping_sub(self.m.shootz), dist);
        if bot > self.m.topslope { return true; }
        if top > self.m.topslope { top = self.m.topslope; }
        if bot < self.m.bottomslope { bot = self.m.bottomslope; }
        self.m.aimslope = (top.wrapping_add(bot)) / 2;
        self.m.linetarget = Some(th);
        false
    }

    pub fn line_attack(&mut self, t1: Mid, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let m = &self.mobjs[t1];
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        let (x, y) = (m.x, m.y);
        self.m.shootthing = Some(t1);
        self.m.la_damage = damage;
        self.m.shootz = m.z.wrapping_add(m.height >> 1).wrapping_add(8 * FRACUNIT);
        self.m.attackrange = distance;
        self.m.aimslope = slope;
        self.path_traverse(x, y, x2, y2, 3, &mut |g, ic, tr| g.shoot_traverse(ic, tr));
    }

    fn shoot_traverse(&mut self, ic: &Intercept, trace: &Divline) -> bool {
        if let Some(li) = ic.line {
            if self.lv.lines[li].special != 0 {
                let st = self.m.shootthing.unwrap();
                self.shoot_special_line(st, li);
            }
            let mut hit = false;
            if self.lv.lines[li].flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                self.line_opening(li);
                let dist = fmul(self.m.attackrange, ic.frac);
                let l = &self.lv.lines[li];
                let (ff, fc) = (self.lv.sectors[l.frontsector].floorheight, self.lv.sectors[l.frontsector].ceilingheight);
                let (bf, bc, has_back) = match l.backsector { Some(b) => (self.lv.sectors[b].floorheight, self.lv.sectors[b].ceilingheight, true), None => (0, 0, false) };
                if !has_back || ff != bf {
                    let slope = fdiv(self.m.openbottom.wrapping_sub(self.m.shootz), dist);
                    if slope > self.m.aimslope { hit = true; }
                }
                if !hit && (!has_back || fc != bc) {
                    let slope = fdiv(self.m.opentop.wrapping_sub(self.m.shootz), dist);
                    if slope < self.m.aimslope { hit = true; }
                }
                if !hit { return true; }
            }
            let frac = ic.frac.wrapping_sub(fdiv(4 * FRACUNIT, self.m.attackrange));
            let x = trace.x.wrapping_add(fmul(trace.dx, frac));
            let y = trace.y.wrapping_add(fmul(trace.dy, frac));
            let z = self.m.shootz.wrapping_add(fmul(self.m.aimslope, fmul(frac, self.m.attackrange)));
            let l = &self.lv.lines[li];
            let fs = &self.lv.sectors[l.frontsector];
            if fs.ceilingpic == self.res.skyflatnum {
                if z > fs.ceilingheight { return false; }
                if let Some(b) = l.backsector { if self.lv.sectors[b].ceilingpic == self.res.skyflatnum { return false; } }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = ic.thing.unwrap();
        if Some(th) == self.m.shootthing { return true; }
        let t = &self.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fmul(self.m.attackrange, ic.frac);
        let top = fdiv(t.z.wrapping_add(t.height).wrapping_sub(self.m.shootz), dist);
        if top < self.m.aimslope { return true; }
        let bot = fdiv(t.z.wrapping_sub(self.m.shootz), dist);
        if bot > self.m.aimslope { return true; }
        let frac = ic.frac.wrapping_sub(fdiv(10 * FRACUNIT, self.m.attackrange));
        let x = trace.x.wrapping_add(fmul(trace.dx, frac));
        let y = trace.y.wrapping_add(fmul(trace.dy, frac));
        let z = self.m.shootz.wrapping_add(fmul(self.m.aimslope, fmul(frac, self.m.attackrange)));
        if t.flags & MF_NOBLOOD != 0 { self.spawn_puff(x, y, z); } else { let d = self.m.la_damage; self.spawn_blood(x, y, z, d); }
        if self.m.la_damage != 0 {
            let st = self.m.shootthing;
            let d = self.m.la_damage;
            self.damage_mobj(th, st, st, d);
        }
        false
    }

    // ---------------- blasts (§11) ----------------
    pub fn radius_attack(&mut self, spot: Mid, source: Option<Mid>, damage: i32) {
        let dist = damage << FRACBITS;
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let yh = sy.wrapping_add(dist).wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
        self.m.bombspot = Some(spot);
        self.m.bombsource = source;
        self.m.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.iter_block_things(x, y, &mut |g, t| {
                    let th = &g.mobjs[t];
                    if th.flags & MF_SHOOTABLE == 0 { return true; }
                    if th.typ == MT_CYBORG || th.typ == MT_SPIDER { return true; }
                    let bs = g.m.bombspot.unwrap();
                    let dx = th.x.wrapping_sub(g.mobjs[bs].x).wrapping_abs();
                    let dy = th.y.wrapping_sub(g.mobjs[bs].y).wrapping_abs();
                    let d = if dx > dy { dx } else { dy };
                    let mut d = d.wrapping_sub(th.radius) >> FRACBITS;
                    if d < 0 { d = 0; }
                    if d >= g.m.bombdamage { return true; }
                    if g.check_sight(t, bs) {
                        let src = g.m.bombsource;
                        let dmg = g.m.bombdamage - d;
                        g.damage_mobj(t, Some(bs), src, dmg);
                    }
                    true
                });
            }
        }
    }

    // ---------------- sector height changes (§12) ----------------
    pub fn change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        self.m.nofit = false;
        self.m.crushchange = crunch;
        let bb = self.lv.sectors[sec].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.iter_block_things(x, y, &mut |g, t| g.pit_change_sector(t));
            }
        }
        self.m.nofit
    }

    fn pit_change_sector(&mut self, t: Mid) -> bool {
        if self.thing_height_clip(t) { return true; }
        if self.mobjs[t].health <= 0 {
            self.set_mobj_state(t, S_GIBS);
            let m = &mut self.mobjs[t];
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[t].flags & MF_DROPPED != 0 {
            self.remove_mobj(t);
            return true;
        }
        if self.mobjs[t].flags & MF_SHOOTABLE == 0 { return true; }
        self.m.nofit = true;
        if self.m.crushchange && (self.leveltime & 3) == 0 {
            self.damage_mobj(t, None, None, 10);
            let m = &self.mobjs[t];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, MT_BLOOD);
            let a = self.rng.spread(12);
            self.mobjs[mo].momx = a;
            let b = self.rng.spread(12);
            self.mobjs[mo].momy = b;
        }
        true
    }

    pub fn thing_height_clip(&mut self, t: Mid) -> bool {
        let onfloor = self.mobjs[t].z == self.mobjs[t].floorz;
        let (x, y) = (self.mobjs[t].x, self.mobjs[t].y);
        self.check_position(t, x, y);
        let m = &mut self.mobjs[t];
        m.floorz = self.m.tmfloorz;
        m.ceilingz = self.m.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }
}
