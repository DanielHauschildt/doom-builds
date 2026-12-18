//! The variant's route (VARIANT §1, §2.3, §2.5, §4).
use super::*;
use super::maputl::*;
use std::collections::BinaryHeap;
use std::cmp::Reverse;

const DIAG: Fixed = 1482910;
const UNIT16: Fixed = 16 * FRACUNIT;
/// east, north-east, north, north-west, west, south-west, south, south-east
const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

struct LineGrid {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    cells: Vec<Vec<u32>>,
    stamp: Vec<u32>,
    cur: u32,
}

impl LineGrid {
    fn new(lines: &[level::Line]) -> LineGrid {
        let mut minx = i32::MAX; let mut miny = i32::MAX; let mut maxx = i32::MIN; let mut maxy = i32::MIN;
        for l in lines {
            minx = minx.min(l.bbox[BOXLEFT]); maxx = maxx.max(l.bbox[BOXRIGHT]);
            miny = miny.min(l.bbox[BOXBOTTOM]); maxy = maxy.max(l.bbox[BOXTOP]);
        }
        if lines.is_empty() { minx = 0; miny = 0; maxx = 0; maxy = 0; }
        let x0 = (minx >> 23) - 1;
        let y0 = (miny >> 23) - 1;
        let w = (maxx >> 23) - x0 + 2;
        let h = (maxy >> 23) - y0 + 2;
        let mut cells = vec![Vec::new(); (w * h) as usize];
        for (i, l) in lines.iter().enumerate() {
            for cy in (l.bbox[BOXBOTTOM] >> 23)..=(l.bbox[BOXTOP] >> 23) {
                for cx in (l.bbox[BOXLEFT] >> 23)..=(l.bbox[BOXRIGHT] >> 23) {
                    cells[((cy - y0) * w + (cx - x0)) as usize].push(i as u32);
                }
            }
        }
        LineGrid { x0, y0, w, h, cells, stamp: vec![0; lines.len()], cur: 0 }
    }
    /// Lines whose cells overlap the box (each once, in increasing number).
    fn query(&mut self, b: &[Fixed; 4], out: &mut Vec<usize>) {
        out.clear();
        self.cur += 1;
        // lines are in every cell their box covers, so the cells the query box covers suffice
        let cx1 = (b[BOXLEFT] >> 23).max(self.x0);
        let cx2 = (b[BOXRIGHT] >> 23).min(self.x0 + self.w - 1);
        let cy1 = (b[BOXBOTTOM] >> 23).max(self.y0);
        let cy2 = (b[BOXTOP] >> 23).min(self.y0 + self.h - 1);
        for cy in cy1..=cy2 {
            for cx in cx1..=cx2 {
                for &li in &self.cells[((cy - self.y0) * self.w + (cx - self.x0)) as usize] {
                    if self.stamp[li as usize] != self.cur {
                        self.stamp[li as usize] = self.cur;
                        out.push(li as usize);
                    }
                }
            }
        }
        out.sort_unstable();
    }
}

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    cost: i32,
    dir: usize,
    teleport: bool,
}

fn blocking(l: &level::Line) -> bool { l.backsector.is_none() || l.sidenum[1] == -1 || l.flags & level::ML_BLOCKING != 0 }

fn crosses(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, l: &level::Line) -> bool {
    let way = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
    let s1 = point_on_divline_side(l.v1.x, l.v1.y, &way);
    let s2 = point_on_divline_side(l.v2.x, l.v2.y, &way);
    if s1 == s2 { return false; }
    point_on_line_side(x1, y1, l) != point_on_line_side(x2, y2, l)
}

fn sbox(cx: Fixed, cy: Fixed, r: Fixed) -> [Fixed; 4] {
    let mut b = [0; 4];
    b[BOXTOP] = cy.wrapping_add(r); b[BOXBOTTOM] = cy.wrapping_sub(r);
    b[BOXLEFT] = cx.wrapping_sub(r); b[BOXRIGHT] = cx.wrapping_add(r);
    b
}

impl Route {
    /// Index of the piece for position s, going forward (start <= s < end; last piece at L).
    pub fn piece_at(&self, s: Fixed) -> Option<usize> {
        let n = self.lens.len();
        if n == 0 { return None; }
        // binary search: last piece with start <= s
        let mut lo = 0usize; let mut hi = n;
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.starts[mid] <= s { lo = mid; } else { hi = mid; }
        }
        Some(lo)
    }
    /// The piece used when going backward from s (start < s <= end).
    pub fn piece_back(&self, s: Fixed) -> Option<usize> {
        let n = self.lens.len();
        if n == 0 { return None; }
        let mut lo = 0usize; let mut hi = n;
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.starts[mid] < s { lo = mid; } else { hi = mid; }
        }
        Some(lo)
    }
    pub fn point_in_piece(&self, i: usize, d: Fixed) -> (Fixed, Fixed) {
        let (x, y) = self.points[i];
        if i == 0 && self.first_special {
            let a = self.angles[0];
            return (x.wrapping_add(fmul(d, cos_a(a))), y.wrapping_add(fmul(d, sin_a(a))));
        }
        let (px, py) = self.points[i + 1];
        let sx = (px - x).signum();
        let sy = (py - y).signum();
        if sx != 0 && sy != 0 {
            let v = fmul(d, 46341);
            (x.wrapping_add(sx * v), y.wrapping_add(sy * v))
        } else {
            (x.wrapping_add(sx * d), y.wrapping_add(sy * d))
        }
    }
    pub fn point_at(&self, s: Fixed) -> (Fixed, Fixed) {
        if self.lens.is_empty() { return self.points.first().copied().unwrap_or((0, 0)); }
        if s >= self.length { return *self.points.last().unwrap(); }
        let i = self.piece_at(s.max(0)).unwrap();
        self.point_in_piece(i, s.max(0) - self.starts[i])
    }
    pub fn piece_angle(&self, s: Fixed) -> Angle {
        match self.piece_at(s) { Some(i) => self.angles[i], None => 0 }
    }
    /// Whether (cx, cy) is within r in x and y of some point of the route (exact, per piece).
    pub fn near(&self, cx: Fixed, cy: Fixed, r: Fixed) -> bool {
        self.nearest(cx, cy, r, false).is_some()
    }
    /// The interval [lo, hi] of d in piece i where |coord(d) - c| <= r, coord monotone in d.
    fn interval(&self, i: usize, c: Fixed, r: Fixed, axis: usize) -> Option<(Fixed, Fixed)> {
        let len = self.lens[i];
        // d ranges over [0, len) for pieces, plus the end point handled separately
        let maxd = len - 1;
        if maxd < 0 { return None; }
        let f = |d: Fixed| -> i64 { let p = self.point_in_piece(i, d); (if axis == 0 { p.0 } else { p.1 }) as i64 };
        let a = f(0); let b = f(maxd);
        let inc = b >= a;
        let lo_v = c as i64 - r as i64; let hi_v = c as i64 + r as i64;
        let ok = |v: i64| v >= lo_v && v <= hi_v;
        if a == b { return if ok(a) { Some((0, maxd)) } else { None }; }
        // g(d) monotone non-decreasing version
        let g = |d: Fixed| if inc { f(d) } else { -f(d) };
        let (glo, ghi) = if inc { (lo_v, hi_v) } else { (-hi_v, -lo_v) };
        // first d with g(d) >= glo
        let first = { let (mut l, mut h) = (0i64, maxd as i64 + 1); while l < h { let m = (l + h) / 2; if g(m as i32) >= glo { h = m; } else { l = m + 1; } } l };
        // last d with g(d) <= ghi
        let last = { let (mut l, mut h) = (-1i64, maxd as i64); while l < h { let m = (l + h + 1) / 2; if g(m as i32) <= ghi { l = m; } else { h = m - 1; } } l };
        if first > last || first > maxd as i64 || last < 0 { return None; }
        Some((first as i32, last as i32))
    }
    /// The route position of a point within r (x and y) of (cx, cy).  With `best`, the one nearest by
    /// the larger of the x and y differences (of equal ones the lower position, approximately);
    /// otherwise any (the first found).
    pub fn nearest(&self, cx: Fixed, cy: Fixed, r: Fixed, best: bool) -> Option<Fixed> {
        if self.points.is_empty() { return None; }
        let mut found: Option<(i64, Fixed)> = None;
        for i in 0..self.lens.len() {
            let bb = &self.bboxes[i];
            if (cx as i64) < bb.0 as i64 - r as i64 || (cx as i64) > bb.2 as i64 + r as i64 || (cy as i64) < bb.1 as i64 - r as i64 || (cy as i64) > bb.3 as i64 + r as i64 { continue; }
            let ix = match self.interval(i, cx, r, 0) { Some(v) => v, None => continue };
            let iy = match self.interval(i, cy, r, 1) { Some(v) => v, None => continue };
            let lo = ix.0.max(iy.0); let hi = ix.1.min(iy.1);
            if lo > hi { continue; }
            if !best { return Some(self.starts[i] + lo); }
            // search the minimum of the larger difference in [lo, hi]: sample then refine
            let cheb = |d: Fixed| { let p = self.point_in_piece(i, d); ((p.0 as i64 - cx as i64).abs()).max((p.1 as i64 - cy as i64).abs()) };
            let mut bd = lo; let mut bv = cheb(lo);
            let steps = 16;
            for k in 1..=steps {
                let d = lo + ((hi as i64 - lo as i64) * k / steps) as i32;
                let v = cheb(d);
                if v < bv { bv = v; bd = d; }
            }
            // ternary refine around bd
            let span = ((hi as i64 - lo as i64) / steps + 1) as i32;
            let (mut a, mut b) = ((bd - span).max(lo), (bd + span).min(hi));
            while b - a > 2 {
                let m1 = a + (b - a) / 3; let m2 = b - (b - a) / 3;
                if cheb(m1) <= cheb(m2) { b = m2; } else { a = m1; }
            }
            for d in a..=b { let v = cheb(d); if v < bv || (v == bv && d < bd) { bv = v; bd = d; } }
            let pos = self.starts[i] + bd;
            if found.map(|(fv, fp)| bv < fv || (bv == fv && pos < fp)).unwrap_or(true) { found = Some((bv, pos)); }
        }
        // the last point
        let (lx, ly) = *self.points.last().unwrap();
        let v = ((lx as i64 - cx as i64).abs()).max((ly as i64 - cy as i64).abs());
        if v <= r as i64 {
            if !best && found.is_none() { return Some(self.length); }
            if found.map(|(fv, _)| v < fv).unwrap_or(true) { found = Some((v, self.length)); }
        }
        found.map(|f| f.1)
    }

    pub fn build(points: Vec<(Fixed, Fixed)>, first_special: bool, leads: i32) -> Route {
        Route::build_sized(points, first_special, leads, 20)
    }
    pub fn build_sized(points: Vec<(Fixed, Fixed)>, first_special: bool, leads: i32, sh: i32) -> Route {
        let (unit, diag) = if sh == 20 { (UNIT16, DIAG) } else { (UNIT16 >> (20 - sh), DIAG >> (20 - sh)) };
        let mut r = Route { points, leads, valid: true, first_special, ..Default::default() };
        let mut s: Fixed = 0;
        for i in 0..r.points.len().saturating_sub(1) {
            let (x1, y1) = r.points[i];
            let (x2, y2) = r.points[i + 1];
            let (len, ang) = if i == 0 && first_special {
                (approx_distance(x2.wrapping_sub(x1), y2.wrapping_sub(y1)), point_to_angle2(x1, y1, x2, y2))
            } else {
                let sx = (x2 - x1).signum(); let sy = (y2 - y1).signum();
                let k = DIRS.iter().position(|&d| d == (sx, sy)).unwrap_or(0);
                (if sx != 0 && sy != 0 { diag } else { unit }, (ANG45).wrapping_mul(k as u32))
            };
            r.starts.push(s);
            r.lens.push(len);
            r.angles.push(ang);
            r.bboxes.push((x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2)));
            s = s.wrapping_add(len);
        }
        r.length = s;
        r
    }
}

impl Game {
    /// VARIANT §1: make the route for player p from its body's place.
    pub fn make_route(&mut self, p: usize) {
        let mo = match self.players[p].mo { Some(m) => m, None => return };
        let (px, py) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let mut grid = LineGrid::new(&self.lv.lines);
        // VARIANT §1.1 uses squares of 16 units (shift 20); changed maps may use a route of their own with 8 (shift 19)
        let sh: i32 = if self.fine_route_map() { 19 } else { 20 };
        let half: Fixed = 1 << (sh - 1);
        let ksh = 20 - sh;
        // square bounds
        let mut minx = i32::MAX; let mut miny = i32::MAX; let mut maxx = i32::MIN; let mut maxy = i32::MIN;
        for v in &self.lv.vertexes { minx = minx.min(v.x); miny = miny.min(v.y); maxx = maxx.max(v.x); maxy = maxy.max(v.y); }
        minx = minx.min(px); maxx = maxx.max(px); miny = miny.min(py); maxy = maxy.max(py);
        let sx0 = (minx >> sh) - 3; let sy0 = (miny >> sh) - 3;
        let w = ((maxx >> sh) - sx0 + 4) as usize; let h = ((maxy >> sh) - sy0 + 4) as usize;
        let n = w * h;
        let idx = |sx: i32, sy: i32| -> Option<usize> {
            let (a, b) = (sx - sx0, sy - sy0);
            if a < 0 || b < 0 || a as usize >= w || b as usize >= h { None } else { Some(b as usize * w + a as usize) }
        };
        let center = |i: usize| -> (Fixed, Fixed) {
            let sx = (i % w) as i32 + sx0; let sy = (i / w) as i32 + sy0;
            ((sx << sh) + half, (sy << sh) + half)
        };
        let start = idx(px >> sh, py >> sh).unwrap();
        let mut open: Vec<i8> = vec![-1; n];
        open[start] = 1;
        let mut tmp = Vec::new();
        let mut is_open = |g: &Game, grid: &mut LineGrid, tmp: &mut Vec<usize>, open: &mut Vec<i8>, i: usize| -> bool {
            if open[i] >= 0 { return open[i] == 1; }
            let (cx, cy) = center(i);
            let b = sbox(cx, cy, 16 * FRACUNIT);
            grid.query(&b, tmp);
            let mut o = true;
            for &li in tmp.iter() {
                let l = &g.lv.lines[li];
                if blocking(l) && box_touches_line(&b, l) { o = false; break; }
            }
            open[i] = o as i8;
            o
        };
        let mut floor_cache: Vec<Fixed> = vec![i32::MIN; n];
        let mut floor_at = |g: &Game, i: usize| -> Fixed {
            if floor_cache[i] == i32::MIN {
                let (cx, cy) = center(i);
                let s = g.sector_at(cx, cy);
                floor_cache[i] = g.lv.sectors[s].floorheight;
                if floor_cache[i] == i32::MIN { floor_cache[i] = i32::MIN + 1; }
            }
            floor_cache[i]
        };
        // teleport destinations per line, cached
        let mut tele_cache: std::collections::HashMap<usize, Option<(Fixed, Fixed)>> = Default::default();
        // forward search
        let mut edges: Vec<Option<Vec<Edge>>> = vec![None; n];
        let mut dist: Vec<i32> = vec![i32::MAX; n];
        let mut heap = BinaryHeap::new();
        dist[start] = 0;
        heap.push(Reverse((0i32, start)));
        let mut order: Vec<usize> = Vec::new();
        while let Some(Reverse((d, i))) = heap.pop() {
            if d != dist[i] { continue; }
            order.push(i);
            // compute steps of square i
            let mut es = Vec::new();
            let (cx, cy) = center(i);
            let sx = (i % w) as i32 + sx0; let sy = (i / w) as i32 + sy0;
            let f0 = floor_at(self, i);
            for (k, &(dx, dy)) in DIRS.iter().enumerate() {
                let j = match idx(sx + dx, sy + dy) { Some(j) => j, None => continue };
                let (nx, ny) = center(j);
                let diag = dx != 0 && dy != 0;
                let cost0 = if diag { 23 >> ksh } else { 16 >> ksh };
                // lines near the way
                let mut b = [0; 4];
                b[BOXTOP] = cy.max(ny) + FRACUNIT; b[BOXBOTTOM] = cy.min(ny) - FRACUNIT;
                b[BOXLEFT] = cx.min(nx) - FRACUNIT; b[BOXRIGHT] = cx.max(nx) + FRACUNIT;
                grid.query(&b, &mut tmp);
                let mut blocked = false;
                let mut tele: Option<usize> = None;
                for &li in tmp.iter() {
                    let l = &self.lv.lines[li];
                    if !crosses(cx, cy, nx, ny, l) { continue; }
                    if blocking(l) { blocked = true; break; }
                    if (l.special == 39 || l.special == 97) && tele.is_none() && point_on_line_side(cx, cy, l) == 0 {
                        let dest = *tele_cache.entry(li).or_insert_with(|| self.teleport_dest(li).map(|m| (self.mobjs[m].x, self.mobjs[m].y)));
                        if dest.is_some() { tele = Some(li); }
                    }
                }
                if blocked { continue; }
                if let Some(li) = tele {
                    let (tx, ty) = tele_cache[&li].unwrap();
                    if let Some(t) = idx(tx >> sh, ty >> sh) {
                        open[t] = 1;
                        es.push(Edge { to: t, cost: cost0, dir: k, teleport: true });
                    }
                    continue;
                }
                if !is_open(self, &mut grid, &mut tmp, &mut open, j) { continue; }
                if diag {
                    let a = idx(sx + dx, sy).unwrap_or(j); let c = idx(sx, sy + dy).unwrap_or(j);
                    if !is_open(self, &mut grid, &mut tmp, &mut open, a) || !is_open(self, &mut grid, &mut tmp, &mut open, c) { continue; }
                }
                let f1 = floor_at(self, j);
                let extra = if (f1 as i64 - f0 as i64) > 69 * FRACUNIT as i64 { 1024 } else { 0 };
                es.push(Edge { to: j, cost: cost0 + extra, dir: k, teleport: false });
            }
            for e in &es {
                let nd = d + e.cost;
                if nd < dist[e.to] { dist[e.to] = nd; heap.push(Reverse((nd, e.to))); }
            }
            edges[i] = Some(es);
        }
        // goal
        let mut exits = Vec::new(); let mut secrets = Vec::new();
        for &i in &order {
            if !is_open(self, &mut grid, &mut tmp, &mut open, i) { continue; }
            let (cx, cy) = center(i);
            let b = sbox(cx, cy, 32 * FRACUNIT);
            grid.query(&b, &mut tmp);
            let mut ex = false; let mut se = false;
            for &li in tmp.iter() {
                let l = &self.lv.lines[li];
                let sp = l.special;
                if sp == 11 || sp == 52 || sp == 51 || sp == 124 {
                    if box_touches_line(&b, l) {
                        if sp == 11 || sp == 52 { ex = true; } else { se = true; }
                    }
                }
            }
            let sec = self.sector_at(cx, cy);
            // a sector special 11 counts as exit; there's no sector special for secret exits
            if self.lv.sectors[sec].special == 11 { ex = true; }
            if ex { exits.push(i); }
            if se { secrets.push(i); }
        }
        let (goal, leads) = if !exits.is_empty() { (exits, 1) } else if !secrets.is_empty() { (secrets, 2) } else {
            let mut best = start;
            for &i in &order {
                let (bx, by) = (best % w, best / w); let (ix, iy) = (i % w, i / w);
                if dist[i] > dist[best] || (dist[i] == dist[best] && (iy < by || (iy == by && ix < bx))) { best = i; }
            }
            (vec![best], 0)
        };
        // backward costs
        let mut rev: Vec<Vec<(usize, i32)>> = vec![Vec::new(); n];
        for &i in &order {
            if let Some(es) = &edges[i] { for e in es { rev[e.to].push((i, e.cost)); } }
        }
        let mut cost: Vec<i32> = vec![i32::MAX; n];
        let mut in_goal = vec![false; n];
        let mut heap = BinaryHeap::new();
        for &g in &goal { cost[g] = 0; in_goal[g] = true; heap.push(Reverse((0i32, g))); }
        while let Some(Reverse((d, i))) = heap.pop() {
            if d != cost[i] { continue; }
            for &(j, c) in &rev[i] {
                if d + c < cost[j] { cost[j] = d + c; heap.push(Reverse((d + c, j))); }
            }
        }
        // walk
        let mut points = vec![(px, py)];
        let sc = center(start);
        let first_special = sc != (px, py);
        if first_special { points.push(sc); }
        let mut cur = start;
        let mut leads = leads;
        let mut guard = 0;
        while !in_goal[cur] && cost[cur] != i32::MAX {
            let es = edges[cur].as_ref().unwrap();
            let mut next = None;
            for e in es {
                if cost[e.to] != i32::MAX && e.cost + cost[e.to] == cost[cur] { next = Some(*e); break; }
            }
            let e = match next { Some(e) => e, None => break };
            if e.teleport {
                let (dx, dy) = DIRS[e.dir];
                let (cx, cy) = center(cur);
                points.push((cx + (dx << sh), cy + (dy << sh)));
                leads = 0;
                break;
            }
            cur = e.to;
            points.push(center(cur));
            guard += 1;
            if guard > n { break; }
        }
        let r = Route::build_sized(points, first_special, leads, sh);
        let pl = &mut self.players[p];
        pl.route = r;
        pl.rpos = 0;
        pl.rspeed = 0;
        pl.backward = false;
        pl.jumpheld = true;
        if p == self.displayplayer { self.ui.camera_snap = true; }
    }

    pub fn route_piece_angle(&self, p: usize) -> Angle {
        let pl = &self.players[p];
        pl.route.piece_angle(pl.rpos)
    }

    /// VARIANT §2.2 step 2.
    pub fn facing_angle(&self, p: usize) -> Angle {
        let pl = &self.players[p];
        let mo = pl.mo.unwrap();
        let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let s = if pl.backward { pl.rpos.wrapping_sub(64 * FRACUNIT) } else { pl.rpos.wrapping_add(64 * FRACUNIT) };
        let s = s.clamp(0, pl.route.length);
        let (tx, ty) = pl.route.point_at(s);
        if tx == x && ty == y { return self.mobjs[mo].angle; }
        point_to_angle2(x, y, tx, ty)
    }

    /// VARIANT §2.3.
    pub fn route_move(&mut self, p: usize, mo: Mid) {
        let tele_before = self.players[p].teleports;
        let l = self.players[p].route.length;
        let speed = self.players[p].rspeed.clamp(-30 * FRACUNIT, 30 * FRACUNIT);
        self.players[p].rspeed = speed;
        let aim = (self.players[p].rpos as i64 + speed as i64).clamp(0, l as i64) as Fixed;
        loop {
            let pos = self.players[p].rpos;
            if pos == aim { break; }
            let r = &self.players[p].route;
            let end = if aim > pos {
                let i = r.piece_at(pos).unwrap();
                let pe = r.starts[i] + r.lens[i];
                aim.min(pe).min(pos + 15 * FRACUNIT)
            } else {
                let i = r.piece_back(pos).unwrap();
                let ps = r.starts[i];
                aim.max(ps).max(pos - 15 * FRACUNIT)
            };
            let (x, y) = r.point_at(end);
            self.m.ignore_players = true;
            let ok = self.try_move(mo, x, y);
            self.m.ignore_players = false;
            if self.players[p].teleports != tele_before { return; }
            if self.mobjs[mo].removed { return; }
            if !ok {
                self.players[p].rspeed = 0;
                break;
            }
            self.players[p].rpos = end;
            if end == l && self.players[p].route.leads != 0 && self.players[p].mo == Some(mo) {
                if self.players[p].route.leads == 2 { self.secret_exit_level(); } else { self.exit_level(); }
            }
        }
        let pl = &mut self.players[p];
        if (pl.rpos == 0 && pl.rspeed < 0) || (pl.rpos == l && pl.rspeed > 0) { pl.rspeed = 0; }
        // slowing down
        if pl.cheats & CF_NOMOMENTUM != 0 { pl.rspeed = 0; return; }
        let m = &self.mobjs[mo];
        if m.z > m.floorz { return; }
        if pl.rspeed > -4096 && pl.rspeed < 4096 && pl.cmd.sidemove == 0 {
            pl.rspeed = 0;
            let s = self.mobjs[mo].state;
            if (super::mobj::S_PLAY_RUN1..super::mobj::S_PLAY_RUN1 + 4).contains(&s) {
                self.set_mobj_state(mo, super::mobj::S_PLAY);
            }
        } else {
            pl.rspeed = fmul(pl.rspeed, 0xE800);
        }
    }

    /// VARIANT §4: the target of player p, if any.
    pub fn find_target(&mut self, p: usize) -> Option<Mid> {
        let mo = self.players[p].mo?;
        if !self.players[p].route.valid { return None; }
        let (x, y) = (self.mobjs[mo].x, self.mobjs[mo].y);
        let facing = self.facing_angle(p);
        let mut best: Option<(i32, Mid)> = None;
        let deathmatch = self.deathmatch != 0;
        for t in 0..self.mobjs.len() {
            let m = &self.mobjs[t];
            if m.removed || t == mo { continue; }
            if m.flags & MF_SHOOTABLE == 0 || m.health <= 0 { continue; }
            if m.typ == MT_BARREL { continue; }
            if m.player.is_some() && !deathmatch { continue; }
            let d = approx_distance(m.x.wrapping_sub(x), m.y.wrapping_sub(y));
            if d > 1024 * FRACUNIT { continue; }
            if let Some((bd, _)) = best { if d >= bd { continue; } }
            let diff = point_to_angle2(x, y, m.x, m.y).wrapping_sub(facing);
            if !(diff < ANG90 || diff > 0u32.wrapping_sub(ANG90)) { continue; }
            let (mx, my) = (m.x, m.y);
            if !self.players[p].route.near(mx, my, 128 * FRACUNIT) { continue; }
            if !self.check_sight(mo, t) { continue; }
            best = Some((d, t));
        }
        best.map(|b| b.1)
    }

    /// Right before a player's aim: turn the body to its target, or to the facing angle.
    pub fn variant_aim(&mut self, body: Mid) {
        let p = match self.is_route_body(body) { Some(p) => p, None => return };
        let a = match self.find_target(p) {
            Some(t) => point_to_angle2(self.mobjs[body].x, self.mobjs[body].y, self.mobjs[t].x, self.mobjs[t].y),
            None => self.facing_angle(p),
        };
        self.mobjs[body].angle = a;
    }
}
