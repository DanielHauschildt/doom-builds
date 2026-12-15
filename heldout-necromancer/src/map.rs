//! Movement, collision, hitscan and sight (spec ch05, with ch16 and ch17.4).
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::tables::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct Divline {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: i32,
    pub isaline: bool,
    pub d: usize,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

type Trav = fn(&mut Game, Intercept) -> bool;
type ItFn = fn(&mut Game, usize) -> bool;

/// The "tm" globals and friends.
#[derive(Debug)]
pub struct MoveState {
    pub tmthing: usize,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub tmbbox: [i32; 4],
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: usize,
    pub floatok: bool,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub linetarget: usize,
    pub shootthing: usize,
    pub shootz: i32,
    pub la_damage: i32,
    pub attackrange: i32,
    pub aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    pub bulletslope: i32,
    pub trace: Divline,
    pub intercepts: Vec<Intercept>,
    pub bestslidefrac: i32,
    pub bestslideline: usize,
    pub slidemo: usize,
    pub tmxmove: i32,
    pub tmymove: i32,
    pub usething: usize,
    pub bombspot: usize,
    pub bombsource: usize,
    pub bombdamage: i32,
    pub nofit: bool,
    pub crushchange: i32,
    pub sightzstart: i32,
    pub strace: Divline,
    pub t2x: i32,
    pub t2y: i32,
}

impl Default for MoveState {
    fn default() -> Self {
        MoveState {
            tmthing: NIL, tmflags: 0, tmx: 0, tmy: 0, tmbbox: [0; 4], tmfloorz: 0, tmceilingz: 0, tmdropoffz: 0,
            ceilingline: NIL, floatok: false, spechit: Vec::new(), numspechit: 0, opentop: 0, openbottom: 0,
            openrange: 0, lowfloor: 0, linetarget: NIL, shootthing: NIL, shootz: 0, la_damage: 0, attackrange: 0,
            aimslope: 0, topslope: 0, bottomslope: 0, bulletslope: 0, trace: Divline::default(),
            intercepts: Vec::new(), bestslidefrac: 0, bestslideline: NIL, slidemo: NIL, tmxmove: 0, tmymove: 0,
            usething: NIL, bombspot: NIL, bombsource: NIL, bombdamage: 0, nofit: false, crushchange: 0,
            sightzstart: 0, strace: Divline::default(), t2x: 0, t2y: 0,
        }
    }
}

pub fn point_on_line_side(x: i32, y: i32, l: &Line) -> i32 {
    if l.dx == 0 {
        return if x <= l.v1.0 { l.dy > 0 } else { l.dy < 0 } as i32;
    }
    if l.dy == 0 {
        return if y <= l.v1.1 { l.dx < 0 } else { l.dx > 0 } as i32;
    }
    let dx = x - l.v1.0;
    let dy = y - l.v1.1;
    let left = fmul(l.dy >> 16, dx);
    let right = fmul(dy, l.dx >> 16);
    (right >= left) as i32
}

fn box_on_line_side(b: &[i32; 4], l: &Line) -> i32 {
    let (p1, p2);
    match l.slopetype {
        ST_HORIZONTAL => {
            let f = (l.dx < 0) as i32;
            p1 = (b[BOXTOP] > l.v1.1) as i32 ^ f;
            p2 = (b[BOXBOTTOM] > l.v1.1) as i32 ^ f;
        }
        ST_VERTICAL => {
            let f = (l.dy < 0) as i32;
            p1 = (b[BOXRIGHT] < l.v1.0) as i32 ^ f;
            p2 = (b[BOXLEFT] < l.v1.0) as i32 ^ f;
        }
        ST_POSITIVE => {
            p1 = point_on_line_side(b[BOXLEFT], b[BOXTOP], l);
            p2 = point_on_line_side(b[BOXRIGHT], b[BOXBOTTOM], l);
        }
        _ => {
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

fn point_on_divline_side(x: i32, y: i32, l: &Divline) -> i32 {
    if l.dx == 0 {
        return if x <= l.x { l.dy > 0 } else { l.dy < 0 } as i32;
    }
    if l.dy == 0 {
        return if y <= l.y { l.dx < 0 } else { l.dx > 0 } as i32;
    }
    let dx = x - l.x;
    let dy = y - l.y;
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        return ((l.dy ^ dx) < 0) as i32;
    }
    let left = fmul(l.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, l.dx >> 8);
    (right >= left) as i32
}

fn intercept_vector(v2: &Divline, v1: &Divline) -> i32 {
    let den = fmul(v1.dy >> 8, v2.dx) - fmul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0;
    }
    let num = fmul((v1.x - v2.x) >> 8, v1.dy) + fmul((v2.y - v1.y) >> 8, v1.dx);
    fdiv(num, den)
}

/// P_DivlineSide: 0 front, 1 back, 2 on (with the original `x == node.y` bug).
fn divline_side(x: i32, y: i32, n: &Divline) -> i32 {
    if n.dx == 0 {
        if x == n.x {
            return 2;
        }
        return if x <= n.x { n.dy > 0 } else { n.dy < 0 } as i32;
    }
    if n.dy == 0 {
        if x == n.y {
            return 2;
        }
        return if y <= n.y { n.dx < 0 } else { n.dx > 0 } as i32;
    }
    let dx = x - n.x;
    let dy = y - n.y;
    let left = (n.dy >> 16) * (dx >> 16);
    let right = (dy >> 16) * (n.dx >> 16);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

impl Game {
    pub fn sec_of(&self, m: usize) -> usize {
        self.lv.subs[self.mo[m].subsector].sector
    }

    fn line_opening(&mut self, li: usize) {
        let l = &self.lv.lines[li];
        let mv = &mut self.mv;
        if l.sidenum[1] == NIL {
            mv.openrange = 0;
            return;
        }
        let f = &self.lv.sectors[l.front];
        let b = &self.lv.sectors[l.back];
        mv.opentop = f.ceilingheight.min(b.ceilingheight);
        if f.floorheight > b.floorheight {
            mv.openbottom = f.floorheight;
            mv.lowfloor = b.floorheight;
        } else {
            mv.openbottom = b.floorheight;
            mv.lowfloor = f.floorheight;
        }
        mv.openrange = mv.opentop - mv.openbottom;
    }

    // ---------------------------------------------------------------- links

    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        let l = &self.lv;
        let bx = (x - l.bmaporgx) >> MAPBLOCKSHIFT;
        let by = (y - l.bmaporgy) >> MAPBLOCKSHIFT;
        if bx >= 0 && by >= 0 && bx < l.bmapwidth && by < l.bmapheight {
            Some((by * l.bmapwidth + bx) as usize)
        } else {
            None
        }
    }

    pub fn unset_thing_position(&mut self, t: usize) {
        let m = self.mo[t];
        if m.flags & MF_NOSECTOR == 0 {
            if m.snext != NIL {
                self.mo[m.snext].sprev = m.sprev;
            }
            if m.sprev != NIL {
                self.mo[m.sprev].snext = m.snext;
            } else {
                let s = self.lv.subs[m.subsector].sector;
                self.lv.sectors[s].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if m.bnext != NIL {
                self.mo[m.bnext].bprev = m.bprev;
            }
            if m.bprev != NIL {
                self.mo[m.bprev].bnext = m.bnext;
            } else if let Some(c) = self.cell(m.x, m.y) {
                self.lv.blocklinks[c] = m.bnext;
            }
        }
    }

    pub fn set_thing_position(&mut self, t: usize) {
        let (x, y) = (self.mo[t].x, self.mo[t].y);
        let ss = self.lv.point_in_subsector(x, y);
        self.mo[t].subsector = ss;
        let flags = self.mo[t].flags;
        if flags & MF_NOSECTOR == 0 {
            let s = self.lv.subs[ss].sector;
            let head = self.lv.sectors[s].thinglist;
            self.mo[t].sprev = NIL;
            self.mo[t].snext = head;
            if head != NIL {
                self.mo[head].sprev = t;
            }
            self.lv.sectors[s].thinglist = t;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            self.mo[t].bprev = NIL;
            if let Some(c) = self.cell(x, y) {
                let head = self.lv.blocklinks[c];
                self.mo[t].bnext = head;
                if head != NIL {
                    self.mo[head].bprev = t;
                }
                self.lv.blocklinks[c] = t;
            } else {
                self.mo[t].bnext = NIL;
            }
        }
    }

    fn block_lines(&mut self, x: i32, y: i32, f: ItFn) -> bool {
        let l = &self.lv;
        if x < 0 || y < 0 || x >= l.bmapwidth || y >= l.bmapheight {
            return true;
        }
        let mut p = l.blockmaplump[(4 + y * l.bmapwidth + x) as usize] as isize;
        loop {
            let n = match self.lv.blockmaplump.get(p as usize) {
                Some(&n) if p >= 0 => n,
                _ => return true,
            };
            if n == -1 {
                return true;
            }
            p += 1;
            let Some(ld) = self.lv.lines.get_mut(n as usize) else { continue };
            if ld.validcount == self.validcount {
                continue;
            }
            ld.validcount = self.validcount;
            if !f(self, n as usize) {
                return false;
            }
        }
    }

    pub fn block_things(&mut self, x: i32, y: i32, f: ItFn) -> bool {
        let l = &self.lv;
        if x < 0 || y < 0 || x >= l.bmapwidth || y >= l.bmapheight {
            return true;
        }
        let mut m = l.blocklinks[(y * l.bmapwidth + x) as usize];
        while m != NIL {
            if !f(self, m) {
                return false;
            }
            m = self.mo[m].bnext;
        }
        true
    }

    // ---------------------------------------------------------------- position checks

    fn pit_check_thing(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        let tm = self.mv.tmthing;
        let tmo = &self.mo[tm];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let bd = th.radius + tmo.radius;
        if iabs(th.x - self.mv.tmx) >= bd || iabs(th.y - self.mv.tmy) >= bd {
            return true;
        }
        if t == tm {
            return true;
        }
        if tmo.flags & MF_SKULLFLY != 0 {
            let dmg = (self.p_random() % 8 + 1) * self.mobjinfo[self.mo[tm].typ].damage;
            self.damage_mobj(t, tm, tm, dmg);
            let m = &mut self.mo[tm];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let s = self.mobjinfo[m.typ].spawnstate;
            self.set_mobj_state(tm, s);
            return false;
        }
        if tmo.flags & MF_MISSILE != 0 {
            if tmo.z > th.z + th.height || tmo.z + tmo.height < th.z {
                return true;
            }
            if tmo.target != NIL {
                let src = &self.mo[tmo.target];
                let same = src.typ == th.typ
                    || (src.typ == MT_KNIGHT && th.typ == MT_BRUISER)
                    || (src.typ == MT_BRUISER && th.typ == MT_KNIGHT);
                // ch17.4: only between two thralls or two non-thralls
                if same && src.is_thrall() == th.is_thrall() {
                    if t == tmo.target {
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
            let (src, typ) = (tmo.target, tmo.typ);
            let dmg = (self.p_random() % 8 + 1) * self.mobjinfo[typ].damage;
            self.damage_mobj(t, tm, src, dmg);
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.mv.tmflags & MF_PICKUP != 0 {
                self.touch_special_thing(t, tm);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    fn pit_check_line(&mut self, li: usize) -> bool {
        let ld = self.lv.lines[li];
        let b = &self.mv.tmbbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || b[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || b[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || b[BOXBOTTOM] >= ld.bbox[BOXTOP]
        {
            return true;
        }
        if box_on_line_side(b, &ld) != -1 {
            return true;
        }
        if ld.back == NIL {
            return false;
        }
        let tm = &self.mo[self.mv.tmthing];
        if tm.flags & MF_MISSILE == 0 {
            if ld.flags & ML_BLOCKING != 0 {
                return false;
            }
            if tm.player == NIL && ld.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.line_opening(li);
        let mv = &mut self.mv;
        if mv.opentop < mv.tmceilingz {
            mv.tmceilingz = mv.opentop;
            mv.ceilingline = li;
        }
        if mv.openbottom > mv.tmfloorz {
            mv.tmfloorz = mv.openbottom;
        }
        if mv.lowfloor < mv.tmdropoffz {
            mv.tmdropoffz = mv.lowfloor;
        }
        if ld.special != 0 {
            mv.spechit.truncate(mv.numspechit as usize);
            mv.spechit.push(li);
            mv.numspechit += 1;
            // spechits overrun emulation (ch05 quirk 6)
            let v = 0x01C0_9C98 + li as i32 * 0x3E;
            match mv.numspechit {
                n @ 9..=12 => mv.tmbbox[n as usize - 9] = v,
                13 => mv.crushchange = v,
                14 => mv.nofit = v != 0,
                _ => {}
            }
        }
        true
    }

    fn init_tm(&mut self, t: usize, x: i32, y: i32) {
        let m = &self.mo[t];
        let (r, flags) = (m.radius, m.flags);
        let s = &self.lv.sectors[self.lv.subs[self.lv.point_in_subsector(x, y)].sector];
        let mv = &mut self.mv;
        mv.tmthing = t;
        mv.tmflags = flags;
        mv.tmx = x;
        mv.tmy = y;
        mv.tmbbox = [y + r, y - r, x - r, x + r];
        mv.ceilingline = NIL;
        mv.tmfloorz = s.floorheight;
        mv.tmdropoffz = s.floorheight;
        mv.tmceilingz = s.ceilingheight;
        self.validcount += 1;
        self.mv.numspechit = 0;
    }

    fn tm_range(&self, margin: i32) -> (i32, i32, i32, i32) {
        let (b, l) = (&self.mv.tmbbox, &self.lv);
        (
            (b[BOXLEFT] - l.bmaporgx - margin) >> MAPBLOCKSHIFT,
            (b[BOXRIGHT] - l.bmaporgx + margin) >> MAPBLOCKSHIFT,
            (b[BOXBOTTOM] - l.bmaporgy - margin) >> MAPBLOCKSHIFT,
            (b[BOXTOP] - l.bmaporgy + margin) >> MAPBLOCKSHIFT,
        )
    }

    pub fn check_position(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.init_tm(t, x, y);
        if self.mv.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let (xl, xh, yl, yh) = self.tm_range(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, Game::pit_check_thing) {
                    return false;
                }
            }
        }
        let (xl, xh, yl, yh) = self.tm_range(0);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines(bx, by, Game::pit_check_line) {
                    return false;
                }
            }
        }
        true
    }

    /// The C `while (numspechit--)` loop; yields the next special line or None.
    pub fn next_spechit(&mut self) -> Option<usize> {
        let old = self.mv.numspechit;
        self.mv.numspechit = old - 1;
        if old == 0 {
            None
        } else {
            Some(self.mv.spechit[old as usize - 1])
        }
    }

    pub fn try_move(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.mv.floatok = false;
        if !self.check_position(t, x, y) {
            return false;
        }
        let m = self.mo[t];
        let (fz, cz, dz) = (self.mv.tmfloorz, self.mv.tmceilingz, self.mv.tmdropoffz);
        if m.flags & MF_NOCLIP == 0 {
            if cz - fz < m.height {
                return false;
            }
            self.mv.floatok = true;
            if m.flags & MF_TELEPORT == 0 && cz - m.z < m.height {
                return false;
            }
            if m.flags & MF_TELEPORT == 0 && fz - m.z > 24 * FRACUNIT {
                return false;
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && fz - dz > 24 * FRACUNIT {
                return false;
            }
        }
        self.unset_thing_position(t);
        let (oldx, oldy) = (self.mo[t].x, self.mo[t].y);
        let m = &mut self.mo[t];
        m.floorz = fz;
        m.ceilingz = cz;
        m.x = x;
        m.y = y;
        self.set_thing_position(t);
        if self.mo[t].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            while let Some(li) = self.next_spechit() {
                let ld = &self.lv.lines[li];
                let side = point_on_line_side(self.mo[t].x, self.mo[t].y, ld);
                let oldside = point_on_line_side(oldx, oldy, ld);
                if side != oldside && ld.special != 0 {
                    self.cross_special_line(li, oldside, t);
                }
            }
        }
        true
    }

    fn thing_height_clip(&mut self, t: usize) -> bool {
        let m = self.mo[t];
        let onfloor = m.z == m.floorz;
        self.check_position(t, m.x, m.y);
        let m = &mut self.mo[t];
        m.floorz = self.mv.tmfloorz;
        m.ceilingz = self.mv.tmceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z + m.height > m.ceilingz {
            m.z = m.ceilingz - m.height;
        }
        m.ceilingz - m.floorz >= m.height
    }

    fn pit_stomp_thing(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let tm = self.mv.tmthing;
        let bd = th.radius + self.mo[tm].radius;
        if iabs(th.x - self.mv.tmx) >= bd || iabs(th.y - self.mv.tmy) >= bd {
            return true;
        }
        if t == tm {
            return true;
        }
        if self.mo[tm].player == NIL && self.gamemap != 30 {
            return false;
        }
        self.damage_mobj(t, tm, tm, 10000);
        true
    }

    pub fn teleport_move(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.init_tm(t, x, y);
        let (xl, xh, yl, yh) = self.tm_range(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, Game::pit_stomp_thing) {
                    return false;
                }
            }
        }
        self.unset_thing_position(t);
        let m = &mut self.mo[t];
        m.floorz = self.mv.tmfloorz;
        m.ceilingz = self.mv.tmceilingz;
        m.x = x;
        m.y = y;
        self.set_thing_position(t);
        true
    }

    // ---------------------------------------------------------------- sliding

    fn hit_slide_line(&mut self, li: usize) {
        let ld = &self.lv.lines[li];
        if ld.slopetype == ST_HORIZONTAL {
            self.mv.tmymove = 0;
            return;
        }
        if ld.slopetype == ST_VERTICAL {
            self.mv.tmxmove = 0;
            return;
        }
        let s = &self.mo[self.mv.slidemo];
        let side = point_on_line_side(s.x, s.y, ld);
        let mut lineangle = point_to_angle(0, 0, ld.dx, ld.dy);
        if side == 1 {
            lineangle += ANG180;
        }
        let mv = &mut self.mv;
        let moveangle = point_to_angle(0, 0, mv.tmxmove, mv.tmymove);
        let mut delta = moveangle - lineangle;
        if delta > ANG180 {
            delta += ANG180;
        }
        let movelen = approx_distance(mv.tmxmove, mv.tmymove);
        let newlen = fmul(movelen, cos(fine(delta)));
        mv.tmxmove = fmul(newlen, cos(fine(lineangle)));
        mv.tmymove = fmul(newlen, sin(fine(lineangle)));
    }

    fn ptr_slide(&mut self, i: Intercept) -> bool {
        let li = i.d;
        let s = self.mo[self.mv.slidemo];
        let ld = &self.lv.lines[li];
        if ld.flags & ML_TWOSIDED == 0 {
            if point_on_line_side(s.x, s.y, ld) != 0 {
                return true;
            }
        } else {
            self.line_opening(li);
            let mv = &self.mv;
            if mv.openrange >= s.height && mv.opentop - s.z >= s.height && mv.openbottom - s.z <= 24 * FRACUNIT {
                return true;
            }
        }
        if i.frac < self.mv.bestslidefrac {
            self.mv.bestslidefrac = i.frac;
            self.mv.bestslideline = li;
        }
        false
    }

    pub fn slide_move(&mut self, t: usize) {
        self.mv.slidemo = t;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            let m = self.mo[t];
            if hitcount == 3 {
                break;
            }
            let (leadx, trailx) =
                if m.momx > 0 { (m.x + m.radius, m.x - m.radius) } else { (m.x - m.radius, m.x + m.radius) };
            let (leady, traily) =
                if m.momy > 0 { (m.y + m.radius, m.y - m.radius) } else { (m.y - m.radius, m.y + m.radius) };
            self.mv.bestslidefrac = FRACUNIT + 1;
            for (x, y) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                self.path_traverse(x, y, x + m.momx, y + m.momy, PT_ADDLINES, Game::ptr_slide);
            }
            if self.mv.bestslidefrac == FRACUNIT + 1 {
                break;
            }
            self.mv.bestslidefrac -= 0x800;
            let f = self.mv.bestslidefrac;
            if f > 0 {
                let m = self.mo[t];
                if !self.try_move(t, m.x + fmul(m.momx, f), m.y + fmul(m.momy, f)) {
                    break;
                }
            }
            let f = (FRACUNIT - (self.mv.bestslidefrac + 0x800)).min(FRACUNIT);
            self.mv.bestslidefrac = f;
            if f <= 0 {
                return;
            }
            let m = self.mo[t];
            self.mv.tmxmove = fmul(m.momx, f);
            self.mv.tmymove = fmul(m.momy, f);
            self.hit_slide_line(self.mv.bestslideline);
            let (mx, my) = (self.mv.tmxmove, self.mv.tmymove);
            self.mo[t].momx = mx;
            self.mo[t].momy = my;
            let m = self.mo[t];
            if self.try_move(t, m.x + mx, m.y + my) {
                return;
            }
        }
        // stairstep
        let m = self.mo[t];
        if !self.try_move(t, m.x, m.y + m.momy) {
            let m = self.mo[t];
            self.try_move(t, m.x + m.momx, m.y);
        }
    }

    // ---------------------------------------------------------------- traversal

    fn add_intercept(&mut self, i: Intercept) {
        let n = self.mv.intercepts.len();
        self.mv.intercepts.push(i);
        if n > 128 {
            let loc = (n as i32 - 129) * 12;
            self.intercepts_overrun(loc, i.frac);
            self.intercepts_overrun(loc + 4, i.isaline as i32);
            self.intercepts_overrun(loc + 8, i.d as i32);
        }
    }

    fn intercepts_overrun(&mut self, loc: i32, v: i32) {
        const LENS: [i32; 22] = [4, 4, 4, 4, 4, 4, 4, 4, 120, 8, 4, 4, 4, 4, 40, 4, 4, 4, 4, 4, 4, 4];
        let mut off = 0;
        for (i, len) in LENS.iter().enumerate() {
            if off + len > loc {
                match i + 1 {
                    4 => self.mv.lowfloor = v,
                    5 => self.mv.openbottom = v,
                    6 => self.mv.opentop = v,
                    7 => self.mv.openrange = v,
                    11 => self.mv.bulletslope = v,
                    15 => {
                        let k = ((loc - off) / 2) as usize;
                        for (j, h) in [(k, v as i16), (k + 1, (v >> 16) as i16)] {
                            let Some(s) = self.playerstarts.get_mut(j / 5) else { continue };
                            match j % 5 {
                                0 => s.x = h,
                                1 => s.y = h,
                                2 => s.angle = h,
                                3 => s.typ = h,
                                _ => s.options = h,
                            }
                        }
                    }
                    17 => self.lv.bmapwidth = v,
                    19 => self.lv.bmaporgx = v,
                    20 => self.lv.bmaporgy = v,
                    22 => self.lv.bmapheight = v,
                    _ => {}
                }
                return;
            }
            off += len;
        }
    }

    fn pit_add_line(&mut self, li: usize) -> bool {
        let ld = &self.lv.lines[li];
        let tr = self.mv.trace;
        let lim = 16 * FRACUNIT;
        let (s1, s2) = if tr.dx > lim || tr.dy > lim || tr.dx < -lim || tr.dy < -lim {
            (point_on_divline_side(ld.v1.0, ld.v1.1, &tr), point_on_divline_side(ld.v2.0, ld.v2.1, &tr))
        } else {
            (point_on_line_side(tr.x, tr.y, ld), point_on_line_side(tr.x + tr.dx, tr.y + tr.dy, ld))
        };
        if s1 == s2 {
            return true;
        }
        let dl = Divline { x: ld.v1.0, y: ld.v1.1, dx: ld.dx, dy: ld.dy };
        let frac = intercept_vector(&tr, &dl);
        if frac >= 0 {
            self.add_intercept(Intercept { frac, isaline: true, d: li });
        }
        true
    }

    fn pit_add_thing(&mut self, t: usize) -> bool {
        let m = &self.mo[t];
        let tr = self.mv.trace;
        let r = m.radius;
        let (x1, y1, x2, y2) = if (tr.dx ^ tr.dy) > 0 {
            (m.x - r, m.y + r, m.x + r, m.y - r)
        } else {
            (m.x - r, m.y - r, m.x + r, m.y + r)
        };
        if point_on_divline_side(x1, y1, &tr) == point_on_divline_side(x2, y2, &tr) {
            return true;
        }
        let dl = Divline { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        let frac = intercept_vector(&tr, &dl);
        if frac >= 0 {
            self.add_intercept(Intercept { frac, isaline: false, d: t });
        }
        true
    }

    fn traverse_intercepts(&mut self, f: Trav, maxfrac: i32) -> bool {
        let count = self.mv.intercepts.len();
        for _ in 0..count {
            let mut dist = i32::MAX;
            let mut best = NIL;
            for (i, s) in self.mv.intercepts[..count].iter().enumerate() {
                if s.frac < dist {
                    dist = s.frac;
                    best = i;
                }
            }
            if dist > maxfrac || best == NIL {
                return true;
            }
            let it = self.mv.intercepts[best];
            if !f(self, it) {
                return false;
            }
            self.mv.intercepts[best].frac = i32::MAX;
        }
        true
    }

    pub fn path_traverse(&mut self, mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32, flags: i32, f: Trav) -> bool {
        self.validcount += 1;
        self.mv.intercepts.clear();
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        const BM: i32 = (128 << 16) - 1;
        if (x1 - ox) & BM == 0 {
            x1 += FRACUNIT;
        }
        if (y1 - oy) & BM == 0 {
            y1 += FRACUNIT;
        }
        self.mv.trace = Divline { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        x1 -= ox;
        y1 -= oy;
        x2 -= ox;
        y2 -= oy;
        let (xt1, yt1, xt2, yt2) = (x1 >> 23, y1 >> 23, x2 >> 23, y2 >> 23);
        let axis = |t1: i32, t2: i32, a1: i32, num: i32, den: i32| {
            if t2 > t1 {
                (1, FRACUNIT - ((a1 >> 7) & 0xFFFF), fdiv(num, iabs(den)))
            } else if t2 < t1 {
                (-1, (a1 >> 7) & 0xFFFF, fdiv(num, iabs(den)))
            } else {
                (0, FRACUNIT, 256 * FRACUNIT)
            }
        };
        let (mapxstep, partial, ystep) = axis(xt1, xt2, x1, y2 - y1, x2 - x1);
        let mut yintercept = (y1 >> 7) + fmul(partial, ystep);
        let (mapystep, partial, xstep) = axis(yt1, yt2, y1, x2 - x1, y2 - y1);
        let mut xintercept = (x1 >> 7) + fmul(partial, xstep);
        let (mut mapx, mut mapy) = (xt1, yt1);
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.block_lines(mapx, mapy, Game::pit_add_line) {
                return false;
            }
            if flags & PT_ADDTHINGS != 0 && !self.block_things(mapx, mapy, Game::pit_add_thing) {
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
        self.traverse_intercepts(f, FRACUNIT)
    }

    // ---------------------------------------------------------------- hitscan

    fn ptr_aim(&mut self, i: Intercept) -> bool {
        let dist = fmul(self.mv.attackrange, i.frac);
        if i.isaline {
            let ld = self.lv.lines[i.d];
            if ld.flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.line_opening(i.d);
            let mv = &mut self.mv;
            if mv.openbottom >= mv.opentop {
                return false;
            }
            let (fs, bs) = (&self.lv.sectors[ld.front], &self.lv.sectors[ld.back]);
            if fs.floorheight != bs.floorheight {
                mv.bottomslope = mv.bottomslope.max(fdiv(mv.openbottom - mv.shootz, dist));
            }
            if fs.ceilingheight != bs.ceilingheight {
                mv.topslope = mv.topslope.min(fdiv(mv.opentop - mv.shootz, dist));
            }
            return mv.topslope > mv.bottomslope;
        }
        let th = &self.mo[i.d];
        let mv = &mut self.mv;
        if i.d == mv.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let top = fdiv(th.z + th.height - mv.shootz, dist);
        if top < mv.bottomslope {
            return true;
        }
        let bot = fdiv(th.z - mv.shootz, dist);
        if bot > mv.topslope {
            return true;
        }
        mv.aimslope = (top.min(mv.topslope) + bot.max(mv.bottomslope)) / 2;
        mv.linetarget = i.d;
        false
    }

    pub fn aim_line_attack(&mut self, t1: usize, angle: u32, distance: i32) -> i32 {
        let a = fine(angle);
        let m = self.mo[t1];
        let x2 = m.x + (distance >> 16) * cos(a);
        let y2 = m.y + (distance >> 16) * sin(a);
        let mv = &mut self.mv;
        mv.shootthing = t1;
        mv.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        mv.topslope = 40960;
        mv.bottomslope = -40960;
        mv.attackrange = distance;
        mv.linetarget = NIL;
        self.path_traverse(m.x, m.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_aim);
        if self.mv.linetarget != NIL {
            self.mv.aimslope
        } else {
            0
        }
    }

    fn ptr_shoot(&mut self, i: Intercept) -> bool {
        if i.isaline {
            let special = self.lv.lines[i.d].special;
            if special != 0 {
                self.shoot_special_line(self.mv.shootthing, i.d);
            }
            let ld = self.lv.lines[i.d];
            if ld.flags & ML_TWOSIDED != 0 {
                self.line_opening(i.d);
                let mv = &self.mv;
                let dist = fmul(mv.attackrange, i.frac);
                let (fs, bs) = (&self.lv.sectors[ld.front], &self.lv.sectors[ld.back]);
                let hit = (fs.floorheight != bs.floorheight
                    && fdiv(mv.openbottom - mv.shootz, dist) > mv.aimslope)
                    || (fs.ceilingheight != bs.ceilingheight && fdiv(mv.opentop - mv.shootz, dist) < mv.aimslope);
                if !hit {
                    return true;
                }
            }
            let (x, y, z) = self.shot_point(i.frac - fdiv(4 * FRACUNIT, self.mv.attackrange));
            let fs = &self.lv.sectors[ld.front];
            let sky = self.gfx.skyflatnum;
            if fs.ceilingpic == sky {
                if z > fs.ceilingheight {
                    return false;
                }
                if ld.back != NIL && self.lv.sectors[ld.back].ceilingpic == sky {
                    return false;
                }
            }
            self.spawn_puff(x, y, z);
            return false;
        }
        let th = &self.mo[i.d];
        let mv = &self.mv;
        if i.d == mv.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fmul(mv.attackrange, i.frac);
        if fdiv(th.z + th.height - mv.shootz, dist) < mv.aimslope {
            return true;
        }
        if fdiv(th.z - mv.shootz, dist) > mv.aimslope {
            return true;
        }
        let noblood = th.flags & MF_NOBLOOD != 0;
        let (x, y, z) = self.shot_point(i.frac - fdiv(10 * FRACUNIT, mv.attackrange));
        let dmg = self.mv.la_damage;
        if noblood {
            self.spawn_puff(x, y, z);
        } else {
            self.spawn_blood(x, y, z, dmg);
        }
        if dmg != 0 {
            let s = self.mv.shootthing;
            self.damage_mobj(i.d, s, s, dmg);
        }
        false
    }

    fn shot_point(&self, frac: i32) -> (i32, i32, i32) {
        let mv = &self.mv;
        (
            mv.trace.x + fmul(mv.trace.dx, frac),
            mv.trace.y + fmul(mv.trace.dy, frac),
            mv.shootz + fmul(mv.aimslope, fmul(frac, mv.attackrange)),
        )
    }

    pub fn line_attack(&mut self, t1: usize, angle: u32, distance: i32, slope: i32, damage: i32) {
        let a = fine(angle);
        let m = self.mo[t1];
        let x2 = m.x + (distance >> 16) * cos(a);
        let y2 = m.y + (distance >> 16) * sin(a);
        let mv = &mut self.mv;
        mv.shootthing = t1;
        mv.la_damage = damage;
        mv.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        mv.attackrange = distance;
        mv.aimslope = slope;
        self.path_traverse(m.x, m.y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Game::ptr_shoot);
    }

    // ---------------------------------------------------------------- use

    fn ptr_use(&mut self, i: Intercept) -> bool {
        let t = self.mv.usething;
        if self.lv.lines[i.d].special == 0 {
            self.line_opening(i.d);
            if self.mv.openrange <= 0 {
                self.s_start(Org::Mobj(t), sfx_noway);
                return false;
            }
            return true;
        }
        let side = point_on_line_side(self.mo[t].x, self.mo[t].y, &self.lv.lines[i.d]);
        self.use_special_line(t, i.d, side);
        false
    }

    pub fn use_lines(&mut self, pn: usize) {
        let t = self.players[pn].mo;
        self.mv.usething = t;
        let m = self.mo[t];
        let a = fine(m.angle);
        self.path_traverse(m.x, m.y, m.x + 64 * cos(a), m.y + 64 * sin(a), PT_ADDLINES, Game::ptr_use);
    }

    // ---------------------------------------------------------------- radius attack

    fn pit_radius_attack(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        if th.flags & MF_SHOOTABLE == 0 || th.typ == MT_CYBORG || th.typ == MT_SPIDER {
            return true;
        }
        let spot = self.mv.bombspot;
        let b = &self.mo[spot];
        let d = iabs(th.x - b.x).max(iabs(th.y - b.y));
        let dist = ((d - th.radius) >> 16).max(0);
        if dist >= self.mv.bombdamage {
            return true;
        }
        if self.check_sight(t, spot) {
            self.damage_mobj(t, spot, self.mv.bombsource, self.mv.bombdamage - dist);
        }
        true
    }

    pub fn radius_attack(&mut self, spot: usize, source: usize, damage: i32) {
        let dist = damage << 16;
        let m = self.mo[spot];
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        let yh = (m.y + dist - oy) >> MAPBLOCKSHIFT;
        let yl = (m.y - dist - oy) >> MAPBLOCKSHIFT;
        let xh = (m.x + dist - ox) >> MAPBLOCKSHIFT;
        let xl = (m.x - dist - ox) >> MAPBLOCKSHIFT;
        self.mv.bombspot = spot;
        self.mv.bombsource = source;
        self.mv.bombdamage = damage;
        for y in yl..=yh {
            for x in xl..=xh {
                self.block_things(x, y, Game::pit_radius_attack);
            }
        }
    }

    // ---------------------------------------------------------------- crushing

    fn pit_change_sector(&mut self, t: usize) -> bool {
        if self.thing_height_clip(t) {
            return true;
        }
        if self.mo[t].health <= 0 {
            self.set_mobj_state(t, S_GIBS);
            let m = &mut self.mo[t];
            if self.gameversion > EXE_1_2 {
                m.flags &= !MF_SOLID;
            }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mo[t].flags & MF_DROPPED != 0 {
            self.remove_mobj(t);
            return true;
        }
        if self.mo[t].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.mv.nofit = true;
        if self.mv.crushchange != 0 && self.leveltime & 3 == 0 {
            self.damage_mobj(t, NIL, NIL, 10);
            let m = self.mo[t];
            let b = self.spawn_mobj(m.x, m.y, m.z + m.height / 2, MT_BLOOD);
            let mx = self.p_subrandom() << 12;
            let my = self.p_subrandom() << 12;
            self.mo[b].momx = mx;
            self.mo[b].momy = my;
        }
        true
    }

    pub fn change_sector(&mut self, s: usize, crunch: i32) -> bool {
        self.mv.nofit = false;
        self.mv.crushchange = crunch;
        let b = self.lv.sectors[s].blockbox;
        for x in b[BOXLEFT]..=b[BOXRIGHT] {
            for y in b[BOXBOTTOM]..=b[BOXTOP] {
                self.block_things(x, y, Game::pit_change_sector);
            }
        }
        self.mv.nofit
    }

    // ---------------------------------------------------------------- sight

    fn cross_subsector(&mut self, num: usize) -> bool {
        let sub = self.lv.subs[num];
        for i in sub.firstline..sub.firstline + sub.numlines {
            let seg = &self.lv.segs[i];
            let line = &mut self.lv.lines[seg.line];
            if line.validcount == self.validcount {
                continue;
            }
            line.validcount = self.validcount;
            let mv = &mut self.mv;
            let s1 = divline_side(line.v1.0, line.v1.1, &mv.strace);
            let s2 = divline_side(line.v2.0, line.v2.1, &mv.strace);
            if s1 == s2 {
                continue;
            }
            let dl = Divline {
                x: line.v1.0,
                y: line.v1.1,
                dx: line.v2.0 - line.v1.0,
                dy: line.v2.1 - line.v1.1,
            };
            let s1 = divline_side(mv.strace.x, mv.strace.y, &dl);
            let s2 = divline_side(mv.t2x, mv.t2y, &dl);
            if s1 == s2 {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 || seg.back == NIL {
                return false;
            }
            let f = &self.lv.sectors[seg.front];
            let b = &self.lv.sectors[seg.back];
            if f.floorheight == b.floorheight && f.ceilingheight == b.ceilingheight {
                continue;
            }
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&mv.strace, &dl);
            if f.floorheight != b.floorheight {
                mv.bottomslope = mv.bottomslope.max(fdiv(openbottom - mv.sightzstart, frac));
            }
            if f.ceilingheight != b.ceilingheight {
                mv.topslope = mv.topslope.min(fdiv(opentop - mv.sightzstart, frac));
            }
            if mv.topslope <= mv.bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp(&mut self, n: usize) -> bool {
        if n & 0x8000 != 0 {
            return self.cross_subsector(n & 0x7FFF);
        }
        let b = &self.lv.nodes[n];
        let dl = Divline { x: b.x, y: b.y, dx: b.dx, dy: b.dy };
        let ch = b.children;
        let mut side = divline_side(self.mv.strace.x, self.mv.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp(ch[side as usize]) {
            return false;
        }
        if side == divline_side(self.mv.t2x, self.mv.t2y, &dl) {
            return true;
        }
        self.cross_bsp(ch[side as usize ^ 1])
    }

    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let pnum = self.sec_of(t1) * self.lv.sectors.len() + self.sec_of(t2);
        if self.lv.reject.get(pnum >> 3).copied().unwrap_or(0) & (1 << (pnum & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        let (a, b) = (&self.mo[t1], &self.mo[t2]);
        let mv = &mut self.mv;
        mv.sightzstart = a.z + a.height - (a.height >> 2);
        mv.topslope = b.z + b.height - mv.sightzstart;
        mv.bottomslope = b.z - mv.sightzstart;
        mv.strace = Divline { x: a.x, y: a.y, dx: b.x - a.x, dy: b.y - a.y };
        mv.t2x = b.x;
        mv.t2y = b.y;
        match self.lv.nodes.len() {
            0 => self.cross_subsector(0),
            n => self.cross_bsp(n - 1),
        }
    }
}
