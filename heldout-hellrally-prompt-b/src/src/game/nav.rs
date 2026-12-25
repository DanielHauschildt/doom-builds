//! Course navigation: a grid over the map with a distance-to-finish field.
//! Used for race positions, AI steering, seeker rockets and pack placement.
use crate::level::{point_seg_dist, seg_intersect, Level, ML_BLOCKING};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub const CELL: f64 = 16.0;
pub const INF: f32 = f32::INFINITY;
pub const STEP_UP: f64 = 32.0;
pub const KART_HEIGHT: f64 = 40.0;
pub const KART_RADIUS: f64 = 20.0;

#[derive(Clone)]
pub struct Nav {
    pub x0: f64,
    pub y0: f64,
    pub w: i32,
    pub h: i32,
    pub valid: Vec<bool>,
    pub sector: Vec<u16>,
    pub clear: Vec<f32>,
    /// distance to the nearest drop-off edge on the high side
    pub ledge: Vec<f32>,
    /// highest floor under a kart standing at the cell centre (gaps narrower
    /// than a kart are rolled over, as in DOOM's own movement code)
    pub efloor: Vec<f32>,
    pub near_lift: Vec<bool>,
    /// for cells in front of a teleporter: a point just behind the line
    pub tele_aim: std::collections::HashMap<i32, (f64, f64)>,
    pub dist: Vec<f32>,
    pub next: Vec<i32>,
    pub tele_next: Vec<bool>,
    /// Route from start to finish following `next`.
    pub route: Vec<(f64, f64)>,
    pub route_len: f64,
    pub start_cell: i32,
}

#[derive(Clone, Copy)]
pub struct Teleport {
    pub line: usize,
    pub dest: (f64, f64, f64), // x, y, angle (radians)
}

#[derive(PartialEq)]
struct QE(f32, i32);
impl Eq for QE {}
impl Ord for QE {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal).then(o.1.cmp(&self.1))
    }
}
impl PartialOrd for QE {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Floor height range of a sector, accounting for lifts.
pub fn floor_range(lv: &Level, lifts: &[(usize, f64, f64)], s: usize) -> (f64, f64) {
    for &(ls, lo, hi) in lifts {
        if ls == s {
            return (lo, hi);
        }
    }
    let f = lv.sectors[s].floor;
    (f, f)
}

/// Can something walk across line `l` from sector `a` to sector `b` (with given lifts)?
pub fn line_passable(lv: &Level, lifts: &[(usize, f64, f64)], l: usize, from_front: bool) -> bool {
    let ln = &lv.lines[l];
    let Some(bk) = ln.back else { return false };
    if ln.flags & ML_BLOCKING != 0 {
        return false;
    }
    let (a, b) = if from_front { (ln.front, bk) } else { (bk, ln.front) };
    let (alo, ahi) = floor_range(lv, lifts, a);
    let (blo, bhi) = floor_range(lv, lifts, b);
    let _ = bhi;
    let top = lv.sectors[a].ceil.min(lv.sectors[b].ceil);
    let bottom_hi = alo.max(blo);
    if top - bottom_hi < KART_HEIGHT {
        return false;
    }
    // climb: lowest reachable target vs highest source
    if blo - ahi > STEP_UP {
        return false;
    }
    true
}

pub fn wall_line(lv: &Level, l: usize) -> bool {
    let ln = &lv.lines[l];
    let Some(bk) = ln.back else { return true };
    if ln.flags & ML_BLOCKING != 0 {
        return true;
    }
    let f = &lv.sectors[ln.front];
    let b = &lv.sectors[bk];
    f.ceil.min(b.ceil) - f.floor.max(b.floor) < KART_HEIGHT
}

impl Nav {
    pub fn idx(&self, cx: i32, cy: i32) -> Option<i32> {
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
            None
        } else {
            Some(cy * self.w + cx)
        }
    }
    pub fn cell_of(&self, x: f64, y: f64) -> Option<i32> {
        self.idx(((x - self.x0) / CELL).floor() as i32, ((y - self.y0) / CELL).floor() as i32)
    }
    pub fn center(&self, c: i32) -> (f64, f64) {
        let cx = c % self.w;
        let cy = c / self.w;
        (self.x0 + (cx as f64 + 0.5) * CELL, self.y0 + (cy as f64 + 0.5) * CELL)
    }

    /// Distance to finish at a point (nearest valid finite cell in a small neighbourhood).
    pub fn dist_at(&self, x: f64, y: f64) -> f32 {
        let Some(c) = self.cell_of(x, y) else { return INF };
        if self.dist[c as usize].is_finite() {
            return self.dist[c as usize];
        }
        let (cx, cy) = (c % self.w, c / self.w);
        let mut best = INF;
        for r in 1..=3 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if let Some(n) = self.idx(cx + dx, cy + dy) {
                        let d = self.dist[n as usize];
                        if d.is_finite() {
                            let extra = ((dx * dx + dy * dy) as f32).sqrt() * CELL as f32;
                            best = best.min(d + extra);
                        }
                    }
                }
            }
            if best.is_finite() {
                return best;
            }
        }
        INF
    }

    /// Smooth distance using bilinear interpolation of finite neighbours.
    pub fn dist_smooth(&self, x: f64, y: f64) -> f32 {
        let fx = (x - self.x0) / CELL - 0.5;
        let fy = (y - self.y0) / CELL - 0.5;
        let cx = fx.floor() as i32;
        let cy = fy.floor() as i32;
        let tx = (fx - cx as f64) as f32;
        let ty = (fy - cy as f64) as f32;
        let mut acc = 0.0f32;
        let mut wsum = 0.0f32;
        for (dx, dy, w) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
            if let Some(n) = self.idx(cx + dx, cy + dy) {
                let d = self.dist[n as usize];
                if d.is_finite() && w > 0.0 {
                    acc += d * w;
                    wsum += w;
                }
            }
        }
        if wsum > 0.05 {
            acc / wsum
        } else {
            self.dist_at(x, y)
        }
    }

    /// Point `ahead` map units further along the route from (x, y), following next pointers.
    /// Returns (point, crossed_teleport)
    pub fn lookahead(&self, x: f64, y: f64, ahead: f64) -> ((f64, f64), bool) {
        let Some(mut c) = self.cell_of(x, y) else { return ((x, y), false) };
        if !self.dist[c as usize].is_finite() {
            // find nearest finite cell
            let (cx, cy) = (c % self.w, c / self.w);
            let mut best = (INF, c);
            for dy in -3..=3 {
                for dx in -3..=3 {
                    if let Some(n) = self.idx(cx + dx, cy + dy) {
                        let d = self.dist[n as usize] + ((dx * dx + dy * dy) as f32).sqrt() * 16.0;
                        if d < best.0 {
                            best = (d, n);
                        }
                    }
                }
            }
            if !best.0.is_finite() {
                return ((x, y), false);
            }
            c = best.1;
        }
        let mut travelled = 0.0;
        let mut p = (x, y);
        for _ in 0..64 {
            if self.tele_next[c as usize] {
                let _n = self.next[c as usize];
                if let Some(&p) = self.tele_aim.get(&c) {
                    return (p, true);
                }
                return (self.center(c), true);
            }
            let n = self.next[c as usize];
            if n < 0 {
                return (self.center(c), false);
            }
            let q = self.center(n);
            travelled += ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt();
            p = q;
            c = n;
            if travelled >= ahead {
                break;
            }
        }
        (p, false)
    }

    /// Build the grid and the distance field.
    /// `finish_lines`: (line, front_only); `finish_points`: fallback points.
    pub fn build(lv: &Level, lifts: &[(usize, f64, f64)], teleports: &[Teleport], finish_lines: &[(usize, bool)], finish_points: &[(f64, f64)], hazard: &dyn Fn(usize) -> bool, start: (f64, f64), obstacles: &[(f64, f64, f64)]) -> Nav {
        Self::build_dir(lv, lifts, teleports, finish_lines, finish_points, hazard, start, obstacles, false)
    }

    /// `forward`: distances from the finish points outward (edges followed forwards).
    pub fn build_dir(lv: &Level, lifts: &[(usize, f64, f64)], teleports: &[Teleport], finish_lines: &[(usize, bool)], finish_points: &[(f64, f64)], hazard: &dyn Fn(usize) -> bool, start: (f64, f64), obstacles: &[(f64, f64, f64)], forward: bool) -> Nav {
        // cell centres sit at 16k+5 so they almost never fall exactly on the
        // (usually 8-aligned) map lines, where the side tests are ambiguous
        let x0 = (lv.bbox[0] / CELL).floor() * CELL - 32.0 - 3.0;
        let y0 = (lv.bbox[1] / CELL).floor() * CELL - 32.0 - 3.0;
        let w = ((lv.bbox[2] - x0 + 32.0) / CELL).ceil() as i32 + 1;
        let h = ((lv.bbox[3] - y0 + 32.0) / CELL).ceil() as i32 + 1;
        let n = (w * h) as usize;
        let mut nav = Nav { x0, y0, w, h, valid: vec![false; n], sector: vec![0; n], clear: vec![0.0; n], ledge: vec![64.0; n], efloor: vec![0.0; n], near_lift: vec![false; n], tele_aim: Default::default(), dist: vec![INF; n], next: vec![-1; n], tele_next: vec![false; n], route: Vec::new(), route_len: 0.0, start_cell: -1 };
        // validity and clearance
        for c in 0..n as i32 {
            let (x, y) = nav.center(c);
            let ss = lv.subsector_at(x, y);
            let sub = &lv.subsectors[ss];
            let mut inside = true;
            for s in sub.first..sub.first + sub.count {
                let sg = &lv.segs[s];
                let a = lv.verts[sg.v1];
                let b = lv.verts[sg.v2];
                if (x - a.x) * (b.y - a.y) - (y - a.y) * (b.x - a.x) < -0.01 {
                    inside = false;
                    break;
                }
            }
            if !inside {
                continue;
            }
            let sec = sub.sector;
            let s = &lv.sectors[sec];
            let (lo, _) = floor_range(lv, lifts, sec);
            if s.ceil - lo < KART_HEIGHT {
                continue;
            }
            let mut clear = 64.0f64;
            let mut ledge = 64.0f64;
            let is_lift = |q: usize| lifts.iter().any(|l| l.0 == q);
            lv.lines_in_box(x - 64.0, y - 64.0, x + 64.0, y + 64.0, |l| {
                let (lx, ly, dx, dy) = lv.line_vec(l);
                if wall_line(lv, l) {
                    let (d, _) = point_seg_dist(x, y, lx, ly, dx, dy);
                    clear = clear.min(d);
                    return;
                }
                // steps too high to climb act as walls from below and as
                // ledges (where a kart may fall off) from above
                let ln = &lv.lines[l];
                let bk = ln.back.unwrap();
                if is_lift(ln.front) || is_lift(bk) {
                    return;
                }
                let (mine, other) = if lv.line_side(l, x, y) == 0 { (ln.front, bk) } else { (bk, ln.front) };
                if mine != sec {
                    return;
                }
                let diff = lv.sectors[other].floor - lv.sectors[mine].floor;
                if diff > STEP_UP {
                    let (d, _) = point_seg_dist(x, y, lx, ly, dx, dy);
                    ledge = ledge.min(d + 12.0);
                } else if diff < -STEP_UP {
                    let (d, _) = point_seg_dist(x, y, lx, ly, dx, dy);
                    ledge = ledge.min(d);
                }
            });
            nav.ledge[c as usize] = ledge as f32;
            let mut ef = s.floor;
            let mut nl = is_lift(sec);
            lv.lines_in_box(x - KART_RADIUS, y - KART_RADIUS, x + KART_RADIUS, y + KART_RADIUS, |l| {
                let ln = &lv.lines[l];
                let Some(bk) = ln.back else { return };
                let (lx, ly, dx, dy) = lv.line_vec(l);
                if point_seg_dist(x, y, lx, ly, dx, dy).0 < KART_RADIUS - 2.0 {
                    ef = ef.max(lv.sectors[ln.front].floor).max(lv.sectors[bk].floor);
                    nl |= is_lift(ln.front) || is_lift(bk);
                }
            });
            nav.efloor[c as usize] = ef as f32;
            nav.near_lift[c as usize] = nl;
            for &(ox, oy, orad) in obstacles {
                let d = (ox - x).hypot(oy - y) - orad;
                if d < clear {
                    clear = d.max(0.0);
                }
            }
            nav.clear[c as usize] = clear as f32;
            nav.sector[c as usize] = sec as u16;
            if clear >= KART_RADIUS - 4.0 {
                nav.valid[c as usize] = true;
            }
        }
        // edge cost function (from a to b); None if impassable
        let edge = |nav: &Nav, a: i32, b: i32| -> Option<f32> { edge_cost(nav, lv, lifts, hazard, a, b) };
        // finish cells
        let mut heap = BinaryHeap::new();
        for c in 0..n as i32 {
            if !nav.valid[c as usize] {
                continue;
            }
            let (x, y) = nav.center(c);
            let mut fin = false;
            for &(l, front_only) in finish_lines {
                if super::near_line(lv, x, y, l, front_only) {
                    fin = true;
                }
            }
            for &(px, py) in finish_points {
                if (x - px).hypot(y - py) <= 40.0 {
                    fin = true;
                }
            }
            if fin {
                nav.dist[c as usize] = 0.0;
                heap.push(QE(0.0, c));
            }
        }
        // teleport predecessor map: cells on the front side of teleport lines
        let mut tele_src: Vec<(i32, i32)> = Vec::new(); // (src cell, dest cell)
        for t in teleports {
            let Some(dc) = nav.cell_of(t.dest.0, t.dest.1) else { continue };
            let (lx, ly, dx, dy) = lv.line_vec(t.line);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let steps = (len / 8.0).ceil() as i32;
            for i in 0..=steps {
                let f = i as f64 / steps as f64;
                // front side normal is (dy, -dx)
                for off in [6.0, 18.0] {
                    let px = lx + dx * f + dy / len * off;
                    let py = ly + dy * f - dx / len * off;
                    if let Some(c) = nav.cell_of(px, py) {
                        if nav.valid[c as usize] && !tele_src.contains(&(c, dc)) {
                            tele_src.push((c, dc));
                            // aim through the line, behind the point nearest the cell
                            let (cx, cy) = nav.center(c);
                            let t = (((cx - lx) * dx + (cy - ly) * dy) / (len * len)).clamp(0.1, 0.9);
                            nav.tele_aim.insert(c, (lx + dx * t - dy / len * 24.0, ly + dy * t + dx / len * 24.0));
                        }
                    }
                }
            }
        }
        let mut dest_valid = vec![];
        for &(_, dc) in &tele_src {
            if !dest_valid.contains(&dc) {
                dest_valid.push(dc);
            }
        }
        for dc in dest_valid {
            nav.valid[dc as usize] = true;
        }
        let nb: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
        while let Some(QE(d, v)) = heap.pop() {
            if d > nav.dist[v as usize] {
                continue;
            }
            let (vx, vy) = (v % w, v / w);
            for &(dx, dy) in &nb {
                let Some(u) = nav.idx(vx + dx, vy + dy) else { continue };
                let e = if forward { edge(&nav, v, u) } else { edge(&nav, u, v) };
                if let Some(cost) = e {
                    let nd = d + cost;
                    if nd < nav.dist[u as usize] {
                        nav.dist[u as usize] = nd;
                        nav.next[u as usize] = v;
                        nav.tele_next[u as usize] = false;
                        heap.push(QE(nd, u));
                    }
                }
            }
            for &(src, dc) in &tele_src {
                if dc == v {
                    let nd = d + 32.0;
                    if nd < nav.dist[src as usize] {
                        nav.dist[src as usize] = nd;
                        nav.next[src as usize] = v;
                        nav.tele_next[src as usize] = true;
                        heap.push(QE(nd, src));
                    }
                }
            }
        }
        nav.start_cell = nav.cell_of(start.0, start.1).unwrap_or(-1);
        nav.compute_route(start);
        nav
    }

    pub fn compute_route(&mut self, start: (f64, f64)) {
        self.route.clear();
        self.route.push(start);
        let Some(mut c) = self.cell_of(start.0, start.1) else { return };
        let d0 = self.dist_at(start.0, start.1);
        self.route_len = if d0.is_finite() { d0 as f64 } else { 0.0 };
        if !self.dist[c as usize].is_finite() {
            // step to nearest finite
            let (cx, cy) = (c % self.w, c / self.w);
            'o: for r in 1..4 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        if let Some(n) = self.idx(cx + dx, cy + dy) {
                            if self.dist[n as usize].is_finite() {
                                c = n;
                                break 'o;
                            }
                        }
                    }
                }
            }
        }
        let mut guard = 0;
        while c >= 0 && guard < 100000 {
            self.route.push(self.center(c));
            c = self.next[c as usize];
            guard += 1;
        }
    }

    /// Cells reachable from a start (forward graph), for fallback finish detection.
    /// The reachable spot (with room for a kart) nearest to any of `lines`.
    pub fn nearest_to_lines(lv: &Level, lifts: &[(usize, f64, f64)], start: (f64, f64), obstacles: &[(f64, f64, f64)], lines: &[usize]) -> Option<(f64, f64)> {
        let tmp = Nav::build_dir(lv, lifts, &[], &[], &[start], &|_| false, start, obstacles, true);
        let mut best: Option<(f64, (f64, f64))> = None;
        for c in 0..tmp.dist.len() {
            if !tmp.dist[c].is_finite() || tmp.clear[c] < 22.0 {
                continue;
            }
            let (x, y) = tmp.center(c as i32);
            for &l in lines {
                let (lx, ly, dx, dy) = lv.line_vec(l);
                let (d, _) = point_seg_dist(x, y, lx, ly, dx, dy);
                if best.map_or(true, |b| d < b.0) {
                    best = Some((d, (x, y)));
                }
            }
        }
        best.map(|b| b.1)
    }

    pub fn farthest_from(lv: &Level, lifts: &[(usize, f64, f64)], start: (f64, f64), obstacles: &[(f64, f64, f64)]) -> (f64, f64) {
        let tmp = Nav::build_dir(lv, lifts, &[], &[], &[start], &|_| false, start, obstacles, true);
        let mut best = (0.0f32, start);
        if std::env::var("NAV_DEBUG").is_ok() {
            eprintln!("farthest: {} finite cells", tmp.dist.iter().filter(|d| d.is_finite()).count());
            if std::env::var("DBG_FRONTIER").is_ok() {
                let mut reach = vec![false; lv.sectors.len()];
                for c in 0..tmp.dist.len() {
                    if tmp.dist[c].is_finite() {
                        reach[tmp.sector[c] as usize] = true;
                    }
                }
                for (i, l) in lv.lines.iter().enumerate() {
                    let Some(b) = l.back else { continue };
                    if reach[l.front] != reach[b] {
                        let (r, u) = if reach[l.front] { (l.front, b) } else { (b, l.front) };
                        let (rs, us) = (&lv.sectors[r], &lv.sectors[u]);
                        eprintln!("frontier line {} sp {} tag {} flags {} reach sec {} ({},{}) -> sec {} ({},{}) special {} tag {} at ({},{})", i, l.special, l.tag, l.flags, r, rs.floor, rs.ceil, u, us.floor, us.ceil, us.special, us.tag, lv.verts[l.v1].x, lv.verts[l.v1].y);
                    }
                }
                for (i, l) in lv.lines.iter().enumerate() {
                    if l.special != 0 && (reach[l.front] || l.back.map_or(false, |b| reach[b])) {
                        eprintln!("reachable special line {} sp {} tag {}", i, l.special, l.tag);
                    }
                }
            }
            if let Ok(v) = std::env::var("DBG_AT") {
                let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                let c = tmp.cell_of(p[0], p[1]).unwrap();
                let (cx, cy) = (c % tmp.w, c / tmp.w);
                for dy in (-16..=16).rev() {
                    let mut line = String::new();
                    for dx in -16..=16 {
                        let Some(n) = tmp.idx(cx + dx, cy + dy) else { continue };
                        let n = n as usize;
                        line.push(if !tmp.valid[n] { '.' } else if tmp.dist[n].is_finite() { '#' } else { (b'a' + (tmp.sector[n] % 26) as u8) as char });
                    }
                    eprintln!("{}", line);
                }
            }
        }
        for c in 0..tmp.dist.len() {
            let d = tmp.dist[c];
            if d.is_finite() && d > best.0 && tmp.clear[c] >= 22.0 {
                best = (d, tmp.center(c as i32));
            }
        }
        best.1
    }
}

pub fn edge_cost(nav: &Nav, lv: &Level, lifts: &[(usize, f64, f64)], hazard: &dyn Fn(usize) -> bool, a: i32, b: i32) -> Option<f32> {
    if !nav.valid[a as usize] || !nav.valid[b as usize] {
        return None;
    }
    let (ax, ay) = nav.center(a);
    let (bx, by) = nav.center(b);
    if !nav.near_lift[a as usize] && !nav.near_lift[b as usize] && nav.efloor[b as usize] - nav.efloor[a as usize] > STEP_UP as f32 {
        return None;
    }
    let mut ok = true;
    lv.lines_in_box(ax.min(bx) - 1.0, ay.min(by) - 1.0, ax.max(bx) + 1.0, ay.max(by) + 1.0, |l| {
        if !ok {
            return;
        }
        let (lx, ly, dx, dy) = lv.line_vec(l);
        if seg_intersect(ax, ay, bx - ax, by - ay, lx, ly, dx, dy).is_some() {
            let from_front = lv.line_side(l, bx, by) != 0;
            if !line_passable(lv, lifts, l, from_front) {
                // a step that is only too high between sector floors may still be
                // crossable when the kart's footprint bridges a narrow gap
                let ln = &lv.lines[l];
                let lift = |q: usize| lifts.iter().any(|t| t.0 == q);
                let bridged = !wall_line(lv, l)
                    && !lift(ln.front)
                    && !ln.back.map_or(true, lift)
                    && nav.efloor[b as usize] - nav.efloor[a as usize] <= STEP_UP as f32
                    && (lv.sectors[nav.sector[a as usize] as usize].ceil.min(lv.sectors[nav.sector[b as usize] as usize].ceil) - nav.efloor[b as usize] as f64) >= KART_HEIGHT;
                if !bridged {
                    ok = false;
                }
            }
        }
    });
    if !ok {
        return None;
    }
    let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt() as f32;
    let cl = nav.clear[b as usize].min(48.0);
    let mut pen = ((48.0 - cl) / 48.0).max(0.0) * 1.5;
    // keep away from drop-offs: falling off a ledge usually costs the route
    let le = nav.ledge[b as usize].min(40.0);
    pen += ((40.0 - le) / 40.0).max(0.0) * 2.5;
    let sec = nav.sector[b as usize] as usize;
    if hazard(sec) {
        pen += 2.0;
    }
    if lifts.iter().any(|l| l.0 == sec) {
        pen += 3.0;
    }
    Some(len * (1.0 + pen))
}
