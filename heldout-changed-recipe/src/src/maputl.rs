// Map utilities: sides, openings, links, block iterators, traces (chapter 05 §1, §2, §7, §14.2).
use crate::fixed::*;
use crate::game::*;
use crate::setup::MAPBLOCKSHIFT;

pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
pub const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

#[derive(Clone, Copy)]
pub struct DivLine { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        if x <= l.v1.x {
            return (l.dy > 0) as i32;
        }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= l.v1.y {
            return (l.dx < 0) as i32;
        }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

pub fn point_on_divline_side(x: Fixed, y: Fixed, n: &DivLine) -> i32 {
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
    let left = fixed_mul(n.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, n.dx >> 8);
    if right < left { 0 } else { 1 }
}

pub fn point_on_node_side(x: Fixed, y: Fixed, n: &Node) -> usize {
    if n.dx == 0 {
        if x <= n.x {
            return (n.dy > 0) as usize;
        }
        return (n.dy < 0) as usize;
    }
    if n.dy == 0 {
        if y <= n.y {
            return (n.dx < 0) as usize;
        }
        return (n.dx > 0) as usize;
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

pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (mut p, mut p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            p = (tmbox[BOXTOP] > ld.v1.y) as i32;
            p2 = (tmbox[BOXBOTTOM] > ld.v1.y) as i32;
            if ld.dx < 0 {
                p ^= 1;
                p2 ^= 1;
            }
        }
        SlopeType::Vertical => {
            p = (tmbox[BOXRIGHT] < ld.v1.x) as i32;
            p2 = (tmbox[BOXLEFT] < ld.v1.x) as i32;
            if ld.dy < 0 {
                p ^= 1;
                p2 ^= 1;
            }
        }
        SlopeType::Positive => {
            p = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        SlopeType::Negative => {
            p = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p == p2 { p } else { -1 }
}

pub fn make_divline(l: &Line) -> DivLine { DivLine { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy } }

/// Crossing fraction of v1 along v2 (v2 = trace, v1 = other line).
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul((v1.x.wrapping_sub(v2.x)) >> 8, v1.dy).wrapping_add(fixed_mul((v2.y.wrapping_sub(v1.y)) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lvl.lines[li];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.lvl.sectors[l.frontsector];
        let back = &self.lvl.sectors[l.backsector.unwrap()];
        self.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        let nodes = &self.lvl.nodes;
        if nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let n = &nodes[nodenum as usize];
            let side = point_on_node_side(x, y, n);
            nodenum = n.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }

    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.lvl.subsectors[self.point_in_subsector(x, y)].sector
    }

    #[inline]
    fn block_index(&self, bx: i32, by: i32) -> Option<usize> {
        if bx < 0 || by < 0 || bx >= self.lvl.bmapwidth || by >= self.lvl.bmapheight {
            return None;
        }
        let i = (by.wrapping_mul(self.lvl.bmapwidth).wrapping_add(bx)) as usize;
        if i < self.lvl.blocklinks.len() { Some(i) } else { None }
    }

    pub fn unset_thing_position(&mut self, t: MobjId) {
        let (flags, snext, sprev, bnext, bprev, x, y, ss) = {
            let m = &self.mobjs[t];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.x, m.y, m.subsector)
        };
        if flags & MF_NOSECTOR == 0 {
            if let Some(n) = snext {
                self.mobjs[n].sprev = sprev;
            }
            if let Some(p) = sprev {
                self.mobjs[p].snext = snext;
            } else {
                let sec = self.lvl.subsectors[ss].sector;
                self.lvl.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = bnext {
                self.mobjs[n].bprev = bprev;
            }
            if let Some(p) = bprev {
                self.mobjs[p].bnext = bnext;
            } else {
                let bx = (x.wrapping_sub(self.lvl.bmaporgx)) >> MAPBLOCKSHIFT;
                let by = (y.wrapping_sub(self.lvl.bmaporgy)) >> MAPBLOCKSHIFT;
                if let Some(i) = self.block_index(bx, by) {
                    self.lvl.blocklinks[i] = bnext;
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, t: MobjId) {
        let (x, y, flags) = {
            let m = &self.mobjs[t];
            (m.x, m.y, m.flags)
        };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[t].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.lvl.subsectors[ss].sector;
            let head = self.lvl.sectors[sec].thinglist;
            self.mobjs[t].sprev = None;
            self.mobjs[t].snext = head;
            if let Some(h) = head {
                self.mobjs[h].sprev = Some(t);
            }
            self.lvl.sectors[sec].thinglist = Some(t);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = (x.wrapping_sub(self.lvl.bmaporgx)) >> MAPBLOCKSHIFT;
            let by = (y.wrapping_sub(self.lvl.bmaporgy)) >> MAPBLOCKSHIFT;
            if let Some(i) = self.block_index(bx, by) {
                let head = self.lvl.blocklinks[i];
                self.mobjs[t].bprev = None;
                self.mobjs[t].bnext = head;
                if let Some(h) = head {
                    self.mobjs[h].bprev = Some(t);
                }
                self.lvl.blocklinks[i] = Some(t);
            } else {
                self.mobjs[t].bnext = None;
                self.mobjs[t].bprev = None;
            }
        }
    }

    pub fn block_lines_iterator(&mut self, x: i32, y: i32, func: fn(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.lvl.bmapwidth || y >= self.lvl.bmapheight {
            return true;
        }
        let oi = 4 + (y.wrapping_mul(self.lvl.bmapwidth).wrapping_add(x)) as usize;
        if oi >= self.lvl.blockmap.len() {
            return true;
        }
        let mut list = self.lvl.blockmap[oi] as u16 as usize;
        loop {
            if list >= self.lvl.blockmap.len() {
                return true;
            }
            let v = self.lvl.blockmap[list];
            if v == -1 {
                break;
            }
            let li = v as u16 as usize;
            list += 1;
            if li >= self.lvl.lines.len() {
                continue;
            }
            if self.lvl.lines[li].validcount == self.validcount {
                continue;
            }
            self.lvl.lines[li].validcount = self.validcount;
            if !func(self, li) {
                return false;
            }
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, func: fn(&mut Game, MobjId) -> bool) -> bool {
        let Some(i) = self.block_index(x, y) else { return true };
        let mut mobj = self.lvl.blocklinks[i];
        while let Some(m) = mobj {
            if !func(self, m) {
                return false;
            }
            mobj = self.mobjs[m].bnext;
        }
        true
    }

    fn trace_dl(&self) -> DivLine { DivLine { x: self.trace.0, y: self.trace.1, dx: self.trace.2, dy: self.trace.3 } }

    fn add_intercept(&mut self, ic: Intercept) {
        self.intercepts.push(ic);
        let n = self.intercepts.len(); // 1-based crossing number
        if n > 130 {
            let kind = ic.isaline as i32;
            let frac = ic.frac;
            let low = (frac as u32 & 0xffff) as i16;
            let high = ((frac as u32) >> 16) as i16;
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
                148 => self.lvl.bmapwidth = kind,
                149 => {
                    self.lvl.bmaporgx = frac;
                    self.lvl.bmaporgy = kind;
                }
                150 => self.lvl.bmapheight = frac,
                _ => {}
            }
        }
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: fn(&mut Game, &Intercept) -> bool) -> bool {
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.lvl.bmaporgx)) & (MAPBLOCKSIZE - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.lvl.bmaporgy)) & (MAPBLOCKSIZE - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = (x1, y1, x2.wrapping_sub(x1), y2.wrapping_sub(y1));
        x1 = x1.wrapping_sub(self.lvl.bmaporgx);
        y1 = y1.wrapping_sub(self.lvl.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.lvl.bmaporgx);
        y2 = y2.wrapping_sub(self.lvl.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, partial, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _count in 0..64 {
            if flags & PT_ADDLINES != 0 {
                if !self.block_lines_iterator(mapx, mapy, pit_add_line_intercepts) {
                    return false;
                }
            }
            if flags & PT_ADDTHINGS != 0 {
                if !self.block_things_iterator(mapx, mapy, pit_add_thing_intercepts) {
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

    fn traverse_intercepts(&mut self, func: fn(&mut Game, &Intercept) -> bool, maxfrac: Fixed) -> bool {
        let mut count = self.intercepts.len();
        let mut inn: usize = 0;
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            for (i, ic) in self.intercepts.iter().enumerate() {
                if ic.frac < dist {
                    dist = ic.frac;
                    inn = i;
                }
            }
            if dist > maxfrac {
                return true;
            }
            if self.intercepts.is_empty() {
                return true;
            }
            let ic = self.intercepts[inn];
            if !func(self, &ic) {
                return false;
            }
            self.intercepts[inn].frac = MAXINT;
        }
        true
    }
}

fn pit_add_line_intercepts(g: &mut Game, li: usize) -> bool {
    let trace = g.trace_dl();
    let ld = g.lvl.lines[li];
    let (s1, s2);
    if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
        s1 = point_on_divline_side(ld.v1.x, ld.v1.y, &trace);
        s2 = point_on_divline_side(ld.v2.x, ld.v2.y, &trace);
    } else {
        s1 = point_on_line_side(trace.x, trace.y, &ld);
        s2 = point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), &ld);
    }
    if s1 == s2 {
        return true;
    }
    let dl = make_divline(&ld);
    let frac = intercept_vector(&trace, &dl);
    if frac < 0 {
        return true;
    }
    g.add_intercept(Intercept { frac, isaline: true, line: li, thing: 0 });
    true
}

fn pit_add_thing_intercepts(g: &mut Game, t: MobjId) -> bool {
    let trace = g.trace_dl();
    let m = &g.mobjs[t];
    let tracepositive = (trace.dx ^ trace.dy) > 0;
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
    let s1 = point_on_divline_side(x1, y1, &trace);
    let s2 = point_on_divline_side(x2, y2, &trace);
    if s1 == s2 {
        return true;
    }
    let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
    let frac = intercept_vector(&trace, &dl);
    if frac < 0 {
        return true;
    }
    g.add_intercept(Intercept { frac, isaline: false, line: 0, thing: t });
    true
}
