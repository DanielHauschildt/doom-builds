//! Movement, collision, hitscan and sight (spec/05).
use crate::game::Game;
use crate::math::*;
use crate::mobj::*;
use crate::tables::*;
use crate::types::*;

const MAXRADIUS: i32 = 32 * FRACUNIT;
const MBS: i32 = 23; // MAPBLOCKSHIFT
const PT_ADDLINES: i32 = 1;
const PT_ADDTHINGS: i32 = 2;

type Trav = fn(&mut Game, Intercept) -> bool;

pub fn point_on_line_side(x: i32, y: i32, l: &Line) -> i32 {
    if l.dx == 0 {
        return if x <= l.v1.0 { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.v1.1 { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let dx = x - l.v1.0;
    let dy = y - l.v1.1;
    let left = fixed_mul(l.dy >> 16, dx);
    let right = fixed_mul(dy, l.dx >> 16);
    (right >= left) as i32
}

fn box_on_line_side(b: &[i32; 4], l: &Line) -> i32 {
    let (p1, p2);
    match l.slopetype {
        Slope::Horizontal => {
            let f = (l.dx < 0) as i32;
            p1 = (b[BOXTOP] > l.v1.1) as i32 ^ f;
            p2 = (b[BOXBOTTOM] > l.v1.1) as i32 ^ f;
        }
        Slope::Vertical => {
            let f = (l.dy < 0) as i32;
            p1 = (b[BOXRIGHT] < l.v1.0) as i32 ^ f;
            p2 = (b[BOXLEFT] < l.v1.0) as i32 ^ f;
        }
        Slope::Positive => {
            p1 = point_on_line_side(b[BOXLEFT], b[BOXTOP], l);
            p2 = point_on_line_side(b[BOXRIGHT], b[BOXBOTTOM], l);
        }
        Slope::Negative => {
            p1 = point_on_line_side(b[BOXRIGHT], b[BOXTOP], l);
            p2 = point_on_line_side(b[BOXLEFT], b[BOXBOTTOM], l);
        }
    }
    if p1 == p2 {
        p1
    } else {
        -1
    }
}

fn line_divline(l: &Line) -> Divline {
    Divline { x: l.v1.0, y: l.v1.1, dx: l.dx, dy: l.dy }
}

impl Game {
    pub fn p_line_opening(&mut self, l: usize) {
        let l = &self.lines[l];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let f = &self.sectors[l.front];
        let b = &self.sectors[l.back];
        self.opentop = f.ceilingheight.min(b.ceilingheight);
        if f.floorheight > b.floorheight {
            self.openbottom = f.floorheight;
            self.lowfloor = b.floorheight;
        } else {
            self.openbottom = b.floorheight;
            self.lowfloor = f.floorheight;
        }
        self.openrange = self.opentop - self.openbottom;
    }

    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        while n & 0x8000 == 0 {
            let node = &self.nodes[n];
            n = node.children[point_on_node_side(x, y, &node.l) as usize];
        }
        n & 0x7FFF
    }

    fn block_index(&self, bx: i32, by: i32) -> usize {
        if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
            by.wrapping_mul(self.bmapwidth).wrapping_add(bx) as usize
        } else {
            NIL
        }
    }

    pub fn p_unset_thing_position(&mut self, m: usize) {
        let mo = &self.mo[m];
        let (flags, sn, sp, bn, bp, x, y) = (mo.flags, mo.snext, mo.sprev, mo.bnext, mo.bprev, mo.x, mo.y);
        if flags & MF_NOSECTOR == 0 {
            if sn != NIL {
                self.mo[sn].sprev = sp;
            }
            if sp != NIL {
                self.mo[sp].snext = sn;
            } else {
                let s = self.mo_sector(m);
                self.sectors[s].thinglist = sn;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if bn != NIL {
                self.mo[bn].bprev = bp;
            }
            if bp != NIL {
                self.mo[bp].bnext = bn;
            } else {
                let i = self.block_index((x - self.bmaporgx) >> MBS, (y - self.bmaporgy) >> MBS);
                if let Some(l) = self.blocklinks.get_mut(i) {
                    *l = bn;
                }
            }
        }
    }

    pub fn p_set_thing_position(&mut self, m: usize) {
        let (x, y, flags) = (self.mo[m].x, self.mo[m].y, self.mo[m].flags);
        let ss = self.point_in_subsector(x, y);
        self.mo[m].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let s = self.subsectors[ss].sector;
            let head = self.sectors[s].thinglist;
            self.mo[m].sprev = NIL;
            self.mo[m].snext = head;
            if head != NIL {
                self.mo[head].sprev = m;
            }
            self.sectors[s].thinglist = m;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let i = self.block_index((x - self.bmaporgx) >> MBS, (y - self.bmaporgy) >> MBS);
            self.mo[m].bprev = NIL;
            self.mo[m].bnext = NIL;
            if let Some(&head) = self.blocklinks.get(i) {
                self.mo[m].bnext = head;
                if head != NIL {
                    self.mo[head].bprev = m;
                }
                self.blocklinks[i] = m;
            }
        }
    }

    pub fn p_block_lines_iterator(&mut self, x: i32, y: i32, f: fn(&mut Game, usize) -> bool) -> bool {
        let i = self.block_index(x, y);
        if i == NIL {
            return true;
        }
        let Some(&off) = self.blockmap.get(4 + i) else { return true };
        let mut p = off as isize;
        loop {
            let Some(&n) = usize::try_from(p).ok().and_then(|p| self.blockmap.get(p)) else { return true };
            if n == -1 {
                return true;
            }
            p += 1;
            let l = n as usize;
            if self.lines[l].validcount == self.validcount {
                continue;
            }
            self.lines[l].validcount = self.validcount;
            if !f(self, l) {
                return false;
            }
        }
    }

    pub fn p_block_things_iterator(&mut self, x: i32, y: i32, f: fn(&mut Game, usize) -> bool) -> bool {
        let i = self.block_index(x, y);
        let mut m = self.blocklinks.get(i).copied().unwrap_or(NIL);
        while m != NIL {
            if !f(self, m) {
                return false;
            }
            m = self.mo[m].bnext;
        }
        true
    }

    // ---- position checks ---------------------------------------------------

    fn pit_check_thing(&mut self, t: usize) -> bool {
        let tm = self.tmthing;
        let th = &self.mo[t];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let tmo = &self.mo[tm];
        let bd = th.radius + tmo.radius;
        if iabs(th.x - self.tmx) >= bd || iabs(th.y - self.tmy) >= bd {
            return true;
        }
        if t == tm {
            return true;
        }
        if tmo.flags & MF_SKULLFLY != 0 {
            let info = self.mobjinfo[tmo.typ];
            let damage = (self.p_random() % 8 + 1) * info.damage;
            self.p_damage_mobj(t, tm, tm, damage);
            let tmo = &mut self.mo[tm];
            tmo.flags &= !MF_SKULLFLY;
            tmo.momx = 0;
            tmo.momy = 0;
            tmo.momz = 0;
            self.p_set_mobj_state(tm, info.spawnstate);
            return false;
        }
        if tmo.flags & MF_MISSILE != 0 {
            if tmo.z > th.z + th.height || tmo.z + tmo.height < th.z {
                return true;
            }
            let src = tmo.target;
            if src != NIL {
                let st = self.mo[src].typ;
                if st == th.typ
                    || (st == MT_KNIGHT && th.typ == MT_BRUISER)
                    || (st == MT_BRUISER && th.typ == MT_KNIGHT)
                {
                    if t == src {
                        return true;
                    }
                    if th.typ != MT_PLAYER {
                        return false;
                    }
                }
            }
            if th.flags & MF_SHOOTABLE == 0 {
                return th.flags & MF_SOLID == 0;
            }
            let dmg = self.mobjinfo[tmo.typ].damage;
            let damage = (self.p_random() % 8 + 1) * dmg;
            self.p_damage_mobj(t, tm, src, damage);
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.tmflags & MF_PICKUP != 0 {
                self.p_touch_special_thing(t, tm);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    fn pit_check_line(&mut self, l: usize) -> bool {
        let ld = &self.lines[l];
        let b = &self.tmbbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || b[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || b[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || b[BOXBOTTOM] >= ld.bbox[BOXTOP]
        {
            return true;
        }
        if box_on_line_side(b, ld) != -1 {
            return true;
        }
        if ld.back == NIL {
            return false;
        }
        let tmo = &self.mo[self.tmthing];
        if tmo.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tmo.player == NIL && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        let special = ld.special;
        self.p_line_opening(l);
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
        if special != 0 {
            let n = self.numspechit as usize;
            if self.spechit.len() <= n {
                self.spechit.resize(n + 1, 0);
            }
            self.spechit[n] = l;
            self.numspechit += 1;
            // spec/05 quirk 6: emulate the DOS memory layout behind spechit[8]
            let addr = 0x01C09C98i32.wrapping_add((l as i32).wrapping_mul(0x3E));
            match self.numspechit {
                n @ 9..=12 => self.tmbbox[n as usize - 9] = addr,
                13 => self.crushchange = addr,
                14 => self.nofit = addr,
                _ => {}
            }
        }
        true
    }

    fn set_tm(&mut self, m: usize, x: i32, y: i32) {
        self.tmthing = m;
        self.tmflags = self.mo[m].flags;
        self.tmx = x;
        self.tmy = y;
        let r = self.mo[m].radius;
        self.tmbbox[BOXTOP] = y + r;
        self.tmbbox[BOXBOTTOM] = y - r;
        self.tmbbox[BOXRIGHT] = x + r;
        self.tmbbox[BOXLEFT] = x - r;
        let ss = self.point_in_subsector(x, y);
        let s = &self.sectors[self.subsectors[ss].sector];
        self.ceilingline = NIL;
        self.tmfloorz = s.floorheight;
        self.tmdropoffz = s.floorheight;
        self.tmceilingz = s.ceilingheight;
        self.validcount += 1;
        self.numspechit = 0;
    }

    fn tm_things(&mut self, f: fn(&mut Game, usize) -> bool) -> bool {
        let xl = (self.tmbbox[BOXLEFT] - self.bmaporgx - MAXRADIUS) >> MBS;
        let xh = (self.tmbbox[BOXRIGHT] - self.bmaporgx + MAXRADIUS) >> MBS;
        let yl = (self.tmbbox[BOXBOTTOM] - self.bmaporgy - MAXRADIUS) >> MBS;
        let yh = (self.tmbbox[BOXTOP] - self.bmaporgy + MAXRADIUS) >> MBS;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.p_block_things_iterator(bx, by, f) {
                    return false;
                }
            }
        }
        true
    }

    pub fn p_check_position(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.set_tm(m, x, y);
        if self.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        if !self.tm_things(Game::pit_check_thing) {
            return false;
        }
        let xl = (self.tmbbox[BOXLEFT] - self.bmaporgx) >> MBS;
        let xh = (self.tmbbox[BOXRIGHT] - self.bmaporgx) >> MBS;
        let yl = (self.tmbbox[BOXBOTTOM] - self.bmaporgy) >> MBS;
        let yh = (self.tmbbox[BOXTOP] - self.bmaporgy) >> MBS;
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.p_block_lines_iterator(bx, by, Game::pit_check_line) {
                    return false;
                }
            }
        }
        true
    }

    pub fn p_try_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.floatok = false;
        if !self.p_check_position(m, x, y) {
            return false;
        }
        let mo = &self.mo[m];
        if mo.flags & MF_NOCLIP == 0 {
            if self.tmceilingz - self.tmfloorz < mo.height {
                return false;
            }
            self.floatok = true;
            if mo.flags & MF_TELEPORT == 0 && self.tmceilingz - mo.z < mo.height {
                return false;
            }
            if mo.flags & MF_TELEPORT == 0 && self.tmfloorz - mo.z > 24 * FRACUNIT {
                return false;
            }
            if mo.flags & (MF_DROPOFF | MF_FLOAT) == 0 && self.tmfloorz - self.tmdropoffz > 24 * FRACUNIT {
                return false;
            }
        }
        self.p_unset_thing_position(m);
        let mo = &mut self.mo[m];
        let (oldx, oldy) = (mo.x, mo.y);
        mo.floorz = self.tmfloorz;
        mo.ceilingz = self.tmceilingz;
        mo.x = x;
        mo.y = y;
        self.p_set_thing_position(m);
        if self.mo[m].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let old = self.numspechit;
                self.numspechit = old - 1;
                if old == 0 {
                    break;
                }
                let l = self.spechit[self.numspechit as usize];
                let ld = &self.lines[l];
                let side = point_on_line_side(self.mo[m].x, self.mo[m].y, ld);
                let oldside = point_on_line_side(oldx, oldy, ld);
                if side != oldside && ld.special != 0 {
                    self.p_cross_special_line(l, oldside, m);
                }
            }
        }
        true
    }

    fn p_thing_height_clip(&mut self, m: usize) -> bool {
        let onfloor = self.mo[m].z == self.mo[m].floorz;
        let (x, y) = (self.mo[m].x, self.mo[m].y);
        self.p_check_position(m, x, y);
        let mo = &mut self.mo[m];
        mo.floorz = self.tmfloorz;
        mo.ceilingz = self.tmceilingz;
        if onfloor {
            mo.z = mo.floorz;
        } else if mo.z + mo.height > mo.ceilingz {
            mo.z = mo.ceilingz - mo.height;
        }
        mo.ceilingz - mo.floorz >= mo.height
    }

    fn pit_stomp_thing(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = self.tmthing;
        let bd = th.radius + self.mo[tm].radius;
        if iabs(th.x - self.tmx) >= bd || iabs(th.y - self.tmy) >= bd || t == tm {
            return true;
        }
        if self.mo[tm].player == NIL && self.gamemap != 30 {
            return false;
        }
        self.p_damage_mobj(t, tm, tm, 10000);
        true
    }

    pub fn p_teleport_move(&mut self, m: usize, x: i32, y: i32) -> bool {
        self.set_tm(m, x, y);
        if !self.tm_things(Game::pit_stomp_thing) {
            return false;
        }
        self.p_unset_thing_position(m);
        let mo = &mut self.mo[m];
        mo.floorz = self.tmfloorz;
        mo.ceilingz = self.tmceilingz;
        mo.x = x;
        mo.y = y;
        self.p_set_thing_position(m);
        true
    }

    // ---- sliding ------------------------------------------------------------

    fn p_hit_slide_line(&mut self, l: usize) {
        let ld = &self.lines[l];
        if ld.slopetype == Slope::Horizontal {
            self.tmymove = 0;
            return;
        }
        if ld.slopetype == Slope::Vertical {
            self.tmxmove = 0;
            return;
        }
        let mo = &self.mo[self.slidemo];
        let side = point_on_line_side(mo.x, mo.y, ld);
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut delta = moveangle.wrapping_sub(lineangle);
        if delta > ANG180 {
            delta = delta.wrapping_add(ANG180);
        }
        let la = (lineangle >> 19) as usize;
        let movelen = aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine((delta >> 19) as usize));
        self.tmxmove = fixed_mul(newlen, finecosine(la));
        self.tmymove = fixed_mul(newlen, finesine(la));
    }

    fn ptr_slide_traverse(&mut self, i: Intercept) -> bool {
        let l = i.d;
        let ld = &self.lines[l];
        let (mx, my, mz, mh) = {
            let m = &self.mo[self.slidemo];
            (m.x, m.y, m.z, m.height)
        };
        if ld.flags & ML_TWOSIDED == 0 {
            if point_on_line_side(mx, my, ld) != 0 {
                return true;
            }
        } else {
            self.p_line_opening(l);
            if self.openrange >= mh && self.opentop - mz >= mh && self.openbottom - mz <= 24 * FRACUNIT {
                return true;
            }
        }
        if i.frac < self.bestslidefrac {
            self.bestslidefrac = i.frac;
            self.bestslideline = l;
        }
        false
    }

    pub fn p_slide_move(&mut self, m: usize) {
        self.slidemo = m;
        let mut hit = 0;
        loop {
            hit += 1;
            if hit == 3 {
                break;
            }
            let mo = &self.mo[m];
            let (x, y, r, mx, my) = (mo.x, mo.y, mo.radius, mo.momx, mo.momy);
            let (leadx, trailx) = if mx > 0 { (x + r, x - r) } else { (x - r, x + r) };
            let (leady, traily) = if my > 0 { (y + r, y - r) } else { (y - r, y + r) };
            self.bestslidefrac = FRACUNIT + 1;
            self.p_path_traverse(leadx, leady, leadx + mx, leady + my, PT_ADDLINES, Game::ptr_slide_traverse);
            self.p_path_traverse(trailx, leady, trailx + mx, leady + my, PT_ADDLINES, Game::ptr_slide_traverse);
            self.p_path_traverse(leadx, traily, leadx + mx, traily + my, PT_ADDLINES, Game::ptr_slide_traverse);
            if self.bestslidefrac == FRACUNIT + 1 {
                break;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let nx = fixed_mul(mx, self.bestslidefrac);
                let ny = fixed_mul(my, self.bestslidefrac);
                if !self.p_try_move(m, x + nx, y + ny) {
                    break;
                }
            }
            self.bestslidefrac = FRACUNIT - (self.bestslidefrac + 0x800);
            if self.bestslidefrac > FRACUNIT {
                self.bestslidefrac = FRACUNIT;
            }
            if self.bestslidefrac <= 0 {
                return;
            }
            // momentum is re-read: a crossed line may have changed it
            self.tmxmove = fixed_mul(self.mo[m].momx, self.bestslidefrac);
            self.tmymove = fixed_mul(self.mo[m].momy, self.bestslidefrac);
            self.p_hit_slide_line(self.bestslideline);
            let (tx, ty) = (self.tmxmove, self.tmymove);
            let mo = &mut self.mo[m];
            mo.momx = tx;
            mo.momy = ty;
            let (nx, ny) = (mo.x + tx, mo.y + ty);
            if self.p_try_move(m, nx, ny) {
                return;
            }
        }
        // stairstep
        let (nx, ny) = (self.mo[m].x, self.mo[m].y + self.mo[m].momy);
        if !self.p_try_move(m, nx, ny) {
            let (nx, ny) = (self.mo[m].x + self.mo[m].momx, self.mo[m].y);
            self.p_try_move(m, nx, ny);
        }
    }

    // ---- path traversal ------------------------------------------------------

    fn add_intercept(&mut self, i: Intercept) {
        let n = self.intercepts.len() as i32;
        self.intercepts.push(i);
        if n > 128 {
            // spec/05 quirk 7; the third (pointer) write is not reproducible and skipped
            let loc = (n - 129) * 12;
            self.intercepts_overrun(loc, i.frac);
            self.intercepts_overrun(loc + 4, i.isaline as i32);
        }
    }

    fn intercepts_overrun(&mut self, loc: i32, v: i32) {
        match loc {
            12 => self.lowfloor = v,
            16 => self.openbottom = v,
            20 => self.opentop = v,
            24 => self.openrange = v,
            160 => self.bulletslope = v,
            176..=212 => {
                for (k, w) in [(0, v & 0xFFFF), (1, (v >> 16) & 0xFFFF)] {
                    let i = (loc - 176) as usize / 2 + k;
                    let w = w as i16 as i32;
                    let m = &mut self.playerstarts[i / 5];
                    match i % 5 {
                        0 => m.x = w,
                        1 => m.y = w,
                        2 => m.angle = w,
                        3 => m.typ = w,
                        _ => m.options = w,
                    }
                }
            }
            220 => self.bmapwidth = v,
            228 => self.bmaporgx = v,
            232 => self.bmaporgy = v,
            240 => self.bmapheight = v,
            _ => {}
        }
    }

    fn pit_add_line_intercepts(&mut self, l: usize) -> bool {
        let ld = &self.lines[l];
        let t = self.trace;
        const T: i32 = 16 * FRACUNIT;
        let (s1, s2);
        if t.dx > T || t.dy > T || t.dx < -T || t.dy < -T {
            s1 = point_on_divline_side(ld.v1.0, ld.v1.1, &t);
            s2 = point_on_divline_side(ld.v2.0, ld.v2.1, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, ld);
            s2 = point_on_line_side(t.x + t.dx, t.y + t.dy, ld);
        }
        if s1 == s2 {
            return true;
        }
        let frac = intercept_vector(&t, &line_divline(ld));
        if frac < 0 {
            return true;
        }
        self.add_intercept(Intercept { frac, isaline: true, d: l });
        true
    }

    fn pit_add_thing_intercepts(&mut self, m: usize) -> bool {
        let mo = &self.mo[m];
        let r = mo.radius;
        let t = self.trace;
        let (x1, x2) = (mo.x - r, mo.x + r);
        let (y1, y2) = if (t.dx ^ t.dy) > 0 { (mo.y + r, mo.y - r) } else { (mo.y - r, mo.y + r) };
        if point_on_divline_side(x1, y1, &t) == point_on_divline_side(x2, y2, &t) {
            return true;
        }
        let dl = Divline { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        self.add_intercept(Intercept { frac, isaline: false, d: m });
        true
    }

    pub fn p_path_traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, flags: i32, trav: Trav) -> bool {
        let (mut x1, mut y1, mut x2, mut y2) = (x1, y1, x2, y2);
        self.validcount += 1;
        self.intercepts.clear();
        const BM: i32 = (128 << 16) - 1;
        if (x1 - self.bmaporgx) & BM == 0 {
            x1 += FRACUNIT;
        }
        if (y1 - self.bmaporgy) & BM == 0 {
            y1 += FRACUNIT;
        }
        self.trace = Divline { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        x1 -= self.bmaporgx;
        y1 -= self.bmaporgy;
        x2 -= self.bmaporgx;
        y2 -= self.bmaporgy;
        let (xt1, yt1, xt2, yt2) = (x1 >> MBS, y1 >> MBS, x2 >> MBS, y2 >> MBS);

        let (mapxstep, partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & 0xFFFF);
            ystep = fixed_div(y2 - y1, iabs(x2 - x1));
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & 0xFFFF;
            ystep = fixed_div(y2 - y1, iabs(x2 - x1));
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7) + fixed_mul(partial, ystep);

        let (mapystep, partial, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & 0xFFFF);
            xstep = fixed_div(x2 - x1, iabs(y2 - y1));
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & 0xFFFF;
            xstep = fixed_div(x2 - x1, iabs(y2 - y1));
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7) + fixed_mul(partial, xstep);

        let (mut mapx, mut mapy) = (xt1, yt1);
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.p_block_lines_iterator(mapx, mapy, Game::pit_add_line_intercepts) {
                return false;
            }
            if flags & PT_ADDTHINGS != 0 && !self.p_block_things_iterator(mapx, mapy, Game::pit_add_thing_intercepts) {
                return false;
            }
            if mapx == xt2 && mapy == yt2 {
                break;
            }
            if yintercept >> 16 == mapy {
                yintercept += ystep;
                mapx += mapxstep;
            } else if xintercept >> 16 == mapx {
                xintercept += xstep;
                mapy += mapystep;
            }
        }
        self.p_traverse_intercepts(trav, FRACUNIT)
    }

    fn p_traverse_intercepts(&mut self, f: Trav, maxfrac: i32) -> bool {
        let count = self.intercepts.len();
        // Traversers never start a nested path traversal before they stop the walk,
        // except through special lines; keep the list local to be safe.
        let mut list = std::mem::take(&mut self.intercepts);
        let mut ret = true;
        for _ in 0..count {
            let mut dist = i32::MAX;
            let mut best = 0;
            for (i, s) in list.iter().enumerate() {
                if s.frac < dist {
                    dist = s.frac;
                    best = i;
                }
            }
            if dist > maxfrac {
                break;
            }
            if !f(self, list[best]) {
                ret = false;
                break;
            }
            list[best].frac = i32::MAX;
        }
        self.intercepts = list;
        ret
    }

    // ---- hitscan ---------------------------------------------------------------

    fn ptr_aim_traverse(&mut self, i: Intercept) -> bool {
        if i.isaline {
            let ld = &self.lines[i.d];
            if ld.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let (f, b) = (ld.front, ld.back);
            self.p_line_opening(i.d);
            if self.openbottom >= self.opentop {
                return false;
            }
            let dist = fixed_mul(self.attackrange, i.frac);
            if self.sectors[f].floorheight != self.sectors[b].floorheight {
                let s = fixed_div(self.openbottom - self.shootz, dist);
                if s > self.bottomslope {
                    self.bottomslope = s;
                }
            }
            if self.sectors[f].ceilingheight != self.sectors[b].ceilingheight {
                let s = fixed_div(self.opentop - self.shootz, dist);
                if s < self.topslope {
                    self.topslope = s;
                }
            }
            return self.topslope > self.bottomslope;
        }
        let th = &self.mo[i.d];
        if i.d == self.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.attackrange, i.frac);
        let mut top = fixed_div(th.z + th.height - self.shootz, dist);
        if top < self.bottomslope {
            return true;
        }
        let mut bottom = fixed_div(th.z - self.shootz, dist);
        if bottom > self.topslope {
            return true;
        }
        top = top.min(self.topslope);
        bottom = bottom.max(self.bottomslope);
        self.aimslope = (top + bottom) / 2;
        self.linetarget = i.d;
        false
    }

    fn shoot_end(&self, m: usize, angle: u32, distance: i32) -> (i32, i32) {
        let a = (angle >> 19) as usize;
        let d = distance >> 16;
        (self.mo[m].x + d.wrapping_mul(finecosine(a)), self.mo[m].y + d.wrapping_mul(finesine(a)))
    }

    pub fn p_aim_line_attack(&mut self, m: usize, angle: u32, distance: i32) -> i32 {
        self.shootthing = m;
        let (x2, y2) = self.shoot_end(m, angle, distance);
        let mo = &self.mo[m];
        let (x, y) = (mo.x, mo.y);
        self.shootz = mo.z + (mo.height >> 1) + 8 * FRACUNIT;
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -100 * FRACUNIT / 160;
        self.attackrange = distance;
        self.linetarget = NIL;
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim_traverse);
        if self.linetarget != NIL {
            self.aimslope
        } else {
            0
        }
    }

    pub fn p_line_attack(&mut self, m: usize, angle: u32, distance: i32, slope: i32, damage: i32) {
        self.shootthing = m;
        self.la_damage = damage;
        let (x2, y2) = self.shoot_end(m, angle, distance);
        let mo = &self.mo[m];
        let (x, y) = (mo.x, mo.y);
        self.shootz = mo.z + (mo.height >> 1) + 8 * FRACUNIT;
        self.attackrange = distance;
        self.aimslope = slope;
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot_traverse);
    }

    fn shoot_point(&self, infrac: i32, back: i32) -> (i32, i32, i32) {
        let frac = infrac - fixed_div(back, self.attackrange);
        (
            self.trace.x + fixed_mul(self.trace.dx, frac),
            self.trace.y + fixed_mul(self.trace.dy, frac),
            self.shootz + fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)),
        )
    }

    fn ptr_shoot_traverse(&mut self, i: Intercept) -> bool {
        if i.isaline {
            if self.lines[i.d].special != 0 {
                self.p_shoot_special_line(self.shootthing, i.d);
            }
            let (flags, f, b) = {
                let l = &self.lines[i.d];
                (l.flags, l.front, l.back)
            };
            if flags & ML_TWOSIDED != 0 {
                self.p_line_opening(i.d);
                let dist = fixed_mul(self.attackrange, i.frac);
                let (fs, bs) = (&self.sectors[f], &self.sectors[b]);
                let low = fs.floorheight != bs.floorheight
                    && fixed_div(self.openbottom - self.shootz, dist) > self.aimslope;
                let hit = low
                    || (fs.ceilingheight != bs.ceilingheight
                        && fixed_div(self.opentop - self.shootz, dist) < self.aimslope);
                if !hit {
                    return true;
                }
            }
            let (x, y, z) = self.shoot_point(i.frac, 4 * FRACUNIT);
            if self.sectors[f].ceilingpic == self.skyflatnum {
                if z > self.sectors[f].ceilingheight {
                    return false;
                }
                if b != NIL && self.sectors[b].ceilingpic == self.skyflatnum {
                    return false;
                }
            }
            self.p_spawn_puff(x, y, z);
            return false;
        }
        let th = &self.mo[i.d];
        if i.d == self.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fixed_mul(self.attackrange, i.frac);
        if fixed_div(th.z + th.height - self.shootz, dist) < self.aimslope {
            return true;
        }
        if fixed_div(th.z - self.shootz, dist) > self.aimslope {
            return true;
        }
        let noblood = th.flags & MF_NOBLOOD != 0;
        let (x, y, z) = self.shoot_point(i.frac, 10 * FRACUNIT);
        if noblood {
            self.p_spawn_puff(x, y, z);
        } else {
            self.p_spawn_blood(x, y, z, self.la_damage);
        }
        if self.la_damage != 0 {
            self.p_damage_mobj(i.d, self.shootthing, self.shootthing, self.la_damage);
        }
        false
    }

    // ---- use -------------------------------------------------------------------

    pub fn p_use_lines(&mut self, pn: usize) {
        let m = self.players[pn].mo;
        self.usething = m;
        let (x2, y2) = self.shoot_end(m, self.mo[m].angle, 64 * FRACUNIT);
        let (x1, y1) = (self.mo[m].x, self.mo[m].y);
        self.p_path_traverse(x1, y1, x2, y2, PT_ADDLINES, Game::ptr_use_traverse);
    }

    fn ptr_use_traverse(&mut self, i: Intercept) -> bool {
        let m = self.usething;
        if self.lines[i.d].special == 0 {
            self.p_line_opening(i.d);
            if self.openrange <= 0 {
                self.s_start(Origin::Mobj(m), sfx_noway);
                return false;
            }
            return true;
        }
        let side = point_on_line_side(self.mo[m].x, self.mo[m].y, &self.lines[i.d]);
        self.p_use_special_line(m, i.d, side);
        false
    }

    // ---- radius attack -----------------------------------------------------------

    pub fn p_radius_attack(&mut self, spot: usize, source: usize, damage: i32) {
        let dist = damage << 16;
        let (x, y) = (self.mo[spot].x, self.mo[spot].y);
        let yh = (y + dist - self.bmaporgy) >> MBS;
        let yl = (y - dist - self.bmaporgy) >> MBS;
        let xh = (x + dist - self.bmaporgx) >> MBS;
        let xl = (x - dist - self.bmaporgx) >> MBS;
        self.bombspot = spot;
        self.bombsource = source;
        self.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.p_block_things_iterator(x, y, Game::pit_radius_attack);
            }
        }
    }

    fn pit_radius_attack(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        if th.flags & MF_SHOOTABLE == 0 || th.typ == MT_CYBORG || th.typ == MT_SPIDER {
            return true;
        }
        let s = &self.mo[self.bombspot];
        let d = iabs(th.x - s.x).max(iabs(th.y - s.y));
        let dist = ((d - th.radius) >> 16).max(0);
        if dist >= self.bombdamage {
            return true;
        }
        if self.p_check_sight(t, self.bombspot) {
            self.p_damage_mobj(t, self.bombspot, self.bombsource, self.bombdamage - dist);
        }
        true
    }

    // ---- sector height changes ------------------------------------------------------

    pub fn p_change_sector(&mut self, s: usize, crunch: i32) -> bool {
        self.nofit = 0;
        self.crushchange = crunch;
        let b = self.sectors[s].blockbox;
        for x in b[BOXLEFT]..=b[BOXRIGHT] {
            for y in b[BOXBOTTOM]..=b[BOXTOP] {
                self.p_block_things_iterator(x, y, Game::pit_change_sector);
            }
        }
        self.nofit != 0
    }

    fn pit_change_sector(&mut self, t: usize) -> bool {
        if self.p_thing_height_clip(t) {
            return true;
        }
        if self.mo[t].health <= 0 {
            self.p_set_mobj_state(t, S_GIBS);
            let mo = &mut self.mo[t];
            if self.ver > Ver::V12 {
                mo.flags &= !MF_SOLID;
            }
            mo.height = 0;
            mo.radius = 0;
            return true;
        }
        if self.mo[t].flags & MF_DROPPED != 0 {
            self.p_remove_mobj(t);
            return true;
        }
        if self.mo[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = 1;
        if self.crushchange != 0 && self.leveltime & 3 == 0 {
            self.p_damage_mobj(t, NIL, NIL, 10);
            let mo = &self.mo[t];
            let (x, y, z) = (mo.x, mo.y, mo.z + mo.height / 2);
            let b = self.p_spawn_mobj(x, y, z, MT_BLOOD);
            self.mo[b].momx = self.p_random_diff() << 12;
            self.mo[b].momy = self.p_random_diff() << 12;
        }
        true
    }

    // ---- sight -----------------------------------------------------------------------

    fn p_cross_subsector(&mut self, num: usize) -> bool {
        let (first, n) = (self.subsectors[num].firstline, self.subsectors[num].numlines);
        for s in first..first + n {
            let seg = &self.segs[s];
            let (f, b) = (seg.front, seg.back);
            let line = &mut self.lines[seg.line];
            if line.validcount == self.validcount {
                continue;
            }
            line.validcount = self.validcount;
            let s1 = divline_side(line.v1.0, line.v1.1, &self.strace);
            let s2 = divline_side(line.v2.0, line.v2.1, &self.strace);
            if s1 == s2 {
                continue;
            }
            let divl = line_divline(line);
            let s1 = divline_side(self.strace.x, self.strace.y, &divl);
            let s2 = divline_side(self.t2x, self.t2y, &divl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let (fs, bs) = (&self.sectors[f], &self.sectors[b]);
            if fs.floorheight == bs.floorheight && fs.ceilingheight == bs.ceilingheight {
                continue;
            }
            let opentop = fs.ceilingheight.min(bs.ceilingheight);
            let openbottom = fs.floorheight.max(bs.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&self.strace, &divl);
            if fs.floorheight != bs.floorheight {
                let s = fixed_div(openbottom - self.sightzstart, frac);
                if s > self.bottomslope {
                    self.bottomslope = s;
                }
            }
            if fs.ceilingheight != bs.ceilingheight {
                let s = fixed_div(opentop - self.sightzstart, frac);
                if s < self.topslope {
                    self.topslope = s;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
        }
        true
    }

    fn p_cross_bsp_node(&mut self, n: usize) -> bool {
        if n == NIL {
            return self.p_cross_subsector(0);
        }
        if n & 0x8000 != 0 {
            return self.p_cross_subsector(n & 0x7FFF);
        }
        let l = self.nodes[n].l;
        let ch = self.nodes[n].children;
        let mut side = divline_side(self.strace.x, self.strace.y, &l);
        if side == 2 {
            side = 0;
        }
        if !self.p_cross_bsp_node(ch[side as usize]) {
            return false;
        }
        if side == divline_side(self.t2x, self.t2y, &l) {
            return true;
        }
        self.p_cross_bsp_node(ch[side as usize ^ 1])
    }

    pub fn p_check_sight(&mut self, a: usize, b: usize) -> bool {
        let s1 = self.mo_sector(a);
        let s2 = self.mo_sector(b);
        let p = s1 * self.sectors.len() + s2;
        if self.reject.get(p >> 3).copied().unwrap_or(0) & (1 << (p & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        let (m1, m2) = (&self.mo[a], &self.mo[b]);
        self.sightzstart = m1.z + m1.height - (m1.height >> 2);
        self.topslope = m2.z + m2.height - self.sightzstart;
        self.bottomslope = m2.z - self.sightzstart;
        self.strace = Divline { x: m1.x, y: m1.y, dx: m2.x - m1.x, dy: m2.y - m1.y };
        self.t2x = m2.x;
        self.t2y = m2.y;
        self.p_cross_bsp_node(self.nodes.len().wrapping_sub(1))
    }
}
