// Sides, openings, blockmap links and traces (chapter 05 §1, §2, §7).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;

#[derive(Clone, Copy, Default)]
pub struct DivLine {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

#[derive(Clone, Copy)]
pub struct Intercept {
    pub frac: i32,
    pub isaline: bool,
    pub d: i32, // line or mobj index
}

#[derive(Clone, Copy, PartialEq)]
pub enum ThingFn {
    CheckThing,
    StompThing,
    RadiusAttack,
    ChangeSector,
    VileCheck,
    AddThingIntercepts,
}

#[derive(Clone, Copy, PartialEq)]
pub enum LineFn {
    CheckLine,
    AddLineIntercepts,
}

#[derive(Clone, Copy, PartialEq)]
pub enum TravFn {
    Slide,
    Aim,
    Shoot,
    Use,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

/// Chapter 05 §1.1
pub fn point_on_line_side_raw(x: i32, y: i32, lx: i32, ly: i32, ldx: i32, ldy: i32) -> i32 {
    if ldx == 0 {
        if x <= lx {
            return (ldy > 0) as i32;
        }
        return (ldy < 0) as i32;
    }
    if ldy == 0 {
        if y <= ly {
            return (ldx < 0) as i32;
        }
        return (ldx > 0) as i32;
    }
    let dx = x.wrapping_sub(lx);
    let dy = y.wrapping_sub(ly);
    let left = fixed_mul(ldy >> FRACBITS, dx);
    let right = fixed_mul(dy, ldx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Chapter 05 §1.2
pub fn point_on_divline_side(x: i32, y: i32, l: &DivLine) -> i32 {
    if l.dx == 0 {
        if x <= l.x {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.y {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        if (l.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(l.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// Chapter 05 §1.3 (side test for nodes)
pub fn point_on_node_side(x: i32, y: i32, n: &Node) -> i32 {
    if n.dx == 0 {
        if x <= n.x {
            return (n.dy > 0) as i32;
        }
        return (n.dy < 0) as i32;
    }
    if n.dy == 0 {
        if y <= n.y {
            return (n.dx < 0) as i32;
        }
        return (n.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        if (n.dy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(n.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, n.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Crossing fraction (chapter 05 §1.4). v2 is the trace, v1 the other line.
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> i32 {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn point_on_line_side(&self, x: i32, y: i32, line: usize) -> i32 {
        let l = &self.lines[line];
        let (vx, vy) = self.vertexes[l.v1];
        point_on_line_side_raw(x, y, vx, vy, l.dx, l.dy)
    }

    pub fn box_on_line_side(&self, tmbox: &[i32; 4], line: usize) -> i32 {
        let ld = &self.lines[line];
        let (vx, vy) = self.vertexes[ld.v1];
        let (p1, p2);
        match ld.slopetype {
            ST_HORIZONTAL => {
                let mut a = (tmbox[BOXTOP] > vy) as i32;
                let mut b = (tmbox[BOXBOTTOM] > vy) as i32;
                if ld.dx < 0 {
                    a ^= 1;
                    b ^= 1;
                }
                p1 = a;
                p2 = b;
            }
            ST_VERTICAL => {
                let mut a = (tmbox[BOXRIGHT] < vx) as i32;
                let mut b = (tmbox[BOXLEFT] < vx) as i32;
                if ld.dy < 0 {
                    a ^= 1;
                    b ^= 1;
                }
                p1 = a;
                p2 = b;
            }
            ST_POSITIVE => {
                p1 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], line);
                p2 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], line);
            }
            _ => {
                p1 = self.point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], line);
                p2 = self.point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], line);
            }
        }
        if p1 == p2 { p1 } else { -1 }
    }

    pub fn line_opening(&mut self, line: usize) {
        let l = &self.lines[line];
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

    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum as usize];
            let side = point_on_node_side(x, y, node);
            nodenum = node.children[side as usize];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }

    pub fn block_index(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight {
            return None;
        }
        let idx = by.wrapping_mul(self.bmapwidth).wrapping_add(bx);
        if idx < 0 || idx as usize >= self.blocklinks.len() {
            return None;
        }
        Some(idx as usize)
    }

    pub fn unset_thing_position(&mut self, th: i32) {
        let t = th as usize;
        let flags = self.mobjs[t].flags;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let snext = self.mobjs[t].snext;
            let sprev = self.mobjs[t].sprev;
            if snext >= 0 {
                self.mobjs[snext as usize].sprev = sprev;
            }
            if sprev >= 0 {
                self.mobjs[sprev as usize].snext = snext;
            } else {
                let sec = self.subsectors[self.mobjs[t].subsector as usize].sector as usize;
                self.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            let bnext = self.mobjs[t].bnext;
            let bprev = self.mobjs[t].bprev;
            if bnext >= 0 {
                self.mobjs[bnext as usize].bprev = bprev;
            }
            if bprev >= 0 {
                self.mobjs[bprev as usize].bnext = bnext;
            } else {
                let bx = self.mobjs[t].x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
                let by = self.mobjs[t].y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
                if let Some(i) = self.block_index(bx, by) {
                    self.blocklinks[i] = bnext;
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, th: i32) {
        let t = th as usize;
        let ss = self.point_in_subsector(self.mobjs[t].x, self.mobjs[t].y);
        self.mobjs[t].subsector = ss as i32;
        let sec = self.subsectors[ss].sector;
        self.mobjs[t].sector = sec;
        let flags = self.mobjs[t].flags;
        if flags & MF_NOT_IN_SECTOR_LIST == 0 {
            let s = sec as usize;
            self.mobjs[t].sprev = -1;
            let head = self.sectors[s].thinglist;
            self.mobjs[t].snext = head;
            if head >= 0 {
                self.mobjs[head as usize].sprev = th;
            }
            self.sectors[s].thinglist = th;
        }
        if flags & MF_NOT_IN_BLOCKMAP == 0 {
            let bx = self.mobjs[t].x.wrapping_sub(self.bmaporgx) >> MAPBLOCKSHIFT;
            let by = self.mobjs[t].y.wrapping_sub(self.bmaporgy) >> MAPBLOCKSHIFT;
            if let Some(i) = self.block_index(bx, by) {
                self.mobjs[t].bprev = -1;
                let head = self.blocklinks[i];
                self.mobjs[t].bnext = head;
                if head >= 0 {
                    self.mobjs[head as usize].bprev = th;
                }
                self.blocklinks[i] = th;
            } else {
                self.mobjs[t].bnext = -1;
                self.mobjs[t].bprev = -1;
            }
        }
    }

    pub fn block_lines_iterator(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight {
            return true;
        }
        let off = (y.wrapping_mul(self.bmapwidth).wrapping_add(x)) as usize + 4;
        if off >= self.blockmaplump.len() {
            return true;
        }
        let mut list = self.blockmaplump[off] as u16 as usize;
        loop {
            if list >= self.blockmaplump.len() {
                return true;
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
            let r = match f {
                LineFn::CheckLine => self.pit_check_line(ld),
                LineFn::AddLineIntercepts => self.pit_add_line_intercepts(ld),
            };
            if !r {
                return false;
            }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        let idx = match self.block_index(x, y) {
            Some(i) => i,
            None => return true,
        };
        let mut mo = self.blocklinks[idx];
        while mo >= 0 {
            let r = match f {
                ThingFn::CheckThing => self.pit_check_thing(mo),
                ThingFn::StompThing => self.pit_stomp_thing(mo),
                ThingFn::RadiusAttack => self.pit_radius_attack(mo),
                ThingFn::ChangeSector => self.pit_change_sector(mo),
                ThingFn::VileCheck => self.pit_vile_check(mo),
                ThingFn::AddThingIntercepts => self.pit_add_thing_intercepts(mo),
            };
            if !r {
                return false;
            }
            mo = self.mobjs[mo as usize].bnext;
        }
        true
    }

    fn add_intercept(&mut self, frac: i32, isaline: bool, d: i32) {
        self.intercepts.push(Intercept { frac, isaline, d });
        let n = self.intercepts.len();
        if n >= 131 {
            self.intercept_overflow(n, frac, if isaline { 1 } else { 0 });
        }
    }

    /// Chapter 05 §14.2
    fn intercept_overflow(&mut self, n: usize, frac: i32, kind: i32) {
        let low = (frac & 0xffff) as i16 as i16;
        let high = ((frac >> 16) & 0xffff) as i16;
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

    fn pit_add_line_intercepts(&mut self, ld: usize) -> bool {
        let tr = self.trace;
        let (s1, s2);
        let l = &self.lines[ld];
        let (x1, y1) = self.vertexes[l.v1];
        let (x2, y2) = self.vertexes[l.v2];
        if tr.dx > FRACUNIT * 16 || tr.dy > FRACUNIT * 16 || tr.dx < -FRACUNIT * 16 || tr.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(x1, y1, &tr);
            s2 = point_on_divline_side(x2, y2, &tr);
        } else {
            s1 = self.point_on_line_side(tr.x, tr.y, ld);
            s2 = self.point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: x1, y: y1, dx: l.dx, dy: l.dy };
        let frac = intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        if self.earlyout && frac < FRACUNIT && self.lines[ld].backsector < 0 {
            return false;
        }
        self.add_intercept(frac, true, ld as i32);
        true
    }

    fn pit_add_thing_intercepts(&mut self, th: i32) -> bool {
        let tr = self.trace;
        let m = &self.mobjs[th as usize];
        let tracepositive = (tr.dx ^ tr.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = m.x.wrapping_sub(m.radius);
            y1 = m.y.wrapping_add(m.radius);
            x2 = m.x.wrapping_add(m.radius);
            y2 = m.y.wrapping_sub(m.radius);
        } else {
            x1 = m.x.wrapping_sub(m.radius);
            y1 = m.y.wrapping_sub(m.radius);
            x2 = m.x.wrapping_add(m.radius);
            y2 = m.y.wrapping_add(m.radius);
        }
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

    fn traverse_intercepts(&mut self, func: TravFn, maxfrac: i32) -> bool {
        let mut count = self.intercepts.len();
        let mut inn: usize = 0;
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            for (i, sc) in self.intercepts.iter().enumerate() {
                if sc.frac < dist {
                    dist = sc.frac;
                    inn = i;
                }
            }
            if dist > maxfrac {
                return true;
            }
            let ic = self.intercepts[inn];
            let r = match func {
                TravFn::Slide => self.ptr_slide_traverse(&ic),
                TravFn::Aim => self.ptr_aim_traverse(&ic),
                TravFn::Shoot => self.ptr_shoot_traverse(&ic),
                TravFn::Use => self.ptr_use_traverse(&ic),
            };
            if !r {
                return false;
            }
            self.intercepts[inn].frac = MAXINT;
        }
        true
    }

    pub fn path_traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, flags: i32, trav: TravFn) -> bool {
        let mut x1 = x1;
        let mut y1 = y1;
        let mut x2 = x2;
        let mut y2 = y2;
        self.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount = self.validcount.wrapping_add(1);
        self.intercepts.clear();
        if (x1.wrapping_sub(self.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.bmaporgx);
        y1 = y1.wrapping_sub(self.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.bmaporgx);
        y2 = y2.wrapping_sub(self.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mapystep);
        let mut partial;
        let (ystep, xstep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial, ystep));
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _count in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_iterator(mapx, mapy, LineFn::AddLineIntercepts) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, ThingFn::AddThingIntercepts) {
                    return false;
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
}
