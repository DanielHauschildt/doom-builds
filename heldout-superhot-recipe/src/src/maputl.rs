// Map utility rules: sides, openings, links, block iteration, traces (spec 05 §1, §2, §7, §14.2).
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::level::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub enum InterceptD {
    Line(usize),
    Thing(MobjId),
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub d: InterceptD,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;

pub fn point_on_line_side(x: Fixed, y: Fixed, lv: &Level, li: usize) -> i32 {
    let line = &lv.lines[li];
    let v1 = lv.vertexes[line.v1];
    if line.dx == 0 {
        if x <= v1.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= v1.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fixed_mul(line.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, line.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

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
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32 & 0x8000_0000) != 0 {
        if ((line.dy ^ dx) as u32 & 0x8000_0000) != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(line.dy >> 8, dx >> 8);
    let right = fixed_mul(dy >> 8, line.dx >> 8);
    if right < left {
        0
    } else {
        1
    }
}

/// Node side test (spec 05 §1.3).
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> i32 {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as i32;
        }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as i32;
        }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32 & 0x8000_0000) != 0 {
        if ((node.dy ^ dx) as u32 & 0x8000_0000) != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

pub fn point_in_subsector(lv: &Level, x: Fixed, y: Fixed) -> usize {
    if lv.nodes.is_empty() {
        return 0;
    }
    let mut nodenum = (lv.nodes.len() - 1) as u16;
    while nodenum & NF_SUBSECTOR == 0 {
        let node = &lv.nodes[nodenum as usize];
        let side = point_on_node_side(x, y, node);
        nodenum = node.children[side as usize];
    }
    (nodenum & !NF_SUBSECTOR) as usize
}

pub fn box_on_line_side(tmbox: &[Fixed; 4], lv: &Level, li: usize) -> i32 {
    let ld = &lv.lines[li];
    let v1 = lv.vertexes[ld.v1];
    let (p1, p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            let mut a = (tmbox[BOXTOP] > v1.y) as i32;
            let mut b = (tmbox[BOXBOTTOM] > v1.y) as i32;
            if ld.dx < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Vertical => {
            let mut a = (tmbox[BOXRIGHT] < v1.x) as i32;
            let mut b = (tmbox[BOXLEFT] < v1.x) as i32;
            if ld.dy < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], lv, li);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], lv, li);
        }
        SlopeType::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], lv, li);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], lv, li);
        }
    }
    if p1 == p2 {
        p1
    } else {
        -1
    }
}

pub fn make_divline(lv: &Level, li: usize) -> DivLine {
    let l = &lv.lines[li];
    let v1 = lv.vertexes[l.v1];
    DivLine { x: v1.x, y: v1.y, dx: l.dx, dy: l.dy }
}

/// Crossing fraction of v1 along v2 (spec 05 §1.4); v2 is the trace.
pub fn intercept_vector(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

impl Game {
    pub fn line_opening(&mut self, li: usize) {
        let l = &self.level.lines[li];
        if l.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.level.sectors[l.frontsector];
        let back = &self.level.sectors[l.backsector.unwrap()];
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

    pub fn unset_thing_position(&mut self, id: MobjId) {
        let (flags, snext, sprev, bnext, bprev, ss, x, y) = {
            let m = &self.mobjs[id as usize];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.subsector, m.x, m.y)
        };
        use crate::info::*;
        if flags & MF_NOSECTOR == 0 {
            if let Some(n) = snext {
                self.mobjs[n as usize].sprev = sprev;
            }
            if let Some(p) = sprev {
                self.mobjs[p as usize].snext = snext;
            } else {
                let sec = self.level.subsectors[ss].sector;
                self.level.sectors[sec].thinglist = snext;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = bnext {
                self.mobjs[n as usize].bprev = bprev;
            }
            if let Some(p) = bprev {
                self.mobjs[p as usize].bnext = bnext;
            } else {
                let bx = x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && bx < self.level.bmapwidth && by >= 0 && by < self.level.bmapheight {
                    let idx = (by * self.level.bmapwidth + bx) as usize;
                    if idx < self.level.blocklinks.len() {
                        self.level.blocklinks[idx] = bnext;
                    }
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, id: MobjId) {
        use crate::info::*;
        let (x, y, flags) = {
            let m = &self.mobjs[id as usize];
            (m.x, m.y, m.flags)
        };
        let ss = point_in_subsector(&self.level, x, y);
        self.mobjs[id as usize].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.level.subsectors[ss].sector;
            let head = self.level.sectors[sec].thinglist;
            self.mobjs[id as usize].sprev = None;
            self.mobjs[id as usize].snext = head;
            if let Some(h) = head {
                self.mobjs[h as usize].sprev = Some(id);
            }
            self.level.sectors[sec].thinglist = Some(id);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.level.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.level.bmaporgy) >> MAPBLOCKSHIFT;
            let idx = (by.wrapping_mul(self.level.bmapwidth)).wrapping_add(bx);
            if bx >= 0 && bx < self.level.bmapwidth && by >= 0 && by < self.level.bmapheight && (idx as usize) < self.level.blocklinks.len() {
                let head = self.level.blocklinks[idx as usize];
                self.mobjs[id as usize].bprev = None;
                self.mobjs[id as usize].bnext = head;
                if let Some(h) = head {
                    self.mobjs[h as usize].bprev = Some(id);
                }
                self.level.blocklinks[idx as usize] = Some(id);
            } else {
                self.mobjs[id as usize].bnext = None;
                self.mobjs[id as usize].bprev = None;
            }
        }
    }

    pub fn block_lines_iterator(&mut self, x: i32, y: i32, func: fn(&mut Game, usize) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let offset = y.wrapping_mul(self.level.bmapwidth).wrapping_add(x);
        let oi = 4 + offset as i64;
        if oi < 0 || oi as usize >= self.level.blockmaplump.len() {
            return true;
        }
        let mut list = self.level.blockmaplump[oi as usize] as i64;
        loop {
            if list < 0 || list as usize >= self.level.blockmaplump.len() {
                return true;
            }
            let ln = self.level.blockmaplump[list as usize];
            if ln == -1 {
                break;
            }
            let ln = ln as u16 as usize;
            if ln >= self.level.lines.len() {
                list += 1;
                continue;
            }
            if self.level.lines[ln].validcount == self.validcount {
                list += 1;
                continue;
            }
            self.level.lines[ln].validcount = self.validcount;
            if !func(self, ln) {
                return false;
            }
            list += 1;
        }
        true
    }

    pub fn block_things_iterator(&mut self, x: i32, y: i32, func: fn(&mut Game, MobjId) -> bool) -> bool {
        if x < 0 || y < 0 || x >= self.level.bmapwidth || y >= self.level.bmapheight {
            return true;
        }
        let idx = (y * self.level.bmapwidth + x) as usize;
        if idx >= self.level.blocklinks.len() {
            return true;
        }
        let mut m = self.level.blocklinks[idx];
        while let Some(id) = m {
            if !func(self, id) {
                return false;
            }
            m = self.mobjs[id as usize].bnext;
        }
        true
    }

    fn add_intercept(&mut self, frac: Fixed, d: InterceptD) {
        let n = self.intercepts.len() + 1; // 1-based count of this crossing
        let kind = match d {
            InterceptD::Line(_) => 1,
            InterceptD::Thing(_) => 0,
        };
        if n > 130 {
            let low = (frac as u32 & 0xffff) as i16 as i32;
            let high = ((frac as u32) >> 16) as i16 as i32;
            match n {
                131 => self.openbottom = kind,
                143 => self.bulletslope = kind,
                145 => {
                    self.playerstarts[0].angle = low as i16;
                    self.playerstarts[0].typ = high as i16;
                    self.playerstarts[0].options = kind as i16;
                    self.playerstarts[1].x = 0;
                }
                146 => {
                    self.playerstarts[1].typ = low as i16;
                    self.playerstarts[1].options = high as i16;
                    self.playerstarts[2].x = kind as i16;
                    self.playerstarts[2].y = 0;
                }
                147 => {
                    self.playerstarts[2].options = low as i16;
                    self.playerstarts[3].x = high as i16;
                    self.playerstarts[3].y = kind as i16;
                    self.playerstarts[3].angle = 0;
                }
                148 => self.level.bmapwidth = kind,
                149 => {
                    self.level.bmaporgx = frac;
                    self.level.bmaporgy = kind;
                }
                150 => self.level.bmapheight = frac,
                _ => {}
            }
        }
        self.intercepts.push(Intercept { frac, d });
    }

    fn pit_add_line_intercepts(g: &mut Game, li: usize) -> bool {
        let t = g.trace;
        let (s1, s2);
        if t.dx > FRACUNIT * 16 || t.dy > FRACUNIT * 16 || t.dx < -FRACUNIT * 16 || t.dy < -FRACUNIT * 16 {
            let l = &g.level.lines[li];
            let a = g.level.vertexes[l.v1];
            let b = g.level.vertexes[l.v2];
            s1 = point_on_divline_side(a.x, a.y, &t);
            s2 = point_on_divline_side(b.x, b.y, &t);
        } else {
            s1 = point_on_line_side(t.x, t.y, &g.level, li);
            s2 = point_on_line_side(t.x.wrapping_add(t.dx), t.y.wrapping_add(t.dy), &g.level, li);
        }
        if s1 == s2 {
            return true;
        }
        let dl = make_divline(&g.level, li);
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        g.add_intercept(frac, InterceptD::Line(li));
        true
    }

    fn pit_add_thing_intercepts(g: &mut Game, id: MobjId) -> bool {
        let t = g.trace;
        let m = &g.mobjs[id as usize];
        let tracepositive = (t.dx ^ t.dy) > 0;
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
        let s1 = point_on_divline_side(x1, y1, &t);
        let s2 = point_on_divline_side(x2, y2, &t);
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(&t, &dl);
        if frac < 0 {
            return true;
        }
        g.add_intercept(frac, InterceptD::Thing(id));
        true
    }

    fn traverse_intercepts(&mut self, func: fn(&mut Game, Intercept) -> bool, maxfrac: Fixed) -> bool {
        let mut count = self.intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = MAXINT;
            let mut inn: Option<usize> = None;
            for (i, sc) in self.intercepts.iter().enumerate() {
                if sc.frac < dist {
                    dist = sc.frac;
                    inn = Some(i);
                }
            }
            if dist > maxfrac {
                return true;
            }
            let i = match inn {
                Some(i) => i,
                None => return true,
            };
            let ic = self.intercepts[i];
            if !func(self, ic) {
                return false;
            }
            self.intercepts[i].frac = MAXINT;
        }
        true
    }

    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, trav: fn(&mut Game, Intercept) -> bool) -> bool {
        const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;
        const MAPBTOFRAC: i32 = 7;
        self.validcount += 1;
        self.intercepts.clear();
        if (x1.wrapping_sub(self.level.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.level.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.level.bmaporgx);
        y1 = y1.wrapping_sub(self.level.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.level.bmaporgx);
        y2 = y2.wrapping_sub(self.level.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mut partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> MAPBTOFRAC).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _count in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.block_lines_iterator(mapx, mapy, Game::pit_add_line_intercepts) {
                return false;
            }
            if flags & PT_ADDTHINGS != 0 && !self.block_things_iterator(mapx, mapy, Game::pit_add_thing_intercepts) {
                return false;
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
