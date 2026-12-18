// p_map.c
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::maputl::*;
use crate::tables::*;

impl Game {
    fn pit_check_line(g: &mut Game, ld: usize) -> bool {
        let l = g.lv.lines[ld];
        let b = g.tmbbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if box_on_line_side(&b, &l) != -1 {
            return true;
        }
        if l.backsector.is_none() {
            return false;
        }
        let tm = &g.mobjs[g.tmthing];
        if tm.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 { return false; }
            if tm.player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 { return false; }
        }
        g.line_opening(ld);
        if g.opentop < g.tmceilingz {
            g.tmceilingz = g.opentop;
            g.ceilingline = Some(ld);
        }
        if g.openbottom > g.tmfloorz { g.tmfloorz = g.openbottom; }
        if g.lowfloor < g.tmdropoffz { g.tmdropoffz = g.lowfloor; }
        if l.special != 0 {
            g.spechit.push(ld);
        }
        true
    }

    fn pit_check_thing(g: &mut Game, thing: MobjId) -> bool {
        let tmthing = g.tmthing;
        let th = &g.mobjs[thing];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = &g.mobjs[tmthing];
        let blockdist = th.radius + tm.radius;
        if (th.x.wrapping_sub(g.tmx)).wrapping_abs() >= blockdist || (th.y.wrapping_sub(g.tmy)).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == tmthing {
            return true;
        }
        if tm.flags & MF_SKULLFLY != 0 {
            let dmg = g.mobjinfo[tm.type_].damage;
            let damage = ((g.p_random() % 8) + 1) * dmg;
            g.p_damage_mobj(thing, Some(tmthing), Some(tmthing), damage);
            let m = &mut g.mobjs[tmthing];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0; m.momy = 0; m.momz = 0;
            let ss = g.mobjinfo[m.type_].spawnstate;
            g.p_set_mobj_state(tmthing, ss);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > th.z + th.height { return true; }
            if tm.z + tm.height < th.z { return true; }
            if let Some(t) = tm.target {
                let tt = g.mobjs[t].type_;
                if tt == th.type_ || (tt == MT_KNIGHT && th.type_ == MT_BRUISER) || (tt == MT_BRUISER && th.type_ == MT_KNIGHT) {
                    if thing == t { return true; }
                    if th.type_ != MT_PLAYER { return false; }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 {
                return th.flags & MF_SOLID == 0;
            }
            let dmg = g.mobjinfo[tm.type_].damage;
            let target = tm.target;
            let damage = ((g.p_random() % 8) + 1) * dmg;
            g.p_damage_mobj(thing, Some(tmthing), target, damage);
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if g.tmflags & MF_PICKUP != 0 {
                g.p_touch_special_thing(thing, tmthing);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    pub fn p_check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y.wrapping_add(r);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(r);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(r);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(r);
        let ss = self.point_in_subsector(x, y);
        let sec = &self.lv.sectors[self.lv.subsectors[ss].sector];
        self.ceilingline = None;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.spechit.clear();
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(ox).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(ox).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(oy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(oy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, Game::pit_check_thing) { return false; }
            }
        }
        let xl = (self.tmbbox[BOXLEFT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT].wrapping_sub(ox)) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP].wrapping_sub(oy)) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, Game::pit_check_line) { return false; }
            }
        }
        true
    }

    pub fn p_try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.p_check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing];
        if m.flags & MF_NOCLIP == 0 {
            if self.tmceilingz - self.tmfloorz < m.height { return false; }
            self.floatok = true;
            if m.flags & MF_TELEPORT == 0 && self.tmceilingz - m.z < m.height { return false; }
            if m.flags & MF_TELEPORT == 0 && self.tmfloorz - m.z > 24 * FRACUNIT { return false; }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz - self.tmdropoffz > 24 * FRACUNIT { return false; }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy) = (self.mobjs[thing].x, self.mobjs[thing].y);
        {
            let m = &mut self.mobjs[thing];
            m.floorz = self.tmfloorz;
            m.ceilingz = self.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            while let Some(ld) = self.spechit.pop() {
                let l = self.lv.lines[ld];
                let side = point_on_line_side(self.mobjs[thing].x, self.mobjs[thing].y, &l);
                let oldside = point_on_line_side(oldx, oldy, &l);
                if side != oldside && l.special != 0 {
                    self.p_cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    pub fn p_thing_height_clip(&mut self, thing: MobjId) -> bool {
        let onfloor = self.mobjs[thing].z == self.mobjs[thing].floorz;
        let (x, y) = (self.mobjs[thing].x, self.mobjs[thing].y);
        self.p_check_position(thing, x, y);
        let m = &mut self.mobjs[thing];
        m.floorz = self.tmfloorz;
        m.ceilingz = self.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z + m.height > m.ceilingz {
            m.z = m.ceilingz - m.height;
        }
        m.ceilingz - m.floorz >= m.height
    }

    fn p_hit_slide_line(&mut self, ld: usize) {
        let l = self.lv.lines[ld];
        if l.slopetype == SlopeType::Horizontal {
            self.tmymove = 0;
            return;
        }
        if l.slopetype == SlopeType::Vertical {
            self.tmxmove = 0;
            return;
        }
        let sm = &self.mobjs[self.slidemo];
        let side = point_on_line_side(sm.x, sm.y, &l);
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
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    fn ptr_slide_traverse(g: &mut Game, inter: &Intercept) -> bool {
        let li = inter.line;
        let l = g.lv.lines[li];
        let sm = g.slidemo;
        let mut blocking = false;
        if l.flags & ML_TWOSIDED == 0 {
            if point_on_line_side(g.mobjs[sm].x, g.mobjs[sm].y, &l) != 0 {
                return true;
            }
            blocking = true;
        }
        if !blocking {
            g.line_opening(li);
            let m = &g.mobjs[sm];
            if g.openrange < m.height || g.opentop - m.z < m.height || g.openbottom - m.z > 24 * FRACUNIT {
                blocking = true;
            } else {
                return true;
            }
        }
        let _ = blocking;
        if inter.frac < g.bestslidefrac {
            g.secondslidefrac = g.bestslidefrac;
            g.secondslideline = g.bestslideline;
            g.bestslidefrac = inter.frac;
            g.bestslideline = Some(li);
        }
        false
    }

    pub fn p_slide_move(&mut self, mo: MobjId) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let m = self.mobjs[mo].clone();
            let (leadx, trailx, leady, traily);
            if m.momx > 0 { leadx = m.x + m.radius; trailx = m.x - m.radius; } else { leadx = m.x - m.radius; trailx = m.x + m.radius; }
            if m.momy > 0 { leady = m.y + m.radius; traily = m.y - m.radius; } else { leady = m.y - m.radius; traily = m.y + m.radius; }
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx + m.momx, leady + m.momy, PT_ADDLINES, Game::ptr_slide_traverse);
            self.path_traverse(trailx, leady, trailx + m.momx, leady + m.momy, PT_ADDLINES, Game::ptr_slide_traverse);
            self.path_traverse(leadx, traily, leadx + m.momx, traily + m.momy, PT_ADDLINES, Game::ptr_slide_traverse);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let newx = fixed_mul(m.momx, self.bestslidefrac);
                let newy = fixed_mul(m.momy, self.bestslidefrac);
                if !self.p_try_move(mo, m.x + newx, m.y + newy) {
                    self.stairstep(mo);
                    return;
                }
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT { self.bestslidefrac = FRACUNIT; }
            if self.bestslidefrac <= 0 { return; }
            let (momx, momy) = (self.mobjs[mo].momx, self.mobjs[mo].momy);
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            if let Some(bl) = self.bestslideline {
                self.p_hit_slide_line(bl);
            }
            self.mobjs[mo].momx = self.tmxmove;
            self.mobjs[mo].momy = self.tmymove;
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            if !self.p_try_move(mo, x + self.tmxmove, y + self.tmymove) {
                continue;
            }
            return;
        }
    }

    fn stairstep(&mut self, mo: MobjId) {
        let m = &self.mobjs[mo];
        let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
        if !self.p_try_move(mo, x, y + my) {
            let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
            self.p_try_move(mo, x + mx, y);
        }
    }

    fn ptr_aim_traverse(g: &mut Game, inter: &Intercept) -> bool {
        if inter.isaline {
            let li = inter.line;
            let l = g.lv.lines[li];
            if l.flags & ML_TWOSIDED == 0 { return false; }
            g.line_opening(li);
            if g.openbottom >= g.opentop { return false; }
            let dist = fixed_mul(g.attackrange, inter.frac);
            let front = &g.lv.sectors[l.frontsector];
            let back = &g.lv.sectors[l.backsector.unwrap_or(l.frontsector)];
            if front.floorheight != back.floorheight {
                let slope = fixed_div(g.openbottom - g.shootz, dist);
                if slope > g.bottomslope { g.bottomslope = slope; }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(g.opentop - g.shootz, dist);
                if slope < g.topslope { g.topslope = slope; }
            }
            if g.topslope <= g.bottomslope { return false; }
            return true;
        }
        let th = inter.thing;
        if th == g.shootthing { return true; }
        let t = &g.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(g.attackrange, inter.frac);
        let mut thingtopslope = fixed_div(t.z + t.height - g.shootz, dist);
        if thingtopslope < g.bottomslope { return true; }
        let mut thingbottomslope = fixed_div(t.z - g.shootz, dist);
        if thingbottomslope > g.topslope { return true; }
        if thingtopslope > g.topslope { thingtopslope = g.topslope; }
        if thingbottomslope < g.bottomslope { thingbottomslope = g.bottomslope; }
        g.aimslope = (thingtopslope + thingbottomslope) / 2;
        g.linetarget = Some(th);
        false
    }

    fn ptr_shoot_traverse(g: &mut Game, inter: &Intercept) -> bool {
        if inter.isaline {
            let li = inter.line;
            let l = g.lv.lines[li];
            if l.special != 0 {
                let st = g.shootthing;
                g.p_shoot_special_line(st, li);
            }
            let mut hit = false;
            if l.flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                g.line_opening(li);
                let dist = fixed_mul(g.attackrange, inter.frac);
                let front = &g.lv.sectors[l.frontsector];
                let back = &g.lv.sectors[l.backsector.unwrap_or(l.frontsector)];
                if front.floorheight != back.floorheight {
                    let slope = fixed_div(g.openbottom - g.shootz, dist);
                    if slope > g.aimslope { hit = true; }
                }
                if !hit && front.ceilingheight != back.ceilingheight {
                    let slope = fixed_div(g.opentop - g.shootz, dist);
                    if slope < g.aimslope { hit = true; }
                }
                if !hit { return true; }
            }
            let frac = inter.frac - fixed_div(4 * FRACUNIT, g.attackrange);
            let x = g.trace.x + fixed_mul(g.trace.dx, frac);
            let y = g.trace.y + fixed_mul(g.trace.dy, frac);
            let z = g.shootz + fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange));
            let front = &g.lv.sectors[l.frontsector];
            if front.ceilingpic == g.r.skyflatnum {
                if z > front.ceilingheight { return false; }
                if let Some(bs) = l.backsector {
                    if g.lv.sectors[bs].ceilingpic == g.r.skyflatnum { return false; }
                }
            }
            g.p_spawn_puff(x, y, z);
            return false;
        }
        let th = inter.thing;
        if th == g.shootthing { return true; }
        let t = &g.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let dist = fixed_mul(g.attackrange, inter.frac);
        let thingtopslope = fixed_div(t.z + t.height - g.shootz, dist);
        if thingtopslope < g.aimslope { return true; }
        let thingbottomslope = fixed_div(t.z - g.shootz, dist);
        if thingbottomslope > g.aimslope { return true; }
        let frac = inter.frac - fixed_div(10 * FRACUNIT, g.attackrange);
        let x = g.trace.x + fixed_mul(g.trace.dx, frac);
        let y = g.trace.y + fixed_mul(g.trace.dy, frac);
        let z = g.shootz + fixed_mul(g.aimslope, fixed_mul(frac, g.attackrange));
        if t.flags & MF_NOBLOOD != 0 {
            g.p_spawn_puff(x, y, z);
        } else {
            let d = g.la_damage;
            g.p_spawn_blood(x, y, z, d);
        }
        if g.la_damage != 0 {
            let st = g.shootthing;
            let d = g.la_damage;
            g.p_damage_mobj(th, Some(st), Some(st), d);
        }
        false
    }

    pub fn p_aim_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed) -> Fixed {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let m = &self.mobjs[t1];
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = None;
        let (x, y) = (m.x, m.y);
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim_traverse);
        if self.linetarget.is_some() { self.aimslope } else { 0 }
    }

    pub fn p_line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        self.la_damage = damage;
        let m = &self.mobjs[t1];
        let x2 = m.x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = m.y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        self.attackrange = distance;
        self.aimslope = slope;
        let (x, y) = (m.x, m.y);
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot_traverse);
    }

    fn ptr_use_traverse(g: &mut Game, inter: &Intercept) -> bool {
        let li = inter.line;
        if g.lv.lines[li].special == 0 {
            g.line_opening(li);
            if g.openrange <= 0 {
                let u = g.usething;
                g.s_start_sound(Some(u), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let u = g.usething;
        let side = if point_on_line_side(g.mobjs[u].x, g.mobjs[u].y, &g.lv.lines[li]) == 1 { 1 } else { 0 };
        g.p_use_special_line(u, li, side);
        false
    }

    pub fn p_use_lines(&mut self, player: usize) {
        let Some(mo) = self.players[player].mo else { return };
        self.usething = mo;
        let m = &self.mobjs[mo];
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        let (x1, y1) = (m.x, m.y);
        let x2 = x1 + (USERANGE >> FRACBITS) * finecosine(an);
        let y2 = y1 + (USERANGE >> FRACBITS) * finesine(an);
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, Game::ptr_use_traverse);
    }

    fn pit_radius_attack(g: &mut Game, thing: MobjId) -> bool {
        let t = &g.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        if t.type_ == MT_CYBORG || t.type_ == MT_SPIDER { return true; }
        let bs = &g.mobjs[g.bombspot];
        let dx = (t.x.wrapping_sub(bs.x)).wrapping_abs();
        let dy = (t.y.wrapping_sub(bs.y)).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = (dist - t.radius) >> FRACBITS;
        if dist < 0 { dist = 0; }
        if dist >= g.bombdamage { return true; }
        let spot = g.bombspot;
        if g.p_check_sight(thing, spot) {
            let src = g.bombsource_opt;
            let d = g.bombdamage - dist;
            g.p_damage_mobj(thing, Some(spot), src, d);
        }
        true
    }

    pub fn p_radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = (damage + MAXRADIUS) << FRACBITS;
        let (sx, sy) = (self.mobjs[spot].x, self.mobjs[spot].y);
        let yh = (sy.wrapping_add(dist).wrapping_sub(self.lv.bmaporgy)) >> MAPBLOCKSHIFT;
        let yl = (sy.wrapping_sub(dist).wrapping_sub(self.lv.bmaporgy)) >> MAPBLOCKSHIFT;
        let xh = (sx.wrapping_add(dist).wrapping_sub(self.lv.bmaporgx)) >> MAPBLOCKSHIFT;
        let xl = (sx.wrapping_sub(dist).wrapping_sub(self.lv.bmaporgx)) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource_opt = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, Game::pit_radius_attack);
            }
        }
    }

    fn pit_change_sector(g: &mut Game, thing: MobjId) -> bool {
        if g.p_thing_height_clip(thing) {
            return true;
        }
        if g.mobjs[thing].health <= 0 {
            g.p_set_mobj_state(thing, S_GIBS);
            let m = &mut g.mobjs[thing];
            m.flags &= !MF_SOLID;
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if g.mobjs[thing].flags & MF_DROPPED != 0 {
            g.p_remove_mobj(thing);
            return true;
        }
        if g.mobjs[thing].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        g.nofit = true;
        if g.crushchange && (g.leveltime & 3) == 0 {
            g.p_damage_mobj(thing, None, None, 10);
            let m = &g.mobjs[thing];
            let (x, y, z) = (m.x, m.y, m.z + m.height / 2);
            let mo = g.p_spawn_mobj(x, y, z, MT_BLOOD);
            let r1 = g.p_random();
            let r2 = g.p_random();
            g.mobjs[mo].momx = (r1 - r2) << 12;
            let r1 = g.p_random();
            let r2 = g.p_random();
            g.mobjs[mo].momy = (r1 - r2) << 12;
        }
        true
    }

    pub fn p_change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.lv.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, Game::pit_change_sector);
            }
        }
        self.nofit
    }

    fn pit_stomp_thing(g: &mut Game, thing: MobjId) -> bool {
        let t = &g.mobjs[thing];
        if t.flags & MF_SHOOTABLE == 0 { return true; }
        let tm = &g.mobjs[g.tmthing];
        let blockdist = t.radius + tm.radius;
        if (t.x.wrapping_sub(g.tmx)).wrapping_abs() >= blockdist || (t.y.wrapping_sub(g.tmy)).wrapping_abs() >= blockdist {
            return true;
        }
        if thing == g.tmthing { return true; }
        if tm.player.is_none() && g.gamemap != 30 { return false; }
        let tmt = g.tmthing;
        g.p_damage_mobj(thing, Some(tmt), Some(tmt), 10000);
        true
    }

    pub fn p_teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.tmthing = thing;
        self.tmflags = self.mobjs[thing].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mobjs[thing].radius;
        self.tmbbox[BOXTOP] = y + r;
        self.tmbbox[BOXBOTTOM] = y - r;
        self.tmbbox[BOXRIGHT] = x + r;
        self.tmbbox[BOXLEFT] = x - r;
        let ss = self.point_in_subsector(x, y);
        let sec = &self.lv.sectors[self.lv.subsectors[ss].sector];
        self.ceilingline = None;
        self.tmfloorz = sec.floorheight;
        self.tmdropoffz = sec.floorheight;
        self.tmceilingz = sec.ceilingheight;
        self.validcount += 1;
        self.spechit.clear();
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let xl = (self.tmbbox[BOXLEFT] - ox - MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = (self.tmbbox[BOXRIGHT] - ox + MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = (self.tmbbox[BOXBOTTOM] - oy - MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = (self.tmbbox[BOXTOP] - oy + MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, Game::pit_stomp_thing) { return false; }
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
