//! Position checks, moves, sliding, aiming, shots, use, blasts, crushing (chapter 05).
use super::level::{MAPBLOCKSHIFT, MAXRADIUS};
use super::maputl::*;
use super::mobj::*;
use super::*;
use crate::data::*;

pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;

impl Game {
    fn add_spechit(&mut self, ld: usize) {
        let n = self.m.numspechit;
        if n >= 0 && (n as usize) < self.m.spechit.len() {
            self.m.spechit[n as usize] = ld;
        } else {
            self.m.spechit.push(ld);
        }
        self.m.numspechit = n + 1;
        let k = self.m.numspechit;
        if k > 8 {
            let addr = 0x01C09C98i32.wrapping_add((ld as i32).wrapping_mul(62));
            match k {
                9 => self.m.tmbbox[BOXTOP] = addr,
                10 => self.m.tmbbox[BOXBOTTOM] = addr,
                11 => self.m.tmbbox[BOXLEFT] = addr,
                12 => self.m.tmbbox[BOXRIGHT] = addr,
                13 => self.m.crushchange = true,
                14 => self.m.nofit = false,
                _ => {}
            }
        }
    }

    fn pit_check_line(g: &mut Game, ld: usize) -> bool {
        let b = g.m.tmbbox;
        let l = &g.lines[ld];
        if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
            return true;
        }
        if g.box_on_line_side(&b, ld) != -1 {
            return true;
        }
        let l = &g.lines[ld];
        if l.backsector.is_none() {
            return false;
        }
        let tm = &g.mobjs[g.m.tmthing as usize];
        if tm.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player.is_none() && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = l.special;
        g.line_opening(ld);
        if g.m.opentop < g.m.tmceilingz {
            g.m.tmceilingz = g.m.opentop;
            g.m.ceilingline = Some(ld);
        }
        if g.m.openbottom > g.m.tmfloorz {
            g.m.tmfloorz = g.m.openbottom;
        }
        if g.m.lowfloor < g.m.tmdropoffz {
            g.m.tmdropoffz = g.m.lowfloor;
        }
        if special != 0 {
            g.add_spechit(ld);
        }
        true
    }

    fn pit_check_thing(g: &mut Game, th: MobjId) -> bool {
        let tmthing = g.m.tmthing;
        let thing = &g.mobjs[th as usize];
        if thing.flags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = &g.mobjs[tmthing as usize];
        let blockdist = thing.radius.wrapping_add(tm.radius);
        if thing.x.wrapping_sub(g.m.tmx).wrapping_abs() >= blockdist || thing.y.wrapping_sub(g.m.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if th == tmthing {
            return true;
        }
        if tm.flags & MF_CHARGING != 0 {
            let dmg_base = g.d.mobjinfo[tm.type_].damage;
            let damage = (g.p_random() % 8 + 1) * dmg_base;
            g.damage_mobj(th, Some(tmthing), Some(tmthing), damage);
            let t = g.m.tmthing;
            let ty = g.mobjs[t as usize].type_;
            {
                let m = &mut g.mobjs[t as usize];
                m.flags &= !MF_CHARGING;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
            }
            let ss = g.d.mobjinfo[ty].spawnstate;
            g.set_mobj_state(t, ss);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > thing.z.wrapping_add(thing.height) {
                return true;
            }
            if tm.z.wrapping_add(tm.height) < thing.z {
                return true;
            }
            if let Some(src) = tm.target {
                let st = g.mobjs[src as usize].type_;
                let tt = thing.type_;
                if st == tt || (st == MT_KNIGHT && tt == MT_BRUISER) || (st == MT_BRUISER && tt == MT_KNIGHT) {
                    if th == src {
                        return true;
                    }
                    if tt != MT_PLAYER && !g.d.infighting {
                        return false;
                    }
                }
            }
            if thing.flags & MF_SHOOTABLE == 0 {
                return thing.flags & MF_SOLID == 0;
            }
            let dmg_base = g.d.mobjinfo[tm.type_].damage;
            let target = tm.target;
            let damage = (g.p_random() % 8 + 1) * dmg_base;
            g.damage_mobj(th, Some(tmthing), target, damage);
            return false;
        }
        if thing.flags & MF_PICKUP != 0 {
            let solid = thing.flags & MF_SOLID != 0;
            if g.m.tmflags & MF_PICKSUPITEMS != 0 {
                g.touch_special_thing(th, tmthing);
            }
            return !solid;
        }
        thing.flags & MF_SOLID == 0
    }

    /// P_CheckPosition
    pub fn check_position(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.radius)
        };
        self.m.tmthing = thing;
        self.m.tmflags = flags;
        self.m.tmx = x;
        self.m.tmy = y;
        self.m.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.m.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.m.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.m.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let sec = self.sector_at(x, y);
        self.m.ceilingline = None;
        self.m.tmfloorz = self.sectors[sec].floorheight;
        self.m.tmdropoffz = self.m.tmfloorz;
        self.m.tmceilingz = self.sectors[sec].ceilingheight;
        self.m.validcount = self.m.validcount.wrapping_add(1);
        self.m.numspechit = 0;
        if flags & MF_NOCLIPPING != 0 {
            return true;
        }
        let b = self.m.tmbbox;
        let xl = b[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, Game::pit_check_thing) {
                    return false;
                }
            }
        }
        let b = self.m.tmbbox;
        let xl = b[BOXLEFT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, Game::pit_check_line) {
                    return false;
                }
            }
        }
        true
    }

    /// P_TryMove
    pub fn try_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        self.m.floatok = false;
        if !self.check_position(thing, x, y) {
            return false;
        }
        let m = &self.mobjs[thing as usize];
        if m.flags & MF_NOCLIPPING == 0 {
            if self.m.tmceilingz.wrapping_sub(self.m.tmfloorz) < m.height {
                return false;
            }
            self.m.floatok = true;
            if m.flags & MF_TELEPORTING == 0 && self.m.tmceilingz.wrapping_sub(m.z) < m.height {
                return false;
            }
            if m.flags & MF_TELEPORTING == 0 && self.m.tmfloorz.wrapping_sub(m.z) > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_CROSSESLEDGES | MF_FLOATS) == 0 && self.m.tmfloorz.wrapping_sub(self.m.tmdropoffz) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(thing);
        let (oldx, oldy);
        {
            let m = &mut self.mobjs[thing as usize];
            oldx = m.x;
            oldy = m.y;
            m.floorz = self.m.tmfloorz;
            m.ceilingz = self.m.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        if self.mobjs[thing as usize].flags & (MF_TELEPORTING | MF_NOCLIPPING) == 0 {
            loop {
                let n = self.m.numspechit;
                self.m.numspechit = n - 1;
                if n == 0 {
                    break;
                }
                let idx = self.m.numspechit;
                if idx < 0 || idx as usize >= self.m.spechit.len() {
                    break;
                }
                let ld = self.m.spechit[idx as usize];
                let (tx, ty) = (self.mobjs[thing as usize].x, self.mobjs[thing as usize].y);
                let side = self.point_on_line_side(tx, ty, ld);
                let oldside = self.point_on_line_side(oldx, oldy, ld);
                if side != oldside && self.lines[ld].special != 0 {
                    self.cross_special_line(ld, oldside, thing);
                }
            }
        }
        true
    }

    fn pit_stomp_thing(g: &mut Game, th: MobjId) -> bool {
        let thing = &g.mobjs[th as usize];
        if thing.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = &g.mobjs[g.m.tmthing as usize];
        let blockdist = thing.radius.wrapping_add(tm.radius);
        if thing.x.wrapping_sub(g.m.tmx).wrapping_abs() >= blockdist || thing.y.wrapping_sub(g.m.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if th == g.m.tmthing {
            return true;
        }
        if tm.player.is_none() && g.map != 30 {
            return false;
        }
        let t = g.m.tmthing;
        g.damage_mobj(th, Some(t), Some(t), 10000);
        true
    }

    /// P_TeleportMove
    pub fn teleport_move(&mut self, thing: MobjId, x: Fixed, y: Fixed) -> bool {
        let (flags, radius) = {
            let m = &self.mobjs[thing as usize];
            (m.flags, m.radius)
        };
        self.m.tmthing = thing;
        self.m.tmflags = flags;
        self.m.tmx = x;
        self.m.tmy = y;
        self.m.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.m.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.m.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.m.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let sec = self.sector_at(x, y);
        self.m.ceilingline = None;
        self.m.tmfloorz = self.sectors[sec].floorheight;
        self.m.tmdropoffz = self.m.tmfloorz;
        self.m.tmceilingz = self.sectors[sec].ceilingheight;
        self.m.validcount = self.m.validcount.wrapping_add(1);
        self.m.numspechit = 0;
        let b = self.m.tmbbox;
        let xl = b[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = b[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = b[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = b[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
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
            m.floorz = self.m.tmfloorz;
            m.ceilingz = self.m.tmceilingz;
            m.x = x;
            m.y = y;
        }
        self.set_thing_position(thing);
        true
    }

    // ------------------------------------------------------------ sliding

    fn ptr_slide_traverse(g: &mut Game, ic: Intercept) -> bool {
        let li = ic.line;
        let sm = g.m.slidemo;
        let blocking;
        if g.lines[li].flags & ML_TWOSIDED == 0 {
            let (x, y) = (g.mobjs[sm as usize].x, g.mobjs[sm as usize].y);
            if g.point_on_line_side(x, y, li) != 0 {
                return true;
            }
            blocking = true;
        } else {
            g.line_opening(li);
            let m = &g.mobjs[sm as usize];
            blocking = g.m.openrange < m.height
                || g.m.opentop.wrapping_sub(m.z) < m.height
                || g.m.openbottom.wrapping_sub(m.z) > 24 * FRACUNIT;
            if !blocking {
                return true;
            }
        }
        let _ = blocking;
        if ic.frac < g.m.bestslidefrac {
            g.m.secondslidefrac = g.m.bestslidefrac;
            g.m.secondslideline = g.m.bestslideline;
            g.m.bestslidefrac = ic.frac;
            g.m.bestslideline = Some(li);
        }
        false
    }

    fn hit_slide_line(&mut self, ld: usize) {
        let l = &self.lines[ld];
        if l.slopetype == SlopeType::Horizontal {
            self.m.tmymove = 0;
            return;
        }
        if l.slopetype == SlopeType::Vertical {
            self.m.tmxmove = 0;
            return;
        }
        let (dx, dy) = (l.dx, l.dy);
        let sm = self.m.slidemo;
        let (x, y) = (self.mobjs[sm as usize].x, self.mobjs[sm as usize].y);
        let side = self.point_on_line_side(x, y, ld);
        let mut lineangle = point_to_angle2(0, 0, dx, dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.m.tmxmove, self.m.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let la = (lineangle >> ANGLETOFINESHIFT) as usize;
        let da = (deltaangle >> ANGLETOFINESHIFT) as usize;
        let movelen = aprox_distance(self.m.tmxmove, self.m.tmymove);
        let newlen = fixed_mul(movelen, finecosine(da));
        self.m.tmxmove = fixed_mul(newlen, finecosine(la));
        self.m.tmymove = fixed_mul(newlen, finesine(la));
    }

    fn stairstep(&mut self, mo: MobjId) {
        let (x, y, mx, my) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.momx, m.momy)
        };
        if !self.try_move(mo, x, y.wrapping_add(my)) {
            self.try_move(mo, x.wrapping_add(mx), y);
        }
    }

    /// P_SlideMove
    pub fn slide_move(&mut self, mo: MobjId) {
        self.m.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let (x, y, r, mx, my) = {
                let m = &self.mobjs[mo as usize];
                (m.x, m.y, m.radius, m.momx, m.momy)
            };
            let (leadx, trailx) = if mx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if my > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.m.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES, Game::ptr_slide_traverse);
            self.path_traverse(trailx, leady, trailx.wrapping_add(mx), leady.wrapping_add(my), PT_ADDLINES, Game::ptr_slide_traverse);
            self.path_traverse(leadx, traily, leadx.wrapping_add(mx), traily.wrapping_add(my), PT_ADDLINES, Game::ptr_slide_traverse);
            if self.m.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.m.bestslidefrac -= 0x800;
            if self.m.bestslidefrac > 0 {
                let (mx, my, x, y) = {
                    let m = &self.mobjs[mo as usize];
                    (m.momx, m.momy, m.x, m.y)
                };
                let newx = fixed_mul(mx, self.m.bestslidefrac);
                let newy = fixed_mul(my, self.m.bestslidefrac);
                if !self.try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
                    self.stairstep(mo);
                    return;
                }
            }
            self.m.bestslidefrac = FRACUNIT - (self.m.bestslidefrac + 0x800);
            if self.m.bestslidefrac > FRACUNIT {
                self.m.bestslidefrac = FRACUNIT;
            }
            if self.m.bestslidefrac <= 0 {
                return;
            }
            let (mx, my) = (self.mobjs[mo as usize].momx, self.mobjs[mo as usize].momy);
            self.m.tmxmove = fixed_mul(mx, self.m.bestslidefrac);
            self.m.tmymove = fixed_mul(my, self.m.bestslidefrac);
            let bl = self.m.bestslideline.unwrap();
            self.hit_slide_line(bl);
            let (tx, ty) = (self.m.tmxmove, self.m.tmymove);
            {
                let m = &mut self.mobjs[mo as usize];
                m.momx = tx;
                m.momy = ty;
            }
            let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            if self.try_move(mo, x.wrapping_add(tx), y.wrapping_add(ty)) {
                return;
            }
        }
    }

    // ------------------------------------------------------------ aiming

    fn ptr_aim_traverse(g: &mut Game, ic: Intercept) -> bool {
        if ic.isaline {
            let li = ic.line;
            if g.lines[li].flags & ML_TWOSIDED == 0 {
                return false;
            }
            g.line_opening(li);
            if g.m.openbottom >= g.m.opentop {
                return false;
            }
            let dist = fixed_mul(g.m.attackrange, ic.frac);
            let l = &g.lines[li];
            let fs = &g.sectors[l.frontsector];
            let bs = l.backsector.map(|b| &g.sectors[b]);
            if bs.is_none() || fs.floorheight != bs.unwrap().floorheight {
                let slope = fixed_div(g.m.openbottom.wrapping_sub(g.m.shootz), dist);
                if slope > g.m.bottomslope {
                    g.m.bottomslope = slope;
                }
            }
            if bs.is_none() || fs.ceilingheight != bs.unwrap().ceilingheight {
                let slope = fixed_div(g.m.opentop.wrapping_sub(g.m.shootz), dist);
                if slope < g.m.topslope {
                    g.m.topslope = slope;
                }
            }
            if g.m.topslope <= g.m.bottomslope {
                return false;
            }
            return true;
        }
        let th = ic.thing;
        if th == g.m.shootthing {
            return true;
        }
        let t = &g.mobjs[th as usize];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(g.m.attackrange, ic.frac);
        let mut thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(g.m.shootz), dist);
        if thingtopslope < g.m.bottomslope {
            return true;
        }
        let mut thingbottomslope = fixed_div(t.z.wrapping_sub(g.m.shootz), dist);
        if thingbottomslope > g.m.topslope {
            return true;
        }
        if thingtopslope > g.m.topslope {
            thingtopslope = g.m.topslope;
        }
        if thingbottomslope < g.m.bottomslope {
            thingbottomslope = g.m.bottomslope;
        }
        g.m.aimslope = thingtopslope.wrapping_add(thingbottomslope) / 2;
        g.m.linetarget = Some(th);
        false
    }

    fn shooter_pos(&self, t1: Option<MobjId>) -> (Fixed, Fixed, Fixed, Fixed) {
        match t1 {
            Some(t) => {
                let m = &self.mobjs[t as usize];
                (m.x, m.y, m.z, m.height)
            }
            None => (0, 0, 0, 0),
        }
    }

    /// P_AimLineAttack
    pub fn aim_line_attack(&mut self, t1: Option<MobjId>, angle: Angle, distance: Fixed) -> Fixed {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.m.shootthing = t1.unwrap_or(NIL);
        let (x, y, z, h) = self.shooter_pos(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.m.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.m.topslope = 100 * FRACUNIT / 160;
        self.m.bottomslope = -100 * FRACUNIT / 160;
        self.m.attackrange = distance;
        self.m.linetarget = None;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim_traverse);
        if self.m.linetarget.is_some() {
            self.m.aimslope
        } else {
            0
        }
    }

    fn ptr_shoot_traverse(g: &mut Game, ic: Intercept) -> bool {
        if ic.isaline {
            let li = ic.line;
            if g.lines[li].special != 0 {
                let st = g.m.shootthing;
                g.shoot_special_line(st, li);
            }
            let mut hit = false;
            if g.lines[li].flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                g.line_opening(li);
                let dist = fixed_mul(g.m.attackrange, ic.frac);
                let l = &g.lines[li];
                match l.backsector {
                    None => {
                        let slope = fixed_div(g.m.openbottom.wrapping_sub(g.m.shootz), dist);
                        if slope > g.m.aimslope {
                            hit = true;
                        } else {
                            let slope = fixed_div(g.m.opentop.wrapping_sub(g.m.shootz), dist);
                            if slope < g.m.aimslope {
                                hit = true;
                            }
                        }
                    }
                    Some(b) => {
                        let fs = &g.sectors[l.frontsector];
                        let bs = &g.sectors[b];
                        if fs.floorheight != bs.floorheight {
                            let slope = fixed_div(g.m.openbottom.wrapping_sub(g.m.shootz), dist);
                            if slope > g.m.aimslope {
                                hit = true;
                            }
                        }
                        if !hit && fs.ceilingheight != bs.ceilingheight {
                            let slope = fixed_div(g.m.opentop.wrapping_sub(g.m.shootz), dist);
                            if slope < g.m.aimslope {
                                hit = true;
                            }
                        }
                    }
                }
            }
            if !hit {
                return true;
            }
            let frac = ic.frac.wrapping_sub(fixed_div(4 * FRACUNIT, g.m.attackrange));
            let t = g.m.trace;
            let x = t.x.wrapping_add(fixed_mul(t.dx, frac));
            let y = t.y.wrapping_add(fixed_mul(t.dy, frac));
            let z = g.m.shootz.wrapping_add(fixed_mul(g.m.aimslope, fixed_mul(frac, g.m.attackrange)));
            let l = &g.lines[li];
            let fs = &g.sectors[l.frontsector];
            if fs.ceilingpic == g.res.skyflatnum {
                if z > fs.ceilingheight {
                    return false;
                }
                if let Some(b) = l.backsector {
                    if g.sectors[b].ceilingpic == g.res.skyflatnum {
                        return false;
                    }
                }
            }
            g.spawn_puff(x, y, z);
            return false;
        }
        let th = ic.thing;
        if th == g.m.shootthing {
            return true;
        }
        let t = &g.mobjs[th as usize];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(g.m.attackrange, ic.frac);
        let thingtopslope = fixed_div(t.z.wrapping_add(t.height).wrapping_sub(g.m.shootz), dist);
        if thingtopslope < g.m.aimslope {
            return true;
        }
        let thingbottomslope = fixed_div(t.z.wrapping_sub(g.m.shootz), dist);
        if thingbottomslope > g.m.aimslope {
            return true;
        }
        let frac = ic.frac.wrapping_sub(fixed_div(10 * FRACUNIT, g.m.attackrange));
        let tr = g.m.trace;
        let x = tr.x.wrapping_add(fixed_mul(tr.dx, frac));
        let y = tr.y.wrapping_add(fixed_mul(tr.dy, frac));
        let z = g.m.shootz.wrapping_add(fixed_mul(g.m.aimslope, fixed_mul(frac, g.m.attackrange)));
        if t.flags & MF_NOBLOOD != 0 {
            g.spawn_puff(x, y, z);
        } else {
            let d = g.m.la_damage;
            g.spawn_blood(x, y, z, d);
        }
        if g.m.la_damage != 0 {
            let st = g.m.shootthing;
            let d = g.m.la_damage;
            let s = if st == NIL { None } else { Some(st) };
            g.damage_mobj(th, s, s, d);
        }
        false
    }

    /// P_LineAttack
    pub fn line_attack(&mut self, t1: MobjId, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.m.shootthing = t1;
        self.m.la_damage = damage;
        let (x, y, z, h) = self.shooter_pos(Some(t1));
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.m.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.m.attackrange = distance;
        self.m.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot_traverse);
    }

    // ------------------------------------------------------------ use

    fn ptr_use_traverse(g: &mut Game, ic: Intercept) -> bool {
        let li = ic.line;
        if g.lines[li].special == 0 {
            g.line_opening(li);
            if g.m.openrange <= 0 {
                let u = g.m.usething;
                g.start_sound_mobj(u, crate::sound::SFX_NOWAY);
                return false;
            }
            return true;
        }
        let u = g.m.usething;
        let (x, y) = (g.mobjs[u as usize].x, g.mobjs[u as usize].y);
        let side = if g.point_on_line_side(x, y, li) == 1 { 1 } else { 0 };
        g.use_special_line(u, li, side);
        false
    }

    pub fn use_lines(&mut self, player: usize) {
        let mo = self.players[player].mo.unwrap();
        self.m.usething = mo;
        let m = &self.mobjs[mo as usize];
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, PT_ADDLINES, Game::ptr_use_traverse);
    }

    // ------------------------------------------------------------ blasts

    fn pit_radius_attack(g: &mut Game, th: MobjId) -> bool {
        let t = &g.mobjs[th as usize];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if t.type_ == MT_CYBORG || t.type_ == MT_SPIDER {
            return true;
        }
        let bs = &g.mobjs[g.m.bombspot as usize];
        let dx = t.x.wrapping_sub(bs.x).wrapping_abs();
        let dy = t.y.wrapping_sub(bs.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(t.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= g.m.bombdamage {
            return true;
        }
        let spot = g.m.bombspot;
        if g.check_sight(th, spot) {
            let src = g.m.bombsource;
            let d = g.m.bombdamage - dist;
            g.damage_mobj(th, Some(spot), src, d);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: MobjId, source: Option<MobjId>, damage: i32) {
        let dist = damage.wrapping_shl(FRACBITS as u32);
        let (sx, sy) = (self.mobjs[spot as usize].x, self.mobjs[spot as usize].y);
        let yh = sy.wrapping_add(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        self.m.bombspot = spot;
        self.m.bombsource = source;
        self.m.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, Game::pit_radius_attack);
            }
        }
    }

    // ------------------------------------------------------------ sector changes

    fn thing_height_clip(&mut self, th: MobjId) -> bool {
        let (z, floorz, x, y) = {
            let m = &self.mobjs[th as usize];
            (m.z, m.floorz, m.x, m.y)
        };
        let onfloor = z == floorz;
        self.check_position(th, x, y);
        let m = &mut self.mobjs[th as usize];
        m.floorz = self.m.tmfloorz;
        m.ceilingz = self.m.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z.wrapping_add(m.height) > m.ceilingz {
            m.z = m.ceilingz.wrapping_sub(m.height);
        }
        m.ceilingz.wrapping_sub(m.floorz) >= m.height
    }

    fn pit_change_sector(g: &mut Game, th: MobjId) -> bool {
        if g.thing_height_clip(th) {
            return true;
        }
        let t = &g.mobjs[th as usize];
        if t.health <= 0 {
            g.set_mobj_state(th, S_GIBS);
            let m = &mut g.mobjs[th as usize];
            if g.version != Version::V12 {
                m.flags &= !MF_SOLID;
            }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if t.flags & MF_DROPPED != 0 {
            g.remove_mobj(th);
            return true;
        }
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        g.m.nofit = true;
        if g.m.crushchange && g.leveltime & 3 == 0 {
            g.damage_mobj(th, None, None, 10);
            let t = &g.mobjs[th as usize];
            let (x, y, z) = (t.x, t.y, t.z.wrapping_add(t.height / 2));
            let mo = g.spawn_mobj(x, y, z, MT_BLOOD);
            let a = g.p_random();
            let b = g.p_random();
            g.mobjs[mo as usize].momx = (a - b) << 12;
            let a = g.p_random();
            let b = g.p_random();
            g.mobjs[mo as usize].momy = (a - b) << 12;
        }
        true
    }

    /// P_ChangeSector
    pub fn change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.m.nofit = false;
        self.m.crushchange = crunch;
        let bb = self.sectors[sector].blockbox;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, Game::pit_change_sector);
            }
        }
        self.m.nofit
    }
}
