//! Side tests, openings, linking, blockmap iteration and traces (chapter 05 §1, §2, §7, §14.2).
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct Divline { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

#[derive(Clone, Copy, Debug)]
pub enum InterceptKind { Line(usize), Thing(Id) }

#[derive(Clone, Copy, Debug)]
pub struct Intercept { pub frac: Fixed, pub kind: InterceptKind }

/// §1.1 side of a map line: 0 front, 1 back.
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line, v1: Vertex) -> i32 {
    if l.dx == 0 {
        if x <= v1.x { return (l.dy > 0) as i32; }
        return (l.dy < 0) as i32;
    }
    if l.dy == 0 {
        if y <= v1.y { return (l.dx < 0) as i32; }
        return (l.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(v1.x);
    let dy = y.wrapping_sub(v1.y);
    let left = fmul(l.dy >> FRACBITS, dx);
    let right = fmul(dy, l.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

/// §1.2 side of a trace / divline.
pub fn point_on_divline_side(x: Fixed, y: Fixed, line: &Divline) -> i32 {
    if line.dx == 0 {
        if x <= line.x { return (line.dy > 0) as i32; }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y { return (line.dx < 0) as i32; }
        return (line.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(line.x);
    let dy = y.wrapping_sub(line.y);
    if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((line.dy ^ dx) as u32) & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fmul(line.dy >> 8, dx >> 8);
    let right = fmul(dy >> 8, line.dx >> 8);
    if right < left { 0 } else { 1 }
}

/// §1.4 crossing fraction of v1 (trace) by v2
pub fn intercept_vector(v2: &Divline, v1: &Divline) -> Fixed {
    let den = fmul(v1.dy >> 8, v2.dx).wrapping_sub(fmul(v1.dx >> 8, v2.dy));
    if den == 0 { return 0; }
    let num = fmul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fmul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fdiv(num, den)
}

/// Box on line side (used by position check). Returns 0, 1 or -1 (crosses).
pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line, v1: Vertex) -> i32 {
    let (p1, p2);
    match ld.slopetype {
        Slope::Horizontal => {
            let mut a = (tmbox[BOXTOP] > v1.y) as i32;
            let mut b = (tmbox[BOXBOTTOM] > v1.y) as i32;
            if ld.dx < 0 { a ^= 1; b ^= 1; }
            p1 = a; p2 = b;
        }
        Slope::Vertical => {
            let mut a = (tmbox[BOXRIGHT] < v1.x) as i32;
            let mut b = (tmbox[BOXLEFT] < v1.x) as i32;
            if ld.dy < 0 { a ^= 1; b ^= 1; }
            p1 = a; p2 = b;
        }
        Slope::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld, v1);
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld, v1);
        }
        Slope::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld, v1);
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld, v1);
        }
    }
    if p1 == p2 { p1 } else { -1 }
}

impl Game {
    pub fn line_v1(&self, l: usize) -> Vertex { self.level.m.vertexes[self.level.m.lines[l].v1] }

    pub fn line_side(&self, x: Fixed, y: Fixed, l: usize) -> i32 {
        let line = &self.level.m.lines[l];
        point_on_line_side(x, y, line, self.level.m.vertexes[line.v1])
    }

    pub fn make_divline(&self, l: usize) -> Divline {
        let line = &self.level.m.lines[l];
        let v = self.level.m.vertexes[line.v1];
        Divline { x: v.x, y: v.y, dx: line.dx, dy: line.dy }
    }

    /// §1.5 opening of a line. Lines without a back side keep the last opening (openrange 0).
    pub fn line_opening(&mut self, l: usize) {
        let line = &self.level.m.lines[l];
        if line.sidenum[1] == -1 {
            self.g.openrange = 0;
            return;
        }
        let front = &self.level.m.sectors[line.frontsector];
        let back = &self.level.m.sectors[line.backsector.unwrap()];
        self.g.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.g.openbottom = front.floorheight;
            self.g.lowfloor = back.floorheight;
        } else {
            self.g.openbottom = back.floorheight;
            self.g.lowfloor = front.floorheight;
        }
        self.g.openrange = self.g.opentop.wrapping_sub(self.g.openbottom);
    }

    /// §1.3 subsector of a point.
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        let m = &self.level.m;
        if m.nodes.is_empty() { return 0; }
        let mut nodenum = m.nodes.len() - 1;
        loop {
            let node = &m.nodes[nodenum];
            let side = node_point_side(x, y, node);
            let c = node.children[side as usize];
            if c & 0x8000 != 0 { return (c & 0x7fff) as usize; }
            nodenum = c as usize;
        }
    }

    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize { self.level.m.subsectors[self.point_in_subsector(x, y)].sector }

    pub fn block_cell(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let m = &self.level.m;
        let bx = (x.wrapping_sub(m.bmaporgx)) >> 23;
        let by = (y.wrapping_sub(m.bmaporgy)) >> 23;
        self.cell_index(bx, by)
    }
    pub fn cell_index(&self, bx: i32, by: i32) -> Option<usize> {
        let m = &self.level.m;
        if bx >= 0 && by >= 0 && bx < m.bmapwidth && by < m.bmapheight {
            let n = (by * m.bmapwidth + bx) as usize;
            if n < m.blocklinks.len() { Some(n) } else { None }
        } else { None }
    }

    /// §2 unlink an object from its sector and cell lists.
    pub fn unset_thing_position(&mut self, id: Id) {
        let (flags, snext, sprev, bnext, bprev, x, y, ss) = {
            let t = &self.level.mobjs[id];
            (t.flags, t.snext, t.sprev, t.bnext, t.bprev, t.x, t.y, t.subsector)
        };
        if flags & crate::data::tables::MF_NOT_IN_SECTOR_LIST == 0 {
            if snext != NONE { self.level.mobjs[snext].sprev = sprev; }
            if sprev != NONE { self.level.mobjs[sprev].snext = snext; }
            else {
                let sec = self.level.m.subsectors[ss].sector;
                self.level.m.sectors[sec].thinglist = snext;
            }
        }
        if flags & crate::data::tables::MF_NOT_IN_BLOCKMAP == 0 {
            if bnext != NONE { self.level.mobjs[bnext].bprev = bprev; }
            if bprev != NONE { self.level.mobjs[bprev].bnext = bnext; }
            else if let Some(c) = self.block_cell(x, y) {
                self.level.m.blocklinks[c] = bnext;
            }
        }
    }

    pub fn set_thing_position(&mut self, id: Id) {
        let (x, y, flags) = { let t = &self.level.mobjs[id]; (t.x, t.y, t.flags) };
        let ss = self.point_in_subsector(x, y);
        self.level.mobjs[id].subsector = ss;
        if flags & crate::data::tables::MF_NOT_IN_SECTOR_LIST == 0 {
            let sec = self.level.m.subsectors[ss].sector;
            let head = self.level.m.sectors[sec].thinglist;
            self.level.mobjs[id].sprev = NONE;
            self.level.mobjs[id].snext = head;
            if head != NONE { self.level.mobjs[head].sprev = id; }
            self.level.m.sectors[sec].thinglist = id;
        }
        if flags & crate::data::tables::MF_NOT_IN_BLOCKMAP == 0 {
            if let Some(c) = self.block_cell(x, y) {
                let head = self.level.m.blocklinks[c];
                self.level.mobjs[id].bprev = NONE;
                self.level.mobjs[id].bnext = head;
                if head != NONE { self.level.mobjs[head].bprev = id; }
                self.level.m.blocklinks[c] = id;
            } else {
                self.level.mobjs[id].bnext = NONE;
                self.level.mobjs[id].bprev = NONE;
            }
        }
    }

    /// Lines of a cell, in list order, including the leading entry. Each line at most once per validcount.
    pub fn block_lines(&mut self, bx: i32, by: i32) -> Vec<usize> {
        let m = &self.level.m;
        let mut out = Vec::new();
        if bx < 0 || by < 0 || bx >= m.bmapwidth || by >= m.bmapheight { return out; }
        let offset = m.blockmap[4 + (by * m.bmapwidth + bx) as usize] as u16 as usize;
        let mut i = offset;
        while i < m.blockmap.len() && m.blockmap[i] != -1 {
            let ln = m.blockmap[i] as u16 as usize;
            i += 1;
            if ln >= m.lines.len() { continue; }
            out.push(ln);
        }
        let vc = self.g.validcount;
        out.retain(|&ln| { let l = &mut self.level.m.lines[ln]; if l.validcount == vc { false } else { l.validcount = vc; true } });
        out
    }

    /// Visit objects of a cell with the "next looked up after" semantics. f returns false to stop.
    pub fn block_things<F: FnMut(&mut Game, Id) -> bool>(&mut self, bx: i32, by: i32, mut f: F) -> bool {
        let Some(c) = self.cell_index(bx, by) else { return true };
        let mut id = self.level.m.blocklinks[c];
        while id != NONE {
            if !f(self, id) { return false; }
            id = self.level.mobjs[id].bnext;
        }
        true
    }

    /// §7 trace. Returns the intercepts sorted for handing over; the caller walks them.
    pub fn path_traverse(&mut self, mut x1: Fixed, mut y1: Fixed, x2: Fixed, y2: Fixed, add_things: bool) -> (Divline, Vec<Intercept>) {
        self.g.validcount = self.g.validcount.wrapping_add(1);
        let mut intercepts: Vec<Intercept> = Vec::new();
        let orgx = self.level.m.bmaporgx;
        let orgy = self.level.m.bmaporgy;
        if (x1.wrapping_sub(orgx)) & ((128 << 16) - 1) == 0 { x1 = x1.wrapping_add(FRACUNIT); }
        if (y1.wrapping_sub(orgy)) & ((128 << 16) - 1) == 0 { y1 = y1.wrapping_add(FRACUNIT); }
        let trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(orgx);
        let y1 = y1.wrapping_sub(orgy);
        let xt1 = x1 >> 23;
        let yt1 = y1 >> 23;
        let x2 = x2.wrapping_sub(orgx);
        let y2 = y2.wrapping_sub(orgy);
        let xt2 = x2 >> 23;
        let yt2 = y2 >> 23;
        let (mapxstep, partial, ystep);
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fdiv(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fdiv(y2.wrapping_sub(y1), (x2.wrapping_sub(x1)).wrapping_abs());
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
            xstep = fdiv(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fdiv(x2.wrapping_sub(x1), (y2.wrapping_sub(y1)).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fmul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        let mut count = 0usize;
        for _ in 0..64 {
            // lines
            for ln in self.block_lines(mapx, mapy) {
                self.add_line_intercept(&trace, ln, &mut intercepts, &mut count);
            }
            if add_things {
                let mut ids = Vec::new();
                self.block_things(mapx, mapy, |_, id| { ids.push(id); true });
                for id in ids { self.add_thing_intercept(&trace, id, &mut intercepts, &mut count); }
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
        // stable sort by frac (earliest found first on ties); drop > 1.0 at handing over
        let mut sorted: Vec<Intercept> = Vec::with_capacity(intercepts.len());
        let mut used = vec![false; intercepts.len()];
        loop {
            let mut best: Option<usize> = None;
            let mut dist = i32::MAX;
            for (i, ic) in intercepts.iter().enumerate() {
                if !used[i] && ic.frac < dist { dist = ic.frac; best = Some(i); }
            }
            let Some(b) = best else { break };
            if dist > FRACUNIT { break; }
            used[b] = true;
            sorted.push(intercepts[b]);
        }
        (trace, sorted)
    }

    fn add_line_intercept(&mut self, trace: &Divline, ln: usize, out: &mut Vec<Intercept>, count: &mut usize) {
        let line = &self.level.m.lines[ln];
        let v1 = self.level.m.vertexes[line.v1];
        let v2 = self.level.m.vertexes[line.v2];
        let (s1, s2);
        if trace.dx > FRACUNIT * 16 || trace.dy > FRACUNIT * 16 || trace.dx < -FRACUNIT * 16 || trace.dy < -FRACUNIT * 16 {
            s1 = point_on_divline_side(v1.x, v1.y, trace);
            s2 = point_on_divline_side(v2.x, v2.y, trace);
        } else {
            s1 = point_on_line_side(trace.x, trace.y, line, v1);
            s2 = point_on_line_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), line, v1);
        }
        if s1 == s2 { return; }
        let dl = Divline { x: v1.x, y: v1.y, dx: line.dx, dy: line.dy };
        let frac = intercept_vector(trace, &dl);
        if frac < 0 { return; }
        out.push(Intercept { frac, kind: InterceptKind::Line(ln) });
        *count += 1;
        self.intercept_overflow(*count, 1, frac);
    }

    fn add_thing_intercept(&mut self, trace: &Divline, id: Id, out: &mut Vec<Intercept>, count: &mut usize) {
        let t = &self.level.mobjs[id];
        let tracepositive = (trace.dx ^ trace.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = t.x.wrapping_sub(t.radius); y1 = t.y.wrapping_add(t.radius);
            x2 = t.x.wrapping_add(t.radius); y2 = t.y.wrapping_sub(t.radius);
        } else {
            x1 = t.x.wrapping_sub(t.radius); y1 = t.y.wrapping_sub(t.radius);
            x2 = t.x.wrapping_add(t.radius); y2 = t.y.wrapping_add(t.radius);
        }
        let s1 = point_on_divline_side(x1, y1, trace);
        let s2 = point_on_divline_side(x2, y2, trace);
        if s1 == s2 { return; }
        let dl = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = intercept_vector(trace, &dl);
        if frac < 0 { return; }
        out.push(Intercept { frac, kind: InterceptKind::Thing(id) });
        *count += 1;
        self.intercept_overflow(*count, 0, frac);
    }

    /// §14.2 more than 130 crossings.
    fn intercept_overflow(&mut self, n: usize, kind: i32, frac: Fixed) {
        if n < 131 { return; }
        let low = (frac & 0xffff) as i16;
        let high = ((frac as u32) >> 16) as i16;
        match n {
            131 => self.g.openbottom = kind,
            143 => self.g.bulletslope = kind,
            145 => {
                if let Some(s) = self.player_starts[0].as_mut() { s.angle = low; s.kind = high; s.options = kind as i16; }
                if let Some(s) = self.player_starts[1].as_mut() { s.x = 0; }
            }
            146 => {
                if let Some(s) = self.player_starts[1].as_mut() { s.kind = low; s.options = high; }
                if let Some(s) = self.player_starts[2].as_mut() { s.x = kind as i16; s.y = 0; }
            }
            147 => {
                if let Some(s) = self.player_starts[2].as_mut() { s.options = low; }
                if let Some(s) = self.player_starts[3].as_mut() { s.x = high; s.y = kind as i16; s.angle = 0; }
            }
            148 => self.level.m.bmapwidth = kind,
            149 => { self.level.m.bmaporgx = frac; self.level.m.bmaporgy = kind; }
            150 => self.level.m.bmapheight = frac,
            _ => {}
        }
    }
}

/// Node side test: §1.3 (divline test with the products of §1.1).
pub fn node_point_side(x: Fixed, y: Fixed, node: &Node) -> i32 {
    if node.dx == 0 {
        if x <= node.x { return (node.dy > 0) as i32; }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        if y <= node.y { return (node.dx < 0) as i32; }
        return (node.dx > 0) as i32;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 { return 1; }
        return 0;
    }
    let left = fmul(node.dy >> FRACBITS, dx);
    let right = fmul(dy, node.dx >> FRACBITS);
    if right < left { 0 } else { 1 }
}
