//! Chapter 05 §3 to §12: position check, moves, teleport placement, sliding, use, blasts, squeeze.
use super::level::*;
use super::maputil::*;
use super::*;

pub const MAXRADIUS: Fixed = 32 * FRACUNIT;

impl Game {
    fn pit_check_thing(&mut self, thing: MobjId) -> bool {
        let tmid = self.g.tmthing.unwrap();
        let (tflags, tx, ty, tr, tz, th, ttype) = {
            let t = &self.mobjs[thing as usize];
            (t.flags, t.x, t.y, t.radius, t.z, t.height, t.type_)
        };
        if tflags & (mf::SOLID | mf::PICKUP | mf::SHOOTABLE) == 0 {
            return true;
        }
        let tm = &self.mobjs[tmid as usize];
        let blockdist = tr.wrapping_add(tm.radius);
        if (tx.wrapping_sub(self.g.tmx)).wrapping_abs() >= blockdist || (ty.wrapping_sub(self.g.tmy)).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tmid {
            return true;
        }
        let tmflags_now = tm.flags;
        if tmflags_now & mf::MISSILE != 0 {
            let (mz, mh, mtarget) = (tm.z, tm.height, tm.target);
            if mz > tz.wrapping_add(th) {
                return true;
            }
            if mz.wrapping_add(mh) < tz {
                return true;
            }
            if let Some(src) = mtarget {
                let stype = self.mobjs[src as usize].type_;
                if stype == ttype
                    || (stype == mt::HELL_KNIGHT && ttype == mt::BARON)
                    || (stype == mt::BARON && ttype == mt::HELL_KNIGHT)
                {
                    if thing == src {
                        return true;
                    }
                    if ttype != mt::PLAYER {
                        return false;
                    }
                }
            }
            if tflags & mf::SHOOTABLE == 0 {
                return tflags & mf::SOLID == 0;
            }
            let damage = ((self.rng.p_random() % 8) + 1) * self.mobjinfo[self.mobjs[tmid as usize].type_].damage;
            let src = self.mobjs[tmid as usize].target;
            self.damage_mobj_ex(thing, Some(tmid), src, damage, true);
            return false;
        }
        // racers that overlap at the start of a move don't block each other
        if tm.racer.is_some() && self.mobjs[thing as usize].racer.is_some() {
            let bd = blockdist;
            if (tx.wrapping_sub(tm.x)).wrapping_abs() < bd && (ty.wrapping_sub(tm.y)).wrapping_abs() < bd {
                return true;
            }
        }
        if tflags & mf::PICKUP != 0 {
            let solid = tflags & mf::SOLID != 0;
            if self.g.tmflags & mf::PICKS_UP_ITEMS != 0 && !self.g.test_only {
                self.touch_special_thing(thing, tmid);
            }
            return !solid;
        }
        if tflags & mf::SOLID != 0 {
            if self.mobjs[thing as usize].racer.is_some() && self.g.blocking_racer.is_none() {
                self.g.blocking_racer = Some(thing);
            }
            return false;
        }
        true
    }

    fn pit_check_line(&mut self, li: usize) -> bool {
        let ld = &self.level.lines[li];
        let b = self.g.tmbbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT] || b[BOXLEFT] >= ld.bbox[BOXRIGHT] || b[BOXTOP] <= ld.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= ld.bbox[BOXTOP] {
            return true;
        }
        if box_on_line_side(&b, ld) != -1 {
            return true;
        }
        if ld.sidenum[1] == -1 {
            return false;
        }
        let tm = &self.mobjs[self.g.tmthing.unwrap() as usize];
        if tm.flags & mf::MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player.is_none() && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = ld.special;
        self.line_opening(li);
        if self.g.opentop < self.g.tmceilingz {
            self.g.tmceilingz = self.g.opentop;
            self.g.ceilingline = Some(li);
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
            self.g.spechit[n] = li;
            self.g.numspechit = n as i32 + 1;
            if self.g.numspechit > 8 {
                let v = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(li as i32));
                match self.g.numspechit {
                    9 => self.g.tmbbox[BOXTOP] = v,
                    10 => self.g.tmbbox[BOXBOTTOM] = v,
                    11 => self.g.tmbbox[BOXLEFT] = v,
                    12 => self.g.tmbbox[BOXRIGHT] = v,
                    13 => self.g.crushchange = true,
                    14 => self.g.nofit = false,
                    _ => {}
                }
            }
        }
        true
    }

    /// §3 position check
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = {
            let t = &self.mobjs[thing as usize];
            (t.flags, t.radius)
        };
        self.g.tmthing = Some(thing);
        self.g.tmflags = flags;
        self.g.tmx = x;
        self.g.tmy = y;
        self.g.tmbbox = [y.wrapping_add(radius), y.wrapping_sub(radius), x.wrapping_sub(radius), x.wrapping_add(radius)];
        let sec = self.level.sector_at(x, y);
        self.g.ceilingline = None;
        self.g.tmfloorz = self.level.sectors[sec].floorheight;
        self.g.tmdropoffz = self.g.tmfloorz;
        self.g.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.g.validcount += 1;
        self.g.numspechit = 0;
        self.g.blocking_racer = None;
        if flags & mf::NO_CLIPPING != 0 {
            return true;
        }
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        let b = self.g.tmbbox;
        let xl = (b[BOXLEFT].wrapping_sub(orgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (b[BOXRIGHT].wrapping_sub(orgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (b[BOXBOTTOM].wrapping_sub(orgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (b[BOXTOP].wrapping_sub(orgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, &mut |g, id| g.pit_check_thing(id)) {
                    return false;
                }
            }
        }
        let xl = (b[BOXLEFT].wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        let xh = (b[BOXRIGHT].wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        let yl = (b[BOXBOTTOM].wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        let yh = (b[BOXTOP].wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, &mut |g, li| g.pit_check_line(li)) {
                    return false;
                }
            }
        }
        true
    }

    /// §4 attempt to move
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.g.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let (flags, height, z) = {
            let t = &self.mobjs[thing as usize];
            (t.flags, t.height, t.z)
        };
        if flags & mf::NO_CLIPPING == 0 {
            if self.g.tmceilingz.wrapping_sub(self.g.tmfloorz) < height {
                return false;
            }
            self.g.floatok = true;
            if flags & mf::TELEPORTING == 0 && self.g.tmceilingz.wrapping_sub(z) < height {
                return false;
            }
            if flags & mf::TELEPORTING == 0 && self.g.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT {
                return false;
            }
            if flags & (mf::CROSSES_LEDGES | mf::FLOATS) == 0 && self.g.tmfloorz.wrapping_sub(self.g.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = {
            let t = &mut self.mobjs[thing as usize];
            let o = (t.x, t.y);
            t.floorz = self.g.tmfloorz;
            t.ceilingz = self.g.tmceilingz;
            t.x = x;
            t.y = y;
            o
        };
        self.set_thing_position(thing);
        if flags & (mf::TELEPORTING | mf::NO_CLIPPING) == 0 {
            loop {
                if self.g.numspechit <= 0 {
                    self.g.numspechit = -1;
                    break;
                }
                self.g.numspechit -= 1;
                let li = self.g.spechit[self.g.numspechit as usize];
                let (nx, ny) = {
                    let t = &self.mobjs[thing as usize];
                    (t.x, t.y)
                };
                let side = point_on_line_side(nx, ny, &self.level.lines[li]);
                let oldside = point_on_line_side(oldx, oldy, &self.level.lines[li]);
                if side != oldside && self.level.lines[li].special != 0 {
                    self.cross_special_line(li, oldside, thing);
                }
            }
        }
        true
    }

    /// §5 teleport placement
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = {
            let t = &self.mobjs[thing as usize];
            (t.flags, t.radius)
        };
        self.g.tmthing = Some(thing);
        self.g.tmflags = flags;
        self.g.tmx = x;
        self.g.tmy = y;
        self.g.tmbbox = [y.wrapping_add(radius), y.wrapping_sub(radius), x.wrapping_sub(radius), x.wrapping_add(radius)];
        let sec = self.level.sector_at(x, y);
        self.g.ceilingline = None;
        self.g.tmfloorz = self.level.sectors[sec].floorheight;
        self.g.tmdropoffz = self.g.tmfloorz;
        self.g.tmceilingz = self.level.sectors[sec].ceilingheight;
        self.g.validcount += 1;
        self.g.numspechit = 0;
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        let b = self.g.tmbbox;
        let xl = (b[BOXLEFT].wrapping_sub(orgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (b[BOXRIGHT].wrapping_sub(orgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (b[BOXBOTTOM].wrapping_sub(orgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (b[BOXTOP].wrapping_sub(orgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let ok = self.block_things_iterator(bx, by, &mut |g, id| {
                    let t = &g.mobjs[id as usize];
                    if t.flags & mf::SHOOTABLE == 0 {
                        return true;
                    }
                    let tm = &g.mobjs[thing as usize];
                    let blockdist = t.radius.wrapping_add(tm.radius);
                    if (t.x.wrapping_sub(g.g.tmx)).wrapping_abs() >= blockdist || (t.y.wrapping_sub(g.g.tmy)).wrapping_abs() >= blockdist {
                        return true;
                    }
                    if id == thing {
                        return true;
                    }
                    if tm.player.is_none() && g.gamemap != 30 {
                        return false;
                    }
                    g.damage_mobj(id, Some(thing), Some(thing), 10000);
                    true
                });
                if !ok {
                    return false;
                }
            }
        }
        self.unset_thing_position(thing);
        {
            let t = &mut self.mobjs[thing as usize];
            t.floorz = self.g.tmfloorz;
            t.ceilingz = self.g.tmceilingz;
            t.x = x;
            t.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    /// §6 sliding
    pub fn slide_move(&mut self, mo: MobjId) {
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
            let mut best: (Fixed, Option<usize>) = (FRACUNIT + 1, None);
            for (sx, sy) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                let mut f = |g: &mut Game, ic: &Intercept, _t: &DivLine| -> bool {
                    let li = match ic.kind {
                        InterceptKind::Line(l) => l,
                        _ => return true,
                    };
                    let (mx, my, mz, mh) = {
                        let m = &g.mobjs[mo as usize];
                        (m.x, m.y, m.z, m.height)
                    };
                    let blocking = if g.level.lines[li].flags & ML_TWOSIDED == 0 {
                        if point_on_line_side(mx, my, &g.level.lines[li]) != 0 {
                            return true;
                        }
                        true
                    } else {
                        g.line_opening(li);
                        g.g.openrange < mh || g.g.opentop.wrapping_sub(mz) < mh || g.g.openbottom.wrapping_sub(mz) > 24 * FRACUNIT
                    };
                    if !blocking {
                        return true;
                    }
                    if ic.frac < best.0 {
                        best = (ic.frac, Some(li));
                    }
                    false
                };
                self.path_traverse(sx, sy, sx.wrapping_add(momx), sy.wrapping_add(momy), true, false, &mut f);
            }
            if best.0 == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            let mut frac = best.0 - 0x800;
            if frac > 0 {
                let newx = fixed_mul(momx, frac);
                let newy = fixed_mul(momy, frac);
                let (x, y) = {
                    let m = &self.mobjs[mo as usize];
                    (m.x, m.y)
                };
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
                    self.stairstep(mo);
                    return;
                }
            }
            frac = FRACUNIT - (frac + 0x800);
            if frac > FRACUNIT {
                frac = FRACUNIT;
            }
            if frac <= 0 {
                return;
            }
            let (momx, momy) = {
                let m = &self.mobjs[mo as usize];
                (m.momx, m.momy)
            };
            let mut tmxmove = fixed_mul(momx, frac);
            let mut tmymove = fixed_mul(momy, frac);
            let li = best.1.unwrap();
            let l = &self.level.lines[li];
            match l.slopetype {
                Slope::Horizontal => tmymove = 0,
                Slope::Vertical => tmxmove = 0,
                _ => {
                    let m = &self.mobjs[mo as usize];
                    let side = point_on_line_side(m.x, m.y, l);
                    let mut lineangle = point_to_angle2(0, 0, l.dx, l.dy);
                    if side == 1 {
                        lineangle = lineangle.wrapping_add(ANG180);
                    }
                    let moveangle = point_to_angle2(0, 0, tmxmove, tmymove);
                    let mut deltaangle = moveangle.wrapping_sub(lineangle);
                    if deltaangle > ANG180 {
                        deltaangle = deltaangle.wrapping_add(ANG180);
                    }
                    let la = (lineangle >> ANGLETOFINESHIFT) as usize;
                    let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
                    let movelen = approx_distance(tmxmove, tmymove);
                    let newlen = fixed_mul(movelen, finecosine(da));
                    tmxmove = fixed_mul(newlen, finecosine(la));
                    tmymove = fixed_mul(newlen, finesine(la));
                }
            }
            {
                let m = &mut self.mobjs[mo as usize];
                m.momx = tmxmove;
                m.momy = tmymove;
            }
            let (x, y) = {
                let m = &self.mobjs[mo as usize];
                (m.x, m.y)
            };
            if self.try_move(mo, x.wrapping_add(tmxmove), y.wrapping_add(tmymove)) {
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
            let (x, y) = {
                let m = &self.mobjs[mo as usize];
                (m.x, m.y)
            };
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    /// §10 using
    pub fn use_lines(&mut self, pnum: usize) {
        let mo = match self.players[pnum].mo {
            Some(m) => m,
            None => return,
        };
        let (x1, y1, angle) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.angle)
        };
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let x2 = x1.wrapping_add(64 * finecosine(an));
        let y2 = y1.wrapping_add(64 * finesine(an));
        let mut f = |g: &mut Game, ic: &Intercept, _t: &DivLine| -> bool {
            let li = match ic.kind {
                InterceptKind::Line(l) => l,
                _ => return true,
            };
            if g.level.lines[li].special == 0 {
                g.line_opening(li);
                if g.g.openrange <= 0 {
                    g.start_sound(Some(mo), sfx::NOWAY);
                    return false;
                }
                return true;
            }
            let m = &g.mobjs[mo as usize];
            let side = point_on_line_side(m.x, m.y, &g.level.lines[li]);
            g.use_special_line(mo, li, side);
            false
        };
        self.path_traverse(x1, y1, x2, y2, true, false, &mut f);
    }

    /// §11 blast
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let (sx, sy) = {
            let m = &self.mobjs[spot as usize];
            (m.x, m.y)
        };
        let dist = (damage + (MAXRADIUS >> FRACBITS)) << FRACBITS;
        let _ = dist;
        let d = damage << FRACBITS;
        let orgx = self.level.bmaporgx;
        let orgy = self.level.bmaporgy;
        let yh = (sy.wrapping_add(d).wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        let yl = (sy.wrapping_sub(d).wrapping_sub(orgy)) >> MAPBLOCKSHIFT;
        let xh = (sx.wrapping_add(d).wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        let xl = (sx.wrapping_sub(d).wrapping_sub(orgx)) >> MAPBLOCKSHIFT;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, &mut |g, id| {
                    let t = &g.mobjs[id as usize];
                    if t.flags & mf::SHOOTABLE == 0 {
                        return true;
                    }
                    if t.type_ == mt::CYBERDEMON || t.type_ == mt::SPIDER_MASTERMIND {
                        return true;
                    }
                    let s = &g.mobjs[spot as usize];
                    let dx = (t.x.wrapping_sub(s.x)).wrapping_abs();
                    let dy = (t.y.wrapping_sub(s.y)).wrapping_abs();
                    let mut dist = dx.max(dy);
                    dist = (dist.wrapping_sub(t.radius)) >> FRACBITS;
                    if dist < 0 {
                        dist = 0;
                    }
                    if dist >= damage {
                        return true;
                    }
                    if g.check_sight(id, spot) {
                        g.damage_mobj(id, Some(spot), source, damage - dist);
                    }
                    true
                });
            }
        }
    }

    /// §12 squeeze check. Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.g.nofit = false;
        self.g.crushchange = crunch;
        let bb = self.level.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, &mut |g, id| {
                    g.pit_change_sector(id);
                    true
                });
            }
        }
        self.g.nofit
    }

    fn pit_change_sector(&mut self, id: MobjId) {
        // height clip
        let onfloor = {
            let m = &self.mobjs[id as usize];
            m.z == m.floorz
        };
        let (x, y) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y)
        };
        self.check_position(id, x, y);
        {
            let (fz, cz) = (self.g.tmfloorz, self.g.tmceilingz);
            let m = &mut self.mobjs[id as usize];
            m.floorz = fz;
            m.ceilingz = cz;
            if onfloor {
                m.z = m.floorz;
            } else if m.z.wrapping_add(m.height) > m.ceilingz {
                m.z = m.ceilingz.wrapping_sub(m.height);
            }
            if m.ceilingz.wrapping_sub(m.floorz) >= m.height {
                return;
            }
        }
        let (health, flags) = {
            let m = &self.mobjs[id as usize];
            (m.health, m.flags)
        };
        if health <= 0 {
            self.set_mobj_state(id, crate::game::mobj::S_GIBS);
            let m = &mut self.mobjs[id as usize];
            m.flags &= !mf::SOLID;
            m.height = 0;
            m.radius = 0;
            return;
        }
        if flags & mf::DROPPED != 0 {
            self.remove_mobj(id);
            return;
        }
        if flags & mf::SHOOTABLE == 0 {
            return;
        }
        self.g.nofit = true;
        if self.g.crushchange && self.leveltime & 3 == 0 {
            self.damage_mobj(id, None, None, 10);
            let (x, y, z, h) = {
                let m = &self.mobjs[id as usize];
                (m.x, m.y, m.z, m.height)
            };
            let mo = self.spawn_mobj(x, y, z.wrapping_add(h / 2), mt::BLOOD);
            let a = self.rng.spread(12);
            self.mobjs[mo as usize].momx = a;
            let b = self.rng.spread(12);
            self.mobjs[mo as usize].momy = b;
        }
    }
}
