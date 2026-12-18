//! Position checks, moves, sliding, aiming, shots, use, blasts, squeeze (chapter 05).
use super::fixed::*;
use super::info::*;
use super::level::*;
use super::maputl::*;
use super::mobj::*;
use super::sound::Origin;
use super::*;

pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;

/// What a shot paints (paint variant).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ShotPaint {
    #[default]
    None,
    /// a player's bullet or pellet: hit splat radius 32 or 24, with drips
    PlayerBullet(i32),
    /// a monster's bullet: radius 24, theirs
    MonsterBullet,
}

impl Game {
    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let Some(tm) = self.g.tmthing else { return true };
        let t = &self.mobjs[thing as usize];
        if t.flags & (mf::SOLID | mf::PICKUP | mf::SHOOTABLE) == 0 {
            return true;
        }
        let tmo = &self.mobjs[tm as usize];
        let blockdist = t.radius.wrapping_add(tmo.radius);
        if t.x.wrapping_sub(self.g.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.g.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tm {
            return true;
        }
        if self.variant_on && t.player.is_some() && tmo.player.is_some() {
            // two players' bodies don't block each other while they overlap
            if t.x.wrapping_sub(tmo.x).wrapping_abs() < blockdist && t.y.wrapping_sub(tmo.y).wrapping_abs() < blockdist {
                return true;
            }
        }
        if tmo.flags & mf::CHARGING != 0 {
            let dmg = self.mobjinfo[tmo.ty].damage;
            let r = self.p_random();
            let damage = ((r % 8) + 1) * dmg;
            if self.variant_on {
                let (x, y) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
                self.splat(x, y, 32 * FRACUNIT, paint::THEIRS, None);
            }
            self.damage_mobj(thing, Some(tm), Some(tm), damage);
            let tm2 = self.g.tmthing.unwrap_or(tm);
            let m = &mut self.mobjs[tm2 as usize];
            m.flags &= !mf::CHARGING;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let s = self.mobjinfo[m.ty].spawnstate;
            self.set_mobj_state(tm2, s);
            return false;
        }
        if tmo.flags & mf::MISSILE != 0 {
            if tmo.z > t.z.wrapping_add(t.height) {
                return true;
            }
            if tmo.z.wrapping_add(tmo.height) < t.z {
                return true;
            }
            if let Some(src) = tmo.target {
                let sty = self.mobjs[src as usize].ty;
                let tty = t.ty;
                if sty == tty || (sty == mt::HELL_KNIGHT && tty == mt::BARON) || (sty == mt::BARON && tty == mt::HELL_KNIGHT) {
                    if thing == src {
                        return true;
                    }
                    if tty != mt::PLAYER {
                        return false;
                    }
                }
            }
            if t.flags & mf::SHOOTABLE == 0 {
                return t.flags & mf::SOLID == 0;
            }
            let dmg = self.mobjinfo[tmo.ty].damage;
            let target = tmo.target;
            let r = self.p_random();
            let damage = ((r % 8) + 1) * dmg;
            self.damage_mobj(thing, Some(tm), target, damage);
            return false;
        }
        if t.flags & mf::PICKUP != 0 {
            let solid = t.flags & mf::SOLID != 0;
            if self.g.tmflags & mf::PICKS_UP_ITEMS != 0 {
                self.touch_special_thing(thing, tm);
            }
            return !solid;
        }
        t.flags & mf::SOLID == 0
    }

    fn pit_check_line(&mut self, ld: usize) -> bool {
        let line = &self.level.lines[ld];
        let b = &self.g.tmbbox;
        if b[BOXRIGHT] <= line.bbox[BOXLEFT] || b[BOXLEFT] >= line.bbox[BOXRIGHT] || b[BOXTOP] <= line.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= line.bbox[BOXTOP] {
            return true;
        }
        if box_on_line_side(b, line) != -1 {
            return true;
        }
        if line.backsector.is_none() {
            return false;
        }
        let Some(tm) = self.g.tmthing else { return true };
        let tmo = &self.mobjs[tm as usize];
        if tmo.flags & mf::MISSILE == 0 {
            if line.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tmo.player.is_none() && line.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = line.special;
        self.line_opening(ld);
        if self.g.opentop < self.g.tmceilingz {
            self.g.tmceilingz = self.g.opentop;
            self.g.ceilingline = Some(ld);
        }
        if self.g.openbottom > self.g.tmfloorz {
            self.g.tmfloorz = self.g.openbottom;
        }
        if self.g.lowfloor < self.g.tmdropoffz {
            self.g.tmdropoffz = self.g.lowfloor;
        }
        if special != 0 {
            let n = self.g.numspechit.max(0) as usize;
            if self.g.spechit.len() <= n {
                self.g.spechit.resize(n + 1, 0);
            }
            self.g.spechit[n] = ld;
            self.g.numspechit += 1;
            let count = self.g.numspechit;
            if count > 8 {
                let v = 0x01C09C98i32.wrapping_add((ld as i32).wrapping_mul(62));
                match count {
                    9 => self.g.tmbbox[BOXTOP] = v,
                    10 => self.g.tmbbox[BOXBOTTOM] = v,
                    11 => self.g.tmbbox[BOXLEFT] = v,
                    12 => self.g.tmbbox[BOXRIGHT] = v,
                    13 => {
                        if self.g.in_change_sector {
                            self.g.crushchange = true;
                        }
                    }
                    14 => {
                        if self.g.in_change_sector {
                            self.g.nofit = false;
                        }
                    }
                    _ => {}
                }
            }
        }
        true
    }

    /// Position check (§3).
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = (self.mobjs[thing as usize].flags, self.mobjs[thing as usize].radius);
        self.g.tmthing = Some(thing);
        self.g.tmflags = flags;
        self.g.tmx = x;
        self.g.tmy = y;
        self.g.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.g.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.g.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.g.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.level.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        self.g.ceilingline = None;
        self.g.tmfloorz = self.level.sectors[sec].floorheight;
        self.g.tmdropoffz = self.g.tmfloorz;
        self.g.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.g.validcount += 1;
        self.g.numspechit = 0;
        if flags & mf::NO_CLIPPING != 0 {
            return true;
        }
        let (orgx, orgy) = (self.level.bmaporgx, self.level.bmaporgy);
        let bb = self.g.tmbbox;
        let xl = bb[BOXLEFT].wrapping_sub(orgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = bb[BOXRIGHT].wrapping_sub(orgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = bb[BOXBOTTOM].wrapping_sub(orgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = bb[BOXTOP].wrapping_sub(orgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, t| g.pit_check_thing(t)) {
                    return false;
                }
            }
        }
        let xl = bb[BOXLEFT].wrapping_sub(orgx) >> MAPBLOCKSHIFT;
        let xh = bb[BOXRIGHT].wrapping_sub(orgx) >> MAPBLOCKSHIFT;
        let yl = bb[BOXBOTTOM].wrapping_sub(orgy) >> MAPBLOCKSHIFT;
        let yh = bb[BOXTOP].wrapping_sub(orgy) >> MAPBLOCKSHIFT;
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
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.g.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing as usize];
        if m.flags & mf::NO_CLIPPING == 0 {
            if self.g.tmceilingz.wrapping_sub(self.g.tmfloorz) < m.height {
                return false;
            }
            self.g.floatok = true;
            if m.flags & mf::TELEPORTING == 0 && self.g.tmceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & mf::TELEPORTING == 0 && self.g.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (mf::CROSSES_LEDGES | mf::FLOATS) == 0 && self.g.tmfloorz.wrapping_sub(self.g.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
        {
            let m = &mut self.mobjs[thing as usize];
            m.floorz = self.g.tmfloorz;
            m.ceilingz = self.g.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing as usize].flags & (mf::TELEPORTING | mf::NO_CLIPPING) == 0 {
            loop {
                let n = self.g.numspechit;
                self.g.numspechit -= 1;
                if n <= 0 {
                    if n < 0 {
                        self.g.numspechit = n - 1;
                    }
                    break;
                }
                let idx = self.g.numspechit as usize;
                let ld = self.g.spechit[idx];
                let (tx, ty) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
                let line = &self.level.lines[ld];
                let side = point_on_line_side(tx, ty, line);
                let oldside = point_on_line_side(oldx, oldy, line);
                if side != oldside && line.special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    /// Teleport placement (§5).
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = (self.mobjs[thing as usize].flags, self.mobjs[thing as usize].radius);
        self.g.tmthing = Some(thing);
        self.g.tmflags = flags;
        self.g.tmx = x;
        self.g.tmy = y;
        self.g.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.g.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.g.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.g.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let ss = self.level.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        self.g.ceilingline = None;
        self.g.tmfloorz = self.level.sectors[sec].floorheight;
        self.g.tmdropoffz = self.g.tmfloorz;
        self.g.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.g.validcount += 1;
        self.g.numspechit = 0;
        let (orgx, orgy) = (self.level.bmaporgx, self.level.bmaporgy);
        let bb = self.g.tmbbox;
        let xl = bb[BOXLEFT].wrapping_sub(orgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = bb[BOXRIGHT].wrapping_sub(orgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = bb[BOXBOTTOM].wrapping_sub(orgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = bb[BOXTOP].wrapping_sub(orgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.block_things_iterator(bx, by, &mut |g, t| {
                    let Some(tm) = g.g.tmthing else { return true };
                    let th = &g.mobjs[t as usize];
                    if th.flags & mf::SHOOTABLE == 0 {
                        return true;
                    }
                    let blockdist = th.radius.wrapping_add(g.mobjs[tm as usize].radius);
                    if th.x.wrapping_sub(g.g.tmx).wrapping_abs() >= blockdist || th.y.wrapping_sub(g.g.tmy).wrapping_abs() >= blockdist {
                        return true;
                    }
                    if t == tm {
                        return true;
                    }
                    if g.mobjs[tm as usize].player.is_none() && g.gamemap != 30 {
                        return false;
                    }
                    g.damage_mobj(t, Some(tm), Some(tm), 10000);
                    true
                });
                if !ok {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let m = &mut self.mobjs[thing as usize];
            m.floorz = self.g.tmfloorz;
            m.ceilingz = self.g.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    fn slide_traverse(&mut self, ic: &Intercept) -> bool {
        let InterceptKind::Line(li) = ic.kind else { return true };
        let Some(sm) = self.g.slidemo else { return true };
        let (sx, sy, sz, sh) = {
            let m = &self.mobjs[sm as usize];
            (m.x, m.y, m.z, m.height)
        };
        let blocking = if self.level.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(sx, sy, &self.level.lines[li]) != 0 {
                return true;
            }
            true
        } else {
            self.line_opening(li);
            self.g.openrange < sh || self.g.opentop.wrapping_sub(sz) < sh || self.g.openbottom.wrapping_sub(sz) > 24 * FRACUNIT
        };
        if !blocking {
            return true;
        }
        if ic.frac < self.g.bestslidefrac {
            self.g.secondslidefrac = self.g.bestslidefrac;
            self.g.secondslideline = self.g.bestslideline;
            self.g.bestslidefrac = ic.frac;
            self.g.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let line = &self.level.lines[ld];
        if line.slopetype == SlopeType::Horizontal {
            self.g.tmymove = 0;
            return;
        }
        if line.slopetype == SlopeType::Vertical {
            self.g.tmxmove = 0;
            return;
        }
        let sm = self.g.slidemo.unwrap();
        let (sx, sy) = (self.mobjs[sm as usize].x, self.mobjs[sm as usize].y);
        let side = point_on_line_side(sx, sy, line);
        let mut lineangle = point_to_angle2(0, 0, line.dx, line.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.g.tmxmove, self.g.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = fine(lineangle);
        let da = fine(deltaangle);
        let movelen = approx_distance(self.g.tmxmove, self.g.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.g.tmxmove = fixed_mul(newlen, finecosine(la));
        self.g.tmymove = fixed_mul(newlen, finesine(la));
    }

    /// Sliding (§6).
    pub fn slide_move(&mut self, mo: MobjId) {
        self.g.slidemo = Some(mo);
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
            self.g.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, &mut |g, ic| g.slide_traverse(ic));
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, &mut |g, ic| g.slide_traverse(ic));
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), PT_ADDLINES, &mut |g, ic| g.slide_traverse(ic));
            if self.g.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.g.bestslidefrac -= 0x800;
            if self.g.bestslidefrac > 0 {
                let m = &self.mobjs[mo as usize];
                let newx = fixed_mul(m.momx, self.g.bestslidefrac);
                let newy = fixed_mul(m.momy, self.g.bestslidefrac);
                let (tx, ty) = (m.x.wrapping_add(newx), m.y.wrapping_add(newy));
                if !self.try_move(mo, tx, ty) {
                    self.stairstep(mo);
                    return;
                }
            }
            self.g.bestslidefrac = FRACUNIT - (self.g.bestslidefrac + 0x800);
            if self.g.bestslidefrac > FRACUNIT {
                self.g.bestslidefrac = FRACUNIT;
            }
            if self.g.bestslidefrac <= 0 {
                return;
            }
            let m = &self.mobjs[mo as usize];
            self.g.tmxmove = fixed_mul(m.momx, self.g.bestslidefrac);
            self.g.tmymove = fixed_mul(m.momy, self.g.bestslidefrac);
            if let Some(l) = self.g.bestslideline {
                self.hit_slide_line(l);
            }
            let (tmx, tmy) = (self.g.tmxmove, self.g.tmymove);
            let m = &mut self.mobjs[mo as usize];
            m.momx = tmx;
            m.momy = tmy;
            let (tx, ty) = (m.x.wrapping_add(tmx), m.y.wrapping_add(tmy));
            if self.try_move(mo, tx, ty) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo as usize];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            let m = &self.mobjs[mo as usize];
            let (x, y) = (m.x, m.y);
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    fn shooter_vals(&self, t1: Option<MobjId>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => {
                let m = &self.mobjs[t as usize];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        }
    }

    fn aim_traverse(&mut self, ic: &Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                if self.level.lines[li].flags & ML_TWOSIDED == 0 {
                    return false;
                }
                self.line_opening(li);
                if self.g.openbottom >= self.g.opentop {
                    return false;
                }
                let dist = fixed_mul(self.g.attackrange, ic.frac);
                let line = &self.level.lines[li];
                let (fdiff, cdiff) = match line.backsector {
                    Some(b) => {
                        let f = &self.level.sectors[line.frontsector];
                        let bk = &self.level.sectors[b];
                        (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                    }
                    None => (true, true),
                };
                if fdiff {
                    let slope = fixed_div(self.g.openbottom.wrapping_sub(self.g.shootz), dist);
                    if slope > self.g.bottomslope {
                        self.g.bottomslope = slope;
                    }
                }
                if cdiff {
                    let slope = fixed_div(self.g.opentop.wrapping_sub(self.g.shootz), dist);
                    if slope < self.g.topslope {
                        self.g.topslope = slope;
                    }
                }
                self.g.topslope > self.g.bottomslope
            }
            InterceptKind::Thing(th) => {
                if Some(th) == self.g.shootthing {
                    return true;
                }
                let t = &self.mobjs[th as usize];
                if t.flags & mf::SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.g.attackrange, ic.frac);
                let mut thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(self.g.shootz), dist);
                if thingtopslope < self.g.bottomslope {
                    return true;
                }
                let mut thingbottomslope = fixed_div(t.z.wrapping_sub(self.g.shootz), dist);
                if thingbottomslope > self.g.topslope {
                    return true;
                }
                if thingtopslope > self.g.topslope {
                    thingtopslope = self.g.topslope;
                }
                if thingbottomslope < self.g.bottomslope {
                    thingbottomslope = self.g.bottomslope;
                }
                self.g.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
                self.g.linetarget = Some(th);
                false
            }
        }
    }

    /// Aiming (§8).
    pub fn aim_line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let a = fine(angle);
        self.g.shootthing = t1;
        let (x, y, z, h) = self.shooter_vals(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.g.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.g.topslope = 100 * FRACUNIT / 160;
        self.g.bottomslope = -100 * FRACUNIT / 160;
        self.g.attackrange = distance;
        self.g.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.aim_traverse(ic));
        if self.g.linetarget.is_some() {
            return self.g.aimslope;
        }
        0
    }

    fn hit_point(&self, frac: Fixed) -> (Fixed, Fixed, Fixed) {
        let t = &self.g.trace;
        let x = t.x.wrapping_add(fixed_mul(t.dx, frac));
        let y = t.y.wrapping_add(fixed_mul(t.dy, frac));
        let z = self.g.shootz.wrapping_add(fixed_mul(self.g.aimslope, fixed_mul(frac, self.g.attackrange)));
        (x, y, z)
    }

    fn shoot_traverse(&mut self, ic: &Intercept) -> bool {
        match ic.kind {
            InterceptKind::Line(li) => {
                if self.level.lines[li].special != 0 {
                    if let Some(st) = self.g.shootthing {
                        self.shoot_special_line(st, li);
                    }
                }
                let hit = if self.level.lines[li].flags & ML_TWOSIDED == 0 {
                    true
                } else {
                    self.line_opening(li);
                    let dist = fixed_mul(self.g.attackrange, ic.frac);
                    let line = &self.level.lines[li];
                    let (fdiff, cdiff) = match line.backsector {
                        Some(b) => {
                            let f = &self.level.sectors[line.frontsector];
                            let bk = &self.level.sectors[b];
                            (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
                        }
                        None => (true, true),
                    };
                    let mut h = false;
                    if fdiff {
                        let slope = fixed_div(self.g.openbottom.wrapping_sub(self.g.shootz), dist);
                        if slope > self.g.aimslope {
                            h = true;
                        }
                    }
                    if !h && cdiff {
                        let slope = fixed_div(self.g.opentop.wrapping_sub(self.g.shootz), dist);
                        if slope < self.g.aimslope {
                            h = true;
                        }
                    }
                    h
                };
                if !hit {
                    return true;
                }
                let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.g.attackrange));
                let (x, y, z) = self.hit_point(frac);
                if self.variant_on {
                    self.paint_shot_hit(frac, x, y, z, Some(li));
                }
                let line = &self.level.lines[li];
                let sky = self.assets.skyflatnum;
                let front = &self.level.sectors[line.frontsector];
                if front.ceilingpic == sky {
                    if z > front.ceilingheight {
                        return false;
                    }
                    if let Some(b) = line.backsector {
                        if self.level.sectors[b].ceilingpic == sky {
                            return false;
                        }
                    }
                }
                self.spawn_puff(x, y, z);
                false
            }
            InterceptKind::Thing(th) => {
                if Some(th) == self.g.shootthing {
                    return true;
                }
                let t = &self.mobjs[th as usize];
                if t.flags & mf::SHOOTABLE == 0 {
                    return true;
                }
                let dist = fixed_mul(self.g.attackrange, ic.frac);
                let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(self.g.shootz), dist);
                if thingtopslope < self.g.aimslope {
                    return true;
                }
                let thingbottomslope = fixed_div(t.z.wrapping_sub(self.g.shootz), dist);
                if thingbottomslope > self.g.aimslope {
                    return true;
                }
                let noblood = t.flags & mf::NO_BLOOD != 0;
                let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.g.attackrange));
                let (x, y, z) = self.hit_point(frac);
                if noblood {
                    self.spawn_puff(x, y, z);
                } else {
                    self.spawn_blood(x, y, z, self.g.la_damage);
                }
                if self.variant_on {
                    self.paint_shot_hit(frac, x, y, z, None);
                }
                if self.g.la_damage != 0 {
                    let st = self.g.shootthing;
                    let d = self.g.la_damage;
                    self.damage_mobj(th, st, st, d);
                }
                false
            }
        }
    }

    /// Shot (§9).
    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let a = fine(angle);
        self.g.shootthing = Some(t1);
        self.g.la_damage = damage;
        let (x, y, z, h) = self.shooter_vals(Some(t1));
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(a)));
        self.g.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.g.attackrange = distance;
        self.g.aimslope = slope;
        self.g.shot_hit_frac = None;
        self.g.shot_angle = angle;
        self.g.shot_origin = (x, y);
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, &mut |g, ic| g.shoot_traverse(ic));
        if self.variant_on && self.g.shot_hit_frac.is_none() {
            self.paint_shot_miss();
        }
        self.g.shot_paint = ShotPaint::None;
    }

    /// Using (§10).
    pub fn use_lines(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        self.g.usething = Some(mo);
        let m = &self.mobjs[mo as usize];
        let a = fine(m.angle);
        let (x1, y1) = (m.x, m.y);
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(a)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(a)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, &mut |g, ic| {
            let InterceptKind::Line(li) = ic.kind else { return true };
            let ut = g.g.usething.unwrap();
            if g.level.lines[li].special == 0 {
                g.line_opening(li);
                if g.g.openrange <= 0 {
                    g.start_sound(Origin::Mobj(ut), sfx::NOWAY);
                    return false;
                }
                return true;
            }
            let (ux, uy) = (g.mobjs[ut as usize].x, g.mobjs[ut as usize].y);
            let side = point_on_line_side(ux, uy, &g.level.lines[li]);
            g.use_special_line(ut, li, side);
            false
        });
    }

    /// Blast (§11).
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage << FRACBITS;
        let (sx, sy) = (self.mobjs[spot as usize].x, self.mobjs[spot as usize].y);
        let (orgx, orgy) = (self.level.bmaporgx, self.level.bmaporgy);
        let yh = sy.wrapping_add(dist).wrapping_sub(orgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(orgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(orgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(orgx) >> MAPBLOCKSHIFT;
        self.g.bombspot = Some(spot);
        self.g.bombsource = source;
        self.g.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, th| {
                    let t = &g.mobjs[th as usize];
                    if t.flags & mf::SHOOTABLE == 0 {
                        return true;
                    }
                    if t.ty == mt::CYBERDEMON || t.ty == mt::SPIDER_MASTERMIND {
                        return true;
                    }
                    let bs = g.g.bombspot.unwrap();
                    let b = &g.mobjs[bs as usize];
                    let dx = t.x.wrapping_sub(b.x).wrapping_abs();
                    let dy = t.y.wrapping_sub(b.y).wrapping_abs();
                    let d = if dx > dy { dx } else { dy };
                    let mut d = d.wrapping_sub(t.radius) >> FRACBITS;
                    if d < 0 {
                        d = 0;
                    }
                    if d >= g.g.bombdamage {
                        return true;
                    }
                    if g.check_sight(th, bs) {
                        let (src, dmg) = (g.g.bombsource, g.g.bombdamage - d);
                        g.damage_mobj(th, Some(bs), src, dmg);
                    }
                    true
                });
            }
        }
    }

    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
        let onfloor = self.mobjs[thing as usize].z == self.mobjs[thing as usize].floorz;
        let (x, y) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
        self.check_position(thing, x, y);
        let m = &mut self.mobjs[thing as usize];
        m.floorz = self.g.tmfloorz;
        m.ceilingz = self.g.tmceilingz;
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
        if self.mobjs[thing as usize].flags & MF_SURRENDERED != 0 {
            return true;
        }
        if self.mobjs[thing as usize].health <= 0 {
            self.set_mobj_state(thing, st::CRUSHED_REMAINS);
            let m = &mut self.mobjs[thing as usize];
            m.flags &= !mf::SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[thing as usize].flags & mf::DROPPED != 0 {
            self.remove_mobj(thing);
            return true;
        }
        if self.mobjs[thing as usize].flags & mf::SHOOTABLE == 0 {
            return true;
        }
        self.g.nofit = true;
        if self.g.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(thing, None, None, 10);
            let m = &self.mobjs[thing as usize];
            let (x, y, z) = (m.x, m.y, m.z.wrapping_add(m.height / 2));
            let mo = self.spawn_mobj(x, y, z, mt::BLOOD);
            let a = self.p_subrandom();
            self.mobjs[mo as usize].momx = a << 12;
            let b = self.p_subrandom();
            self.mobjs[mo as usize].momy = b << 12;
        }
        true
    }

    /// Squeeze check (§12). Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.g.nofit = false;
        self.g.crushchange = crunch;
        let was = self.g.in_change_sector;
        self.g.in_change_sector = true;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, t| g.pit_change_sector(t));
            }
        }
        self.g.in_change_sector = was;
        self.g.nofit
    }
}
