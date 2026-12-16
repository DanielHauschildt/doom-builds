//! Movement, collision, hitscan and sight (spec 05).
use crate::fatal;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
const PT_ADDLINES: i32 = 1;
const PT_ADDTHINGS: i32 = 2;

#[derive(Clone, Copy, Debug, Default)]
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

/// The collision code's global variables.
#[derive(Clone, Debug)]
pub struct MapGlobals {
    pub tmthing: usize,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub tmbbox: BBox,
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
    pub trace: Divline,
    pub intercepts: Vec<Intercept>,
    // slide
    pub bestslidefrac: i32,
    pub bestslideline: usize,
    pub slidemo: usize,
    pub tmxmove: i32,
    pub tmymove: i32,
    pub usething: usize,
    pub bombspot: usize,
    pub bombsource: usize,
    pub bombdamage: i32,
    pub crushchange: bool,
    pub nofit: bool,
    // sight
    pub sightzstart: i32,
    pub strace: Divline,
    pub t2x: i32,
    pub t2y: i32,
}
impl Default for MapGlobals {
    fn default() -> Self {
        MapGlobals {
            tmthing: NIL, tmflags: 0, tmx: 0, tmy: 0, tmbbox: [0; 4], tmfloorz: 0, tmceilingz: 0, tmdropoffz: 0,
            ceilingline: NIL, floatok: false, spechit: vec![0; 16], numspechit: 0, opentop: 0, openbottom: 0, openrange: 0,
            lowfloor: 0, linetarget: NIL, shootthing: NIL, shootz: 0, la_damage: 0, attackrange: 0, aimslope: 0,
            topslope: 0, bottomslope: 0, trace: Divline::default(), intercepts: Vec::with_capacity(128), bestslidefrac: 0,
            bestslideline: NIL, slidemo: NIL, tmxmove: 0, tmymove: 0, usething: NIL, bombspot: NIL, bombsource: NIL,
            bombdamage: 0, crushchange: false, nofit: false, sightzstart: 0, strace: Divline::default(), t2x: 0, t2y: 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LineFn {
    Check,
    AddIntercepts,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThingFn {
    Check,
    Stomp,
    Radius,
    ChangeSector,
    VileCheck,
    AddIntercepts,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trav {
    Slide,
    Aim,
    Shoot,
    Use,
}

#[inline]
pub fn point_on_line_side(x: i32, y: i32, l: &Line) -> i32 {
    if l.dx == 0 {
        return (if x <= l.x1 { l.dy > 0 } else { l.dy < 0 }) as i32;
    }
    if l.dy == 0 {
        return (if y <= l.y1 { l.dx < 0 } else { l.dx > 0 }) as i32;
    }
    let dx = x - l.x1;
    let dy = y - l.y1;
    let left = fmul(l.dy >> 16, dx);
    let right = fmul(dy, l.dx >> 16);
    (right >= left) as i32
}

pub fn box_on_line_side(b: &BBox, l: &Line) -> i32 {
    let (mut p1, mut p2);
    match l.slope {
        Slope::Horizontal => {
            p1 = (b[BOXTOP] > l.y1) as i32;
            p2 = (b[BOXBOTTOM] > l.y1) as i32;
            if l.dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        Slope::Vertical => {
            p1 = (b[BOXRIGHT] < l.x1) as i32;
            p2 = (b[BOXLEFT] < l.x1) as i32;
            if l.dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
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
    if p1 == p2 { p1 } else { -1 }
}

pub fn point_on_divline_side(x: i32, y: i32, l: &Divline) -> i32 {
    if l.dx == 0 {
        return (if x <= l.x { l.dy > 0 } else { l.dy < 0 }) as i32;
    }
    if l.dy == 0 {
        return (if y <= l.y { l.dx < 0 } else { l.dx > 0 }) as i32;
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

pub fn intercept_vector(v2: &Divline, v1: &Divline) -> i32 {
    let den = fmul(v1.dy >> 8, v2.dx) - fmul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0;
    }
    let num = fmul((v1.x - v2.x) >> 8, v1.dy) + fmul((v2.y - v1.y) >> 8, v1.dx);
    fdiv(num, den)
}

#[inline]
pub fn point_on_side(x: i32, y: i32, n: &Node) -> usize {
    if n.dx == 0 {
        return (if x <= n.x { n.dy > 0 } else { n.dy < 0 }) as usize;
    }
    if n.dy == 0 {
        return (if y <= n.y { n.dx < 0 } else { n.dx > 0 }) as usize;
    }
    let dx = x - n.x;
    let dy = y - n.y;
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        return ((n.dy ^ dx) < 0) as usize;
    }
    let left = fmul(n.dy >> 16, dx);
    let right = fmul(dy, n.dx >> 16);
    (right >= left) as usize
}

fn divline_side(x: i32, y: i32, n: &Divline) -> i32 {
    if n.dx == 0 {
        if x == n.x {
            return 2;
        }
        return (if x <= n.x { n.dy > 0 } else { n.dy < 0 }) as i32;
    }
    if n.dy == 0 {
        if x == n.y {
            return 2; // sic
        }
        return (if y <= n.y { n.dx < 0 } else { n.dx > 0 }) as i32;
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
    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        while n & NF_SUBSECTOR == 0 {
            let node = &self.nodes[n];
            n = node.children[point_on_side(x, y, node)];
        }
        n & !NF_SUBSECTOR
    }

    pub fn p_line_opening(&mut self, li: usize) {
        let l = &self.lines[li];
        if l.side[1] == NIL {
            self.m.openrange = 0;
            return;
        }
        let f = &self.sectors[l.front];
        let b = &self.sectors[l.back];
        let m = &mut self.m;
        m.opentop = f.ceilingheight.min(b.ceilingheight);
        if f.floorheight > b.floorheight {
            m.openbottom = f.floorheight;
            m.lowfloor = b.floorheight;
        } else {
            m.openbottom = b.floorheight;
            m.lowfloor = f.floorheight;
        }
        m.openrange = m.opentop - m.openbottom;
    }

    // ------------------------------------------------------------ links

    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        let bx = (x - self.bmaporgx) >> 23;
        let by = (y - self.bmaporgy) >> 23;
        if bx >= 0 && by >= 0 && bx < self.bmapwidth && by < self.bmapheight {
            Some((by * self.bmapwidth + bx) as usize)
        } else {
            None
        }
    }

    pub fn p_unset_thing_position(&mut self, t: usize) {
        let (flags, sn, sp, bn, bp, ss, x, y) = {
            let o = &self.mo[t];
            (o.flags, o.snext, o.sprev, o.bnext, o.bprev, o.subsector, o.x, o.y)
        };
        if flags & MF_NOSECTOR == 0 {
            if sn != NIL {
                self.mo[sn].sprev = sp;
            }
            if sp != NIL {
                self.mo[sp].snext = sn;
            } else {
                let s = self.subsectors[ss].sector;
                self.sectors[s].thinglist = sn;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if bn != NIL {
                self.mo[bn].bprev = bp;
            }
            if bp != NIL {
                self.mo[bp].bnext = bn;
            } else if let Some(c) = self.cell(x, y) {
                self.blocklinks[c] = bn;
            }
        }
    }

    pub fn p_set_thing_position(&mut self, t: usize) {
        let (x, y, flags) = (self.mo[t].x, self.mo[t].y, self.mo[t].flags);
        let ss = self.point_in_subsector(x, y);
        self.mo[t].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let s = self.subsectors[ss].sector;
            let head = self.sectors[s].thinglist;
            self.mo[t].sprev = NIL;
            self.mo[t].snext = head;
            if head != NIL {
                self.mo[head].sprev = t;
            }
            self.sectors[s].thinglist = t;
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(c) = self.cell(x, y) {
                let head = self.blocklinks[c];
                self.mo[t].bprev = NIL;
                self.mo[t].bnext = head;
                if head != NIL {
                    self.mo[head].bprev = t;
                }
                self.blocklinks[c] = t;
            } else {
                self.mo[t].bprev = NIL;
                self.mo[t].bnext = NIL;
            }
        }
    }

    // ------------------------------------------------------------ iterators

    fn block_lines(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let w = |g: &Game, i: i32| g.blockmaplump.get(i as usize).copied();
        let Some(off) = w(self, 4 + y * self.bmapwidth + x) else { return true };
        let mut p = off as i32;
        loop {
            let Some(li) = w(self, p) else { return true };
            if li == -1 {
                return true;
            }
            p += 1;
            let li = li as u16 as usize;
            let l = &mut self.lines[li];
            if l.validcount == self.validcount {
                continue;
            }
            l.validcount = self.validcount;
            let r = match f {
                LineFn::Check => self.pit_check_line(li),
                LineFn::AddIntercepts => self.pit_add_line_intercepts(li),
            };
            if !r {
                return false;
            }
        }
    }

    pub fn block_things(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let mut t = self.blocklinks[(y * self.bmapwidth + x) as usize];
        while t != NIL {
            let r = match f {
                ThingFn::Check => self.pit_check_thing(t),
                ThingFn::Stomp => self.pit_stomp_thing(t),
                ThingFn::Radius => self.pit_radius_attack(t),
                ThingFn::ChangeSector => self.pit_change_sector(t),
                ThingFn::VileCheck => self.pit_vile_check(t),
                ThingFn::AddIntercepts => self.pit_add_thing_intercepts(t),
            };
            if !r {
                return false;
            }
            t = self.mo[t].bnext;
        }
        true
    }

    // ------------------------------------------------------------ position checks

    fn pit_check_thing(&mut self, t: usize) -> bool {
        let tm = self.m.tmthing;
        let th = &self.mo[t];
        if th.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let o = &self.mo[tm];
        let bd = th.radius + o.radius;
        if iabs(th.x - self.m.tmx) >= bd || iabs(th.y - self.m.tmy) >= bd {
            return true;
        }
        if t == tm {
            return true;
        }
        if o.flags & MF_SKULLFLY != 0 {
            let info = self.mobjinfo[o.typ];
            let damage = ((self.p_random() % 8) + 1) * info.damage;
            self.p_damage_mobj(t, tm, tm, damage);
            let o = &mut self.mo[tm];
            o.flags &= !MF_SKULLFLY;
            o.momx = 0;
            o.momy = 0;
            o.momz = 0;
            self.p_set_mobj_state(tm, info.spawnstate);
            return false;
        }
        if o.flags & MF_MISSILE != 0 {
            if o.z > th.z + th.height || o.z + o.height < th.z {
                return true;
            }
            let tg = o.target;
            if tg != NIL {
                let tt = self.mo[tg].typ;
                if tt == th.typ || (tt == MT_KNIGHT && th.typ == MT_BRUISER) || (tt == MT_BRUISER && th.typ == MT_KNIGHT) {
                    if t == tg {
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
            let d = self.mobjinfo[o.typ].damage;
            let damage = ((self.p_random() % 8) + 1) * d;
            self.p_damage_mobj(t, tm, tg, damage);
            return false;
        }
        if th.flags & MF_SPECIAL != 0 {
            let solid = th.flags & MF_SOLID != 0;
            if self.m.tmflags & MF_PICKUP != 0 {
                self.p_touch_special_thing(t, tm);
            }
            return !solid;
        }
        th.flags & MF_SOLID == 0
    }

    fn pit_check_line(&mut self, li: usize) -> bool {
        let l = self.lines[li];
        let b = &self.m.tmbbox;
        if b[BOXRIGHT] <= l.bbox[BOXLEFT]
            || b[BOXLEFT] >= l.bbox[BOXRIGHT]
            || b[BOXTOP] <= l.bbox[BOXBOTTOM]
            || b[BOXBOTTOM] >= l.bbox[BOXTOP]
        {
            return true;
        }
        if box_on_line_side(b, &l) != -1 {
            return true;
        }
        if l.back == NIL {
            return false;
        }
        let o = &self.mo[self.m.tmthing];
        if o.flags & MF_MISSILE == 0 {
            if l.flags & ML_BLOCKING != 0 {
                return false;
            }
            if o.player == NIL && l.flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.p_line_opening(li);
        let m = &mut self.m;
        if m.opentop < m.tmceilingz {
            m.tmceilingz = m.opentop;
            m.ceilingline = li;
        }
        if m.openbottom > m.tmfloorz {
            m.tmfloorz = m.openbottom;
        }
        if m.lowfloor < m.tmdropoffz {
            m.tmdropoffz = m.lowfloor;
        }
        if l.special != 0 {
            let n = m.numspechit as usize;
            if n >= m.spechit.len() {
                m.spechit.resize(n + 1, 0);
            }
            m.spechit[n] = li;
            m.numspechit += 1;
            let addr = 0x01C0_9C98i32 + li as i32 * 0x3E;
            match m.numspechit {
                9..=12 => m.tmbbox[m.numspechit as usize - 9] = addr,
                13 => m.crushchange = addr != 0,
                14 => m.nofit = addr != 0,
                _ => {}
            }
        }
        true
    }

    fn tm_init(&mut self, t: usize, x: i32, y: i32) {
        let ss = self.point_in_subsector(x, y);
        let s = &self.sectors[self.subsectors[ss].sector];
        let o = &self.mo[t];
        let m = &mut self.m;
        m.tmthing = t;
        m.tmflags = o.flags;
        m.tmx = x;
        m.tmy = y;
        m.tmbbox[BOXTOP] = y + o.radius;
        m.tmbbox[BOXBOTTOM] = y - o.radius;
        m.tmbbox[BOXRIGHT] = x + o.radius;
        m.tmbbox[BOXLEFT] = x - o.radius;
        m.ceilingline = NIL;
        m.tmfloorz = s.floorheight;
        m.tmdropoffz = s.floorheight;
        m.tmceilingz = s.ceilingheight;
        self.validcount += 1;
        m.numspechit = 0;
    }

    /// Cell range of tmbbox widened by `margin`: (xl, xh, yl, yh).
    fn tm_cells(&self, margin: i32) -> (i32, i32, i32, i32) {
        let b = &self.m.tmbbox;
        (
            (b[BOXLEFT] - self.bmaporgx - margin) >> 23,
            (b[BOXRIGHT] - self.bmaporgx + margin) >> 23,
            (b[BOXBOTTOM] - self.bmaporgy - margin) >> 23,
            (b[BOXTOP] - self.bmaporgy + margin) >> 23,
        )
    }

    pub fn p_check_position(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.tm_init(t, x, y);
        if self.m.tmflags & MF_NOCLIP != 0 {
            return true;
        }
        let (xl, xh, yl, yh) = self.tm_cells(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, ThingFn::Check) {
                    return false;
                }
            }
        }
        let (xl, xh, yl, yh) = self.tm_cells(0);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_lines(bx, by, LineFn::Check) {
                    return false;
                }
            }
        }
        true
    }

    pub fn p_try_move(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.m.floatok = false;
        if !self.p_check_position(t, x, y) {
            return false;
        }
        let o = &self.mo[t];
        let m = &mut self.m;
        if o.flags & MF_NOCLIP == 0 {
            if m.tmceilingz - m.tmfloorz < o.height {
                return false;
            }
            m.floatok = true;
            if o.flags & MF_TELEPORT == 0 && m.tmceilingz - o.z < o.height {
                return false;
            }
            if o.flags & MF_TELEPORT == 0 && m.tmfloorz - o.z > 24 * FRACUNIT {
                return false;
            }
            if o.flags & (MF_DROPOFF | MF_FLOAT) == 0 && m.tmfloorz - m.tmdropoffz > 24 * FRACUNIT {
                return false;
            }
        }
        self.p_unset_thing_position(t);
        let o = &mut self.mo[t];
        let (oldx, oldy) = (o.x, o.y);
        o.floorz = self.m.tmfloorz;
        o.ceilingz = self.m.tmceilingz;
        o.x = x;
        o.y = y;
        self.p_set_thing_position(t);
        if self.mo[t].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let old = self.m.numspechit;
                self.m.numspechit = old - 1;
                if old <= 0 {
                    break;
                }
                let li = self.m.spechit[old as usize - 1];
                let l = &self.lines[li];
                let side = point_on_line_side(self.mo[t].x, self.mo[t].y, l);
                let oldside = point_on_line_side(oldx, oldy, l);
                if side != oldside && l.special != 0 {
                    self.p_cross_special_line(li, oldside, t);
                }
            }
        }
        true
    }

    fn p_thing_height_clip(&mut self, t: usize) -> bool {
        let o = &self.mo[t];
        let onfloor = o.z == o.floorz;
        let (x, y) = (o.x, o.y);
        self.p_check_position(t, x, y);
        let o = &mut self.mo[t];
        o.floorz = self.m.tmfloorz;
        o.ceilingz = self.m.tmceilingz;
        if onfloor {
            o.z = o.floorz;
        } else if o.z + o.height > o.ceilingz {
            o.z = o.ceilingz - o.height;
        }
        o.ceilingz - o.floorz >= o.height
    }

    fn pit_stomp_thing(&mut self, t: usize) -> bool {
        let tm = self.m.tmthing;
        let th = &self.mo[t];
        if th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let bd = th.radius + self.mo[tm].radius;
        if iabs(th.x - self.m.tmx) >= bd || iabs(th.y - self.m.tmy) >= bd || t == tm {
            return true;
        }
        if self.mo[tm].player == NIL && self.gamemap != 30 {
            return false;
        }
        self.p_damage_mobj(t, tm, tm, 10000);
        true
    }

    pub fn p_teleport_move(&mut self, t: usize, x: i32, y: i32) -> bool {
        self.tm_init(t, x, y);
        let (xl, xh, yl, yh) = self.tm_cells(MAXRADIUS);
        for bx in xl..=xh {
            for by in yl..=yh {
                if !self.block_things(bx, by, ThingFn::Stomp) {
                    return false;
                }
            }
        }
        self.p_unset_thing_position(t);
        let o = &mut self.mo[t];
        o.floorz = self.m.tmfloorz;
        o.ceilingz = self.m.tmceilingz;
        o.x = x;
        o.y = y;
        self.p_set_thing_position(t);
        true
    }

    // ------------------------------------------------------------ sliding

    fn p_hit_slide_line(&mut self, li: usize) {
        let l = &self.lines[li];
        if l.slope == Slope::Horizontal {
            self.m.tmymove = 0;
            return;
        }
        if l.slope == Slope::Vertical {
            self.m.tmxmove = 0;
            return;
        }
        let s = &self.mo[self.m.slidemo];
        let side = point_on_line_side(s.x, s.y, l);
        let mut la = point_to_angle2(0, 0, l.dx, l.dy);
        if side == 1 {
            la += ANG180;
        }
        let ma = point_to_angle2(0, 0, self.m.tmxmove, self.m.tmymove);
        let mut da = ma - la;
        if da > ANG180 {
            da += ANG180;
        }
        let la = la >> 19;
        let da = da >> 19;
        let movelen = aprox_distance(self.m.tmxmove, self.m.tmymove);
        let newlen = fmul(movelen, finecosine(da));
        self.m.tmxmove = fmul(newlen, finecosine(la));
        self.m.tmymove = fmul(newlen, finesine(la));
    }

    fn ptr_slide(&mut self, it: Intercept) -> bool {
        if !it.isaline {
            fatal("PTR_SlideTraverse: not a line?");
        }
        let li = it.d;
        let (sx, sy, sz, sh) = {
            let s = &self.mo[self.m.slidemo];
            (s.x, s.y, s.z, s.height)
        };
        if self.lines[li].flags & ML_TWOSIDED == 0 {
            if point_on_line_side(sx, sy, &self.lines[li]) != 0 {
                return true;
            }
        } else {
            self.p_line_opening(li);
            let m = &self.m;
            if !(m.openrange < sh || m.opentop - sz < sh || m.openbottom - sz > 24 * FRACUNIT) {
                return true;
            }
        }
        if it.frac < self.m.bestslidefrac {
            self.m.bestslidefrac = it.frac;
            self.m.bestslideline = li;
        }
        false
    }

    pub fn p_slide_move(&mut self, t: usize) {
        self.m.slidemo = t;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            if hitcount == 3 {
                break;
            }
            let (x, y, r, mx, my) = {
                let o = &self.mo[t];
                (o.x, o.y, o.radius, o.momx, o.momy)
            };
            let (leadx, trailx) = if mx > 0 { (x + r, x - r) } else { (x - r, x + r) };
            let (leady, traily) = if my > 0 { (y + r, y - r) } else { (y - r, y + r) };
            self.m.bestslidefrac = FRACUNIT + 1;
            self.path_traverse(leadx, leady, leadx + mx, leady + my, PT_ADDLINES, Trav::Slide);
            self.path_traverse(trailx, leady, trailx + mx, leady + my, PT_ADDLINES, Trav::Slide);
            self.path_traverse(leadx, traily, leadx + mx, traily + my, PT_ADDLINES, Trav::Slide);
            if self.m.bestslidefrac == FRACUNIT + 1 {
                break;
            }
            self.m.bestslidefrac -= 0x800;
            if self.m.bestslidefrac > 0 {
                let nx = fmul(mx, self.m.bestslidefrac);
                let ny = fmul(my, self.m.bestslidefrac);
                let (x, y) = (self.mo[t].x, self.mo[t].y);
                if !self.p_try_move(t, x + nx, y + ny) {
                    break;
                }
            }
            let f = (FRACUNIT - (self.m.bestslidefrac + 0x800)).min(FRACUNIT);
            self.m.bestslidefrac = f;
            if f <= 0 {
                return;
            }
            self.m.tmxmove = fmul(self.mo[t].momx, f);
            self.m.tmymove = fmul(self.mo[t].momy, f);
            self.p_hit_slide_line(self.m.bestslideline);
            let (nx, ny) = (self.m.tmxmove, self.m.tmymove);
            let o = &mut self.mo[t];
            o.momx = nx;
            o.momy = ny;
            let (x, y) = (o.x, o.y);
            if self.p_try_move(t, x + nx, y + ny) {
                return;
            }
        }
        // stairstep
        let o = &self.mo[t];
        let (x, y, my) = (o.x, o.y, o.momy);
        if !self.p_try_move(t, x, y + my) {
            let o = &self.mo[t];
            let (x, y, mx) = (o.x, o.y, o.momx);
            self.p_try_move(t, x + mx, y);
        }
    }

    // ------------------------------------------------------------ path traversal

    fn add_intercept(&mut self, frac: i32, isaline: bool, d: usize) {
        let n = self.m.intercepts.len() as i32;
        self.m.intercepts.push(Intercept { frac, isaline, d });
        if n > 128 {
            let loc = (n - 129) * 12;
            self.overrun_write(loc, frac);
            self.overrun_write(loc + 4, isaline as i32);
            // the third word is a pointer; its value cannot be reproduced
            self.overrun_write(loc + 8, 0);
        }
    }

    fn overrun_write(&mut self, loc: i32, v: i32) {
        const LEN: [i32; 22] = [4, 4, 4, 4, 4, 4, 4, 4, 120, 8, 4, 4, 4, 4, 40, 4, 4, 4, 4, 4, 4, 4];
        let mut off = 0;
        for (i, len) in LEN.iter().enumerate() {
            if off + len > loc {
                match i + 1 {
                    4 => self.m.lowfloor = v,
                    5 => self.m.openbottom = v,
                    6 => self.m.opentop = v,
                    7 => self.m.openrange = v,
                    11 => self.bulletslope = v,
                    15 => {
                        let k = ((loc - off) / 2) as usize;
                        for (k, w) in [(k, v as i16), (k + 1, (v >> 16) as i16)] {
                            let s = &mut self.playerstarts[k / 5];
                            match k % 5 {
                                0 => s.x = w,
                                1 => s.y = w,
                                2 => s.angle = w,
                                3 => s.typ = w,
                                _ => s.options = w,
                            }
                        }
                    }
                    17 => self.bmapwidth = v,
                    19 => self.bmaporgx = v,
                    20 => self.bmaporgy = v,
                    22 => self.bmapheight = v,
                    _ => {}
                }
                return;
            }
            off += len;
        }
    }

    fn pit_add_line_intercepts(&mut self, li: usize) -> bool {
        let l = &self.lines[li];
        let tr = self.m.trace;
        const T: i32 = 16 * FRACUNIT;
        let (s1, s2) = if tr.dx > T || tr.dy > T || tr.dx < -T || tr.dy < -T {
            (point_on_divline_side(l.x1, l.y1, &tr), point_on_divline_side(l.x2, l.y2, &tr))
        } else {
            (point_on_line_side(tr.x, tr.y, l), point_on_line_side(tr.x + tr.dx, tr.y + tr.dy, l))
        };
        if s1 == s2 {
            return true;
        }
        let frac = intercept_vector(&tr, &Divline { x: l.x1, y: l.y1, dx: l.dx, dy: l.dy });
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, true, li);
        true
    }

    fn pit_add_thing_intercepts(&mut self, t: usize) -> bool {
        let tr = self.m.trace;
        let o = &self.mo[t];
        let r = o.radius;
        let (x1, x2) = (o.x - r, o.x + r);
        let (y1, y2) = if (tr.dx ^ tr.dy) > 0 { (o.y + r, o.y - r) } else { (o.y - r, o.y + r) };
        if point_on_divline_side(x1, y1, &tr) == point_on_divline_side(x2, y2, &tr) {
            return true;
        }
        let frac = intercept_vector(&tr, &Divline { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 });
        if frac < 0 {
            return true;
        }
        self.add_intercept(frac, false, t);
        true
    }

    fn path_traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, flags: i32, trav: Trav) -> bool {
        let (mut x1, mut y1, mut x2, mut y2) = (x1, y1, x2, y2);
        self.validcount += 1;
        self.m.intercepts.clear();
        if (x1 - self.bmaporgx) & 0x7F_FFFF == 0 {
            x1 += FRACUNIT;
        }
        if (y1 - self.bmaporgy) & 0x7F_FFFF == 0 {
            y1 += FRACUNIT;
        }
        self.m.trace = Divline { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        x1 -= self.bmaporgx;
        y1 -= self.bmaporgy;
        let (xt1, yt1) = (x1 >> 23, y1 >> 23);
        x2 -= self.bmaporgx;
        y2 -= self.bmaporgy;
        let (xt2, yt2) = (x2 >> 23, y2 >> 23);
        let fr = |v: i32| (v >> 7) & (FRACUNIT - 1);
        let (mapxstep, partial, ystep) = if xt2 > xt1 {
            (1, FRACUNIT - fr(x1), fdiv(y2 - y1, iabs(x2 - x1)))
        } else if xt2 < xt1 {
            (-1, fr(x1), fdiv(y2 - y1, iabs(x2 - x1)))
        } else {
            (0, FRACUNIT, 256 * FRACUNIT)
        };
        let mut yintercept = (y1 >> 7) + fmul(partial, ystep);
        let (mapystep, partial, xstep) = if yt2 > yt1 {
            (1, FRACUNIT - fr(y1), fdiv(x2 - x1, iabs(y2 - y1)))
        } else if yt2 < yt1 {
            (-1, fr(y1), fdiv(x2 - x1, iabs(y2 - y1)))
        } else {
            (0, FRACUNIT, 256 * FRACUNIT)
        };
        let mut xintercept = (x1 >> 7) + fmul(partial, xstep);
        let (mut mapx, mut mapy) = (xt1, yt1);
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.block_lines(mapx, mapy, LineFn::AddIntercepts) {
                return false;
            }
            if flags & PT_ADDTHINGS != 0 && !self.block_things(mapx, mapy, ThingFn::AddIntercepts) {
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
        // P_TraverseIntercepts
        let count = self.m.intercepts.len();
        let mut inn = 0;
        for _ in 0..count {
            let mut dist = i32::MAX;
            for (i, it) in self.m.intercepts.iter().enumerate() {
                if it.frac < dist {
                    dist = it.frac;
                    inn = i;
                }
            }
            if dist > FRACUNIT {
                return true;
            }
            let it = self.m.intercepts[inn];
            let r = match trav {
                Trav::Slide => self.ptr_slide(it),
                Trav::Aim => self.ptr_aim(it),
                Trav::Shoot => self.ptr_shoot(it),
                Trav::Use => self.ptr_use(it),
            };
            if !r {
                return false;
            }
            self.m.intercepts[inn].frac = i32::MAX;
        }
        true
    }

    // ------------------------------------------------------------ hitscan

    /// Front/back sectors as used by the traversers for a ML_TWOSIDED line.
    fn line_heights_differ(&self, li: usize) -> (bool, bool) {
        let l = &self.lines[li];
        if l.back == NIL {
            return (false, false);
        }
        let f = &self.sectors[l.front];
        let b = &self.sectors[l.back];
        (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
    }

    fn ptr_aim(&mut self, it: Intercept) -> bool {
        if it.isaline {
            let li = it.d;
            if self.lines[li].flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.p_line_opening(li);
            let (df, dc) = self.line_heights_differ(li);
            let m = &mut self.m;
            if m.openbottom >= m.opentop {
                return false;
            }
            let dist = fmul(m.attackrange, it.frac);
            if df {
                let s = fdiv(m.openbottom - m.shootz, dist);
                if s > m.bottomslope {
                    m.bottomslope = s;
                }
            }
            if dc {
                let s = fdiv(m.opentop - m.shootz, dist);
                if s < m.topslope {
                    m.topslope = s;
                }
            }
            return m.topslope > m.bottomslope;
        }
        let m = &mut self.m;
        let th = &self.mo[it.d];
        if it.d == m.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fmul(m.attackrange, it.frac);
        let mut top = fdiv(th.z + th.height - m.shootz, dist);
        if top < m.bottomslope {
            return true;
        }
        let mut bot = fdiv(th.z - m.shootz, dist);
        if bot > m.topslope {
            return true;
        }
        top = top.min(m.topslope);
        bot = bot.max(m.bottomslope);
        m.aimslope = (top + bot) / 2;
        m.linetarget = it.d;
        false
    }

    fn hit_point(&self, infrac: i32, back: i32) -> (i32, i32, i32) {
        let m = &self.m;
        let frac = infrac - fdiv(back, m.attackrange);
        (
            m.trace.x + fmul(m.trace.dx, frac),
            m.trace.y + fmul(m.trace.dy, frac),
            m.shootz + fmul(m.aimslope, fmul(frac, m.attackrange)),
        )
    }

    fn ptr_shoot(&mut self, it: Intercept) -> bool {
        if it.isaline {
            let li = it.d;
            if self.lines[li].special != 0 {
                self.p_shoot_special_line(self.m.shootthing, li);
            }
            if self.lines[li].flags & ML_TWOSIDED != 0 {
                self.p_line_opening(li);
                let (df, dc) = self.line_heights_differ(li);
                let m = &self.m;
                let dist = fmul(m.attackrange, it.frac);
                let hit = (df && fdiv(m.openbottom - m.shootz, dist) > m.aimslope)
                    || (dc && fdiv(m.opentop - m.shootz, dist) < m.aimslope);
                if !hit {
                    return true;
                }
            }
            let (x, y, z) = self.hit_point(it.frac, 4 * FRACUNIT);
            let l = &self.lines[li];
            let f = &self.sectors[l.front];
            if f.ceilingpic == self.skyflatnum {
                if z > f.ceilingheight {
                    return false;
                }
                if l.back != NIL && self.sectors[l.back].ceilingpic == self.skyflatnum {
                    return false;
                }
            }
            self.p_spawn_puff(x, y, z);
            return false;
        }
        let m = &self.m;
        let th = &self.mo[it.d];
        if it.d == m.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = fmul(m.attackrange, it.frac);
        if fdiv(th.z + th.height - m.shootz, dist) < m.aimslope {
            return true;
        }
        if fdiv(th.z - m.shootz, dist) > m.aimslope {
            return true;
        }
        let noblood = th.flags & MF_NOBLOOD != 0;
        let (x, y, z) = self.hit_point(it.frac, 10 * FRACUNIT);
        let (dmg, src) = (m.la_damage, m.shootthing);
        if noblood {
            self.p_spawn_puff(x, y, z);
        } else {
            self.p_spawn_blood(x, y, z, dmg);
        }
        if dmg != 0 {
            self.p_damage_mobj(it.d, src, src, dmg);
        }
        false
    }

    pub fn p_aim_line_attack(&mut self, t1: usize, angle: u32, distance: i32) -> i32 {
        let a = angle >> 19;
        let o = &self.mo[t1];
        let m = &mut self.m;
        m.shootthing = t1;
        let (x, y) = (o.x, o.y);
        let x2 = x + (distance >> 16) * finecosine(a);
        let y2 = y + (distance >> 16) * finesine(a);
        m.shootz = o.z + (o.height >> 1) + 8 * FRACUNIT;
        m.topslope = 100 * FRACUNIT / 160;
        m.bottomslope = -100 * FRACUNIT / 160;
        m.attackrange = distance;
        m.linetarget = NIL;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Trav::Aim);
        if self.m.linetarget != NIL { self.m.aimslope } else { 0 }
    }

    pub fn p_line_attack(&mut self, t1: usize, angle: u32, distance: i32, slope: i32, damage: i32) {
        let a = angle >> 19;
        let o = &self.mo[t1];
        let m = &mut self.m;
        m.shootthing = t1;
        m.la_damage = damage;
        let (x, y) = (o.x, o.y);
        let x2 = x + (distance >> 16) * finecosine(a);
        let y2 = y + (distance >> 16) * finesine(a);
        m.shootz = o.z + (o.height >> 1) + 8 * FRACUNIT;
        m.attackrange = distance;
        m.aimslope = slope;
        self.path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Trav::Shoot);
    }

    // ------------------------------------------------------------ use

    pub fn p_use_lines(&mut self, pi: usize) {
        let t = self.players[pi].mo;
        self.m.usething = t;
        let o = &self.mo[t];
        let a = o.angle >> 19;
        let (x, y) = (o.x, o.y);
        self.path_traverse(x, y, x + 64 * finecosine(a), y + 64 * finesine(a), PT_ADDLINES, Trav::Use);
    }

    fn ptr_use(&mut self, it: Intercept) -> bool {
        let u = self.m.usething;
        if self.lines[it.d].special == 0 {
            self.p_line_opening(it.d);
            if self.m.openrange <= 0 {
                self.sound(Org::Mo(u), sfx_noway);
                return false;
            }
            return true;
        }
        let side = point_on_line_side(self.mo[u].x, self.mo[u].y, &self.lines[it.d]);
        self.p_use_special_line(u, it.d, side);
        false
    }

    // ------------------------------------------------------------ radius attack

    pub fn p_radius_attack(&mut self, spot: usize, source: usize, damage: i32) {
        let dist = damage << 16;
        let (x, y) = (self.mo[spot].x, self.mo[spot].y);
        let yh = (y + dist - self.bmaporgy) >> 23;
        let yl = (y - dist - self.bmaporgy) >> 23;
        let xh = (x + dist - self.bmaporgx) >> 23;
        let xl = (x - dist - self.bmaporgx) >> 23;
        self.m.bombspot = spot;
        self.m.bombsource = source;
        self.m.bombdamage = damage;
        for by in yl..=yh {
            for bx in xl..=xh {
                self.block_things(bx, by, ThingFn::Radius);
            }
        }
    }

    fn pit_radius_attack(&mut self, t: usize) -> bool {
        let th = &self.mo[t];
        if th.flags & MF_SHOOTABLE == 0 || th.typ == MT_CYBORG || th.typ == MT_SPIDER {
            return true;
        }
        let sp = self.m.bombspot;
        let dx = iabs(th.x - self.mo[sp].x);
        let dy = iabs(th.y - self.mo[sp].y);
        let dist = ((dx.max(dy) - th.radius) >> 16).max(0);
        if dist >= self.m.bombdamage {
            return true;
        }
        if self.p_check_sight(t, sp) {
            self.p_damage_mobj(t, sp, self.m.bombsource, self.m.bombdamage - dist);
        }
        true
    }

    // ------------------------------------------------------------ sector changes

    pub fn p_change_sector(&mut self, sec: usize, crunch: bool) -> bool {
        self.m.nofit = false;
        self.m.crushchange = crunch;
        let b = self.sectors[sec].blockbox;
        for x in b[BOXLEFT]..=b[BOXRIGHT] {
            for y in b[BOXBOTTOM]..=b[BOXTOP] {
                self.block_things(x, y, ThingFn::ChangeSector);
            }
        }
        self.m.nofit
    }

    fn pit_change_sector(&mut self, t: usize) -> bool {
        if self.p_thing_height_clip(t) {
            return true;
        }
        let o = &self.mo[t];
        if o.health <= 0 {
            self.p_set_mobj_state(t, S_GIBS);
            let o = &mut self.mo[t];
            o.flags &= !MF_SOLID;
            o.height = 0;
            o.radius = 0;
            return true;
        }
        if o.flags & MF_DROPPED != 0 {
            self.p_remove_mobj(t);
            return true;
        }
        if o.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.m.nofit = true;
        if self.m.crushchange && self.leveltime & 3 == 0 {
            self.p_damage_mobj(t, NIL, NIL, 10);
            let o = &self.mo[t];
            let (x, y, z) = (o.x, o.y, o.z + o.height / 2);
            let b = self.p_spawn_mobj(x, y, z, MT_BLOOD);
            let mx = self.p_subrandom() << 12;
            let my = self.p_subrandom() << 12;
            self.mo[b].momx = mx;
            self.mo[b].momy = my;
        }
        true
    }

    // ------------------------------------------------------------ sight

    fn cross_subsector(&mut self, num: usize) -> bool {
        let sub = self.subsectors[num];
        let st = self.m.strace;
        for si in sub.firstseg..sub.firstseg + sub.numsegs {
            let seg = &self.segs[si];
            let l = &mut self.lines[seg.line];
            if l.validcount == self.validcount {
                continue;
            }
            l.validcount = self.validcount;
            if divline_side(l.x1, l.y1, &st) == divline_side(l.x2, l.y2, &st) {
                continue;
            }
            let dl = Divline { x: l.x1, y: l.y1, dx: l.x2 - l.x1, dy: l.y2 - l.y1 };
            if divline_side(st.x, st.y, &dl) == divline_side(self.m.t2x, self.m.t2y, &dl) {
                continue;
            }
            if l.flags & ML_TWOSIDED == 0 || seg.back == NIL {
                return false;
            }
            let f = &self.sectors[seg.front];
            let b = &self.sectors[seg.back];
            if f.floorheight == b.floorheight && f.ceilingheight == b.ceilingheight {
                continue;
            }
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&st, &dl);
            let m = &mut self.m;
            if f.floorheight != b.floorheight {
                let s = fdiv(openbottom - m.sightzstart, frac);
                if s > m.bottomslope {
                    m.bottomslope = s;
                }
            }
            if f.ceilingheight != b.ceilingheight {
                let s = fdiv(opentop - m.sightzstart, frac);
                if s < m.topslope {
                    m.topslope = s;
                }
            }
            if m.topslope <= m.bottomslope {
                return false;
            }
        }
        true
    }

    fn cross_bsp_node(&mut self, n: usize) -> bool {
        if n & NF_SUBSECTOR != 0 {
            return self.cross_subsector(n & !NF_SUBSECTOR);
        }
        let b = self.nodes[n];
        let dl = Divline { x: b.x, y: b.y, dx: b.dx, dy: b.dy };
        let mut side = divline_side(self.m.strace.x, self.m.strace.y, &dl);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(b.children[side as usize]) {
            return false;
        }
        if side == divline_side(self.m.t2x, self.m.t2y, &dl) {
            return true;
        }
        self.cross_bsp_node(b.children[side as usize ^ 1])
    }

    pub fn p_check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let (a, b) = (&self.mo[t1], &self.mo[t2]);
        let s1 = self.subsectors[a.subsector].sector;
        let s2 = self.subsectors[b.subsector].sector;
        let p = s1 * self.sectors.len() + s2;
        if self.reject[p >> 3] & (1 << (p & 7)) != 0 {
            return false;
        }
        self.validcount += 1;
        let m = &mut self.m;
        m.sightzstart = a.z + a.height - (a.height >> 2);
        m.topslope = b.z + b.height - m.sightzstart;
        m.bottomslope = b.z - m.sightzstart;
        m.strace = Divline { x: a.x, y: a.y, dx: b.x - a.x, dy: b.y - a.y };
        m.t2x = b.x;
        m.t2y = b.y;
        if self.nodes.is_empty() {
            return self.cross_subsector(0);
        }
        self.cross_bsp_node(self.nodes.len() - 1)
    }
}
