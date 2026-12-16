//! Map geometry for the views of chapter 17: lines crossed by a ray, what a player can see, and what is remembered.
use doom_core::*;

pub const CELL: f64 = 128.0;
const STEP: f64 = 8.0;

#[inline]
pub fn fl(v: i32) -> f64 { v as f64 / 65536.0 }

#[derive(Clone, Copy)]
pub struct GLine { pub x: f64, pub y: f64, pub dx: f64, pub dy: f64, pub len: f64 }
impl GLine {
    /// Positive on the right (front) side.
    #[inline]
    pub fn side(&self, px: f64, py: f64) -> f64 { (px - self.x) * self.dy - (py - self.y) * self.dx }
}
#[derive(Clone, Copy)]
pub struct Cross { pub t: f64, pub line: u32, /// the side of the line the ray comes from
 pub near: u8 }

/// What never changes in a level.
pub struct Geo {
    pub lines: Vec<GLine>,
    pub min: (f64, f64),
    gw: i32,
    gh: i32,
    cells: Vec<Vec<u32>>,
    /// lines that form the border of each sector: line, and whether the sector is on its right
    pub border: Vec<Vec<(u32, bool)>>,
    pub boxes: Vec<[f64; 4]>,
    /// sector at each point of a grid of 8 units, −1 outside
    pub lw: usize,
    pub lh: usize,
    lattice: Vec<i32>,
}
/// Height of the opening of a line, or nothing without a back side.
pub fn opening(g: &Game, li: usize) -> Option<(f64, f64)> {
    let l = &g.lines[li];
    if l.back < 0 {
        return None;
    }
    let (a, b) = (&g.sectors[l.front as usize], &g.sectors[l.back as usize]);
    Some((fl(a.floor.max(b.floor)), fl(a.ceil.min(b.ceil))))
}
pub fn blocks_sight(g: &Game, li: usize) -> bool { opening(g, li).is_none_or(|(f, c)| c - f <= 0.0) }

impl Geo {
    pub fn new(g: &Game) -> Geo {
        let lines: Vec<GLine> = g.lines.iter().map(|l| GLine { x: fl(l.x), y: fl(l.y), dx: fl(l.dx), dy: fl(l.dy), len: fl(l.dx).hypot(fl(l.dy)).max(0.001) }).collect();
        let (mut a, mut b, mut c, mut d) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for l in &lines {
            a = a.min(l.x).min(l.x + l.dx);
            b = b.min(l.y).min(l.y + l.dy);
            c = c.max(l.x).max(l.x + l.dx);
            d = d.max(l.y).max(l.y + l.dy);
        }
        let (min, max) = ((a - 16.0, b - 16.0), (c + 16.0, d + 16.0));
        let min = ((min.0 / 16.0).floor() * 16.0, (min.1 / 16.0).floor() * 16.0);
        let gw = ((max.0 - min.0) / CELL).ceil() as i32 + 1;
        let gh = ((max.1 - min.1) / CELL).ceil() as i32 + 1;
        let mut cells = vec![Vec::new(); (gw * gh) as usize];
        for (i, l) in lines.iter().enumerate() {
            // every cell the line's box touches and the line itself passes, with some room
            let (x1, x2) = (l.x.min(l.x + l.dx) - 1.0, l.x.max(l.x + l.dx) + 1.0);
            let (y1, y2) = (l.y.min(l.y + l.dy) - 1.0, l.y.max(l.y + l.dy) + 1.0);
            for cy in ((y1 - min.1) / CELL) as i32..=((y2 - min.1) / CELL) as i32 {
                for cx in ((x1 - min.0) / CELL) as i32..=((x2 - min.0) / CELL) as i32 {
                    let (mx, my) = (min.0 + (cx as f64 + 0.5) * CELL, min.1 + (cy as f64 + 0.5) * CELL);
                    let reach = (CELL / 2.0 + 1.0) * (l.dx.abs() + l.dy.abs());
                    if l.side(mx, my).abs() <= reach {
                        cells[(cy * gw + cx) as usize].push(i as u32);
                    }
                }
            }
        }
        let mut border = vec![Vec::new(); g.sectors.len()];
        let mut boxes = vec![[f64::MAX, f64::MAX, f64::MIN, f64::MIN]; g.sectors.len()];
        for (i, l) in g.lines.iter().enumerate() {
            let (f, b) = (l.front, l.back);
            for s in [f, b] {
                if s >= 0 {
                    let q = &mut boxes[s as usize];
                    let v = &lines[i];
                    *q = [q[0].min(v.x).min(v.x + v.dx), q[1].min(v.y).min(v.y + v.dy), q[2].max(v.x).max(v.x + v.dx), q[3].max(v.y).max(v.y + v.dy)];
                }
            }
            if f != b {
                if f >= 0 {
                    border[f as usize].push((i as u32, true));
                }
                if b >= 0 {
                    border[b as usize].push((i as u32, false));
                }
            }
        }
        let lw = ((max.0 - min.0) / STEP) as usize + 3;
        let lh = ((max.1 - min.1) / STEP) as usize + 3;
        let mut geo = Geo { lines, min, gw, gh, cells, border, boxes, lw, lh, lattice: vec![-1; lw * lh] };
        // the sector of each point: row by row, between the lines crossed
        let mut hits: Vec<(f64, u32, bool)> = Vec::new();
        for j in 0..lh {
            let y = min.1 + j as f64 * STEP;
            hits.clear();
            for (i, l) in geo.lines.iter().enumerate() {
                let (a, b) = (l.y > y, l.y + l.dy > y);
                if a != b {
                    hits.push((l.x + l.dx * (y - l.y) / l.dy, i as u32, b));
                }
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            for k in 0..hits.len() {
                // going up, the right side of the line lies to the east
                let l = &g.lines[hits[k].1 as usize];
                let s = if hits[k].2 { l.front } else { l.back };
                let end = hits.get(k + 1).map_or(hits[k].0, |h| h.0);
                let (a, b) = (((hits[k].0 - min.0) / STEP).ceil() as usize, ((end - min.0) / STEP).floor() as usize);
                for i in a..=b.min(lw - 1) {
                    geo.lattice[j * lw + i] = s;
                }
            }
        }
        geo
    }
    /// All lines that a ray crosses between 0 and `max`, in order of distance, until `f` says stop.
    pub fn ray(&self, ox: f64, oy: f64, dx: f64, dy: f64, max: f64, buf: &mut Vec<Cross>, mut f: impl FnMut(&Cross) -> bool) {
        let (gx, gy) = ((ox - self.min.0) / CELL, (oy - self.min.1) / CELL);
        let (mut cx, mut cy) = (gx.floor() as i32, gy.floor() as i32);
        let (sx, sy) = (if dx < 0.0 { -1 } else { 1 }, if dy < 0.0 { -1 } else { 1 });
        let next = |c: i32, s: i32, g: f64, d: f64| if d == 0.0 { f64::INFINITY } else { ((c + (s > 0) as i32) as f64 - g) * CELL / d };
        let (mut tx, mut ty) = (next(cx, sx, gx, dx), next(cy, sy, gy, dy));
        let (ddx, ddy) = ((CELL / dx).abs(), (CELL / dy).abs());
        let mut from = 0.0;
        loop {
            let to = tx.min(ty).min(max);
            if cx >= 0 && cy >= 0 && cx < self.gw && cy < self.gh {
                buf.clear();
                for &li in &self.cells[(cy * self.gw + cx) as usize] {
                    let l = &self.lines[li as usize];
                    let (ax, ay) = (l.x - ox, l.y - oy);
                    let (bx, by) = (l.x + l.dx - ox, l.y + l.dy - oy);
                    if (ax * dy - ay * dx > 0.0) == (bx * dy - by * dx > 0.0) {
                        continue;
                    }
                    let t = (ax * l.dy - ay * l.dx) / (dx * l.dy - dy * l.dx);
                    if t >= from && t < to {
                        buf.push(Cross { t, line: li, near: (l.side(ox, oy) < 0.0) as u8 });
                    }
                }
                if buf.len() > 1 {
                    buf.sort_by(|a, b| a.t.total_cmp(&b.t));
                }
                for c in buf.iter() {
                    if !f(c) {
                        return;
                    }
                }
            } else if (cx < 0 && sx < 0) || (cy < 0 && sy < 0) || (cx >= self.gw && sx > 0) || (cy >= self.gh && sy > 0) {
                return;
            }
            if to >= max {
                return;
            }
            from = to;
            if tx < ty {
                cx += sx;
                tx += ddx;
            } else {
                cy += sy;
                ty += ddy;
            }
        }
    }
    #[inline]
    fn lattice_at(&self, i: usize, j: usize) -> i32 { if i < self.lw && j < self.lh { self.lattice[j * self.lw + i] } else { -1 } }
}

/// Grows with the direction, 0 to 4, without calculating an angle.
#[inline]
pub fn direction(dx: f64, dy: f64) -> f64 {
    let s = dx.abs() + dy.abs();
    if s == 0.0 {
        return 0.0;
    }
    let p = dy / s;
    if dx < 0.0 { 2.0 - p } else if dy < 0.0 { 4.0 + p } else { p }
}
#[derive(Clone, Copy)]
struct Piece { a: f64, b: f64, line: u32, /// sign of the side the eye is on
 sign: f64 }
const BUCKETS: usize = 2048;

/// What is visible from a point (§17.4): for each direction the line that ends the sight.
pub struct Sight {
    pub x: f64,
    pub y: f64,
    pieces: Vec<Piece>,
    bucket: Vec<u32>,
    covered: Vec<(f64, f64)>,
}
impl Sight {
    pub fn new() -> Sight { Sight { x: 0.0, y: 0.0, pieces: vec![], bucket: vec![], covered: vec![] } }
    pub fn look(&mut self, g: &Game, geo: &Geo, x: f64, y: f64) {
        self.x = x;
        self.y = y;
        self.pieces.clear();
        self.covered.clear();
        if g.nodes.is_empty() { self.subsector(g, geo, 0) } else { self.node(g, geo, g.nodes.len() - 1) }
        self.pieces.sort_by(|a, b| a.a.total_cmp(&b.a));
        self.bucket.clear();
        let mut k = 0;
        for i in 0..BUCKETS {
            let a = i as f64 * 4.0 / BUCKETS as f64;
            while k < self.pieces.len() && self.pieces[k].b < a {
                k += 1;
            }
            self.bucket.push(k as u32);
        }
    }
    fn full(&self) -> bool { self.covered.len() == 1 && self.covered[0].0 <= 0.0 && self.covered[0].1 >= 4.0 }
    fn node(&mut self, g: &Game, geo: &Geo, n: usize) {
        if self.full() {
            return;
        }
        if n & 0x8000 != 0 {
            return self.subsector(g, geo, n & 0x7fff);
        }
        let nd = &g.nodes[n];
        let s = ((self.x - fl(nd.x)) * fl(nd.dy) - (self.y - fl(nd.y)) * fl(nd.dx) < 0.0) as usize;
        self.node(g, geo, nd.child[s] as usize);
        if self.box_open(&nd.bbox[s ^ 1]) {
            self.node(g, geo, nd.child[s ^ 1] as usize);
        }
    }
    fn box_open(&self, b: &[i32; 4]) -> bool {
        let (t, bo, l, r) = (fl(b[TOP]), fl(b[BOTTOM]), fl(b[LEFT]), fl(b[RIGHT]));
        if self.x >= l && self.x <= r && self.y >= bo && self.y <= t {
            return true;
        }
        // the corners as seen from the eye span less than half a turn
        let mid = direction((l + r) / 2.0 - self.x, (t + bo) / 2.0 - self.y);
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for (x, y) in [(l, t), (l, bo), (r, t), (r, bo)] {
            let mut d = direction(x - self.x, y - self.y) - mid;
            if d > 2.0 { d -= 4.0 } else if d < -2.0 { d += 4.0 }
            lo = lo.min(d);
            hi = hi.max(d);
        }
        !self.is_covered(mid + lo, mid + hi)
    }
    fn is_covered(&self, a: f64, b: f64) -> bool {
        if a < 0.0 {
            return self.is_covered(a + 4.0, 4.0) && self.is_covered(0.0, b);
        }
        if b > 4.0 {
            return self.is_covered(a, 4.0) && self.is_covered(0.0, b - 4.0);
        }
        self.covered.iter().any(|c| c.0 <= a && c.1 >= b)
    }
    fn subsector(&mut self, g: &Game, geo: &Geo, n: usize) {
        let ss = &g.ssecs[n];
        for s in &g.segs[ss.first as usize..(ss.first + ss.num) as usize] {
            if !blocks_sight(g, s.line as usize) {
                continue;
            }
            let l = &geo.lines[s.line as usize];
            let side = l.side(self.x, self.y);
            if side == 0.0 {
                continue;
            }
            let (v1, v2) = (g.verts[s.v1 as usize], g.verts[s.v2 as usize]);
            let mut a = direction(fl(v1.x) - self.x, fl(v1.y) - self.y);
            let mut b = direction(fl(v2.x) - self.x, fl(v2.y) - self.y);
            if (b - a).rem_euclid(4.0) > 2.0 {
                std::mem::swap(&mut a, &mut b);
            }
            let sign = side.signum();
            if a <= b {
                self.cover(a, b, s.line, sign);
            } else {
                self.cover(a, 4.0, s.line, sign);
                self.cover(0.0, b, s.line, sign);
            }
        }
    }
    /// Adds the part of a..b that nothing nearer covers.
    fn cover(&mut self, a: f64, b: f64, line: u32, sign: f64) {
        let mut at = a;
        let i = self.covered.partition_point(|c| c.1 < a);
        let mut j = i;
        let (mut lo, mut hi) = (a, b);
        while j < self.covered.len() && self.covered[j].0 <= b {
            let c = self.covered[j];
            if c.0 > at {
                self.pieces.push(Piece { a: at, b: c.0, line, sign });
            }
            at = at.max(c.1);
            lo = lo.min(c.0);
            hi = hi.max(c.1);
            j += 1;
        }
        if at < b {
            self.pieces.push(Piece { a: at, b, line, sign });
        }
        self.covered.splice(i..j, [(lo, hi)]);
    }
    #[inline]
    fn piece(&self, d: f64) -> Option<&Piece> {
        let mut k = self.bucket[((d * (BUCKETS as f64 / 4.0)) as usize).min(BUCKETS - 1)] as usize;
        while let Some(p) = self.pieces.get(k) {
            if d <= p.b {
                return if d >= p.a { Some(p) } else { None };
            }
            k += 1;
        }
        None
    }
    #[inline]
    pub fn visible(&self, geo: &Geo, x: f64, y: f64) -> bool {
        match self.piece(direction(x - self.x, y - self.y)) {
            Some(p) => {
                let l = &geo.lines[p.line as usize];
                l.side(x, y) * p.sign >= -0.02 * l.len
            }
            None => true,
        }
    }
    /// The points of the grid of 8 units that are visible.
    fn mark(&self, geo: &Geo, seen: &mut [u64]) {
        // the visible area as a star of triangles: its outline, row by row
        let far = 40000.0;
        let dir = |d: f64| match d { d if d < 1.0 => (1.0 - d, d), d if d < 2.0 => (1.0 - d, 2.0 - d), d if d < 3.0 => (d - 3.0, 2.0 - d), d => (d - 3.0, d - 4.0) };
        let mut pts: Vec<(f64, f64)> = Vec::with_capacity(self.pieces.len() * 2 + 8);
        let open = |pts: &mut Vec<(f64, f64)>, a: f64, b: f64| {
            if b - a > 1e-9 {
                let n = ((b - a) * 4.0).ceil() as i32;
                for k in 0..=n {
                    let (x, y) = dir(a + (b - a) * k as f64 / n as f64);
                    pts.push((x * far, y * far));
                }
            }
        };
        let mut at = 0.0;
        for p in &self.pieces {
            open(&mut pts, at, p.a);
            at = p.b;
            let l = &geo.lines[p.line as usize];
            for d in [p.a, p.b] {
                let (dx, dy) = dir(d);
                let den = dx * l.dy - dy * l.dx;
                let t = if den.abs() < 1e-9 { 0.0 } else { ((l.x - self.x) * l.dy - (l.y - self.y) * l.dx) / den };
                pts.push((dx * t.clamp(0.0, far), dy * t.clamp(0.0, far)));
            }
        }
        open(&mut pts, at, 4.0);
        let n = pts.len();
        if n < 3 {
            return;
        }
        // scan conversion with the even-odd rule
        let (ox, oy) = ((self.x - geo.min.0) / STEP, (self.y - geo.min.1) / STEP);
        let mut rows: Vec<Vec<f32>> = vec![Vec::new(); geo.lh];
        for i in 0..n {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            let (y1, y2) = (p.1 / STEP + oy, q.1 / STEP + oy);
            if y1 == y2 {
                continue;
            }
            let (x1, x2) = (p.0 / STEP + ox, q.0 / STEP + ox);
            let (a, b) = (y1.min(y2).ceil().max(0.0), y1.max(y2).ceil().min(geo.lh as f64));
            let mut y = a;
            while y < b {
                rows[y as usize].push((x1 + (x2 - x1) * (y - y1) / (y2 - y1)) as f32);
                y += 1.0;
            }
        }
        for (j, r) in rows.iter_mut().enumerate() {
            r.sort_by(|a, b| a.total_cmp(b));
            // a point on a wall belongs to the side in the east, as in the grid of sectors
            for s in r.chunks_exact(2) {
                let a = (s[0] - 0.01).ceil().max(0.0) as usize;
                let b = ((s[1] - 0.01).floor().min(geo.lw as f32 - 1.0)) as i64;
                for i in a as i64..=b {
                    let k = j * geo.lw + i as usize;
                    seen[k >> 6] |= 1 << (k & 63);
                }
            }
        }
    }
}
/// Points a player has seen. A square of 16 units is known for a sector if one of its 9 points in this sector was seen.
#[derive(Default)]
pub struct Known { seen: Vec<u64>, last: Option<(i32, i32, u64)> }
impl Known {
    pub fn clear(&mut self, geo: &Geo) {
        self.seen.clear();
        self.seen.resize(geo.lw * geo.lh / 64 + 1, 0);
        self.last = None;
    }
    /// `doors`: changes when a line opens or closes.
    pub fn update(&mut self, g: &Game, geo: &Geo, sight: &mut Sight, x: i32, y: i32, doors: u64) {
        if self.last == Some((x, y, doors)) {
            return;
        }
        self.last = Some((x, y, doors));
        sight.look(g, geo, fl(x), fl(y));
        sight.mark(geo, &mut self.seen);
    }
    /// For the square with this number from the edge of the level.
    pub fn square(&self, geo: &Geo, sector: i32, cx: i64, cy: i64) -> bool {
        if cx < 0 || cy < 0 {
            return false;
        }
        let (mut own, mut any) = (false, false);
        for j in 0..3 {
            for i in 0..3 {
                let (x, y) = (cx as usize * 2 + i, cy as usize * 2 + j);
                let s = geo.lattice_at(x, y);
                if s < 0 {
                    continue;
                }
                let k = y * geo.lw + x;
                let seen = self.seen[k >> 6] >> (k & 63) & 1 != 0;
                if s == sector {
                    if seen {
                        return true;
                    }
                    own = true;
                }
                any |= seen;
            }
        }
        if own {
            return false;
        }
        // only a sliver of the sector is in this square: it goes with the sector's points close by
        for j in -2i64..5 {
            for i in -2i64..5 {
                let (x, y) = (cx * 2 + i, cy * 2 + j);
                if x < 0 || y < 0 || geo.lattice_at(x as usize, y as usize) != sector {
                    continue;
                }
                let k = y as usize * geo.lw + x as usize;
                if self.seen[k >> 6] >> (k & 63) & 1 != 0 {
                    return true;
                }
                own = true;
            }
        }
        // too thin for any point at all: it goes with its surroundings
        !own && any
    }
}
