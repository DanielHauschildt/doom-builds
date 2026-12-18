//! Map utilities: sides of lines, openings, links, blockmap walks, traces (chapter 05 §1, §2, §7).
#![allow(dead_code)]
use super::*;

pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAPBLOCKSIZE: i32 = 128 * FRACUNIT;

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub line: Option<usize>,
    pub thing: Option<Mid>,
}

/// chapter 05 §1.1. 0 front, 1 back.
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> i32 {
    if l.dx == 0 {
        return if x <= l.v1.x { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.v1.y { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(l.v1.x);
    let dy = y.wrapping_sub(l.v1.y);
    let left = fmul(l.dy >> FRACBITS, dx);
    let right = fmul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// chapter 05 §1.2
pub fn point_on_divline_side(x: Fixed, y: Fixed, l: &Divline) -> i32 {
    if l.dx == 0 {
        return if x <= l.x { (l.dy > 0) as i32 } else { (l.dy < 0) as i32 };
    }
    if l.dy == 0 {
        return if y <= l.y { (l.dx < 0) as i32 } else { (l.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(l.x);
    let dy = y.wrapping_sub(l.y);
    if (l.dy ^ l.dx ^ dx ^ dy) < 0 {
        return if (l.dy ^ dx) < 0 { 1 } else { 0 };
    }
    let left = fmul(l.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, l.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// chapter 05 §1.3 (BSP side)
pub fn point_on_node_side(x: Fixed, y: Fixed, n: &Node) -> i32 {
    if n.dx == 0 {
        return if x <= n.x { (n.dy > 0) as i32 } else { (n.dy < 0) as i32 };
    }
    if n.dy == 0 {
        return if y <= n.y { (n.dx < 0) as i32 } else { (n.dx > 0) as i32 };
    }
    let dx = x.wrapping_sub(n.x);
    let dy = y.wrapping_sub(n.y);
    if (n.dy ^ n.dx ^ dx ^ dy) < 0 {
        return if (n.dy ^ dx) < 0 { 1 } else { 0 };
    }
    let left = fmul(n.dy >> FRACBITS, dx);
    let right = fmul(dy, n.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// Returns 0 or 1 if the box is entirely on that side, -1 if it crosses.
pub fn box_on_line_side(b: &[Fixed; 4], l: &Line) -> i32 {
    let (p1, p2);
    match l.slopetype {
        ST_HORIZONTAL => {
            let mut a = (b[BOXTOP] > l.v1.y) as i32;
            let mut c = (b[BOXBOTTOM] > l.v1.y) as i32;
            if l.dx < 0 { a ^= 1; c ^= 1; }
            p1 = a; p2 = c;
        }
        ST_VERTICAL => {
            let mut a = (b[BOXRIGHT] < l.v1.x) as i32;
            let mut c = (b[BOXLEFT] < l.v1.x) as i32;
            if l.dy < 0 { a ^= 1; c ^= 1; }
            p1 = a; p2 = c;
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
    if p1 == p2 { p1 } else { -1 }
}

/// The touching test of chapter 05 §3.3 (box overlap and line crossing the box).
pub fn box_touches_line(b: &[Fixed; 4], l: &Line) -> bool {
    if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] {
        return false;
    }
    box_on_line_side(b, l) == -1
}

pub fn intercept_vector(trace: &Divline, dl: &Divline) -> Fixed {
    let den = fmul(dl.dy >> 8, trace.dx).wrapping_sub(fmul(dl.dx >> 8, trace.dy));
    if den == 0 { return 0; }
    let num = fmul(dl.x.wrapping_sub(trace.x) >> 8, dl.dy).wrapping_add(fmul(trace.y.wrapping_sub(dl.y) >> 8, dl.dx));
    fdiv(num, den)
}

pub fn line_divline(l: &Line) -> Divline { Divline { x: l.v1.x, y: l.v1.y, dx: l.dx, dy: l.dy } }

impl Game {
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.lv.nodes.is_empty() { return 0; }
        let mut n = self.lv.nodes.len() - 1;
        loop {
            let node = &self.lv.nodes[n];
            let side = point_on_node_side(x, y, node) as usize;
            let c = node.children[side];
            if c & 0x8000 != 0 { return (c & 0x7fff) as usize; }
            n = c as usize;
        }
    }
    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize { self.lv.subsectors[self.point_in_subsector(x, y)].sector }

    pub fn line_opening(&mut self, li: usize) {
        let l = &self.lv.lines[li];
        if l.sidenum[1] == -1 {
            self.m.openrange = 0;
            return;
        }
        let front = &self.lv.sectors[l.frontsector];
        let back = &self.lv.sectors[l.backsector.unwrap_or(l.frontsector)];
        self.m.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.m.openbottom = front.floorheight;
            self.m.lowfloor = back.floorheight;
        } else {
            self.m.openbottom = back.floorheight;
            self.m.lowfloor = front.floorheight;
        }
        self.m.openrange = self.m.opentop.wrapping_sub(self.m.openbottom);
    }

    pub fn unset_thing_position(&mut self, t: Mid) {
        let (flags, snext, sprev, bnext, bprev, ss, x, y) = {
            let m = &self.mobjs[t];
            (m.flags, m.snext, m.sprev, m.bnext, m.bprev, m.subsector, m.x, m.y)
        };
        if flags & MF_NOSECTOR == 0 {
            if let Some(n) = snext { self.mobjs[n].sprev = sprev; }
            if let Some(p) = sprev { self.mobjs[p].snext = snext; } else {
                let s = self.lv.subsectors[ss].sector;
                self.lv.sectors[s].thinglist = snext;
            }
        }
        if flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = bnext { self.mobjs[n].bprev = bprev; }
            if let Some(p) = bprev { self.mobjs[p].bnext = bnext; } else {
                let bx = x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
                let by = y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.lv.bmapwidth && by < self.lv.bmapheight {
                    let c = (by * self.lv.bmapwidth + bx) as usize;
                    if c < self.lv.blocklinks.len() { self.lv.blocklinks[c] = bnext; }
                }
            }
        }
    }

    pub fn set_thing_position(&mut self, t: Mid) {
        let (x, y, flags) = { let m = &self.mobjs[t]; (m.x, m.y, m.flags) };
        let ss = self.point_in_subsector(x, y);
        self.mobjs[t].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let s = self.lv.subsectors[ss].sector;
            let head = self.lv.sectors[s].thinglist;
            self.mobjs[t].sprev = None;
            self.mobjs[t].snext = head;
            if let Some(h) = head { self.mobjs[h].sprev = Some(t); }
            self.lv.sectors[s].thinglist = Some(t);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < self.lv.bmapwidth && by < self.lv.bmapheight {
                let c = (by * self.lv.bmapwidth + bx) as usize;
                let head = self.lv.blocklinks[c];
                self.mobjs[t].bprev = None;
                self.mobjs[t].bnext = head;
                if let Some(h) = head { self.mobjs[h].bprev = Some(t); }
                self.lv.blocklinks[c] = Some(t);
            } else {
                self.mobjs[t].bnext = None;
                self.mobjs[t].bprev = None;
            }
        }
    }

    /// Lines of a blockmap cell, honoring validcount. Returns the list of new lines.
    pub fn block_lines(&mut self, x: i32, y: i32, out: &mut Vec<usize>) {
        out.clear();
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight { return; }
        let idx = 4 + (y * self.lv.bmapwidth + x) as usize;
        if idx >= self.lv.blockmap.len() { return; }
        let mut p = self.lv.blockmap[idx] as u16 as usize;
        let vc = self.m.validcount;
        while p < self.lv.blockmap.len() {
            let v = self.lv.blockmap[p];
            if v == -1 { break; }
            let li = v as u16 as usize;
            p += 1;
            if li >= self.lv.lines.len() { continue; }
            if self.lv.lines[li].validcount == vc { continue; }
            self.lv.lines[li].validcount = vc;
            out.push(li);
        }
    }

    pub fn block_first_thing(&self, x: i32, y: i32) -> Option<Mid> {
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight { return None; }
        self.lv.blocklinks.get((y * self.lv.bmapwidth + x) as usize).copied().flatten()
    }

    /// chapter 05 §7. flags: 1 lines, 2 things. Calls f for each crossing in order; f returns false to stop.
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, mut x2: Fixed, mut y2: Fixed, flags: i32, f: &mut dyn FnMut(&mut Game, &Intercept, &Divline) -> bool) -> bool {
        self.m.validcount += 1;
        let mut intercepts: Vec<Intercept> = Vec::new();
        if (x1.wrapping_sub(self.lv.bmaporgx) & (MAPBLOCKSIZE - 1)) == 0 { x1 = x1.wrapping_add(FRACUNIT); }
        if (y1.wrapping_sub(self.lv.bmaporgy) & (MAPBLOCKSIZE - 1)) == 0 { y1 = y1.wrapping_add(FRACUNIT); }
        let trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(self.lv.bmaporgx);
        y1 = y1.wrapping_sub(self.lv.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(self.lv.bmaporgx);
        y2 = y2.wrapping_sub(self.lv.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fdiv(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fmul(partial, ystep));
        let (mapystep, partial, xstep);
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fdiv(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fmul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        let mut lines = Vec::new();
        let long = trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16;
        for _count in 0..64 {
            if flags & 1 != 0 {
                self.block_lines(mapx, mapy, &mut lines);
                for &li in &lines {
                    let ld = &self.lv.lines[li];
                    let (s1, s2) = if long {
                        (point_on_divline_side(ld.v1.x, ld.v1.y, &trace), point_on_divline_side(ld.v2.x, ld.v2.y, &trace))
                    } else {
                        (point_on_line_side(trace.x, trace.y, ld), point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), ld))
                    };
                    if s1 == s2 { continue; }
                    let dl = line_divline(ld);
                    let frac = intercept_vector(&trace, &dl);
                    if frac < 0 { continue; }
                    intercepts.push(Intercept { frac, line: Some(li), thing: None });
                }
            }
            if flags & 2 != 0 {
                let mut cur = self.block_first_thing(mapx, mapy);
                while let Some(t) = cur {
                    let m = &self.mobjs[t];
                    let tracepositive = (trace.dx ^ trace.dy) > 0;
                    let (tx1, ty1, tx2, ty2) = if tracepositive {
                        (m.x.wrapping_sub(m.radius), m.y.wrapping_add(m.radius), m.x.wrapping_add(m.radius), m.y.wrapping_sub(m.radius))
                    } else {
                        (m.x.wrapping_sub(m.radius), m.y.wrapping_sub(m.radius), m.x.wrapping_add(m.radius), m.y.wrapping_add(m.radius))
                    };
                    let s1 = point_on_divline_side(tx1, ty1, &trace);
                    let s2 = point_on_divline_side(tx2, ty2, &trace);
                    if s1 != s2 {
                        let dl = Divline { x: tx1, y: ty1, dx: tx2.wrapping_sub(tx1), dy: ty2.wrapping_sub(ty1) };
                        let frac = intercept_vector(&trace, &dl);
                        if frac >= 0 { intercepts.push(Intercept { frac, line: None, thing: Some(t) }); }
                    }
                    cur = m.bnext;
                }
            }
            if mapx == xt2 && mapy == yt2 { break; }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
        // traverse
        let mut count = intercepts.len();
        while count > 0 {
            count -= 1;
            let mut dist = i32::MAX;
            let mut best = None;
            for (i, ic) in intercepts.iter().enumerate() {
                if ic.frac < dist { dist = ic.frac; best = Some(i); }
            }
            if dist > FRACUNIT { return true; }
            let i = match best { Some(i) => i, None => return true };
            let ic = intercepts[i];
            if !f(self, &ic, &trace) { return false; }
            intercepts[i].frac = i32::MAX;
        }
        true
    }
}
