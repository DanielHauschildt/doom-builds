//! What each player can see and knows (Views §4). Display only: nothing here changes the game.
use super::defs::*;
use super::level::*;
use super::Game;

pub const NBINS: usize = 4096;
/// Distance up to which visibility is worked out, in units.
pub const VIS_RANGE: f64 = 1400.0;

#[derive(Clone, Debug, Default)]
struct Bin {
    cutoff: f64,
    list: Vec<u32>,
}

/// Visibility from one point: a point is visible if the straight line to it crosses no line of
/// the map that has no back side or whose opening is 0 or less.
#[derive(Clone, Debug, Default)]
pub struct Vis {
    pub ox: f64,
    pub oy: f64,
    segs: Vec<[f64; 5]>, // x1 y1 x2 y2 mindist
    bins: Vec<Bin>,
}

fn ang(dx: f64, dy: f64) -> f64 {
    let a = dy.atan2(dx);
    if a < 0.0 { a + std::f64::consts::TAU } else { a }
}

fn bin_of(a: f64) -> usize {
    ((a / std::f64::consts::TAU * NBINS as f64) as usize).min(NBINS - 1)
}

/// Distance along the ray from the origin at angle a to the segment, if it hits.
fn ray_dist(a: f64, s: &[f64; 5]) -> Option<f64> {
    let (dx, dy) = (a.cos(), a.sin());
    let (ex, ey) = (s[2] - s[0], s[3] - s[1]);
    let den = dx * ey - dy * ex;
    if den.abs() < 1e-12 {
        return None;
    }
    let t = (s[0] * ey - s[1] * ex) / den;
    let u = (s[0] * dy - s[1] * dx) / den;
    if t >= 0.0 && (-1e-9..=1.0 + 1e-9).contains(&u) { Some(t) } else { None }
}

pub fn line_blocks(map: &MapData, li: usize) -> bool {
    let l = &map.lines[li];
    match l.backsector {
        None => true,
        Some(b) => {
            let f = &map.sectors[l.frontsector];
            let b = &map.sectors[b];
            let top = f.ceilingheight.min(b.ceilingheight);
            let bottom = f.floorheight.max(b.floorheight);
            (top as i64 - bottom as i64) <= 0
        }
    }
}

impl Vis {
    pub fn new(map: &MapData, ox: f64, oy: f64, range: f64) -> Vis {
        let mut v = Vis { ox, oy, segs: Vec::new(), bins: vec![Bin::default(); NBINS] };
        for li in 0..map.lines.len() {
            if !line_blocks(map, li) {
                continue;
            }
            let l = &map.lines[li];
            let a = &map.vertexes[l.v1];
            let b = &map.vertexes[l.v2];
            let x1 = a.x as f64 / 65536.0 - ox;
            let y1 = a.y as f64 / 65536.0 - oy;
            let x2 = b.x as f64 / 65536.0 - ox;
            let y2 = b.y as f64 / 65536.0 - oy;
            // distance from the origin to the segment
            let (ex, ey) = (x2 - x1, y2 - y1);
            let len2 = ex * ex + ey * ey;
            let t = if len2 > 0.0 { (-(x1 * ex + y1 * ey) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let (cx, cy) = (x1 + t * ex, y1 + t * ey);
            let md = (cx * cx + cy * cy).sqrt();
            if md > range {
                continue;
            }
            let cross = x1 * y2 - y1 * x2;
            if cross.abs() < 1e-9 && md > 1e-6 {
                continue; // seen edge-on: covers no angle
            }
            let idx = v.segs.len() as u32;
            v.segs.push([x1, y1, x2, y2, md]);
            if md < 1e-6 {
                // the origin lies on the line: it blocks nothing for us
                continue;
            }
            let a1 = ang(x1, y1);
            let a2 = ang(x2, y2);
            let (s, mut e) = if cross > 0.0 { (a1, a2) } else { (a2, a1) };
            if e < s {
                e += std::f64::consts::TAU;
            }
            let bs = bin_of(s % std::f64::consts::TAU);
            let mut n = ((e - s) / std::f64::consts::TAU * NBINS as f64) as usize + 2;
            if n > NBINS {
                n = NBINS;
            }
            for k in 0..n {
                v.bins[(bs + k) % NBINS].list.push(idx);
            }
        }
        let w = std::f64::consts::TAU / NBINS as f64;
        for (bi, bin) in v.bins.iter_mut().enumerate() {
            let b0 = bi as f64 * w;
            let b1 = b0 + w;
            let mut cutoff = f64::INFINITY;
            for &si in &bin.list {
                let s = &v.segs[si as usize];
                if let (Some(d0), Some(d1)) = (ray_dist(b0, s), ray_dist(b1, s)) {
                    let m = d0.max(d1);
                    if m < cutoff {
                        cutoff = m;
                    }
                }
            }
            bin.cutoff = cutoff;
            let segs = &v.segs;
            bin.list.retain(|&si| segs[si as usize][4] <= cutoff);
            bin.list.sort_by(|a, b| segs[*a as usize][4].partial_cmp(&segs[*b as usize][4]).unwrap());
        }
        v
    }

    /// Is the map point (x, y) in units visible?
    #[inline]
    pub fn visible(&self, x: f64, y: f64) -> bool {
        let dx = x - self.ox;
        let dy = y - self.oy;
        let d2 = dx * dx + dy * dy;
        if d2 < 1e-12 {
            return true;
        }
        let bin = &self.bins[bin_of(ang(dx, dy))];
        let d = d2.sqrt();
        if d > bin.cutoff + 0.01 {
            return false;
        }
        for &si in &bin.list {
            let s = &self.segs[si as usize];
            if s[4] >= d {
                break;
            }
            // does the segment from (0,0) to (dx,dy) cross s?
            let (ex, ey) = (s[2] - s[0], s[3] - s[1]);
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-12 {
                continue;
            }
            let t = (s[0] * ey - s[1] * ex) / den;
            let u = (s[0] * dy - s[1] * dx) / den;
            if t > 1e-9 && t < 1.0 - 1e-9 && (-1e-9..=1.0 + 1e-9).contains(&u) {
                return false;
            }
        }
        true
    }

    /// Visibility without range limit (for single points, such as objects far away).
    pub fn visible_exact(map: &MapData, ox: f64, oy: f64, x: f64, y: f64) -> bool {
        let (dx, dy) = (x - ox, y - oy);
        for li in 0..map.lines.len() {
            if !line_blocks(map, li) {
                continue;
            }
            let l = &map.lines[li];
            let a = &map.vertexes[l.v1];
            let b = &map.vertexes[l.v2];
            let s = [a.x as f64 / 65536.0 - ox, a.y as f64 / 65536.0 - oy, b.x as f64 / 65536.0 - ox, b.y as f64 / 65536.0 - oy];
            let (ex, ey) = (s[2] - s[0], s[3] - s[1]);
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-12 {
                continue;
            }
            let t = (s[0] * ey - s[1] * ex) / den;
            let u = (s[0] * dy - s[1] * dx) / den;
            if t > 1e-9 && t < 1.0 - 1e-9 && (-1e-9..=1.0 + 1e-9).contains(&u) {
                let cross = s[0] * s[3] - s[1] * s[2];
                if cross.abs() > 1e-9 {
                    return false;
                }
            }
        }
        true
    }
}

/// Known squares of 16 × 16 units, per sector and player.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// lower left corner of the grid, in units (multiple of 16)
    pub x0: i32,
    pub y0: i32,
    /// size in squares
    pub w: i32,
    pub h: i32,
    /// sector of each point of the 8-unit lattice ((w*2+1) × (h*2+1)), -1 outside
    pub lattice: Vec<i16>,
    /// per player: per square, the sectors known there
    pub cells: Vec<Vec<Vec<u16>>>,
}

impl Known {
    #[inline]
    pub fn lat(&self, i: i32, j: i32) -> i16 {
        if i < 0 || j < 0 || i > self.w * 2 || j > self.h * 2 {
            return -1;
        }
        self.lattice[(j * (self.w * 2 + 1) + i) as usize]
    }

    /// Is the point (x, y) of sector `sec` known to player `pn`?
    pub fn is_known(&self, pn: usize, sec: usize, x: f64, y: f64) -> bool {
        let Some(cells) = self.cells.get(pn) else { return false };
        let cx = ((x as i32) - self.x0).div_euclid(16);
        let cy = ((y as i32) - self.y0).div_euclid(16);
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
            return false;
        }
        let c = (cy * self.w + cx) as usize;
        if cells[c].contains(&(sec as u16)) {
            return true;
        }
        // does the square hold a point of this sector at all?
        for dj in 0..3 {
            for di in 0..3 {
                if self.lat(cx * 2 + di, cy * 2 + dj) == sec as i16 {
                    return false;
                }
            }
        }
        // a narrow piece: known with the nearest points of the same sector
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (cx + dx, cy + dy);
                if nx < 0 || ny < 0 || nx >= self.w || ny >= self.h {
                    continue;
                }
                if cells[(ny * self.w + nx) as usize].contains(&(sec as u16)) {
                    return true;
                }
            }
        }
        false
    }
}

impl Game {
    pub fn known_reset(&mut self) {
        let map = &self.map;
        if map.vertexes.is_empty() {
            self.known = Known::default();
            return;
        }
        let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for v in &map.vertexes {
            let (x, y) = (v.x >> 16, v.y >> 16);
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
        let x0 = (minx - 16).div_euclid(16) * 16;
        let y0 = (miny - 16).div_euclid(16) * 16;
        let w = (maxx + 32 - x0) / 16;
        let h = (maxy + 32 - y0) / 16;
        let lw = w * 2 + 1;
        let lh = h * 2 + 1;
        let mut lattice = vec![-1i16; (lw * lh) as usize];
        for j in 0..lh {
            for i in 0..lw {
                let x = (x0 + i * 8) << 16;
                let y = (y0 + j * 8) << 16;
                let ss = map.point_in_subsector(x, y);
                lattice[(j * lw + i) as usize] = map.subsectors[ss].sector as i16;
            }
        }
        let cells = vec![vec![Vec::new(); (w * h) as usize]; MAXPLAYERS];
        self.known = Known { x0, y0, w, h, lattice, cells };
    }

    /// Brings the known squares up to date after a tic (Views §4).
    pub fn known_update(&mut self) {
        if self.known.lattice.is_empty() || self.nodraw {
            return;
        }
        for pn in 0..MAXPLAYERS {
            if !self.playeringame[pn] {
                continue;
            }
            let Some(mo) = self.players[pn].mo else { continue };
            let ox = self.mobjs[mo].x as f64 / 65536.0;
            let oy = self.mobjs[mo].y as f64 / 65536.0;
            let vis = Vis::new(&self.map, ox, oy, VIS_RANGE);
            let k = &mut self.known;
            let lw = k.w * 2 + 1;
            let r = VIS_RANGE as i32;
            let i0 = (((ox as i32) - r - k.x0) / 8).max(0);
            let i1 = (((ox as i32) + r - k.x0) / 8).min(k.w * 2);
            let j0 = (((oy as i32) - r - k.y0) / 8).max(0);
            let j1 = (((oy as i32) + r - k.y0) / 8).min(k.h * 2);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let sec = k.lattice[(j * lw + i) as usize];
                    if sec < 0 {
                        continue;
                    }
                    let x = (k.x0 + i * 8) as f64;
                    let y = (k.y0 + j * 8) as f64;
                    if !vis.visible(x, y) {
                        continue;
                    }
                    // squares that have this point as one of their 9 points
                    let xs: &[i32] = if i % 2 == 0 { &[i / 2 - 1, i / 2] } else { &[i / 2] };
                    let ys: &[i32] = if j % 2 == 0 { &[j / 2 - 1, j / 2] } else { &[j / 2] };
                    for &cy in ys {
                        for &cx in xs {
                            if cx < 0 || cy < 0 || cx >= k.w || cy >= k.h {
                                continue;
                            }
                            let c = &mut k.cells[pn][(cy * k.w + cx) as usize];
                            if !c.contains(&(sec as u16)) {
                                c.push(sec as u16);
                            }
                        }
                    }
                }
            }
        }
    }
}
