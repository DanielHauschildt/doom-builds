//! What the player knows (Views §4): visibility from the body, the shapes of the subsectors,
//! and the known squares of 16 x 16 units for each sector, kept for each player.

use crate::game::*;
use std::collections::HashMap;

pub const NBINS: usize = 8192;
const NONE: u32 = u32::MAX;

/// Map point offsets of the 9 points of a square.
pub const POINTS: [(f64, f64); 9] = [(8., 8.), (0., 0.), (8., 0.), (16., 0.), (16., 8.), (16., 16.), (8., 16.), (0., 16.), (0., 8.)];

#[inline]
pub fn fx(v: Fixed) -> f64 {
    v as f64 / 65536.0
}

/// The shape of each subsector as a convex polygon in map units, cut by the partition
/// lines of the BSP and by its own segs.
pub struct Geometry {
    pub polys: Vec<Poly>,
}

pub struct Poly {
    pub sector: usize,
    pub pts: Vec<(f64, f64)>,
    pub bbox: [f64; 4], // minx, miny, maxx, maxy
}

fn clip(poly: &[(f64, f64)], ax: f64, ay: f64, dx: f64, dy: f64) -> Vec<(f64, f64)> {
    // keep the side where dy*(x-ax) - dx*(y-ay) >= 0
    let f = |p: &(f64, f64)| dy * (p.0 - ax) - dx * (p.1 - ay);
    let mut out = Vec::with_capacity(poly.len() + 1);
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let fa = f(&a);
        let fb = f(&b);
        if fa >= 0.0 {
            out.push(a);
        }
        if (fa >= 0.0) != (fb >= 0.0) {
            let t = fa / (fa - fb);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

impl Geometry {
    pub fn new(lv: &Level) -> Geometry {
        let mut polys: Vec<Poly> = (0..lv.subsectors.len())
            .map(|i| Poly { sector: lv.subsectors[i].sector, pts: Vec::new(), bbox: [0.0; 4] })
            .collect();
        let (mut minx, mut miny, mut maxx, mut maxy) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for v in &lv.vertexes {
            minx = minx.min(fx(v.x));
            maxx = maxx.max(fx(v.x));
            miny = miny.min(fx(v.y));
            maxy = maxy.max(fx(v.y));
        }
        if lv.vertexes.is_empty() {
            return Geometry { polys };
        }
        let m = 64.0;
        let start = vec![(minx - m, miny - m), (minx - m, maxy + m), (maxx + m, maxy + m), (maxx + m, miny - m)];
        // the box as given is clockwise; our "keep" side is the right side of the partition.
        if lv.nodes.is_empty() {
            Self::leaf(lv, &mut polys, 0, start);
        } else {
            let mut stack = vec![((lv.nodes.len() - 1) as u16, start)];
            while let Some((n, poly)) = stack.pop() {
                if n & NF_SUBSECTOR != 0 {
                    let ss = if n == 0xffff { 0 } else { (n & !NF_SUBSECTOR) as usize };
                    Self::leaf(lv, &mut polys, ss, poly);
                    continue;
                }
                let node = &lv.nodes[n as usize];
                let (ax, ay, dx, dy) = (fx(node.x), fx(node.y), fx(node.dx), fx(node.dy));
                let front = clip(&poly, ax, ay, dx, dy);
                let back = clip(&poly, ax, ay, -dx, -dy);
                stack.push((node.children[0], front));
                stack.push((node.children[1], back));
            }
        }
        Geometry { polys }
    }

    fn leaf(lv: &Level, polys: &mut [Poly], ss: usize, mut poly: Vec<(f64, f64)>) {
        if ss >= polys.len() {
            return;
        }
        let s = lv.subsectors[ss];
        for i in 0..s.numlines {
            let seg = &lv.segs[s.firstline + i];
            let a = lv.vertexes[seg.v1];
            let b = lv.vertexes[seg.v2];
            let (ax, ay) = (fx(a.x), fx(a.y));
            let (dx, dy) = (fx(b.x) - ax, fx(b.y) - ay);
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            poly = clip(&poly, ax, ay, dx, dy);
            if poly.len() < 3 {
                break;
            }
        }
        let mut bbox = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for p in &poly {
            bbox[0] = bbox[0].min(p.0);
            bbox[1] = bbox[1].min(p.1);
            bbox[2] = bbox[2].max(p.0);
            bbox[3] = bbox[3].max(p.1);
        }
        polys[ss].pts = poly;
        polys[ss].bbox = bbox;
    }

    /// The sector of a map point, or None outside of the level (in the void).
    pub fn sector_at(&self, lv: &Level, x: f64, y: f64) -> Option<usize> {
        let ss = lv.point_in_subsector((x * 65536.0) as i32, (y * 65536.0) as i32);
        let p = self.polys.get(ss)?;
        let n = p.pts.len();
        if n < 3 {
            return None;
        }
        // inside a convex clockwise-on-screen polygon: on the keep side of every edge (with a tolerance)
        for i in 0..n {
            let a = p.pts[i];
            let b = p.pts[(i + 1) % n];
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-9 {
                continue;
            }
            let f = (dy * (x - a.0) - dx * (y - a.1)) / len;
            if f < -0.01 {
                return None;
            }
        }
        Some(p.sector)
    }
}

/// The lines that block sight from a point, and an angular buffer of the nearest one.
pub struct VisBuf {
    pub px: f64,
    pub py: f64,
    pub segs: Vec<[f64; 4]>,
    /// distance from the body to the straight line of each seg
    pub perp: Vec<f32>,
    pub depth: Vec<f32>,
    pub id: Vec<u32>,
    dirs: Vec<(f64, f64)>,
    pub maxdepth: f32,
    pub valid: bool,
}

#[inline]
pub fn fast_atan2(y: f64, x: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    let (ax, ay) = (x.abs(), y.abs());
    if ax == 0.0 && ay == 0.0 {
        return 0.0;
    }
    let swap = ay > ax;
    let t = if swap { ax / ay } else { ay / ax };
    let t2 = t * t;
    let mut r = t * (0.999_866_0 + t2 * (-0.330_299_5 + t2 * (0.180_141_0 + t2 * (-0.085_133_0 + t2 * 0.020_835_1))));
    if swap {
        r = FRAC_PI_2 - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 {
        -r
    } else {
        r
    }
}

#[inline]
pub fn bin_of(dx: f64, dy: f64) -> usize {
    let a = fast_atan2(dy, dx); // -pi..pi
    let b = ((a + std::f64::consts::PI) * (NBINS as f64 / (2.0 * std::f64::consts::PI))) as i64;
    (b.rem_euclid(NBINS as i64)) as usize
}

/// Whether a line of the map blocks sight: no back side, or an opening of 0 or less.
pub fn blocks_sight(lv: &Level, l: &Line) -> bool {
    match (l.frontsector, l.backsector) {
        (Some(f), Some(b)) if l.sidenum[1] >= 0 => {
            let (f, b) = (&lv.sectors[f], &lv.sectors[b]);
            f.ceilingheight.min(b.ceilingheight) - f.floorheight.max(b.floorheight) <= 0
        }
        _ => true,
    }
}

impl Default for VisBuf {
    fn default() -> Self {
        let dirs = (0..NBINS)
            .map(|i| {
                let a = (i as f64 + 0.5) / NBINS as f64 * 2.0 * std::f64::consts::PI - std::f64::consts::PI;
                (a.cos(), a.sin())
            })
            .collect();
        VisBuf { px: 0.0, py: 0.0, segs: Vec::new(), perp: Vec::new(), depth: vec![f32::MAX; NBINS], id: vec![NONE; NBINS], dirs, maxdepth: 0.0, valid: false }
    }
}

impl VisBuf {
    pub fn build(&mut self, lv: &Level, px: f64, py: f64) {
        self.px = px;
        self.py = py;
        self.segs.clear();
        for l in &lv.lines {
            if blocks_sight(lv, l) {
                let a = lv.vertexes[l.v1];
                let b = lv.vertexes[l.v2];
                self.segs.push([fx(a.x), fx(a.y), fx(b.x), fx(b.y)]);
            }
        }
        self.perp = self
            .segs
            .iter()
            .map(|s| {
                let (ex, ey) = (s[2] - s[0], s[3] - s[1]);
                let len = (ex * ex + ey * ey).sqrt().max(1e-9);
                (((px - s[0]) * ey - (py - s[1]) * ex).abs() / len) as f32 - 0.01
            })
            .collect();
        self.depth.fill(f32::MAX);
        self.id.fill(NONE);
        for (si, s) in self.segs.iter().enumerate() {
            let (ax, ay, bx, by) = (s[0] - px, s[1] - py, s[2] - px, s[3] - py);
            let ba = bin_of(ax, ay);
            let bb = bin_of(bx, by);
            // walk the shorter arc between the two bins
            let fwd = (bb + NBINS - ba) % NBINS;
            let (start, count) = if fwd <= NBINS / 2 { (ba, fwd) } else { (bb, NBINS - fwd) };
            let (ex, ey) = (bx - ax, by - ay);
            let den0 = ax * ey - ay * ex; // cross(A, E)
            for k in 0..=count {
                let bi = (start + k) % NBINS;
                let (dx, dy) = self.dirs[bi];
                let den = dx * ey - dy * ex;
                let t = if den.abs() < 1e-12 {
                    (ax * dx + ay * dy).max(0.0).min((bx * dx + by * dy).max(0.0))
                } else {
                    let t = den0 / den;
                    if t < 0.0 {
                        continue;
                    }
                    t
                };
                let t = t as f32;
                if t < self.depth[bi] {
                    self.depth[bi] = t;
                    self.id[bi] = si as u32;
                }
            }
        }
        self.maxdepth = self.depth.iter().cloned().filter(|d| *d < f32::MAX).fold(0.0, f32::max);
        if self.id.iter().any(|&i| i == NONE) {
            self.maxdepth = f32::MAX;
        }
        self.valid = true;
    }

    #[inline]
    fn crosses(&self, si: u32, x: f64, y: f64) -> bool {
        let s = &self.segs[si as usize];
        let (px, py) = (self.px, self.py);
        let o = |ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64| (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        let d1 = o(s[0], s[1], s[2], s[3], px, py);
        let d2 = o(s[0], s[1], s[2], s[3], x, y);
        if !((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) {
            return false;
        }
        let d3 = o(px, py, x, y, s[0], s[1]);
        let d4 = o(px, py, x, y, s[2], s[3]);
        d3 * d4 <= 0.0
    }

    /// Whether the straight line from the body to (x, y) crosses no blocking line.
    #[inline]
    pub fn visible(&self, x: f64, y: f64) -> bool {
        let dx = x - self.px;
        let dy = y - self.py;
        let b = bin_of(dx, dy);
        let b0 = (b + NBINS - 1) % NBINS;
        let b2 = (b + 1) % NBINS;
        let d2 = (dx * dx + dy * dy) as f32;
        // quick accept: nearer than every blocking line in these directions (with a margin)
        let (i0, i1, i2) = (self.id[b0], self.id[b], self.id[b2]);
        let near = |i: u32| if i == NONE { f32::MAX } else { self.perp[i as usize] };
        let n = near(i0).min(near(i1)).min(near(i2));
        if d2 < n * n {
            return true;
        }
        if i1 != NONE && self.crosses(i1, x, y) {
            return false;
        }
        if i0 != NONE && i0 != i1 && self.crosses(i0, x, y) {
            return false;
        }
        if i2 != NONE && i2 != i1 && i2 != i0 && self.crosses(i2, x, y) {
            return false;
        }
        true
    }
}

/// The known squares of all players.
pub struct Knowledge {
    pub gx0: f64,
    pub gy0: f64,
    pub gw: usize,
    pub gh: usize,
    /// for each square its 9 points: sector + 1 (0 = none)
    pub psec: Vec<u16>,
    /// for each player and square, the points that were visible (and the same sector)
    pub masks: [Vec<u16>; MAXPLAYERS],
    /// per player, number of points not known yet per block of 8 x 8 squares
    pub nearest_cache: std::sync::RwLock<HashMap<(u32, u16), Option<(u32, u8)>>>,
    pub vis: VisBuf,
}

const BLK: usize = 8;

impl Default for Knowledge {
    fn default() -> Self {
        Knowledge {
            gx0: 0.0,
            gy0: 0.0,
            gw: 0,
            gh: 0,
            psec: Vec::new(),
            masks: Default::default(),
            nearest_cache: Default::default(),
            vis: VisBuf::default(),
        }
    }
}

impl Knowledge {
    pub fn new(lv: &Level, geo: &Geometry) -> Knowledge {
        let mut k = Knowledge::default();
        if lv.vertexes.is_empty() {
            return k;
        }
        let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for v in &lv.vertexes {
            minx = minx.min(v.x >> 16);
            maxx = maxx.max(v.x >> 16);
            miny = miny.min(v.y >> 16);
            maxy = maxy.max(v.y >> 16);
        }
        let gx0 = minx.div_euclid(16) * 16;
        let gy0 = miny.div_euclid(16) * 16;
        k.gx0 = gx0 as f64;
        k.gy0 = gy0 as f64;
        k.gw = ((maxx - gx0) / 16 + 1) as usize;
        k.gh = ((maxy - gy0) / 16 + 1) as usize;
        let n = k.gw * k.gh;
        k.psec = vec![0; n * 9];
        for sy in 0..k.gh {
            for sx in 0..k.gw {
                let ox = k.gx0 + 16.0 * sx as f64;
                let oy = k.gy0 + 16.0 * sy as f64;
                for (i, (px, py)) in POINTS.iter().enumerate() {
                    if let Some(s) = geo.sector_at(lv, ox + px, oy + py) {
                        k.psec[(sy * k.gw + sx) * 9 + i] = s as u16 + 1;
                    }
                }
            }
        }
        for m in k.masks.iter_mut() {
            *m = vec![0; n];
        }
        k
    }

    pub fn reset(&mut self, player: usize) {
        self.masks[player].fill(0);
    }

    #[inline]
    pub fn square_of(&self, x: f64, y: f64) -> Option<usize> {
        let sx = ((x - self.gx0) / 16.0).floor();
        let sy = ((y - self.gy0) / 16.0).floor();
        if sx < 0.0 || sy < 0.0 || sx >= self.gw as f64 || sy >= self.gh as f64 {
            return None;
        }
        Some(sy as usize * self.gw + sx as usize)
    }

    /// Whether the square around (x, y) is known for `sector` by `player`.
    pub fn known(&self, player: usize, x: f64, y: f64, sector: usize) -> bool {
        let Some(sq) = self.square_of(x, y) else { return false };
        self.known_sq(player, sq, sector)
    }

    /// The same for a square number.
    pub fn known_sq(&self, player: usize, sq: usize, sector: usize) -> bool {
        let s1 = sector as u16 + 1;
        let ps = &self.psec[sq * 9..sq * 9 + 9];
        let m = self.masks[player][sq];
        let mut any = false;
        for i in 0..9 {
            if ps[i] == s1 {
                if m & (1 << i) != 0 {
                    return true;
                }
                any = true;
            }
        }
        if any {
            return false;
        }
        // a narrow piece without any of the points: the nearest point of the same sector
        let key = (sq as u32, s1);
        let found = {
            let c = self.nearest_cache.read().unwrap();
            c.get(&key).copied()
        };
        let found = match found {
            Some(f) => f,
            None => {
                let f = self.find_nearest(sq, s1);
                self.nearest_cache.write().unwrap().insert(key, f);
                f
            }
        };
        match found {
            Some((sq2, pi)) => self.masks[player][sq2 as usize] & (1 << pi) != 0,
            None => false,
        }
    }

    fn find_nearest(&self, sq: usize, s1: u16) -> Option<(u32, u8)> {
        let (cx, cy) = ((sq % self.gw) as i64, (sq / self.gw) as i64);
        let (mx, my) = (cx as f64 * 16.0 + 8.0, cy as f64 * 16.0 + 8.0);
        let mut best: Option<(f64, u32, u8)> = None;
        for r in 1..=6i64 {
            for yy in cy - r..=cy + r {
                for xx in cx - r..=cx + r {
                    if xx < 0 || yy < 0 || xx >= self.gw as i64 || yy >= self.gh as i64 {
                        continue;
                    }
                    if (xx - cx).abs() != r && (yy - cy).abs() != r {
                        continue;
                    }
                    let q = (yy as usize) * self.gw + xx as usize;
                    for i in 0..9 {
                        if self.psec[q * 9 + i] == s1 {
                            let px = xx as f64 * 16.0 + POINTS[i].0;
                            let py = yy as f64 * 16.0 + POINTS[i].1;
                            let d = (px - mx).powi(2) + (py - my).powi(2);
                            if best.map_or(true, |b| d < b.0) {
                                best = Some((d, q as u32, i as u8));
                            }
                        }
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Brings the known squares of a player at (px, py) up to date.
    pub fn update(&mut self, lv: &Level, player: usize, px: f64, py: f64) {
        if self.gw == 0 {
            return;
        }
        let mut vis = std::mem::take(&mut self.vis);
        vis.build(lv, px, py);
        let maxd = vis.maxdepth as f64 + 32.0;
        let bw = (self.gw + BLK - 1) / BLK;
        let bh = (self.gh + BLK - 1) / BLK;
        let mask = &mut self.masks[player];
        for by in 0..bh {
            for bx in 0..bw {
                let x0 = self.gx0 + (bx * BLK * 16) as f64;
                let y0 = self.gy0 + (by * BLK * 16) as f64;
                let x1 = x0 + (BLK * 16) as f64;
                let y1 = y0 + (BLK * 16) as f64;
                // nearest distance from the body to the block
                let ddx = if px < x0 { x0 - px } else if px > x1 { px - x1 } else { 0.0 };
                let ddy = if py < y0 { y0 - py } else if py > y1 { py - y1 } else { 0.0 };
                let dmin = (ddx * ddx + ddy * ddy).sqrt();
                if dmin > maxd {
                    continue;
                }
                if dmin > 1.0 {
                    // all directions to the block blocked nearer than the block?
                    let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
                    let angs: Vec<f64> = corners.iter().map(|c| (c.1 - py).atan2(c.0 - px)).collect();
                    let a0 = angs[0];
                    let mut lo = 0.0f64;
                    let mut hi = 0.0f64;
                    for a in &angs {
                        let mut d = a - a0;
                        while d > std::f64::consts::PI {
                            d -= 2.0 * std::f64::consts::PI;
                        }
                        while d < -std::f64::consts::PI {
                            d += 2.0 * std::f64::consts::PI;
                        }
                        lo = lo.min(d);
                        hi = hi.max(d);
                    }
                    let tobin = |a: f64| -> i64 { ((a + std::f64::consts::PI) / (2.0 * std::f64::consts::PI) * NBINS as f64).floor() as i64 };
                    let b0 = tobin(a0 + lo) - 2;
                    let b1 = tobin(a0 + hi) + 2;
                    let mut far = 0.0f32;
                    for b in b0..=b1 {
                        far = far.max(vis.depth[b.rem_euclid(NBINS as i64) as usize]);
                    }
                    if (far as f64) + 2.0 < dmin {
                        continue;
                    }
                }
                for sy in by * BLK..((by + 1) * BLK).min(self.gh) {
                    for sx in bx * BLK..((bx + 1) * BLK).min(self.gw) {
                        let sq = sy * self.gw + sx;
                        let ps = &self.psec[sq * 9..sq * 9 + 9];
                        let ox = self.gx0 + 16.0 * sx as f64;
                        let oy = self.gy0 + 16.0 * sy as f64;
                        for i in 0..9 {
                            if ps[i] == 0 || mask[sq] & (1 << i) != 0 {
                                continue;
                            }
                            if vis.visible(ox + POINTS[i].0, oy + POINTS[i].1) {
                                let s = ps[i];
                                for j in 0..9 {
                                    if ps[j] == s {
                                        mask[sq] |= 1 << j;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        self.vis = vis;
    }
}
