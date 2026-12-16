//! Movement, collision, hitscan (spec/05).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const MAXRADIUS: i32 = 32 * FRACUNIT;
const PT_ADDLINES: i32 = 1;
const PT_ADDTHINGS: i32 = 2;
const PT_EARLYOUT: i32 = 4;
const PT_COMPATADDLINES: i32 = 8;

#[derive(Clone, Copy)]
pub struct Intercept {
    pub frac: i32,
    pub isaline: bool,
    pub id: usize,
}
#[derive(Default)]
pub struct MapGlobals {
    pub thing: Mo,
    pub flags: i32,
    pub x: i32,
    pub y: i32,
    pub bbox: [i32; 4],
    pub floorz: i32,
    pub ceilingz: i32,
    pub dropoffz: i32,
    pub ceilingline: Option<usize>,
    pub floatok: bool,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub linetarget: Option<Mo>,
    shootthing: Mo,
    shootz: i32,
    la_damage: i32,
    pub attackrange: i32,
    aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    trace: DivLine,
    earlyout: bool,
    intercepts: Vec<Intercept>,
    bestslidefrac: i32,
    bestslideline: usize,
    slidemo: Mo,
    xmove: i32,
    ymove: i32,
    usething: Mo,
    bombspot: Mo,
    bombsource: Option<Mo>,
    bombdamage: i32,
    pub nofit: bool,
    pub crushchange: i32,
    pub sight_trace: DivLine,
    pub sightzstart: i32,
    pub t2: (i32, i32),
}

type ThingFn = fn(&mut Game, Mo) -> bool;
type LineFn = fn(&mut Game, usize) -> bool;
type TravFn = fn(&mut Game, Intercept) -> bool;

impl Line {
    /// 0 = front, 1 = back
    pub fn point_side(&self, x: i32, y: i32) -> i32 {
        if self.dx == 0 {
            return (if x <= self.v1.x { self.dy > 0 } else { self.dy < 0 }) as i32;
        }
        if self.dy == 0 {
            return (if y <= self.v1.y { self.dx < 0 } else { self.dx > 0 }) as i32;
        }
        let left = fixed_mul(self.dy >> 16, x - self.v1.x);
        let right = fixed_mul(y - self.v1.y, self.dx >> 16);
        (right >= left) as i32
    }
    /// 0, 1 or -1 when the box crosses the line
    pub fn box_side(&self, b: &[i32; 4]) -> i32 {
        let (p1, p2);
        match self.slope {
            Slope::Horizontal => {
                let f = (self.dx < 0) as i32;
                p1 = (b[BOXTOP] > self.v1.y) as i32 ^ f;
                p2 = (b[BOXBOTTOM] > self.v1.y) as i32 ^ f;
            }
            Slope::Vertical => {
                let f = (self.dy < 0) as i32;
                p1 = (b[BOXRIGHT] < self.v1.x) as i32 ^ f;
                p2 = (b[BOXLEFT] < self.v1.x) as i32 ^ f;
            }
            Slope::Positive => {
                p1 = self.point_side(b[BOXLEFT], b[BOXTOP]);
                p2 = self.point_side(b[BOXRIGHT], b[BOXBOTTOM]);
            }
            Slope::Negative => {
                p1 = self.point_side(b[BOXRIGHT], b[BOXTOP]);
                p2 = self.point_side(b[BOXLEFT], b[BOXBOTTOM]);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }
    fn divline(&self) -> DivLine {
        DivLine { x: self.v1.x, y: self.v1.y, dx: self.dx, dy: self.dy }
    }
}
impl DivLine {
    /// P_PointOnDivlineSide (SHIFTED) / R_PointOnSide (not)
    #[inline]
    fn side<const SHIFTED: bool>(&self, x: i32, y: i32) -> usize {
        if self.dx == 0 {
            return (if x <= self.x { self.dy > 0 } else { self.dy < 0 }) as usize;
        }
        if self.dy == 0 {
            return (if y <= self.y { self.dx < 0 } else { self.dx > 0 }) as usize;
        }
        let dx = x - self.x;
        let dy = y - self.y;
        if (self.dy ^ self.dx ^ dx ^ dy) < 0 {
            return ((self.dy ^ dx) < 0) as usize;
        }
        let (left, right) = if SHIFTED {
            (fixed_mul(self.dy >> 8, dx >> 8), fixed_mul(dy >> 8, self.dx >> 8))
        } else {
            (fixed_mul(self.dy >> 16, dx), fixed_mul(dy, self.dx >> 16))
        };
        (right >= left) as usize
    }
    pub fn point_side(&self, x: i32, y: i32) -> usize {
        self.side::<true>(x, y)
    }
    pub fn node_side(&self, x: i32, y: i32) -> usize {
        self.side::<false>(x, y)
    }
}
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> i32 {
    let den = fixed_mul(v1.dy >> 8, v2.dx) - fixed_mul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x - v2.x) >> 8, v1.dy) + fixed_mul((v2.y - v1.y) >> 8, v1.dx);
    fixed_div(num, den)
}

impl Game {
    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[n];
            let c = node.children[node.d.node_side(x, y)] as usize;
            if c & 0x8000 != 0 {
                return c & 0x7fff;
            }
            n = c;
        }
    }
    pub fn p_line_opening(&mut self, l: usize) {
        let li = &self.lines[l];
        let t = &mut self.tm;
        let (Some(f), Some(b)) = (li.front, li.back) else {
            t.openrange = 0;
            return;
        };
        let (f, b) = (&self.sectors[f], &self.sectors[b]);
        t.opentop = f.ceilingheight.min(b.ceilingheight);
        if f.floorheight > b.floorheight {
            t.openbottom = f.floorheight;
            t.lowfloor = b.floorheight;
        } else {
            t.openbottom = b.floorheight;
            t.lowfloor = f.floorheight;
        }
        t.openrange = t.opentop - t.openbottom;
    }

    // ------------------------------------------------------------ links
    fn block_cell(&self, x: i32, y: i32) -> Option<usize> {
        let bx = (x - self.bmaporgx) >> 23;
        let by = (y - self.bmaporgy) >> 23;
        self.cell(bx, by)
    }
    fn cell(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight {
            return None;
        }
        let i = (by * self.bmapwidth + bx) as usize;
        (i < self.blocklinks.len()).then_some(i)
    }
    pub fn p_unset_thing_position(&mut self, mo: Mo) {
        let m = &self.mobjs[mo];
        let (flags, snext, sprev, bnext, bprev, x, y) = (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.x, m.y);
        if flags & MF_NOSECTOR == 0 {
            if let Some(n) = snext {
                self.mobjs[n].sprev = sprev;
            }
            match sprev {
                Some(p) => self.mobjs[p].snext = snext,
                None => {
                    let s = self.mo_sector(mo);
                    self.sectors[s].thinglist = snext;
                }
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = bnext {
                self.mobjs[n].bprev = bprev;
            }
            match bprev {
                Some(p) => self.mobjs[p].bnext = bnext,
                None => {
                    if let Some(c) = self.block_cell(x, y) {
                        self.blocklinks[c] = bnext;
                    }
                }
            }
        }
    }
    pub fn p_set_thing_position(&mut self, mo: Mo) {
        let (x, y, flags) = (self.mobjs[mo].x, self.mobjs[mo].y, self.mobjs[mo].flags);
        let ss = self.point_in_subsector(x, y);
        self.mobjs[mo].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let s = self.subsectors[ss].sector;
            let head = self.sectors[s].thinglist;
            self.mobjs[mo].sprev = None;
            self.mobjs[mo].snext = head;
            if let Some(h) = head {
                self.mobjs[h].sprev = Some(mo);
            }
            self.sectors[s].thinglist = Some(mo);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            self.mobjs[mo].bprev = None;
            match self.block_cell(x, y) {
                Some(c) => {
                    let head = self.blocklinks[c];
                    self.mobjs[mo].bnext = head;
                    if let Some(h) = head {
                        self.mobjs[h].bprev = Some(mo);
                    }
                    self.blocklinks[c] = Some(mo);
                }
                None => self.mobjs[mo].bnext = None,
            }
        }
    }
    fn p_block_lines_iterator(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        let Some(c) = self.cell(x, y) else { return true };
        let mut p = self.blockmaplump.get(c + 4).copied().unwrap_or(0) as isize;
        loop {
            // negative offsets / unterminated lists are undefined in the original
            let Some(&l) = usize::try_from(p).ok().and_then(|p| self.blockmaplump.get(p)) else { return true };
            if l == -1 {
                return true;
            }
            p += 1;
            let l = l as usize;
            let Some(ld) = self.lines.get_mut(l) else { continue };
            if ld.validcount == self.validcount {
                continue;
            }
            ld.validcount = self.validcount;
            if !f(self, l) {
                return false;
            }
        }
    }
    pub fn p_block_things_iterator(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        let Some(c) = self.cell(x, y) else { return true };
        let mut mo = self.blocklinks[c];
        while let Some(m) = mo {
            if !f(self, m) {
                return false;
            }
            mo = self.mobjs[m].bnext;
        }
        true
    }

    // ------------------------------------------------------------ position checks
    fn pit_check_thing(&mut self, th: Mo) -> bool {
        let tm = self.tm.thing;
        let (t, m) = (&self.mobjs[th], &self.mobjs[tm]);
        if t.flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
            return true;
        }
        let bd = t.radius + m.radius;
        if abs32(t.x - self.tm.x) >= bd || abs32(t.y - self.tm.y) >= bd || th == tm {
            return true;
        }
        let mdamage = self.info[m.typ as usize].damage;
        if m.flags & MF_SKULLFLY != 0 {
            let damage = (self.p_random() % 8 + 1) * mdamage;
            self.p_damage_mobj(th, Some(tm), Some(tm), damage);
            // The victim may have woken and moved inside P_DamageMobj, which replaces the
            // *global* tmthing; the original then stops that object, not the skull.
            let tm = self.tm.thing;
            let m = &mut self.mobjs[tm];
            m.flags &= !MF_SKULLFLY;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            let spawn = self.info[m.typ as usize].spawnstate;
            self.p_set_mobj_state(tm, spawn);
            return false;
        }
        if m.flags & MF_MISSILE != 0 {
            if m.z > t.z + t.height || m.z + m.height < t.z {
                return true;
            }
            if let Some(s) = m.target {
                let (a, b) = (self.mobjs[s].typ, t.typ);
                if a == b || (a == MT_KNIGHT && b == MT_BRUISER) || (a == MT_BRUISER && b == MT_KNIGHT) {
                    if th == s {
                        return true;
                    }
                    if b != MT_PLAYER {
                        return false;
                    }
                }
            }
            if t.flags & MF_SHOOTABLE == 0 {
                return t.flags & MF_SOLID == 0;
            }
            let src = m.target;
            let damage = (self.p_random() % 8 + 1) * mdamage;
            self.p_damage_mobj(th, Some(tm), src, damage);
            return false;
        }
        let solid = t.flags & MF_SOLID != 0;
        if t.flags & MF_SPECIAL != 0 && self.tm.flags & MF_PICKUP != 0 {
            self.p_touch_special_thing(th, tm);
        }
        !solid
    }
    fn pit_check_line(&mut self, l: usize) -> bool {
        let ld = &self.lines[l];
        let b = &self.tm.bbox;
        if b[BOXRIGHT] <= ld.bbox[BOXLEFT]
            || b[BOXLEFT] >= ld.bbox[BOXRIGHT]
            || b[BOXTOP] <= ld.bbox[BOXBOTTOM]
            || b[BOXBOTTOM] >= ld.bbox[BOXTOP]
            || ld.box_side(b) != -1
        {
            return true;
        }
        if ld.back.is_none() {
            return false;
        }
        let m = &self.mobjs[self.tm.thing];
        if m.flags & MF_MISSILE == 0
            && (ld.flags & ML_BLOCKING != 0 || (m.player.is_none() && ld.flags & ML_BLOCKMONSTERS != 0))
        {
            return false;
        }
        let special = ld.special;
        self.p_line_opening(l);
        let t = &mut self.tm;
        if t.opentop < t.ceilingz {
            t.ceilingz = t.opentop;
            t.ceilingline = Some(l);
        }
        t.floorz = t.floorz.max(t.openbottom);
        t.dropoffz = t.dropoffz.min(t.lowfloor);
        if special != 0 {
            let n = t.numspechit as usize;
            t.spechit.truncate(n);
            t.spechit.push(l);
            t.numspechit += 1;
            // spechit[8] overflow (spec/05 quirk 6)
            let addr = 0x01C0_9C98 + l as i32 * 0x3E;
            match t.numspechit {
                n @ 9..=12 => t.bbox[n as usize - 9] = addr,
                13 => t.crushchange = addr,
                14 => t.nofit = addr != 0,
                _ => {}
            }
        }
        true
    }
    /// Common head of P_CheckPosition and P_TeleportMove.
    fn tm_init(&mut self, mo: Mo, x: i32, y: i32) {
        let ss = self.point_in_subsector(x, y);
        let s = &self.sectors[self.subsectors[ss].sector];
        let (r, flags) = (self.mobjs[mo].radius, self.mobjs[mo].flags);
        let t = &mut self.tm;
        t.thing = mo;
        t.flags = flags;
        t.x = x;
        t.y = y;
        t.bbox = [y + r, y - r, x - r, x + r];
        t.ceilingline = None;
        t.floorz = s.floorheight;
        t.dropoffz = s.floorheight;
        t.ceilingz = s.ceilingheight;
        t.numspechit = 0;
        self.validcount += 1;
    }
    fn tm_things(&mut self, f: ThingFn) -> bool {
        let b = self.tm.bbox;
        let (ox, oy) = (self.bmaporgx, self.bmaporgy);
        for bx in (b[BOXLEFT] - ox - MAXRADIUS) >> 23..=(b[BOXRIGHT] - ox + MAXRADIUS) >> 23 {
            for by in (b[BOXBOTTOM] - oy - MAXRADIUS) >> 23..=(b[BOXTOP] - oy + MAXRADIUS) >> 23 {
                if !self.p_block_things_iterator(bx, by, f) {
                    return false;
                }
            }
        }
        true
    }
    pub fn p_check_position(&mut self, mo: Mo, x: i32, y: i32) -> bool {
        self.tm_init(mo, x, y);
        if self.tm.flags & MF_NOCLIP != 0 {
            return true;
        }
        if !self.tm_things(Self::pit_check_thing) {
            return false;
        }
        let b = self.tm.bbox;
        let (ox, oy) = (self.bmaporgx, self.bmaporgy);
        for bx in (b[BOXLEFT] - ox) >> 23..=(b[BOXRIGHT] - ox) >> 23 {
            for by in (b[BOXBOTTOM] - oy) >> 23..=(b[BOXTOP] - oy) >> 23 {
                if !self.p_block_lines_iterator(bx, by, Self::pit_check_line) {
                    return false;
                }
            }
        }
        true
    }
    fn relink(&mut self, mo: Mo, x: i32, y: i32) {
        self.p_unset_thing_position(mo);
        let m = &mut self.mobjs[mo];
        m.floorz = self.tm.floorz;
        m.ceilingz = self.tm.ceilingz;
        m.x = x;
        m.y = y;
        self.p_set_thing_position(mo);
    }
    pub fn p_try_move(&mut self, mo: Mo, x: i32, y: i32) -> bool {
        self.tm.floatok = false;
        if !self.p_check_position(mo, x, y) {
            return false;
        }
        let m = &self.mobjs[mo];
        if m.flags & MF_NOCLIP == 0 {
            let t = &mut self.tm;
            if t.ceilingz - t.floorz < m.height {
                return false;
            }
            t.floatok = true;
            if m.flags & MF_TELEPORT == 0 && (t.ceilingz - m.z < m.height || t.floorz - m.z > 24 * FRACUNIT) {
                return false;
            }
            if m.flags & (MF_DROPOFF | MF_FLOAT) == 0 && t.floorz - t.dropoffz > 24 * FRACUNIT {
                return false;
            }
        }
        let (oldx, oldy) = (m.x, m.y);
        self.relink(mo, x, y);
        if self.mobjs[mo].flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            loop {
                let old = self.tm.numspechit;
                self.tm.numspechit = old - 1;
                if old == 0 {
                    break;
                }
                let l = self.tm.spechit[old as usize - 1];
                let ld = &self.lines[l];
                let side = ld.point_side(self.mobjs[mo].x, self.mobjs[mo].y);
                let oldside = ld.point_side(oldx, oldy);
                if side != oldside && ld.special != 0 {
                    self.p_cross_special_line(l, oldside, mo);
                }
            }
        }
        true
    }
    fn p_thing_height_clip(&mut self, mo: Mo) -> bool {
        let m = &self.mobjs[mo];
        let onfloor = m.z == m.floorz;
        let (x, y) = (m.x, m.y);
        self.p_check_position(mo, x, y);
        let m = &mut self.mobjs[mo];
        m.floorz = self.tm.floorz;
        m.ceilingz = self.tm.ceilingz;
        if onfloor {
            m.z = m.floorz;
        } else if m.z + m.height > m.ceilingz {
            m.z = m.ceilingz - m.height;
        }
        m.ceilingz - m.floorz >= m.height
    }
    fn pit_stomp_thing(&mut self, th: Mo) -> bool {
        let tm = self.tm.thing;
        let (t, m) = (&self.mobjs[th], &self.mobjs[tm]);
        if t.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let bd = t.radius + m.radius;
        if abs32(t.x - self.tm.x) >= bd || abs32(t.y - self.tm.y) >= bd || th == tm {
            return true;
        }
        if m.player.is_none() && self.gamemap != 30 {
            return false;
        }
        self.p_damage_mobj(th, Some(tm), Some(tm), 10000);
        true
    }
    pub fn p_teleport_move(&mut self, mo: Mo, x: i32, y: i32) -> bool {
        self.tm_init(mo, x, y);
        if !self.tm_things(Self::pit_stomp_thing) {
            return false;
        }
        self.relink(mo, x, y);
        true
    }

    // ------------------------------------------------------------ sliding
    fn p_hit_slide_line(&mut self, l: usize) {
        let ld = &self.lines[l];
        match ld.slope {
            Slope::Horizontal => self.tm.ymove = 0,
            Slope::Vertical => self.tm.xmove = 0,
            _ => {
                let mo = &self.mobjs[self.tm.slidemo];
                let mut la = point_to_angle(0, 0, ld.dx, ld.dy);
                if ld.point_side(mo.x, mo.y) == 1 {
                    la = la.wrapping_add(ANG180);
                }
                let ma = point_to_angle(0, 0, self.tm.xmove, self.tm.ymove);
                let mut da = ma.wrapping_sub(la);
                if da > ANG180 {
                    da = da.wrapping_add(ANG180);
                }
                let len = fixed_mul(aprox_distance(self.tm.xmove, self.tm.ymove), cos(da));
                self.tm.xmove = fixed_mul(len, cos(la));
                self.tm.ymove = fixed_mul(len, sin(la));
            }
        }
    }
    fn ptr_slide_traverse(&mut self, i: Intercept) -> bool {
        if !i.isaline {
            fatal("PTR_SlideTraverse: not a line?");
        }
        let (mx, my, mz, mh) = {
            let m = &self.mobjs[self.tm.slidemo];
            (m.x, m.y, m.z, m.height)
        };
        let li = &self.lines[i.id];
        if li.flags & ML_TWOSIDED == 0 {
            if li.point_side(mx, my) != 0 {
                return true;
            }
        } else {
            self.p_line_opening(i.id);
            let t = &self.tm;
            if t.openrange >= mh && t.opentop - mz >= mh && t.openbottom - mz <= 24 * FRACUNIT {
                return true;
            }
        }
        if i.frac < self.tm.bestslidefrac {
            self.tm.bestslidefrac = i.frac;
            self.tm.bestslideline = i.id;
        }
        false
    }
    pub fn p_slide_move(&mut self, mo: Mo) {
        self.tm.slidemo = mo;
        let mut hitcount = 0;
        loop {
            hitcount += 1;
            let m = &self.mobjs[mo];
            let (x, y, r, mx, my) = (m.x, m.y, m.radius, m.momx, m.momy);
            if hitcount < 3 {
                let (leadx, trailx) = if mx > 0 { (x + r, x - r) } else { (x - r, x + r) };
                let (leady, traily) = if my > 0 { (y + r, y - r) } else { (y - r, y + r) };
                self.tm.bestslidefrac = FRACUNIT + 1;
                for (px, py) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                    self.p_path_traverse(px, py, px + mx, py + my, PT_ADDLINES, Self::ptr_slide_traverse);
                }
            }
            let mut stair = hitcount == 3 || self.tm.bestslidefrac == FRACUNIT + 1;
            if !stair {
                self.tm.bestslidefrac -= 0x800;
                let f = self.tm.bestslidefrac;
                if f > 0 {
                    stair = !self.p_try_move(mo, x + fixed_mul(mx, f), y + fixed_mul(my, f));
                }
            }
            if stair {
                let m = &self.mobjs[mo];
                let (x, y, mx, my) = (m.x, m.y, m.momx, m.momy);
                if !self.p_try_move(mo, x, y + my) {
                    let m = &self.mobjs[mo];
                    let (x, y) = (m.x, m.y);
                    self.p_try_move(mo, x + mx, y);
                }
                return;
            }
            let f = (FRACUNIT - (self.tm.bestslidefrac + 0x800)).min(FRACUNIT);
            self.tm.bestslidefrac = f;
            if f <= 0 {
                return;
            }
            let m = &self.mobjs[mo];
            self.tm.xmove = fixed_mul(m.momx, f);
            self.tm.ymove = fixed_mul(m.momy, f);
            self.p_hit_slide_line(self.tm.bestslideline);
            let m = &mut self.mobjs[mo];
            m.momx = self.tm.xmove;
            m.momy = self.tm.ymove;
            let (nx, ny) = (m.x + m.momx, m.y + m.momy);
            if self.p_try_move(mo, nx, ny) {
                return;
            }
        }
    }

    // ------------------------------------------------------------ intercepts
    fn add_intercept(&mut self, i: Intercept) {
        let n = self.tm.intercepts.len() as i32;
        self.tm.intercepts.push(i);
        if n > 128 {
            let loc = (n - 129) * 12;
            self.intercepts_write(loc, i.frac);
            self.intercepts_write(loc + 4, i.isaline as i32);
            // pointer value: only its DOS flavour is known, for lines
            self.intercepts_write(loc + 8, 0x01C0_9C98 + i.id as i32 * 0x3E);
        }
    }
    /// Memory overrun emulation (spec/05 quirk 7).
    fn intercepts_write(&mut self, loc: i32, v: i32) {
        match loc {
            12 => self.tm.lowfloor = v,
            16 => self.tm.openbottom = v,
            20 => self.tm.opentop = v,
            24 => self.tm.openrange = v,
            160 => self.bulletslope = v,
            176..=215 => {
                for (k, val) in [(0, v as i16), (1, (v >> 16) as i16)] {
                    let i = ((loc - 176) / 2 + k) as usize;
                    let s = &mut self.playerstarts[i / 5];
                    match i % 5 {
                        0 => s.x = val,
                        1 => s.y = val,
                        2 => s.angle = val,
                        3 => s.typ = val,
                        _ => s.options = val,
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
        let tr = self.tm.trace;
        const S: i32 = 16 * FRACUNIT;
        let same = if tr.dx > S || tr.dy > S || tr.dx < -S || tr.dy < -S {
            tr.point_side(ld.v1.x, ld.v1.y) == tr.point_side(ld.v2.x, ld.v2.y)
        } else {
            ld.point_side(tr.x, tr.y) == ld.point_side(tr.x + tr.dx, tr.y + tr.dy)
        };
        if same {
            return true;
        }
        let frac = intercept_vector(&tr, &ld.divline());
        if frac < 0 {
            return true;
        }
        if self.tm.earlyout && frac < FRACUNIT && ld.back.is_none() {
            return false;
        }
        self.add_intercept(Intercept { frac, isaline: true, id: l });
        true
    }
    fn pit_add_thing_intercepts(&mut self, th: Mo) -> bool {
        let m = &self.mobjs[th];
        let tr = self.tm.trace;
        let r = m.radius;
        let (y1, y2) = if (tr.dx ^ tr.dy) > 0 { (m.y + r, m.y - r) } else { (m.y - r, m.y + r) };
        let (x1, x2) = (m.x - r, m.x + r);
        if tr.point_side(x1, y1) == tr.point_side(x2, y2) {
            return true;
        }
        let frac = intercept_vector(&tr, &DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 });
        if frac >= 0 {
            self.add_intercept(Intercept { frac, isaline: false, id: th });
        }
        true
    }
    fn p_traverse_intercepts(&mut self, f: TravFn, maxfrac: i32) -> bool {
        // Swapped out so nested traversals (none in practice) could not disturb it.
        let mut list = std::mem::take(&mut self.tm.intercepts);
        let mut ok = true;
        for _ in 0..list.len() {
            let mut dist = MAXINT;
            let mut best = None;
            for (i, s) in list.iter().enumerate() {
                if s.frac < dist {
                    dist = s.frac;
                    best = Some(i);
                }
            }
            if dist > maxfrac {
                break;
            }
            let Some(b) = best else { break };
            if !f(self, list[b]) {
                ok = false;
                break;
            }
            list[b].frac = MAXINT;
        }
        list.clear();
        self.tm.intercepts = list;
        ok
    }
    fn p_path_traverse(&mut self, mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32, flags: i32, f: TravFn) -> bool {
        self.tm.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        self.tm.intercepts.clear();
        const BS: i32 = 128 * FRACUNIT;
        if (x1 - self.bmaporgx) & (BS - 1) == 0 {
            x1 += FRACUNIT;
        }
        if (y1 - self.bmaporgy) & (BS - 1) == 0 {
            y1 += FRACUNIT;
        }
        self.tm.trace = DivLine { x: x1, y: y1, dx: x2 - x1, dy: y2 - y1 };
        x1 -= self.bmaporgx;
        y1 -= self.bmaporgy;
        x2 -= self.bmaporgx;
        y2 -= self.bmaporgy;
        let (xt1, yt1, xt2, yt2) = (x1 >> 23, y1 >> 23, x2 >> 23, y2 >> 23);
        let axis = |t1: i32, t2: i32, a: i32, d_other: i32, d_this: i32| {
            let low = (a >> 7) & (FRACUNIT - 1);
            match t2.cmp(&t1) {
                std::cmp::Ordering::Greater => (1, FRACUNIT - low, fixed_div(d_other, abs32(d_this))),
                std::cmp::Ordering::Less => (-1, low, fixed_div(d_other, abs32(d_this))),
                _ => (0, FRACUNIT, 256 * FRACUNIT),
            }
        };
        let (mapxstep, partial, ystep) = axis(xt1, xt2, x1, y2 - y1, x2 - x1);
        let mut yintercept = (y1 >> 7) + fixed_mul(partial, ystep);
        let (mapystep, partial, xstep) = axis(yt1, yt2, y1, x2 - x1, y2 - y1);
        let mut xintercept = (x1 >> 7) + fixed_mul(partial, xstep);
        let (mut mapx, mut mapy) = (xt1, yt1);
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.p_block_lines_iterator(mapx, mapy, Self::pit_add_line_intercepts) {
                return false;
            }
            if flags & PT_ADDTHINGS != 0 && !self.p_block_things_iterator(mapx, mapy, Self::pit_add_thing_intercepts) {
                return false;
            }
            if flags & PT_COMPATADDLINES != 0 && !self.p_block_lines_iterator(mapx, mapy, Self::pit_compat_add_line) {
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
        self.p_traverse_intercepts(f, FRACUNIT)
    }

    // ------------------------------------------------------------ hitscan
    fn attack_setup(&mut self, t1: Mo, angle: u32, distance: i32) -> [i32; 4] {
        let m = &self.mobjs[t1];
        self.tm.shootthing = t1;
        self.tm.shootz = m.z + (m.height >> 1) + 8 * FRACUNIT;
        self.tm.attackrange = distance;
        [m.x, m.y, m.x + (distance >> 16) * cos(angle), m.y + (distance >> 16) * sin(angle)]
    }
    pub fn p_aim_line_attack(&mut self, t1: Mo, angle: u32, distance: i32) -> i32 {
        let [x, y, x2, y2] = self.attack_setup(t1, angle, distance);
        self.tm.topslope = 100 * FRACUNIT / 160;
        self.tm.bottomslope = -100 * FRACUNIT / 160;
        self.tm.linetarget = None;
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Self::ptr_aim_traverse);
        if self.tm.linetarget.is_some() { self.tm.aimslope } else { 0 }
    }
    /// (floors differ, ceilings differ) between the two sides of a line
    fn heights_differ(&self, l: usize) -> (bool, bool) {
        match (self.lines[l].front, self.lines[l].back) {
            (Some(f), Some(b)) => {
                let (f, b) = (&self.sectors[f], &self.sectors[b]);
                (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight)
            }
            _ => (false, false),
        }
    }
    fn ptr_aim_traverse(&mut self, i: Intercept) -> bool {
        let dist = fixed_mul(self.tm.attackrange, i.frac);
        if i.isaline {
            if self.lines[i.id].flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.p_line_opening(i.id);
            let (fd, cd) = self.heights_differ(i.id);
            let t = &mut self.tm;
            if t.openbottom >= t.opentop {
                return false;
            }
            if fd {
                t.bottomslope = t.bottomslope.max(fixed_div(t.openbottom - t.shootz, dist));
            }
            if cd {
                t.topslope = t.topslope.min(fixed_div(t.opentop - t.shootz, dist));
            }
            return t.topslope > t.bottomslope;
        }
        let th = &self.mobjs[i.id];
        let t = &mut self.tm;
        if i.id == t.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let top = fixed_div(th.z + th.height - t.shootz, dist);
        if top < t.bottomslope {
            return true;
        }
        let bot = fixed_div(th.z - t.shootz, dist);
        if bot > t.topslope {
            return true;
        }
        t.aimslope = (top.min(t.topslope) + bot.max(t.bottomslope)) / 2;
        t.linetarget = Some(i.id);
        false
    }
    pub fn p_line_attack(&mut self, t1: Mo, angle: u32, distance: i32, slope: i32, damage: i32) {
        let [x, y, x2, y2] = self.attack_setup(t1, angle, distance);
        self.tm.la_damage = damage;
        self.tm.aimslope = slope;
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, Self::ptr_shoot_traverse);
    }
    fn ptr_shoot_traverse(&mut self, i: Intercept) -> bool {
        let dist = fixed_mul(self.tm.attackrange, i.frac);
        let hitpoint = |t: &MapGlobals, back: i32| {
            let frac = i.frac - fixed_div(back, t.attackrange);
            (
                t.trace.x + fixed_mul(t.trace.dx, frac),
                t.trace.y + fixed_mul(t.trace.dy, frac),
                t.shootz + fixed_mul(t.aimslope, fixed_mul(frac, t.attackrange)),
            )
        };
        if i.isaline {
            if self.lines[i.id].special != 0 {
                self.p_shoot_special_line(self.tm.shootthing, i.id);
            }
            if self.lines[i.id].flags & ML_TWOSIDED != 0 {
                self.p_line_opening(i.id);
                let (fd, cd) = self.heights_differ(i.id);
                let t = &self.tm;
                if !(fd && fixed_div(t.openbottom - t.shootz, dist) > t.aimslope
                    || cd && fixed_div(t.opentop - t.shootz, dist) < t.aimslope)
                {
                    return true;
                }
            }
            let (x, y, z) = hitpoint(&self.tm, 4 * FRACUNIT);
            let li = &self.lines[i.id];
            let sky = self.res.skyflatnum;
            if let Some(f) = li.front.map(|f| &self.sectors[f]) {
                if f.ceilingpic == sky {
                    if z > f.ceilingheight {
                        return false;
                    }
                    if li.back.is_some_and(|b| self.sectors[b].ceilingpic == sky) {
                        return false;
                    }
                }
            }
            self.p_spawn_puff(x, y, z);
            return false;
        }
        let th = &self.mobjs[i.id];
        let t = &self.tm;
        if i.id == t.shootthing || th.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        if fixed_div(th.z + th.height - t.shootz, dist) < t.aimslope || fixed_div(th.z - t.shootz, dist) > t.aimslope {
            return true;
        }
        let (x, y, z) = hitpoint(t, 10 * FRACUNIT);
        let dmg = t.la_damage;
        let src = t.shootthing;
        if th.flags & MF_NOBLOOD != 0 {
            self.p_spawn_puff(x, y, z);
        } else {
            self.p_spawn_blood(x, y, z, dmg);
        }
        if dmg != 0 {
            self.p_damage_mobj(i.id, Some(src), Some(src), dmg);
        }
        false
    }

    // ------------------------------------------------------------ use
    pub fn p_use_lines(&mut self, mo: Mo) {
        self.tm.usething = mo;
        let m = &self.mobjs[mo];
        let (x, y) = (m.x, m.y);
        let (x2, y2) = (x + 64 * cos(m.angle), y + 64 * sin(m.angle));
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES, Self::ptr_use_traverse);
    }
    fn ptr_use_traverse(&mut self, i: Intercept) -> bool {
        let mo = self.tm.usething;
        if self.lines[i.id].special == 0 {
            self.p_line_opening(i.id);
            if self.tm.openrange <= 0 {
                self.sound_mo(mo, SFX_NOWAY);
                return false;
            }
            return true;
        }
        let side = self.lines[i.id].point_side(self.mobjs[mo].x, self.mobjs[mo].y);
        self.p_use_special_line(mo, i.id, side);
        false
    }

    // ------------------------------------------------------------ radius attack
    pub fn p_radius_attack(&mut self, spot: Mo, source: Option<Mo>, damage: i32) {
        let dist = damage << 16; // (damage + MAXRADIUS) << FRACBITS wraps to this
        let (x, y) = (self.mobjs[spot].x, self.mobjs[spot].y);
        self.tm.bombspot = spot;
        self.tm.bombsource = source;
        self.tm.bombdamage = damage;
        for by in (y - dist - self.bmaporgy) >> 23..=(y + dist - self.bmaporgy) >> 23 {
            for bx in (x - dist - self.bmaporgx) >> 23..=(x + dist - self.bmaporgx) >> 23 {
                self.p_block_things_iterator(bx, by, Self::pit_radius_attack);
            }
        }
    }
    fn pit_radius_attack(&mut self, th: Mo) -> bool {
        let t = &self.mobjs[th];
        if t.flags & MF_SHOOTABLE == 0 || t.typ == MT_CYBORG || t.typ == MT_SPIDER {
            return true;
        }
        let spot = self.tm.bombspot;
        let s = &self.mobjs[spot];
        let d = abs32(t.x - s.x).max(abs32(t.y - s.y));
        let dist = ((d - t.radius) >> 16).max(0);
        if dist >= self.tm.bombdamage {
            return true;
        }
        if self.p_check_sight(th, spot) {
            let (src, dmg) = (self.tm.bombsource, self.tm.bombdamage - dist);
            self.p_damage_mobj(th, Some(spot), src, dmg);
        }
        true
    }

    // ------------------------------------------------------------ crushing
    pub fn p_change_sector(&mut self, s: usize, crunch: i32) -> bool {
        self.tm.nofit = false;
        self.tm.crushchange = crunch;
        let b = self.sectors[s].blockbox;
        for x in b[BOXLEFT]..=b[BOXRIGHT] {
            for y in b[BOXBOTTOM]..=b[BOXTOP] {
                self.p_block_things_iterator(x, y, Self::pit_change_sector);
            }
        }
        self.tm.nofit
    }
    fn pit_change_sector(&mut self, th: Mo) -> bool {
        if self.p_thing_height_clip(th) {
            return true;
        }
        if self.mobjs[th].health <= 0 {
            self.p_set_mobj_state(th, S_GIBS);
            let m = &mut self.mobjs[th];
            if self.version > Version::V12 {
                m.flags &= !MF_SOLID;
            }
            m.height = 0;
            m.radius = 0;
            return true;
        }
        if self.mobjs[th].flags & MF_DROPPED != 0 {
            self.p_remove_mobj(th);
            return true;
        }
        if self.mobjs[th].flags & MF_SHOOTABLE == 0 {
            return true;
        }
        self.tm.nofit = true;
        if self.tm.crushchange != 0 && self.leveltime & 3 == 0 {
            self.p_damage_mobj(th, None, None, 10);
            let m = &self.mobjs[th];
            let (x, y, z) = (m.x, m.y, m.z + m.height / 2);
            let b = self.p_spawn_mobj(x, y, z, MT_BLOOD);
            self.mobjs[b].momx = self.p_subrandom() << 12;
            self.mobjs[b].momy = self.p_subrandom() << 12;
        }
        true
    }

    // ------------------------------------------------------------ sight (p_sight.c)
    fn p_cross_subsector(&mut self, num: usize) -> bool {
        let ss = self.subsectors[num];
        let st = self.tm.sight_trace;
        for si in ss.firstline..ss.firstline + ss.numlines {
            let seg = self.segs[si];
            let line = &mut self.lines[seg.line];
            if line.validcount == self.validcount {
                continue;
            }
            line.validcount = self.validcount;
            if divline_side(&st, line.v1.x, line.v1.y) == divline_side(&st, line.v2.x, line.v2.y) {
                continue;
            }
            let divl = line.divline();
            if divline_side(&divl, st.x, st.y) == divline_side(&divl, self.tm.t2.0, self.tm.t2.1) {
                continue;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let Some(back) = seg.back else { return false };
            let (f, b) = (&self.sectors[seg.front], &self.sectors[back]);
            let (fd, cd) = (f.floorheight != b.floorheight, f.ceilingheight != b.ceilingheight);
            if !fd && !cd {
                continue;
            }
            let opentop = f.ceilingheight.min(b.ceilingheight);
            let openbottom = f.floorheight.max(b.floorheight);
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&st, &divl);
            let t = &mut self.tm;
            if fd {
                t.bottomslope = t.bottomslope.max(fixed_div(openbottom - t.sightzstart, frac));
            }
            if cd {
                t.topslope = t.topslope.min(fixed_div(opentop - t.sightzstart, frac));
            }
            if t.topslope <= t.bottomslope {
                return false;
            }
        }
        true
    }
    fn p_cross_bsp_node(&mut self, n: usize) -> bool {
        if n & 0x8000 != 0 {
            return self.p_cross_subsector(n & 0x7fff);
        }
        let node = self.nodes[n];
        let st = self.tm.sight_trace;
        let mut side = divline_side(&node.d, st.x, st.y);
        if side == 2 {
            side = 0;
        }
        if !self.p_cross_bsp_node(node.children[side as usize] as usize) {
            return false;
        }
        if side == divline_side(&node.d, self.tm.t2.0, self.tm.t2.1) {
            return true;
        }
        self.p_cross_bsp_node(node.children[side as usize ^ 1] as usize)
    }
    /// PIT_CompatAddLineIntercepts (v1.2 sight checks, spec/16 S10)
    fn pit_compat_add_line(&mut self, l: usize) -> bool {
        let ld = &self.lines[l];
        let (tr, dl) = (self.tm.trace, ld.divline());
        if tr.point_side(ld.v1.x, ld.v1.y) == tr.point_side(ld.v2.x, ld.v2.y)
            || dl.point_side(tr.x, tr.y) == dl.point_side(tr.x + tr.dx, tr.y + tr.dy)
        {
            return true;
        }
        if ld.back.is_none() {
            return false;
        }
        self.add_intercept(Intercept { frac: intercept_vector(&tr, &dl), isaline: true, id: l });
        true
    }
    fn ptr_sight_traverse(&mut self, i: Intercept) -> bool {
        self.p_line_opening(i.id);
        let (fd, cd) = self.heights_differ(i.id);
        let t = &mut self.tm;
        if t.openbottom >= t.opentop {
            return false;
        }
        if fd {
            t.bottomslope = t.bottomslope.max(fixed_div(t.openbottom - t.sightzstart, i.frac));
        }
        if cd {
            t.topslope = t.topslope.min(fixed_div(t.opentop - t.sightzstart, i.frac));
        }
        t.topslope > t.bottomslope
    }
    pub fn p_check_sight(&mut self, a: Mo, b: Mo) -> bool {
        let pnum = self.mo_sector(a) * self.sectors.len() + self.mo_sector(b);
        if self.reject.get(pnum >> 3).is_some_and(|r| r & (1 << (pnum & 7)) != 0) {
            return false;
        }
        self.validcount += 1;
        let v12 = self.version <= Version::V12;
        let (t1, t2) = (&self.mobjs[a], &self.mobjs[b]);
        let t = &mut self.tm;
        t.sightzstart = t1.z + t1.height - (t1.height >> 2);
        t.topslope = t2.z + t2.height - t.sightzstart;
        t.bottomslope = t2.z - t.sightzstart;
        t.sight_trace = DivLine { x: t1.x, y: t1.y, dx: t2.x - t1.x, dy: t2.y - t1.y };
        t.t2 = (t2.x, t2.y);
        if v12 {
            let (x1, y1, (x2, y2)) = (t1.x, t1.y, t.t2);
            return self.p_path_traverse(x1, y1, x2, y2, PT_EARLYOUT | PT_COMPATADDLINES, Self::ptr_sight_traverse);
        }
        if self.nodes.is_empty() {
            return self.p_cross_subsector(0);
        }
        self.p_cross_bsp_node(self.nodes.len() - 1)
    }
}

/// P_DivlineSide: 0 front, 1 back, 2 on (with the `x == node.y` bug)
fn divline_side(n: &DivLine, x: i32, y: i32) -> i32 {
    if n.dx == 0 {
        if x == n.x {
            return 2;
        }
        return (if x <= n.x { n.dy > 0 } else { n.dy < 0 }) as i32;
    }
    if n.dy == 0 {
        if x == n.y {
            return 2;
        }
        return (if y <= n.y { n.dx < 0 } else { n.dx > 0 }) as i32;
    }
    let left = (n.dy >> 16) * ((x - n.x) >> 16);
    let right = ((y - n.y) >> 16) * (n.dx >> 16);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}
