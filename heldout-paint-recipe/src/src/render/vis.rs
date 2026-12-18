//! What the player knows (Views §4): visibility from the body, known squares per sector, subsector shapes.
use crate::game::level::*;
use crate::game::*;

pub const NB: usize = 8192;

/// Lines that block sight in views 2/3: no back side or opening of 0 or less. (x1, y1, x2, y2) in map units.
pub fn blocking_lines(lv: &Level) -> Vec<[f32; 4]> {
    let mut v = Vec::new();
    for l in &lv.lines {
        let block = match l.backsector {
            None => true,
            Some(b) => {
                let f = &lv.sectors[l.frontsector];
                let b = &lv.sectors[b];
                f.ceilingheight.min(b.ceilingheight) - f.floorheight.max(b.floorheight) <= 0
            }
        };
        if block {
            v.push([l.v1.x as f32 / 65536.0, l.v1.y as f32 / 65536.0, l.v2.x as f32 / 65536.0, l.v2.y as f32 / 65536.0]);
        }
    }
    v
}

/// Distance (squared) to the first blocking line, per direction.
pub struct Vis {
    pub ox: f32,
    pub oy: f32,
    pub d2: Vec<f32>,
    pub maxd: f32,
}

#[inline]
fn bucket(dx: f32, dy: f32) -> usize {
    let a = dy.atan2(dx);
    let b = (a * (NB as f32 / std::f32::consts::TAU)).floor() as i32;
    b.rem_euclid(NB as i32) as usize
}

impl Vis {
    pub fn new() -> Vis {
        Vis { ox: 0.0, oy: 0.0, d2: vec![f32::INFINITY; NB], maxd: 0.0 }
    }
    pub fn build(&mut self, lines: &[[f32; 4]], ox: f32, oy: f32) {
        self.ox = ox;
        self.oy = oy;
        self.d2.iter_mut().for_each(|d| *d = f32::INFINITY);
        let k = NB as f32 / std::f32::consts::TAU;
        for l in lines {
            let (ax, ay, bx, by) = (l[0] - ox, l[1] - oy, l[2] - ox, l[3] - oy);
            let ux = bx - ax;
            let uy = by - ay;
            let cr = ax * uy - ay * ux;
            if cr.abs() < 1e-4 {
                continue; // the line passes through the eye
            }
            let mut a1 = ay.atan2(ax) * k;
            let mut a2 = by.atan2(bx) * k;
            if a2 < a1 {
                std::mem::swap(&mut a1, &mut a2);
            }
            let (s, e) = if a2 - a1 > NB as f32 / 2.0 { (a2, a1 + NB as f32) } else { (a1, a2) };
            let bs = s.floor() as i32;
            let be = e.floor() as i32;
            for b in bs..=be {
                let th = (b as f32 + 0.5) / k;
                let (rx, ry) = (th.cos(), th.sin());
                let den = rx * uy - ry * ux;
                let mut t = if den.abs() > 1e-9 { cr / den } else { -1.0 };
                if t <= 0.0 {
                    t = (ax * ax + ay * ay).min(bx * bx + by * by).sqrt();
                }
                let bi = b.rem_euclid(NB as i32) as usize;
                let t2 = t * t;
                if t2 < self.d2[bi] {
                    self.d2[bi] = t2;
                }
            }
        }
        let mut m = 0.0f32;
        for &d in &self.d2 {
            if d.is_finite() && d > m {
                m = d;
            }
        }
        self.maxd = m.sqrt().min(8192.0);
        if self.d2.iter().any(|d| !d.is_finite()) {
            self.maxd = 8192.0;
        }
    }
    #[inline]
    pub fn visible(&self, x: f32, y: f32) -> bool {
        let dx = x - self.ox;
        let dy = y - self.oy;
        let d2 = dx * dx + dy * dy;
        if d2 < 1.0 {
            return true;
        }
        d2 <= self.d2[bucket(dx, dy)] + 2.0 * d2.sqrt() + 1.0
    }
    /// Strict version (no tolerance), for points beside walls.
    #[inline]
    pub fn visible_strict(&self, x: f32, y: f32) -> bool {
        let dx = x - self.ox;
        let dy = y - self.oy;
        let d2 = dx * dx + dy * dy;
        d2 < 1.0 || d2 < self.d2[bucket(dx, dy)]
    }
}

/// Convex shapes of the subsectors (map units).
pub fn subsector_polys(lv: &Level) -> Vec<Vec<(f32, f32)>> {
    let mut out = vec![Vec::new(); lv.subsectors.len()];
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for v in &lv.vertexes {
        let (x, y) = (v.x as f64 / 65536.0, v.y as f64 / 65536.0);
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    if lv.vertexes.is_empty() {
        return out;
    }
    let bx = vec![(x0 - 64.0, y0 - 64.0), (x1 + 64.0, y0 - 64.0), (x1 + 64.0, y1 + 64.0), (x0 - 64.0, y1 + 64.0)];
    fn clip(p: &[(f64, f64)], x: f64, y: f64, dx: f64, dy: f64, keep_front: bool) -> Vec<(f64, f64)> {
        let f = |q: &(f64, f64)| -> f64 {
            let v = dy * (q.0 - x) - dx * (q.1 - y);
            if keep_front { v } else { -v }
        };
        let mut r = Vec::with_capacity(p.len() + 2);
        for i in 0..p.len() {
            let a = p[i];
            let b = p[(i + 1) % p.len()];
            let (fa, fb) = (f(&a), f(&b));
            if fa >= 0.0 {
                r.push(a);
            }
            if (fa >= 0.0) != (fb >= 0.0) {
                let t = fa / (fa - fb);
                r.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        r
    }
    fn rec(lv: &Level, child: u16, poly: Vec<(f64, f64)>, out: &mut Vec<Vec<(f32, f32)>>) {
        if child & 0x8000 != 0 {
            let si = (child & 0x7fff) as usize;
            if si >= lv.subsectors.len() {
                return;
            }
            let ss = &lv.subsectors[si];
            let mut p = poly;
            for sg in &lv.segs[ss.firstline..ss.firstline + ss.numlines] {
                let (x, y) = (sg.v1.x as f64 / 65536.0, sg.v1.y as f64 / 65536.0);
                let (dx, dy) = (sg.v2.x as f64 / 65536.0 - x, sg.v2.y as f64 / 65536.0 - y);
                let q = clip(&p, x, y, dx, dy, true);
                if q.len() >= 3 {
                    p = q;
                }
            }
            out[si] = p.iter().map(|&(a, b)| (a as f32, b as f32)).collect();
            return;
        }
        let n = &lv.nodes[child as usize];
        let (x, y, dx, dy) = (n.x as f64 / 65536.0, n.y as f64 / 65536.0, n.dx as f64 / 65536.0, n.dy as f64 / 65536.0);
        let f = clip(&poly, x, y, dx, dy, true);
        let b = clip(&poly, x, y, dx, dy, false);
        rec(lv, n.children[0], f, out);
        rec(lv, n.children[1], b, out);
    }
    if lv.nodes.is_empty() {
        out[0] = bx.iter().map(|&(a, b)| (a as f32, b as f32)).collect();
    } else {
        rec(lv, (lv.nodes.len() - 1) as u16, bx, &mut out);
    }
    out
}

pub struct Known {
    pub ox: i32,
    pub oy: i32,
    pub w: i32,
    pub h: i32,
    pub start: Vec<u32>,
    pub sector: Vec<u16>,
    pub mask: Vec<u16>,
    pub alias: Vec<u32>,
    pub known: [Vec<bool>; 4],
}

const PTS: [(i32, i32); 9] = [(8, 8), (0, 0), (8, 0), (16, 0), (16, 8), (16, 16), (8, 16), (0, 16), (0, 8)];

impl Known {
    pub fn new(game: &Game, polys: &[Vec<(f32, f32)>]) -> Known {
        let lv = &game.level;
        let p = &game.paint;
        let (ox, oy, w, h) = (p.ox, p.oy, p.w.max(1), p.h.max(1));
        let n = (w * h) as usize;
        let mut lists: Vec<Vec<(u16, u16, u32)>> = vec![Vec::new(); n];
        let mut cache: std::collections::HashMap<(i32, i32), u16> = std::collections::HashMap::new();
        for j in 0..h {
            for i in 0..w {
                let (sx, sy) = ((ox + i) * 16, (oy + j) * 16);
                let l = &mut lists[(j * w + i) as usize];
                for (k, &(dx, dy)) in PTS.iter().enumerate() {
                    let (x, y) = (sx + dx, sy + dy);
                    let s = *cache.entry((x, y)).or_insert_with(|| lv.subsectors[lv.point_in_subsector(x << 16, y << 16)].sector as u16);
                    if let Some(e) = l.iter_mut().find(|e| e.0 == s) {
                        e.1 |= 1 << k;
                    } else {
                        l.push((s, 1 << k, u32::MAX));
                    }
                }
            }
        }
        // narrow pieces: squares touched by a subsector without a point of its sector
        let mut extra: Vec<(usize, u16, usize)> = Vec::new();
        for (si, poly) in polys.iter().enumerate() {
            if poly.len() < 3 {
                continue;
            }
            let sec = lv.subsectors[si].sector as u16;
            let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for &(x, y) in poly {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
            let (i0, i1) = (((x0 / 16.0).floor() as i32 - ox).max(0), ((x1 / 16.0).floor() as i32 - ox).min(w - 1));
            let (j0, j1) = (((y0 / 16.0).floor() as i32 - oy).max(0), ((y1 / 16.0).floor() as i32 - oy).min(h - 1));
            if (i1 - i0 + 1) * (j1 - j0 + 1) > 4096 {
                continue;
            }
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let q = (j * w + i) as usize;
                    if lists[q].iter().any(|e| e.0 == sec) {
                        continue;
                    }
                    // nearest square with a point of this sector
                    let mut found = None;
                    'r: for r in 1i32..6 {
                        for dj in -r..=r {
                            for di in -r..=r {
                                if di.abs() != r && dj.abs() != r {
                                    continue;
                                }
                                let (a, b) = (i + di, j + dj);
                                if a < 0 || b < 0 || a >= w || b >= h {
                                    continue;
                                }
                                let q2 = (b * w + a) as usize;
                                if let Some(k) = lists[q2].iter().position(|e| e.0 == sec && e.2 == u32::MAX) {
                                    found = Some((q2, k));
                                    break 'r;
                                }
                            }
                        }
                    }
                    if let Some((q2, k)) = found {
                        extra.push((q, sec, q2 * 16 + k));
                    }
                }
            }
        }
        // flatten
        let mut start = Vec::with_capacity(n + 1);
        let mut sector = Vec::new();
        let mut mask = Vec::new();
        let mut alias = Vec::new();
        let mut index_of: Vec<u32> = Vec::new();
        let mut ex_by_sq: std::collections::HashMap<usize, Vec<(u16, usize)>> = std::collections::HashMap::new();
        for (q, s, t) in extra {
            let v = ex_by_sq.entry(q).or_default();
            if !v.iter().any(|e| e.0 == s) {
                v.push((s, t));
            }
        }
        let mut pending: Vec<(usize, usize)> = Vec::new();
        for q in 0..n {
            start.push(sector.len() as u32);
            index_of.push(sector.len() as u32);
            for e in &lists[q] {
                sector.push(e.0);
                mask.push(e.1);
                alias.push(u32::MAX);
            }
            if let Some(v) = ex_by_sq.get(&q) {
                for &(s, t) in v {
                    pending.push((sector.len(), t));
                    sector.push(s);
                    mask.push(0);
                    alias.push(0);
                }
            }
        }
        start.push(sector.len() as u32);
        for (e, t) in pending {
            alias[e] = index_of[t / 16] + (t % 16) as u32;
        }
        let ne = sector.len();
        Known { ox, oy, w, h, start, sector, mask, alias, known: [vec![false; ne], vec![false; ne], vec![false; ne], vec![false; ne]] }
    }

    pub fn clear(&mut self) {
        for k in self.known.iter_mut() {
            k.iter_mut().for_each(|b| *b = false);
        }
    }

    pub fn update(&mut self, pn: usize, vis: &Vis) {
        let r = vis.maxd + 24.0;
        let i0 = (((vis.ox - r) / 16.0).floor() as i32 - self.ox).max(0);
        let i1 = (((vis.ox + r) / 16.0).floor() as i32 - self.ox).min(self.w - 1);
        let j0 = (((vis.oy - r) / 16.0).floor() as i32 - self.oy).max(0);
        let j1 = (((vis.oy + r) / 16.0).floor() as i32 - self.oy).min(self.h - 1);
        let kn = &mut self.known[pn];
        for j in j0..=j1 {
            for i in i0..=i1 {
                let q = (j * self.w + i) as usize;
                let (a, b) = (self.start[q] as usize, self.start[q + 1] as usize);
                let (sx, sy) = (((self.ox + i) * 16) as f32, ((self.oy + j) * 16) as f32);
                for e in a..b {
                    if kn[e] || self.alias[e] != u32::MAX {
                        continue;
                    }
                    let m = self.mask[e];
                    for (k, &(dx, dy)) in PTS.iter().enumerate() {
                        if m & (1 << k) != 0 {
                            // a point on a wall counts if the point a unit toward the middle is visible
                            let (px, py) = (sx + dx as f32 + (8 - dx).signum() as f32, sy + dy as f32 + (8 - dy).signum() as f32);
                            if vis.visible_strict(px, py) {
                                kn[e] = true;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub fn known_at(&self, pn: usize, x: f32, y: f32, sector: usize) -> bool {
        let i = (x / 16.0).floor() as i32 - self.ox;
        let j = (y / 16.0).floor() as i32 - self.oy;
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return false;
        }
        let q = (j * self.w + i) as usize;
        for e in self.start[q] as usize..self.start[q + 1] as usize {
            if self.sector[e] as usize == sector {
                let e2 = if self.alias[e] != u32::MAX { self.alias[e] as usize } else { e };
                return self.known[pn][e2];
            }
        }
        false
    }

    pub fn square_known(&self, pn: usize, sx: i32, sy: i32) -> bool {
        let i = sx - self.ox;
        let j = sy - self.oy;
        if i < 0 || j < 0 || i >= self.w || j >= self.h || pn >= 4 {
            return false;
        }
        let q = (j * self.w + i) as usize;
        (self.start[q] as usize..self.start[q + 1] as usize).any(|e| {
            let e2 = if self.alias[e] != u32::MAX { self.alias[e] as usize } else { e };
            self.known[pn][e2]
        })
    }
}
