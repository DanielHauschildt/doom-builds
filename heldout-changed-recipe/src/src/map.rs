// Position checks, moves, sliding, shots, use, blasts, squeezing (chapter 05).
use crate::fixed::*;
use crate::game::*;
use crate::maputl::*;
use crate::setup::{MAPBLOCKSHIFT, MAXRADIUS};
use crate::tables::mt;

impl Game {
    fn spechit_add(&mut self, li: usize) {
        let n = self.numspechit;
        if n >= 0 {
            let idx = n as usize;
            if idx < self.spechit.len() {
                self.spechit[idx] = li;
            } else {
                self.spechit.resize(idx, 0);
                self.spechit.push(li);
            }
        }
        self.numspechit = n + 1;
        if self.numspechit > MAXSPECIALCROSS as i32 {
            let addr = 0x01C09C98i32.wrapping_add((li as i32).wrapping_mul(62));
            match self.numspechit {
                9 => self.tmbbox[BOXTOP] = addr,
                10 => self.tmbbox[BOXBOTTOM] = addr,
                11 => self.tmbbox[BOXLEFT] = addr,
                12 => self.tmbbox[BOXRIGHT] = addr,
                13 => self.crushchange = true,
                14 => self.nofit = false,
                _ => {}
            }
        }
    }

    /// P_CheckPosition
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let sec = self.sector_at(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.lvl.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.lvl.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let ox = self.lvl.bmaporgx;
        let oy = self.lvl.bmaporgy;
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, pit_check_thing) {
                    return false;
                }
            }
        }
        let ox = self.lvl.bmaporgx;
        let oy = self.lvl.bmaporgy;
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, pit_check_line) {
                    return false;
                }
            }
        }
        true
    }

    /// P_TryMove
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let (flags, height, z) = {
            let m = &self.mobjs[thing];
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
            if flags & MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(z) > if crate::vanilla() { 24 * FRACUNIT } else { 28 * FRACUNIT } {
                return false;
            }
            if flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT {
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
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit = n.wrapping_sub(1);
                if n == 0 {
                    break;
                }
                if self.numspechit < 0 || self.numspechit as usize >= self.spechit.len() {
                    break;
                }
                let li = self.spechit[self.numspechit as usize];
                let (tx, ty) = (self.mobjs[thing].x, self.mobjs[thing].y);
                let side = point_on_line_side(tx, ty, &self.lvl.lines[li]);
                let oldside = point_on_line_side(oldx, oldy, &self.lvl.lines[li]);
                if side != oldside && self.lvl.lines[li].special != 0 {
                    self.cross_special_line(li, oldside, thing);
                }
            }
        }
        true
    }

    /// P_ThingHeightClip
    fn thing_height_clip(&mut self, thing: MobjId) -> bool {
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

    /// P_ChangeSector: the squeeze check. Returns true if something doesn't fit.
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.lvl.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, pit_change_sector);
            }
        }
        self.nofit
    }

    /// P_TeleportMove
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let sec = self.sector_at(x, y);
        self.ceilingline = None;
        self.tmfloorz = self.lvl.sectors[sec].floorheight;
        self.tmdropoffz = self.tmfloorz;
        self.tmceilingz = self.lvl.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
        let ox = self.lvl.bmaporgx;
        let oy = self.lvl.bmaporgy;
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, pit_stomp_thing) {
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

    /// P_SlideMove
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
                let m = &self.mobjs[mo];
                (m.x, m.y, m.radius, m.momx, m.momy)
            };
            let (leadx, trailx) = if momx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if momy > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, ptr_slide_traverse);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), PT_ADDLINES, ptr_slide_traverse);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), PT_ADDLINES, ptr_slide_traverse);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let (momx, momy, x, y) = {
                    let m = &self.mobjs[mo];
                    (m.momx, m.momy, m.x, m.y)
                };
                let newx = fixed_mul(momx, self.bestslidefrac);
                let newy = fixed_mul(momy, self.bestslidefrac);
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
            let (momx, momy) = (self.mobjs[mo].momx, self.mobjs[mo].momy);
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            let bl = self.bestslideline.unwrap();
            self.hit_slide_line(bl);
            {
                let m = &mut self.mobjs[mo];
                m.momx = self.tmxmove;
                m.momy = self.tmymove;
            }
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            if self.try_move(mo, x.wrapping_add(self.tmxmove), y.wrapping_add(self.tmymove)) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let (x, y, momx, momy) = {
            let m = &self.mobjs[mo];
            (m.x, m.y, m.momx, m.momy)
        };
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    fn hit_slide_line(&mut self, li: usize) {
        let ld = self.lvl.lines[li];
        if ld.slopetype == SlopeType::Horizontal {
            self.tmymove = 0;
            return;
        }
        if ld.slopetype == SlopeType::Vertical {
            self.tmxmove = 0;
            return;
        }
        let sm = self.slidemo.unwrap();
        let side = point_on_line_side(self.mobjs[sm].x, self.mobjs[sm].y, &ld);
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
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
        let movelen = approx_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    /// P_AimLineAttack. `t1` None acts as an object of height 0 at 0,0,0.
    pub fn aim_line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let an = fine(angle);
        self.shootthing = t1;
        let (x, y, z, h) = match t1 {
            Some(t) => {
                let m = &self.mobjs[t];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, ptr_aim_traverse);
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    /// P_LineAttack
    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = fine(angle);
        self.shootthing = Some(t1);
        self.la_damage = damage;
        let (x, y, z, h) = {
            let m = &self.mobjs[t1];
            (m.x, m.y, m.z, m.height)
        };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, ptr_shoot_traverse);
    }

    /// P_UseLines
    pub fn use_lines(&mut self, player: usize) {
        let mo = self.players[player].mo.unwrap();
        self.usething = Some(mo);
        let (x1, y1, a) = {
            let m = &self.mobjs[mo];
            (m.x, m.y, m.angle)
        };
        let an = fine(a);
        let x2 = x1.wrapping_add(64i32.wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add(64i32.wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, ptr_use_traverse);
    }

    /// P_RadiusAttack
    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = if crate::vanilla() { damage.wrapping_shl(FRACBITS as u32).wrapping_add(crate::setup::MAXRADIUS) } else { damage.wrapping_shl(FRACBITS as u32) };
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let ox = self.lvl.bmaporgx;
        let oy = self.lvl.bmaporgy;
        let yh = (sy.wrapping_add(dist).wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let yl = (sy.wrapping_sub(dist).wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let xh = (sx.wrapping_add(dist).wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let xl = (sx.wrapping_sub(dist).wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, pit_radius_attack);
            }
        }
    }
}

fn pit_check_thing(g: &mut Game, thing: MobjId) -> bool {
    let tm = match g.tmthing {
        Some(t) => t,
        None => return true,
    };
    let (tflags, tx, ty, tr, ttype) = {
        let m = &g.mobjs[thing];
        (m.flags, m.x, m.y, m.radius, m.type_)
    };
    if tflags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
        return true;
    }
    let blockdist = tr.wrapping_add(g.mobjs[tm].radius);
    if (tx.wrapping_sub(g.tmx)).wrapping_abs() >= blockdist || (ty.wrapping_sub(g.tmy)).wrapping_abs() >= blockdist {
        return true;
    }
    if thing == tm {
        return true;
    }
    let tmflags_now = g.mobjs[tm].flags;
    if tmflags_now & MF_SKULLFLY != 0 {
        let dmg = g.mobjs[tm].type_;
        let damage = ((g.rng.p_random() % 8) + 1) * g.info.mobjinfo[dmg].damage;
        g.damage_mobj(thing, Some(tm), Some(tm), damage);
        // the checked object may have changed during the damage
        let cur = g.tmthing.unwrap_or(tm);
        {
            let m = &mut g.mobjs[cur];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let ss = g.info.mobjinfo[g.mobjs[cur].type_].spawnstate;
        g.set_mobj_state(cur, ss);
        return false;
    }
    if tmflags_now & MF_MISSILE != 0 {
        let (mz, mh, mtarget, mtype) = {
            let m = &g.mobjs[tm];
            (m.z, m.height, m.target, m.type_)
        };
        let (oz, oh) = (g.mobjs[thing].z, g.mobjs[thing].height);
        if mz > oz.wrapping_add(oh) {
            return true;
        }
        if mz.wrapping_add(mh) < oz {
            return true;
        }
        if let Some(tgt) = mtarget {
            let tt = g.mobjs[tgt].type_;
            if tt == ttype || (tt == mt::HELL_KNIGHT && ttype == mt::BARON) || (tt == mt::BARON && ttype == mt::HELL_KNIGHT) {
                if thing == tgt {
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
        let damage = ((g.rng.p_random() % if crate::vanilla() { 8 } else { 6 }) + 1) * g.info.mobjinfo[mtype].damage;
        g.damage_mobj(thing, Some(tm), mtarget, damage);
        return false;
    }
    if tflags & MF_SPECIAL != 0 {
        let solid = tflags & MF_SOLID;
        if g.tmflags & MF_PICKUP != 0 {
            g.touch_special_thing(thing, tm);
        }
        return solid == 0;
    }
    tflags & MF_SOLID == 0
}

fn pit_check_line(g: &mut Game, li: usize) -> bool {
    let ld = g.lvl.lines[li];
    if g.tmbbox[BOXRIGHT] <= ld.bbox[BOXLEFT] || g.tmbbox[BOXLEFT] >= ld.bbox[BOXRIGHT] || g.tmbbox[BOXTOP] <= ld.bbox[BOXBOTTOM] || g.tmbbox[BOXBOTTOM] >= ld.bbox[BOXTOP] {
        return true;
    }
    if box_on_line_side(&g.tmbbox, &ld) != -1 {
        return true;
    }
    if ld.backsector.is_none() {
        return false;
    }
    let tm = g.tmthing.unwrap();
    if g.mobjs[tm].flags & MF_MISSILE == 0 {
        if ld.flags & ML_BLOCKING != 0 {
            return false;
        }
        if g.mobjs[tm].player.is_none() && ld.flags & ML_BLOCKMONSTERS != 0 {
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
    if ld.special != 0 {
        g.spechit_add(li);
    }
    true
}

fn pit_change_sector(g: &mut Game, thing: MobjId) -> bool {
    if g.thing_height_clip(thing) {
        return true;
    }
    if g.mobjs[thing].health <= 0 {
        g.set_mobj_state(thing, crate::tables::st::CRUSHED_REMAINS);
        if g.version != Version::V12 {
            g.mobjs[thing].flags &= !MF_SOLID;
        }
        g.mobjs[thing].height = 0;
        g.mobjs[thing].radius = 0;
        return true;
    }
    if g.mobjs[thing].flags & MF_DROPPED != 0 {
        g.remove_mobj(thing);
        return true;
    }
    if g.mobjs[thing].flags & MF_SHOOTABLE == 0 {
        return true;
    }
    g.nofit = true;
    if g.crushchange && (g.leveltime & 3) == 0 {
        g.damage_mobj(thing, None, None, 10);
        let (x, y, z, h) = {
            let m = &g.mobjs[thing];
            (m.x, m.y, m.z, m.height)
        };
        let mo = g.spawn_mobj(x, y, z.wrapping_add(h / 2), mt::BLOOD);
        let a = g.rng.p_subrandom();
        g.mobjs[mo].momx = a << 12;
        let b = g.rng.p_subrandom();
        g.mobjs[mo].momy = b << 12;
    }
    true
}

fn pit_stomp_thing(g: &mut Game, thing: MobjId) -> bool {
    let tm = g.tmthing.unwrap();
    if g.mobjs[thing].flags & MF_SHOOTABLE == 0 {
        return true;
    }
    let blockdist = g.mobjs[thing].radius.wrapping_add(g.mobjs[tm].radius);
    if (g.mobjs[thing].x.wrapping_sub(g.tmx)).wrapping_abs() >= blockdist || (g.mobjs[thing].y.wrapping_sub(g.tmy)).wrapping_abs() >= blockdist {
        return true;
    }
    if thing == tm {
        return true;
    }
    if g.mobjs[tm].player.is_none() && g.gamemap != 30 {
        return false;
    }
    g.damage_mobj(thing, Some(tm), Some(tm), 10000);
    true
}

fn ptr_slide_traverse(g: &mut Game, ic: &Intercept) -> bool {
    let li = ic.line;
    let sm = g.slidemo.unwrap();
    let ld = g.lvl.lines[li];
    let blocking;
    if ld.flags & ML_TWOSIDED == 0 {
        if point_on_line_side(g.mobjs[sm].x, g.mobjs[sm].y, &ld) != 0 {
            return true;
        }
        blocking = true;
    } else {
        g.line_opening(li);
        let (z, h) = (g.mobjs[sm].z, g.mobjs[sm].height);
        blocking = g.openrange < h || g.opentop.wrapping_sub(z) < h || g.openbottom.wrapping_sub(z) > if crate::vanilla() { 24 * FRACUNIT } else { 28 * FRACUNIT };
    }
    if !blocking {
        return true;
    }
    if ic.frac < g.bestslidefrac {
        g.secondslidefrac = g.bestslidefrac;
        g.secondslideline = g.bestslideline;
        g.bestslidefrac = ic.frac;
        g.bestslideline = Some(li);
    }
    false
}

fn ptr_aim_traverse(g: &mut Game, ic: &Intercept) -> bool {
    if ic.isaline {
        let li = ic.line;
        let ld = g.lvl.lines[li];
        if ld.flags & ML_TWOSIDED == 0 {
            return false;
        }
        g.line_opening(li);
        if g.openbottom >= g.opentop {
            return false;
        }
        let dist = fixed_mul(g.attackrange, ic.frac);
        let (fdiff, cdiff) = match ld.backsector {
            None => (true, true),
            Some(b) => {
                let f = &g.lvl.sectors[ld.frontsector];
                let bk = &g.lvl.sectors[b];
                (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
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
        return true;
    }
    let th = ic.thing;
    if Some(th) == g.shootthing {
        return true;
    }
    if g.mobjs[th].flags & MF_SHOOTABLE == 0 {
        return true;
    }
    let dist = fixed_mul(g.attackrange, ic.frac);
    let (z, h) = (g.mobjs[th].z, g.mobjs[th].height);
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

fn ptr_shoot_traverse(g: &mut Game, ic: &Intercept) -> bool {
    let shooter = g.shootthing.unwrap();
    if ic.isaline {
        let li = ic.line;
        if g.lvl.lines[li].special != 0 {
            g.shoot_special_line(shooter, li);
        }
        let ld = g.lvl.lines[li];
        let mut hit = false;
        if ld.flags & ML_TWOSIDED == 0 {
            hit = true;
        } else {
            g.line_opening(li);
            let dist = fixed_mul(g.attackrange, ic.frac);
            let (fdiff, cdiff) = match ld.backsector {
                None => (true, true),
                Some(b) => {
                    let f = &g.lvl.sectors[ld.frontsector];
                    let bk = &g.lvl.sectors[b];
                    (f.floorheight != bk.floorheight, f.ceilingheight != bk.ceilingheight)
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
        let x = g.trace.0.wrapping_add(fixed_mul(g.trace.2, frac));
        let y = g.trace.1.wrapping_add(fixed_mul(g.trace.3, frac));
        let z = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
        let fs = ld.frontsector;
        if g.lvl.sectors[fs].ceilingpic == g.skyflatnum {
            if z > g.lvl.sectors[fs].ceilingheight {
                return false;
            }
            if let Some(b) = ld.backsector {
                if g.lvl.sectors[b].ceilingpic == g.skyflatnum {
                    return false;
                }
            }
        }
        g.spawn_puff(x, y, z);
        return false;
    }
    let th = ic.thing;
    if th == shooter {
        return true;
    }
    if g.mobjs[th].flags & MF_SHOOTABLE == 0 {
        return true;
    }
    let dist = fixed_mul(g.attackrange, ic.frac);
    let (z, h) = (g.mobjs[th].z, g.mobjs[th].height);
    let thingtopslope = fixed_div(z.wrapping_add(h).wrapping_sub(g.shootz), dist);
    if thingtopslope < g.aimslope {
        return true;
    }
    let thingbottomslope = fixed_div(z.wrapping_sub(g.shootz), dist);
    if thingbottomslope > g.aimslope {
        return true;
    }
    let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, g.attackrange));
    let x = g.trace.0.wrapping_add(fixed_mul(g.trace.2, frac));
    let y = g.trace.1.wrapping_add(fixed_mul(g.trace.3, frac));
    let z = g.shootz.wrapping_add(fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange)));
    if g.mobjs[th].flags & MF_NOBLOOD != 0 {
        g.spawn_puff(x, y, z);
    } else {
        let d = g.la_damage;
        g.spawn_blood(x, y, z, d);
    }
    if g.la_damage != 0 {
        let d = g.la_damage;
        g.damage_mobj(th, Some(shooter), Some(shooter), d);
    }
    false
}

fn ptr_use_traverse(g: &mut Game, ic: &Intercept) -> bool {
    let li = ic.line;
    let ut = g.usething.unwrap();
    if g.lvl.lines[li].special == 0 {
        g.line_opening(li);
        if g.openrange <= 0 {
            g.start_sound(SoundOrigin::Mobj(ut), crate::tables::sfx::NOWAY);
            return false;
        }
        return true;
    }
    let side = if point_on_line_side(g.mobjs[ut].x, g.mobjs[ut].y, &g.lvl.lines[li]) == 1 { 1 } else { 0 };
    g.use_special_line(ut, li, side);
    false
}

fn pit_radius_attack(g: &mut Game, thing: MobjId) -> bool {
    let m = &g.mobjs[thing];
    if m.flags & MF_SHOOTABLE == 0 {
        return true;
    }
    if m.type_ == mt::CYBERDEMON || m.type_ == mt::SPIDER_MASTERMIND {
        return true;
    }
    let spot = g.bombspot;
    let dx = (m.x.wrapping_sub(g.mobjs[spot].x)).wrapping_abs();
    let dy = (m.y.wrapping_sub(g.mobjs[spot].y)).wrapping_abs();
    let mut dist = if dx > dy { dx } else { dy };
    dist = (dist.wrapping_sub(m.radius)) >> FRACBITS;
    if dist < 0 {
        dist = 0;
    }
    if dist >= g.bombdamage {
        return true;
    }
    if g.check_sight(thing, spot) {
        let d = g.bombdamage - dist;
        let src = g.bombsource;
        g.damage_mobj(thing, Some(spot), src, d);
    }
    true
}
