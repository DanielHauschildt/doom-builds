// Collision, movement, traces, aiming, shots, use, blasts, crushing, sight (chapter 05).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::sound::Origin;

const MAXRADIUS: Fixed = 32 * FRACUNIT;
const MAPBLOCKSHIFT: i32 = 23;
const MAPBTOFRAC: i32 = 7;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
const USERANGE: Fixed = 64 * FRACUNIT;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThingFn {
    CheckThing,
    StompThing,
    RadiusAttack,
    ChangeSector,
    VileCheck,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TravFn {
    Slide,
    Aim,
    Shoot,
    Use,
}

impl G {
    // ---------------- utilities ----------------
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> u32 {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum as usize];
            let side = point_on_node_side(x, y, node);
            nodenum = node.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as u32
    }

    /// The same as point_in_subsector; first checks whether the point is in subsector `hint`.
    #[inline]
    pub fn point_in_subsector_hint(&self, x: Fixed, y: Fixed, hint: u32) -> u32 {
        if let Some(&(start, len)) = self.sspath_at.get(hint as usize) {
            if len != 0 {
                let path = &self.sspath[start as usize..(start + len) as usize];
                if path.iter().all(|&p| point_on_node_side(x, y, &self.nodes[(p & 0x7fff) as usize]) == (p >> 15) as usize) {
                    return hint;
                }
            }
        }
        self.point_in_subsector(x, y)
    }

    #[inline]
    pub fn sector_at(&self, x: Fixed, y: Fixed) -> u32 {
        self.subsectors[self.point_in_subsector(x, y) as usize].sector
    }

    pub fn line_opening(&mut self, li: u32) {
        let l = &self.lines[li as usize];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.sectors[l.frontsector as usize];
        let back = &self.sectors[l.backsector as usize];
        self.opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    pub fn unset_thing_position(&mut self, m: u32) {
        let (flags, snext, sprev, bnext, bprev, ss, x, y) = {
            let t = &self.mobjs[m as usize];
            (t.flags, t.snext, t.sprev, t.bnext, t.bprev, t.subsector, t.x, t.y)
        };
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            if snext != NONE {
                self.mobjs[snext as usize].sprev = sprev;
            }
            if sprev != NONE {
                self.mobjs[sprev as usize].snext = snext;
            } else {
                let sec = self.subsectors[ss as usize].sector;
                self.sectors[sec as usize].thinglist = snext;
            }
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            if bnext != NONE {
                self.mobjs[bnext as usize].bprev = bprev;
            }
            if bprev != NONE {
                self.mobjs[bprev as usize].bnext = bnext;
            } else {
                let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
                    let c = (by * self.bmapwidth + bx) as usize;
                    if c < self.blocklinks.len() {
                        self.blocklinks[c] = bnext;
                    }
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, m: u32) {
        let (x, y, flags) = {
            let t = &self.mobjs[m as usize];
            (t.x, t.y, t.flags)
        };
        let ss = self.point_in_subsector_hint(x, y, self.mobjs[m as usize].subsector);
        self.mobjs[m as usize].subsector = ss;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let sec = self.subsectors[ss as usize].sector as usize;
            let head = self.sectors[sec].thinglist;
            {
                let t = &mut self.mobjs[m as usize];
                t.sprev = NONE;
                t.snext = head;
            }
            if head != NONE {
                self.mobjs[head as usize].sprev = m;
            }
            self.sectors[sec].thinglist = m;
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
            let c = by.wrapping_mul(self.bmapwidth).wrapping_add(bx);
            if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight && (c as usize) < self.blocklinks.len() {
                let head = self.blocklinks[c as usize];
                {
                    let t = &mut self.mobjs[m as usize];
                    t.bprev = NONE;
                    t.bnext = head;
                }
                if head != NONE {
                    self.mobjs[head as usize].bprev = m;
                }
                self.blocklinks[c as usize] = m;
            } else {
                let t = &mut self.mobjs[m as usize];
                t.bnext = NONE;
                t.bprev = NONE;
            }
        }
    }

    #[inline]
    fn block_first(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return NONE;
        }
        let c = (y * self.bmapwidth + x) as usize;
        if c >= self.blocklinks.len() {
            return NONE;
        }
        self.blocklinks[c]
    }

    fn block_things_iterator(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        let mut m = self.block_first(x, y);
        while m != NONE {
            let r = match f {
                ThingFn::CheckThing => self.pit_check_thing(m),
                ThingFn::StompThing => self.pit_stomp_thing(m),
                ThingFn::RadiusAttack => self.pit_radius_attack(m),
                ThingFn::ChangeSector => self.pit_change_sector(m),
                ThingFn::VileCheck => self.pit_vile_check(m),
            };
            if !r {
                return false;
            }
            m = self.mobjs[m as usize].bnext;
        }
        true
    }

    /// Iterate lines of a block. kind: 0 = check line, 1 = add line intercepts
    fn block_lines_iterator(&mut self, x: i32, y: i32, kind: u8) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let offset = (y * self.bmapwidth + x) as usize;
        let idx = 4 + offset;
        if idx >= self.blockmaplump.len() {
            return true;
        }
        let mut list = self.blockmaplump[idx] as u16 as usize;
        loop {
            if list >= self.blockmaplump.len() {
                break;
            }
            let ln = self.blockmaplump[list];
            if ln == -1 {
                break;
            }
            list += 1;
            let ld = ln as u16 as usize;
            if ld >= self.lines.len() {
                continue;
            }
            if self.lines[ld].validcount == self.validcount {
                continue;
            }
            self.lines[ld].validcount = self.validcount;
            let r = if kind == 0 { self.pit_check_line(ld as u32) } else { self.pit_add_line_intercepts(ld as u32) };
            if !r {
                return false;
            }
        }
        true
    }

    // ---------------- position checks ----------------
    fn pit_check_line(&mut self, li: u32) -> bool {
        let ld = &self.lines[li as usize];
        if self.tmbbox[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || self.tmbbox[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || self.tmbbox[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || self.tmbbox[BOXBOTTOM] >= ld.bbox[BOXTOP]
        {
            return true;
        }
        if box_on_line_side(&self.tmbbox, ld) != -1 {
            return true;
        }
        if ld.backsector == NONE {
            return false;
        }
        let tm = &self.mobjs[self.tmthing as usize];
        if tm.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player < 0 && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = ld.special;
        self.line_opening(li);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = li;
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoff {
            self.tmdropoff = self.lowfloor;
        }
        if special != 0 {
            let n = self.numspechit.max(0) as usize;
            if n < self.spechit.len() {
                self.spechit[n] = li;
            } else {
                self.spechit.push(li);
            }
            self.numspechit += 1;
            if self.numspechit > 8 {
                let v = 0x01C09C98i32.wrapping_add(62i32.wrapping_mul(li as i32));
                match self.numspechit {
                    9 => self.tmbbox[BOXTOP] = v,
                    10 => self.tmbbox[BOXBOTTOM] = v,
                    11 => self.tmbbox[BOXLEFT] = v,
                    12 => self.tmbbox[BOXRIGHT] = v,
                    13 => {
                        if self.in_changesector {
                            self.crushchange = true;
                        }
                    }
                    14 => {
                        if self.in_changesector {
                            self.nofit = false;
                        }
                    }
                    _ => {}
                }
            }
        }
        true
    }

    fn pit_check_thing(&mut self, th: u32) -> bool {
        let tmthing = self.tmthing;
        let (tflags, tx, ty, tradius, tz, theight, ttype) = {
            let t = &self.mobjs[th as usize];
            (t.flags, t.x, t.y, t.radius, t.z, t.height, t.type_)
        };
        if tflags & (MF_SOLID | MF_PICKUP | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tm = &self.mobjs[tmthing as usize];
        let blockdist = tradius.wrapping_add(tm.radius);
        if tx.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || ty.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if th == tmthing {
            return true;
        }
        if tm.flags & MF_CHARGING != 0 {
            let dmg = self.t.mobjinfo[tm.type_ as usize].damage;
            let damage = ((self.rng.p_random() % 8) + 1) * dmg;
            self.damage_mobj(th, tmthing, tmthing, damage);
            let cur = self.tmthing;
            let spawn = {
                let c = &mut self.mobjs[cur as usize];
                c.flags &= !MF_CHARGING;
                c.momx = 0;
                c.momy = 0;
                c.momz = 0;
                self.t.mobjinfo[c.type_ as usize].spawnstate
            };
            self.set_mobj_state(cur, spawn);
            return false;
        }
        if tm.flags & MF_MISSILE != 0 {
            if tm.z > tz.wrapping_add(theight) {
                return true;
            }
            if tm.z.wrapping_add(tm.height) < tz {
                return true;
            }
            let target = tm.target;
            if target != NONE {
                let tt = self.mobjs[target as usize].type_;
                if tt == ttype
                    || (tt == MT_HELL_KNIGHT && ttype == MT_BARON)
                    || (tt == MT_BARON && ttype == MT_HELL_KNIGHT)
                {
                    if th == target {
                        return true;
                    }
                    if ttype != MT_PLAYER {
                        return false;
                    }
                }
            }
            if tflags & MF_SHOOTABLE == 0 {
                return tflags & MF_SOLID == 0;
            }
            let dmg = self.t.mobjinfo[tm.type_ as usize].damage;
            let damage = ((self.rng.p_random() % 8) + 1) * dmg;
            self.damage_mobj(th, tmthing, target, damage);
            return false;
        }
        if tflags & MF_PICKUP != 0 {
            let solid = tflags & MF_SOLID;
            if self.tmflags & MF_PICKS_UP_ITEMS != 0 {
                self.touch_special_thing(th, tmthing);
            }
            return solid == 0;
        }
        tflags & MF_SOLID == 0
    }

    fn set_tm(&mut self, m: u32, x: Fixed, y: Fixed) {
        self.tmthing = m;
        let (flags, radius) = {
            let t = &self.mobjs[m as usize];
            (t.flags, t.radius)
        };
        self.tmflags = flags;
        self.tmx = x;
        self.tmy = y;
        self.tmbbox[BOXTOP] = y.wrapping_add(radius);
        self.tmbbox[BOXBOTTOM] = y.wrapping_sub(radius);
        self.tmbbox[BOXRIGHT] = x.wrapping_add(radius);
        self.tmbbox[BOXLEFT] = x.wrapping_sub(radius);
        let hint = self.mobjs[m as usize].subsector;
        let sec = self.subsectors[self.point_in_subsector_hint(x, y, hint) as usize].sector as usize;
        self.ceilingline = NONE;
        self.tmfloorz = self.sectors[sec].floorheight;
        self.tmdropoff = self.tmfloorz;
        self.tmceilingz = self.sectors[sec].ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }

    pub fn check_position(&mut self, m: u32, x: Fixed, y: Fixed) -> bool {
        self.set_tm(m, x, y);
        if self.tmflags & MF_NO_CLIPPING != 0 {
            return true;
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingFn::CheckThing) {
                    return false;
                }
            }
        }
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines_iterator(bx, by, 0) {
                    return false;
                }
            }
        }
        true
    }

    pub fn try_move(&mut self, m: u32, x: Fixed, y: Fixed) -> bool {
        self.floatok = false;
        if !self.check_position(m, x, y) {
            return false;
        }
        let (flags, z, height) = {
            let t = &self.mobjs[m as usize];
            (t.flags, t.z, t.height)
        };
        if flags & MF_NO_CLIPPING == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < height {
                return false;
            }
            self.floatok = true;
            if flags & MF_TELEPORTING == 0 && self.tmceilingz.wrapping_sub(z) < height {
                return false;
            }
            if flags & MF_TELEPORTING == 0 && self.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT {
                return false;
            }
            if flags & (MF_CROSSES_LEDGES | MF_FLOATS) == 0 && self.tmfloorz.wrapping_sub(self.tmdropoff) > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(m);
        let (oldx, oldy) = (self.mobjs[m as usize].x, self.mobjs[m as usize].y);
        {
            let t = &mut self.mobjs[m as usize];
            t.floorz = self.tmfloorz;
            t.ceilingz = self.tmceilingz;
            t.x = x;
            t.y = y;
        }
        self.set_thing_position(m);
        if self.mobjs[m as usize].flags & (MF_TELEPORTING | MF_NO_CLIPPING) == 0 {
            loop {
                let n = self.numspechit;
                self.numspechit -= 1;
                if n == 0 {
                    break;
                }
                let li = self.spechit[self.numspechit as usize];
                let (tx, ty) = (self.mobjs[m as usize].x, self.mobjs[m as usize].y);
                let side = point_on_line_side(tx, ty, &self.lines[li as usize]);
                let oldside = point_on_line_side(oldx, oldy, &self.lines[li as usize]);
                if side != oldside && self.lines[li as usize].special != 0 {
                    self.cross_special_line(li, oldside, m);
                }
            }
        }
        true
    }

    fn thing_height_clip(&mut self, m: u32) -> bool {
        let onfloor = self.mobjs[m as usize].z == self.mobjs[m as usize].floorz;
        let (x, y) = (self.mobjs[m as usize].x, self.mobjs[m as usize].y);
        self.check_position(m, x, y);
        let t = &mut self.mobjs[m as usize];
        t.floorz = self.tmfloorz;
        t.ceilingz = self.tmceilingz;
        if onfloor {
            t.z = t.floorz;
        } else if t.z.wrapping_add(t.height) > t.ceilingz {
            t.z = t.ceilingz.wrapping_sub(t.height);
        }
        t.ceilingz.wrapping_sub(t.floorz) >= t.height
    }

    fn pit_change_sector(&mut self, m: u32) -> bool {
        if self.thing_height_clip(m) {
            return true;
        }
        if self.mobjs[m as usize].health <= 0 {
            self.set_mobj_state(m, S_CRUSHED_REMAINS);
            let t = &mut self.mobjs[m as usize];
            t.flags &= !MF_SOLID;
            t.height = 0;
            t.radius = 0;
            return true;
        }
        if self.mobjs[m as usize].flags & MF_DROPPED != 0 {
            self.remove_mobj(m);
            return true;
        }
        if self.mobjs[m as usize].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        if self.crushchange && (self.leveltime & 3) == 0 {
            self.damage_mobj(m, NONE, NONE, 10);
            let (x, y, z, h) = {
                let t = &self.mobjs[m as usize];
                (t.x, t.y, t.z, t.height)
            };
            let b = self.spawn_mobj(x, y, z.wrapping_add(h / 2), MT_BLOOD);
            let dx = self.rng.p_subrandom();
            self.mobjs[b as usize].momx = dx.wrapping_shl(12);
            let dy = self.rng.p_subrandom();
            self.mobjs[b as usize].momy = dy.wrapping_shl(12);
        }
        true
    }

    pub fn change_sector(&mut self, sec: u32, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = self.sectors[sec as usize].blockbox;
        let prev = self.in_changesector;
        self.in_changesector = true;
        for x in bb[BOXLEFT]..=bb[BOXRIGHT] {
            for y in bb[BOXBOTTOM]..=bb[BOXTOP] {
                self.block_things_iterator(x, y, ThingFn::ChangeSector);
            }
        }
        self.in_changesector = prev;
        self.nofit
    }

    // ---------------- teleport placement ----------------
    fn pit_stomp_thing(&mut self, th: u32) -> bool {
        let t = &self.mobjs[th as usize];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = &self.mobjs[self.tmthing as usize];
        let blockdist = t.radius.wrapping_add(tm.radius);
        if t.x.wrapping_sub(self.tmx).wrapping_abs() >= blockdist || t.y.wrapping_sub(self.tmy).wrapping_abs() >= blockdist {
            return true;
        }
        if th == self.tmthing {
            return true;
        }
        if tm.player < 0 && self.gamemap != 30 {
            return false;
        }
        let tmt = self.tmthing;
        self.damage_mobj(th, tmt, tmt, 10000);
        true
    }

    pub fn teleport_move(&mut self, m: u32, x: Fixed, y: Fixed) -> bool {
        self.set_tm(m, x, y);
        let xl = self.tmbbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let xh = self.tmbbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yl = self.tmbbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS) >> MAPBLOCKSHIFT;
        let yh = self.tmbbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingFn::StompThing) {
                    return false;
                }
            }
        }
        self.unset_thing_position(m);
        {
            let t = &mut self.mobjs[m as usize];
            t.floorz = self.tmfloorz;
            t.ceilingz = self.tmceilingz;
            t.x = x;
            t.y = y;
        }
        self.set_thing_position(m);
        true
    }

    // ---------------- sliding ----------------
    pub fn slide_move(&mut self, mo: u32) {
        self.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                self.stairstep(mo);
                return;
            }
            let (x, y, r, momx, momy) = {
                let t = &self.mobjs[mo as usize];
                (t.x, t.y, t.radius, t.momx, t.momy)
            };
            let (leadx, trailx) = if momx > 0 { (x.wrapping_add(r), x.wrapping_sub(r)) } else { (x.wrapping_sub(r), x.wrapping_add(r)) };
            let (leady, traily) = if momy > 0 { (y.wrapping_add(r), y.wrapping_sub(r)) } else { (y.wrapping_sub(r), y.wrapping_add(r)) };
            self.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx.wrapping_add(momx), leady.wrapping_add(momy), true, false, TravFn::Slide);
            self.path_traverse(trailx, leady, trailx.wrapping_add(momx), leady.wrapping_add(momy), true, false, TravFn::Slide);
            self.path_traverse(leadx, traily, leadx.wrapping_add(momx), traily.wrapping_add(momy), true, false, TravFn::Slide);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let (momx, momy, x, y) = {
                    let t = &self.mobjs[mo as usize];
                    (t.momx, t.momy, t.x, t.y)
                };
                let newx = fmul(momx, self.bestslidefrac);
                let newy = fmul(momy, self.bestslidefrac);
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
            let (momx, momy) = (self.mobjs[mo as usize].momx, self.mobjs[mo as usize].momy);
            self.tmxmove = fmul(momx, self.bestslidefrac);
            self.tmymove = fmul(momy, self.bestslidefrac);
            self.hit_slide_line(self.bestslideline);
            let (x, y) = {
                let t = &mut self.mobjs[mo as usize];
                t.momx = self.tmxmove;
                t.momy = self.tmymove;
                (t.x, t.y)
            };
            if self.try_move(mo, x.wrapping_add(self.tmxmove), y.wrapping_add(self.tmymove)) {
                return;
            }
        }
    }

    fn stairstep(&mut self, mo: u32) {
        let (x, y, momx, momy) = {
            let t = &self.mobjs[mo as usize];
            (t.x, t.y, t.momx, t.momy)
        };
        if !self.try_move(mo, x, y.wrapping_add(momy)) {
            let (x, y) = (self.mobjs[mo as usize].x, self.mobjs[mo as usize].y);
            self.try_move(mo, x.wrapping_add(momx), y);
        }
    }

    fn hit_slide_line(&mut self, li: u32) {
        let ld = &self.lines[li as usize];
        if ld.slopetype == ST_HORIZONTAL {
            self.tmymove = 0;
            return;
        }
        if ld.slopetype == ST_VERTICAL {
            self.tmxmove = 0;
            return;
        }
        let sm = &self.mobjs[self.slidemo as usize];
        let side = point_on_line_side(sm.x, sm.y, ld);
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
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
        let newlen = fmul(movelen, finecosine(da));
        self.tmxmove = fmul(newlen, finecosine(la));
        self.tmymove = fmul(newlen, finesine(la));
    }

    fn ptr_slide_traverse(&mut self, ic: Intercept) -> bool {
        let li = ic.d;
        let ld = &self.lines[li as usize];
        let blocking;
        if ld.flags & ML_TWOSIDED == 0 {
            let sm = &self.mobjs[self.slidemo as usize];
            if point_on_line_side(sm.x, sm.y, ld) != 0 {
                return true;
            }
            blocking = true;
        } else {
            self.line_opening(li);
            let sm = &self.mobjs[self.slidemo as usize];
            blocking = self.openrange < sm.height
                || self.opentop.wrapping_sub(sm.z) < sm.height
                || self.openbottom.wrapping_sub(sm.z) > 24 * FRACUNIT;
            if !blocking {
                return true;
            }
        }
        if ic.frac < self.bestslidefrac {
            self.bestslidefrac = ic.frac;
            self.bestslideline = li;
        }
        false
    }

    // ---------------- traces ----------------
    fn add_intercept(&mut self, frac: Fixed, isaline: bool, d: u32) {
        self.intercepts.push(Intercept { frac, isaline, d });
        let n = self.intercepts.len();
        if n > 130 {
            self.intercepts_overrun(n, frac, isaline);
        }
    }

    fn intercepts_overrun(&mut self, n: usize, frac: Fixed, isaline: bool) {
        let kind: i32 = if isaline { 1 } else { 0 };
        let low = frac as i16;
        let high = (frac >> 16) as i16;
        match n {
            131 => self.openbottom = kind,
            143 => self.bulletslope = kind,
            145 => {
                self.playerstarts[0].angle = low;
                self.playerstarts[0].type_ = high;
                self.playerstarts[0].options = kind as i16;
                self.playerstarts[1].x = 0;
            }
            146 => {
                self.playerstarts[1].type_ = low;
                self.playerstarts[1].options = high;
                self.playerstarts[2].x = kind as i16;
                self.playerstarts[2].y = 0;
            }
            147 => {
                self.playerstarts[2].options = low;
                self.playerstarts[3].x = high;
                self.playerstarts[3].y = kind as i16;
                self.playerstarts[3].angle = 0;
            }
            148 => self.bmapwidth = kind,
            149 => {
                self.bmaporgx = frac;
                self.bmaporgy = kind;
            }
            150 => self.bmapheight = frac,
            _ => {}
        }
    }

    fn pit_add_line_intercepts(&mut self, li: u32) -> bool {
        let ld = &self.lines[li as usize];
        let tr = self.trace;
        let (s1, s2);
        if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(ld.v1.x, ld.v1.y, &tr);
            s2 = point_on_divline_side(ld.v2.x, ld.v2.y, &tr);
        } else {
            s1 = point_on_line_side(tr.x, tr.y, ld);
            s2 = point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: ld.v1.x, y: ld.v1.y, dx: ld.dx, dy: ld.dy };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, true, li);
        true
    }

    fn pit_add_thing_intercepts(&mut self, th: u32) -> bool {
        let t = &self.mobjs[th as usize];
        let tr = self.trace;
        let tracepositive = (tr.dx ^ tr.dy) > 0;
        let (x1, y1, x2, y2) = if tracepositive {
            (t.x.wrapping_sub(t.radius), t.y.wrapping_add(t.radius), t.x.wrapping_add(t.radius), t.y.wrapping_sub(t.radius))
        } else {
            (t.x.wrapping_sub(t.radius), t.y.wrapping_sub(t.radius), t.x.wrapping_add(t.radius), t.y.wrapping_add(t.radius))
        };
        let s1 = point_on_divline_side(x1, y1, &tr);
        let s2 = point_on_divline_side(x2, y2, &tr);
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, false, th);
        true
    }

    pub fn path_traverse(&mut self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, addlines: bool, addthings: bool, trav: TravFn) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        let mut x1 = x1;
        let mut y1 = y1;
        if (x1.wrapping_sub(self.bmaporgx) & ((128 << 16) - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.bmaporgy) & ((128 << 16) - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(self.bmaporgx);
        let y1 = y1.wrapping_sub(self.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        let x2 = x2.wrapping_sub(self.bmaporgx);
        let y2 = y2.wrapping_sub(self.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial_x, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial_x = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial_x = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial_x = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> MAPBTOFRAC).wrapping_add(fmul(partial_x, ystep));
        let (mapystep, partial_y, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial_y = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial_y = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial_y = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fmul(partial_y, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if addlines && !self.block_lines_iterator(mapx, mapy, 1) {
                return false;
            }
            if addthings {
                let mut m = self.block_first(mapx, mapy);
                while m != NONE {
                    self.pit_add_thing_intercepts(m);
                    m = self.mobjs[m as usize].bnext;
                }
            }
            if mapx == xt2 && mapy == yt2 {
                break;
            }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        self.traverse_intercepts(trav, FRACUNIT)
    }

    fn traverse_intercepts(&mut self, trav: TravFn, maxfrac: Fixed) -> bool {
        let mut list = std::mem::take(&mut self.intercepts);
        list.sort_by_key(|i| i.frac);
        let mut result = true;
        for ic in list.iter() {
            if ic.frac > maxfrac {
                break;
            }
            let r = match trav {
                TravFn::Slide => self.ptr_slide_traverse(*ic),
                TravFn::Aim => self.ptr_aim_traverse(*ic),
                TravFn::Shoot => self.ptr_shoot_traverse(*ic),
                TravFn::Use => self.ptr_use_traverse(*ic),
            };
            if !r {
                result = false;
                break;
            }
        }
        list.clear();
        self.intercepts = list;
        result
    }

    // ---------------- aiming and shooting ----------------
    fn shooter_vals(&self, t: u32) -> (Fixed, Fixed, Fixed, Fixed) {
        if t == NONE {
            (0, 0, 0, 0)
        } else {
            let m = &self.mobjs[t as usize];
            (m.x, m.y, m.z, m.height)
        }
    }

    fn ptr_aim_traverse(&mut self, ic: Intercept) -> bool {
        if ic.isaline {
            let li = ic.d;
            let (flags, fs, bs) = {
                let l = &self.lines[li as usize];
                (l.flags, l.frontsector, l.backsector)
            };
            if flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.line_opening(li);
            if self.openbottom >= self.opentop {
                return false;
            }
            let dist = fmul(self.attackrange, ic.frac);
            let (fdiffer, cdiffer) = if bs == NONE {
                (true, true)
            } else {
                let f = &self.sectors[fs as usize];
                let b = &self.sectors[bs as usize];
                (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
            };
            if fdiffer {
                let slope = fdiv(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if cdiffer {
                let slope = fdiv(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
            return true;
        }
        let th = ic.d;
        if th == self.shootthing {
            return true;
        }
        let t = &self.mobjs[th as usize];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fmul(self.attackrange, ic.frac);
        let mut thingtopslope = fdiv(t.z.wrapping_add(t.height).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.bottomslope {
            return true;
        }
        let mut thingbottomslope = fdiv(t.z.wrapping_sub(self.shootz), dist);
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
        self.linetarget = th;
        false
    }

    fn ptr_shoot_traverse(&mut self, ic: Intercept) -> bool {
        if ic.isaline {
            let li = ic.d;
            let (flags, special, fs, bs) = {
                let l = &self.lines[li as usize];
                (l.flags, l.special, l.frontsector, l.backsector)
            };
            if special != 0 {
                let st = self.shootthing;
                self.shoot_special_line(st, li);
            }
            let mut hit = false;
            if flags & ML_TWOSIDED == 0 {
                hit = true;
            } else {
                self.line_opening(li);
                let dist = fmul(self.attackrange, ic.frac);
                let (fdiffer, cdiffer) = if bs == NONE {
                    (true, true)
                } else {
                    let f = &self.sectors[fs as usize];
                    let b = &self.sectors[bs as usize];
                    (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
                };
                if fdiffer {
                    let slope = fdiv(self.openbottom.wrapping_sub(self.shootz), dist);
                    if slope > self.aimslope {
                        hit = true;
                    }
                }
                if !hit && cdiffer {
                    let slope = fdiv(self.opentop.wrapping_sub(self.shootz), dist);
                    if slope < self.aimslope {
                        hit = true;
                    }
                }
                if !hit {
                    return true;
                }
            }
            let frac = ic.frac.wrapping_sub(fdiv(4 * FRACUNIT, self.attackrange));
            let x = self.trace.x.wrapping_add(fmul(self.trace.dx, frac));
            let y = self.trace.y.wrapping_add(fmul(self.trace.dy, frac));
            let z = self.shootz.wrapping_add(fmul(self.aimslope, fmul(frac, self.attackrange)));
            let f = &self.sectors[fs as usize];
            if f.ceilingpic == self.skyflatnum {
                if z > f.ceilingheight {
                    return false;
                }
                if bs != NONE && self.sectors[bs as usize].ceilingpic == self.skyflatnum {
                    return false;
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = ic.d;
        if th == self.shootthing {
            return true;
        }
        let (tflags, tz, th_h) = {
            let t = &self.mobjs[th as usize];
            (t.flags, t.z, t.height)
        };
        if tflags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fmul(self.attackrange, ic.frac);
        let thingtopslope = fdiv(tz.wrapping_add(th_h).wrapping_sub(self.shootz), dist);
        if thingtopslope < self.aimslope {
            return true;
        }
        let thingbottomslope = fdiv(tz.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.aimslope {
            return true;
        }
        let frac = ic.frac.wrapping_sub(fdiv(10 * FRACUNIT, self.attackrange));
        let x = self.trace.x.wrapping_add(fmul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fmul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fmul(self.aimslope, fmul(frac, self.attackrange)));
        if tflags & MF_NO_BLOOD != 0 {
            self.spawn_puff(x, y, z);
        } else {
            let d = self.la_damage;
            self.spawn_blood(x, y, z, d);
        }
        if self.la_damage != 0 {
            let st = self.shootthing;
            let d = self.la_damage;
            self.damage_mobj(th, st, st, d);
        }
        false
    }

    pub fn aim_line_attack(&mut self, t1: u32, angle: Angle, distance: Fixed) -> Fixed {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        let (x, y, z, h) = self.shooter_vals(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = NONE;
        self.path_traverse(x, y, x2, y2, true, true, TravFn::Aim);
        if self.linetarget != NONE {
            self.aimslope
        } else {
            0
        }
    }

    pub fn line_attack(&mut self, t1: u32, angle: Angle, distance: Fixed, slope: Fixed, damage: i32) {
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        self.shootthing = t1;
        self.la_damage = damage;
        let (x, y, z, h) = self.shooter_vals(t1);
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(an)));
        self.shootz = z.wrapping_add(h >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.path_traverse(x, y, x2, y2, true, true, TravFn::Shoot);
    }

    // ---------------- use ----------------
    fn ptr_use_traverse(&mut self, ic: Intercept) -> bool {
        let li = ic.d;
        if self.lines[li as usize].special == 0 {
            self.line_opening(li);
            if self.openrange <= 0 {
                let u = self.usething;
                self.start_sound(Origin::Mobj(u), SFX_NOWAY);
                return false;
            }
            return true;
        }
        let u = &self.mobjs[self.usething as usize];
        let side = point_on_line_side(u.x, u.y, &self.lines[li as usize]);
        let ut = self.usething;
        self.use_special_line(ut, li, side);
        false
    }

    pub fn use_lines(&mut self, pl: usize) {
        let mo = self.players[pl].mo;
        self.usething = mo;
        let m = &self.mobjs[mo as usize];
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        let x1 = m.x;
        let y1 = m.y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(an)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(an)));
        self.path_traverse(x1, y1, x2, y2, true, false, TravFn::Use);
    }

    // ---------------- blasts ----------------
    fn pit_radius_attack(&mut self, th: u32) -> bool {
        let t = &self.mobjs[th as usize];
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if t.type_ == MT_CYBERDEMON || t.type_ == MT_SPIDER_MASTERMIND {
            return true;
        }
        let bs = &self.mobjs[self.bombspot as usize];
        let dx = t.x.wrapping_sub(bs.x).wrapping_abs();
        let dy = t.y.wrapping_sub(bs.y).wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(t.radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return true;
        }
        let spot = self.bombspot;
        if self.check_sight(th, spot) {
            let src = self.bombsource;
            let d = self.bombdamage - dist;
            self.damage_mobj(th, spot, src, d);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: u32, source: u32, damage: i32) {
        let dist = damage.wrapping_shl(FRACBITS as u32);
        let (sx, sy) = (self.mobjs[spot as usize].x, self.mobjs[spot as usize].y);
        let yh = sy.wrapping_add(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let yl = sy.wrapping_sub(dist).wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
        let xh = sx.wrapping_add(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        let xl = sx.wrapping_sub(dist).wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things_iterator(x, y, ThingFn::RadiusAttack);
            }
        }
    }

    // ---------------- arch-vile corpse search ----------------
    fn pit_vile_check(&mut self, th: u32) -> bool {
        let t = &self.mobjs[th as usize];
        if t.flags & MF_CORPSE == 0 {
            return true;
        }
        if t.tics != -1 {
            return true;
        }
        if self.t.mobjinfo[t.type_ as usize].raisestate == 0 {
            return true;
        }
        let maxdist = self.t.mobjinfo[t.type_ as usize].radius.wrapping_add(self.t.mobjinfo[MT_ARCH_VILE as usize].radius);
        if t.x.wrapping_sub(self.viletryx).wrapping_abs() > maxdist || t.y.wrapping_sub(self.viletryy).wrapping_abs() > maxdist {
            return true;
        }
        self.corpsehit = th;
        {
            let c = &mut self.mobjs[th as usize];
            c.momx = 0;
            c.momy = 0;
            c.height = c.height.wrapping_shl(2);
        }
        let (x, y) = (self.mobjs[th as usize].x, self.mobjs[th as usize].y);
        let check = self.check_position(th, x, y);
        let c = &mut self.mobjs[self.corpsehit as usize];
        c.height >>= 2;
        !check
    }

    /// Search for a corpse around (x,y); returns the corpse or NONE.
    pub fn vile_search(&mut self, vile: u32, x: Fixed, y: Fixed) -> u32 {
        self.viletryx = x;
        self.viletryy = y;
        self.vileobj = vile;
        let xl = x.wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let xh = x.wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yl = y.wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        let yh = y.wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS * 2) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things_iterator(bx, by, ThingFn::VileCheck) {
                    return self.corpsehit;
                }
            }
        }
        NONE
    }

    // ---------------- sight ----------------
    pub fn check_sight(&mut self, t1: u32, t2: u32) -> bool {
        let (s1, x1, y1, z1, h1) = {
            let a = &self.mobjs[t1 as usize];
            (self.subsectors[a.subsector as usize].sector as usize, a.x, a.y, a.z, a.height)
        };
        let (s2, x2, y2, z2, h2) = {
            let b = &self.mobjs[t2 as usize];
            (self.subsectors[b.subsector as usize].sector as usize, b.x, b.y, b.z, b.height)
        };
        let pnum = s1 * self.numsectors + s2;
        let byte = pnum >> 3;
        let bit = 1u8 << (pnum & 7);
        if byte < self.rejectmatrix.len() && self.rejectmatrix[byte] & bit != 0 {
            return false;
        }
        self.validcount += 1;
        self.sightzstart = z1.wrapping_add(h1).wrapping_sub(h1 >> 2);
        self.sight_topslope = z2.wrapping_add(h2).wrapping_sub(self.sightzstart);
        self.sight_bottomslope = z2.wrapping_sub(self.sightzstart);
        self.strace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        self.t2x = x2;
        self.t2y = y2;
        if self.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        self.cross_bsp_node((self.nodes.len() - 1) as u16)
    }

    fn cross_subsector(&mut self, num: u32) -> bool {
        let ss = self.subsectors[num as usize];
        for i in 0..ss.numlines {
            let seg = self.segs[(ss.firstline + i) as usize];
            let li = seg.linedef as usize;
            if self.lines[li].validcount == self.validcount {
                continue;
            }
            self.lines[li].validcount = self.validcount;
            let line = &self.lines[li];
            let v1 = line.v1;
            let v2 = line.v2;
            let s1 = divline_side(v1.x, v1.y, &self.strace);
            let s2 = divline_side(v2.x, v2.y, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 || line.backsector == NONE {
                return false;
            }
            let front = &self.sectors[seg.frontsector as usize];
            let back = &self.sectors[seg.backsector as usize];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fdiv(openbottom.wrapping_sub(self.sightzstart), frac);
                if slope > self.sight_bottomslope {
                    self.sight_bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fdiv(opentop.wrapping_sub(self.sightzstart), frac);
                if slope < self.sight_topslope {
                    self.sight_topslope = slope;
                }
            }
            if self.sight_topslope <= self.sight_bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, bspnum: u16) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            return self.cross_subsector((bspnum & !NF_SUBSECTOR) as u32);
        }
        let node = self.nodes[bspnum as usize];
        let dl = DivLine { x: node.x, y: node.y, dx: node.dx, dy: node.dy };
        let mut side = divline_side(self.strace.x, self.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(node.children[side as usize]) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(node.children[(side ^ 1) as usize])
    }
}

// ---------------- free functions ----------------
#[inline]
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as usize;
        }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as usize;
        }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if (node.dy ^ node.dx ^ dx ^ dy) < 0 {
        if (node.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fmul(node.dy >> FRACBITS, dx);
    let right = fmul(dy, node.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

#[inline]
pub fn point_on_line_side(x: Fixed, y: Fixed, line: &Line) -> i32 {
    if line.dx == 0 {
        if x <= line.v1.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.v1.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.v1.x);
    let dy = y.wrapping_sub(line.v1.y);
    let left = fmul(line.dy >> FRACBITS, dx);
    let right = fmul(dy, line.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

#[inline]
pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &DivLine) -> i32 {
    if line.dx == 0 {
        if x <= line.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    if (line.dy ^ line.dx ^ dx ^ dy) < 0 {
        if (line.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fmul(line.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, line.dx >> 8);
    if right < left {
        0
    } else {
        1
    }
}

pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (p1, p2);
    match ld.slopetype {
        ST_HORIZONTAL => {
            let mut a = (tmbox[BOXTOP] > ld.v1.y) as i32;
            let mut b = (tmbox[BOXBOTTOM] > ld.v1.y) as i32;
            if ld.dx < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        ST_VERTICAL => {
            let mut a = (tmbox[BOXRIGHT] < ld.v1.x) as i32;
            let mut b = (tmbox[BOXLEFT] < ld.v1.x) as i32;
            if ld.dy < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        ST_POSITIVE => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        _ => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p1 == p2 {
        p1
    } else {
        -1
    }
}

#[inline]
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    // v2 = trace, v1 = the other line (argument order as in the original: P_InterceptVector(trace, line))
    let den = fmul(v1.dy >> 8, v2.dx).wrapping_sub(fmul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fmul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fmul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fdiv(num, den)
}

#[inline]
fn divline_side(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
    if node.dx == 0 {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return (node.dy > 0) as i32;
        }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return (node.dx < 0) as i32;
        }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
    if right < left {
        return 0;
    }
    if left == right {
        return 2;
    }
    1
}
