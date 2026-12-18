//! The views of the variant (VARIANT.md): third person, isometric, from above.
//! Nothing here changes the game state; everything is computed from it.
pub mod control;
pub mod third;
pub mod top;

use crate::fixed::*;
use crate::game::*;

pub const RAYS: usize = 2048;
pub const SQ: i32 = 16;

/// Line of sight on the map from the viewed player (VARIANT §4).
#[derive(Clone, Default)]
pub struct Vis {
    pub ox: f64,
    pub oy: f64,
    pub dist: Vec<f32>,
}

impl Vis {
    pub fn visible(&self, x: f64, y: f64) -> bool {
        let dx = x - self.ox;
        let dy = y - self.oy;
        let d = (dx * dx + dy * dy).sqrt();
        if d < 1.0 {
            return true;
        }
        let f = turns(dy, dx) * RAYS as f64;
        let i = f as usize % RAYS;
        let j = (i + 1) % RAYS;
        let t = f - f.floor();
        let lim = self.dist[i] as f64 * (1.0 - t) + self.dist[j] as f64 * t;
        let lim = lim.min(self.dist[i].max(self.dist[j]) as f64);
        d <= lim + 1.0
    }
}

/// Squares of 16x16 units known for each sector.
#[derive(Clone, Default)]
pub struct Known {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    pub cells: Vec<Vec<u16>>,
}

impl Known {
    pub fn is_known(&self, x: f64, y: f64, sector: usize) -> bool {
        let cx = ((x as i32) - self.x0).div_euclid(SQ);
        let cy = ((y as i32) - self.y0).div_euclid(SQ);
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
            return false;
        }
        self.cells[(cy * self.w + cx) as usize].contains(&(sector as u16))
    }
    /// marks a square known for a sector; also the narrow pieces that go with it
    fn add(&mut self, cx: i32, cy: i32, sector: usize, links: &std::collections::HashMap<(u32, u16), Vec<u32>>) {
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
            return;
        }
        let i = (cy * self.w + cx) as u32;
        let c = &mut self.cells[i as usize];
        if !c.contains(&(sector as u16)) {
            c.push(sector as u16);
            if let Some(l) = links.get(&(i, sector as u16)) {
                for &n in l {
                    let c = &mut self.cells[n as usize];
                    if !c.contains(&(sector as u16)) {
                        c.push(sector as u16);
                    }
                }
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Cam1 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub base: f64,
    pub dist: f64,
    pub valid: bool,
}

#[derive(Default)]
pub struct ViewState {
    pub view: i32,
    pub reset_camera: bool,
    pub cam1: Cam1,
    /// height of the center in views 2 and 3
    pub center_z: f64,
    pub vis: Vis,
    /// known squares of each player
    pub known: Vec<Known>,
    /// narrow pieces: (square, sector) of the nearest point -> squares known together with it
    pub links: std::collections::HashMap<(u32, u16), Vec<u32>>,
    /// sector of each of the 9 points of each square
    pub pts: Vec<[u16; 9]>,
    /// convex floor polygon of each subsector, map units
    pub polys: Vec<Vec<(f64, f64)>>,
    /// zoom: 0 = one half, 1 = normal, 2 = one and a half
    pub zoom: usize,
    pub zoom_set: bool,
    pub ctl: control::AimState,
    last_pos: (Fixed, Fixed),
    last_player: usize,
}

impl ViewState {
    pub fn level_start(&mut self, g: &Game) {
        self.reset_camera = true;
        if !self.zoom_set {
            self.zoom = 1;
            self.zoom_set = true;
        }
        // known squares grid
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for v in &g.vertexes {
            x0 = x0.min(v.x >> 16);
            y0 = y0.min(v.y >> 16);
            x1 = x1.max(v.x >> 16);
            y1 = y1.max(v.y >> 16);
        }
        if x0 > x1 {
            x0 = 0;
            y0 = 0;
            x1 = 0;
            y1 = 0;
        }
        let w = (x1 - x0) / SQ + 2;
        let h = (y1 - y0) / SQ + 2;
        let k = Known { x0, y0, w, h, cells: vec![Vec::new(); (w * h) as usize] };
        self.known = vec![k; 4];
        self.polys = top::subsector_polys(g);
        let (links, pts) = narrow_links(g, &self.polys, x0, y0, w, h);
        self.links = links;
        self.pts = pts;
    }
    pub fn player_spawned(&mut self, _pn: usize) {
        self.reset_camera = true;
    }
    /// after loading a game
    pub fn clear_known(&mut self) {
        for k in self.known.iter_mut() {
            for c in k.cells.iter_mut() {
                c.clear();
            }
        }
    }
}

/// The 9 points of a square (VARIANT §4), relative to its corner.
const PTS: [(f64, f64); 9] = [(8.0, 8.0), (0.5, 0.5), (8.0, 0.5), (15.5, 0.5), (15.5, 8.0), (15.5, 15.5), (8.0, 15.5), (0.5, 15.5), (0.5, 8.0)];

/// Narrow pieces of sectors: parts of a square that hold none of its 9 points of that sector.
/// Each becomes known together with the nearest point of the same sector.
#[allow(clippy::type_complexity)]
fn narrow_links(g: &Game, polys: &[Vec<(f64, f64)>], x0: i32, y0: i32, w: i32, h: i32) -> (std::collections::HashMap<(u32, u16), Vec<u32>>, Vec<[u16; 9]>) {
    let mut links: std::collections::HashMap<(u32, u16), Vec<u32>> = std::collections::HashMap::new();
    // sector of each of the 9 points of each square
    let mut pts = vec![[0u16; 9]; (w * h) as usize];
    for cy in 0..h {
        for cx in 0..w {
            let (bx, by) = ((x0 + cx * SQ) as f64, (y0 + cy * SQ) as f64);
            for (k, (dx, dy)) in PTS.iter().enumerate() {
                pts[(cy * w + cx) as usize][k] = g.sector_at_f(bx + dx, by + dy) as u16;
            }
        }
    }
    for (ss, poly) in polys.iter().enumerate() {
        if poly.len() < 3 {
            continue;
        }
        let s = g.subsectors[ss].sector as u16;
        let (mut ax, mut ay, mut bx, mut by) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for &(x, y) in poly {
            ax = ax.min(x);
            ay = ay.min(y);
            bx = bx.max(x);
            by = by.max(y);
        }
        let cx0 = ((ax as i32 - x0).div_euclid(SQ)).max(0);
        let cx1 = ((bx as i32 - x0).div_euclid(SQ)).min(w - 1);
        let cy0 = ((ay as i32 - y0).div_euclid(SQ)).max(0);
        let cy1 = ((by as i32 - y0).div_euclid(SQ)).min(h - 1);
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                let ci = (cy * w + cx) as usize;
                if pts[ci].contains(&s) {
                    continue;
                }
                let (rx, ry) = ((x0 + cx * SQ) as f64, (y0 + cy * SQ) as f64);
                let piece = clip_rect(poly, rx, ry, rx + SQ as f64, ry + SQ as f64);
                let (area, mx, my) = area_centroid(&piece);
                if area < 0.5 {
                    continue;
                }
                // nearest point of the same sector
                let mut best: Option<(f64, u32)> = None;
                for r in 1..=8 {
                    for qy in (cy - r).max(0)..=(cy + r).min(h - 1) {
                        for qx in (cx - r).max(0)..=(cx + r).min(w - 1) {
                            if (qx - cx).abs() != r && (qy - cy).abs() != r {
                                continue;
                            }
                            let qi = (qy * w + qx) as usize;
                            for (k, (dx, dy)) in PTS.iter().enumerate() {
                                if pts[qi][k] == s {
                                    let px = (x0 + qx * SQ) as f64 + dx;
                                    let py = (y0 + qy * SQ) as f64 + dy;
                                    let d = (px - mx).powi(2) + (py - my).powi(2);
                                    if best.map_or(true, |b| d < b.0) {
                                        best = Some((d, qi as u32));
                                    }
                                }
                            }
                        }
                    }
                    if best.is_some() && r >= 2 {
                        break;
                    }
                }
                if let Some((_, qi)) = best {
                    let e = links.entry((qi, s)).or_default();
                    if !e.contains(&(ci as u32)) {
                        e.push(ci as u32);
                    }
                }
            }
        }
    }
    (links, pts)
}

fn clip_rect(poly: &[(f64, f64)], x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(f64, f64)> {
    let mut p = poly.to_vec();
    // each edge: (axis, value, keep greater)
    for (axis, v, keep_ge) in [(0, x0, true), (0, x1, false), (1, y0, true), (1, y1, false)] {
        if p.is_empty() {
            break;
        }
        let inside = |q: (f64, f64)| {
            let c = if axis == 0 { q.0 } else { q.1 };
            if keep_ge { c >= v } else { c <= v }
        };
        let mut out = vec![];
        for i in 0..p.len() {
            let a = p[i];
            let b = p[(i + 1) % p.len()];
            let (ia, ib) = (inside(a), inside(b));
            if ia {
                out.push(a);
            }
            if ia != ib {
                let (ca, cb) = if axis == 0 { (a.0, b.0) } else { (a.1, b.1) };
                let t = (v - ca) / (cb - ca);
                out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        p = out;
    }
    p
}

fn area_centroid(p: &[(f64, f64)]) -> (f64, f64, f64) {
    if p.len() < 3 {
        return (0.0, 0.0, 0.0);
    }
    let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for i in 0..p.len() {
        let (x0, y0) = p[i];
        let (x1, y1) = p[(i + 1) % p.len()];
        let c = x0 * y1 - x1 * y0;
        a += c;
        cx += (x0 + x1) * c;
        cy += (y0 + y1) * c;
    }
    if a.abs() < 1e-9 {
        return (0.0, 0.0, 0.0);
    }
    (a.abs() / 2.0, cx / (3.0 * a), cy / (3.0 * a))
}

/// Direction of (dx, dy) in turns, 0 to 1 (a fast atan2, error below 1e-5 radians).
#[inline]
fn turns(dy: f64, dx: f64) -> f64 {
    let (ax, ay) = (dx.abs(), dy.abs());
    let (mn, mx) = if ax < ay { (ax, ay) } else { (ay, ax) };
    if mx == 0.0 {
        return 0.0;
    }
    let a = mn / mx;
    let s = a * a;
    // minimax polynomial for atan on [0, 1]
    let mut r = ((-0.0464964749 * s + 0.15931422) * s - 0.327622764) * s * a + a;
    if ay > ax {
        r = std::f64::consts::FRAC_PI_2 - r;
    }
    if dx < 0.0 {
        r = std::f64::consts::PI - r;
    }
    if dy < 0.0 {
        r = -r;
    }
    (r / std::f64::consts::TAU).rem_euclid(1.0)
}

fn ray_dir(i: usize) -> (f64, f64) {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<(f64, f64)>> = OnceLock::new();
    T.get_or_init(|| (0..RAYS).map(|i| {
        let th = i as f64 / RAYS as f64 * std::f64::consts::TAU;
        (th.cos(), th.sin())
    }).collect())[i]
}

pub fn fx(v: Fixed) -> f64 {
    v as f64 / 65536.0
}

impl Game {
    pub fn blocks_sight(&self, l: &Line) -> bool {
        match l.backsector {
            None => true,
            Some(b) => {
                let f = &self.sectors[l.frontsector];
                let b = &self.sectors[b];
                f.ceilingheight.min(b.ceilingheight) <= f.floorheight.max(b.floorheight)
            }
        }
    }

    /// The rays of sight from a point.
    pub fn compute_vis(&self, ox: f64, oy: f64, maxd: f64) -> Vis {
        let mut dist = vec![maxd as f32; RAYS];
        let tau = std::f64::consts::TAU;
        for l in &self.lines {
            if !self.blocks_sight(l) {
                continue;
            }
            let v1 = self.vertexes[l.v1];
            let v2 = self.vertexes[l.v2];
            let (ax, ay) = (fx(v1.x) - ox, fx(v1.y) - oy);
            let (bx, by) = (fx(v2.x) - ox, fx(v2.y) - oy);
            // quick reject
            if (ax < -maxd && bx < -maxd) || (ax > maxd && bx > maxd) || (ay < -maxd && by < -maxd) || (ay > maxd && by > maxd) {
                continue;
            }
            let mut a1 = ay.atan2(ax);
            let mut a2 = by.atan2(bx);
            if a2 < a1 {
                std::mem::swap(&mut a1, &mut a2);
            }
            let (s, e) = if a2 - a1 > std::f64::consts::PI { (a2, a1 + tau) } else { (a1, a2) };
            let i0 = (s / tau * RAYS as f64).floor() as i64;
            let i1 = (e / tau * RAYS as f64).ceil() as i64;
            let (dx, dy) = (bx - ax, by - ay);
            for i in i0..=i1 {
                let (c, sn) = ray_dir(i.rem_euclid(RAYS as i64) as usize);
                // solve t*(c,sn) = a + u*(d)
                let den = c * dy - sn * dx;
                if den.abs() < 1e-12 {
                    let d = (ax * ax + ay * ay).sqrt().min((bx * bx + by * by).sqrt());
                    let idx = i.rem_euclid(RAYS as i64) as usize;
                    if (ax * c + ay * sn) > 0.0 && (d as f32) < dist[idx] && (ax * sn - ay * c).abs() < 0.5 {
                        dist[idx] = d as f32;
                    }
                    continue;
                }
                let t = (ax * dy - ay * dx) / den;
                let u = (ax * sn - ay * c) / den;
                if t >= 0.0 && (-1e-9..=1.0 + 1e-9).contains(&u) {
                    let idx = i.rem_euclid(RAYS as i64) as usize;
                    if (t as f32) < dist[idx] {
                        dist[idx] = t as f32;
                    }
                }
            }
        }
        Vis { ox, oy, dist }
    }

    fn sector_at_f(&self, x: f64, y: f64) -> usize {
        let ss = self.point_in_subsector((x * 65536.0) as Fixed, (y * 65536.0) as Fixed);
        self.subsectors[ss].sector
    }

    /// After every tic: cameras, line of sight and known squares (VARIANT §3, §4).
    pub fn views_tick(&mut self) {
        let pn = self.displayplayer;
        let mo = match self.players[pn].mo {
            Some(m) => m,
            None => return,
        };
        let (px, py, pz) = {
            let m = &self.mobjs[mo as usize];
            (m.x, m.y, m.z)
        };
        let mut v = std::mem::take(&mut self.views);
        let jump = (px.wrapping_sub(v.last_pos.0)).wrapping_abs() > 64 * FRACUNIT || (py.wrapping_sub(v.last_pos.1)).wrapping_abs() > 64 * FRACUNIT;
        if jump || v.last_player != pn {
            v.reset_camera = true;
        }
        v.last_pos = (px, py);
        v.last_player = pn;
        let reset = v.reset_camera;
        v.reset_camera = false;
        // center height of views 2 and 3 follows the floor
        let floor = fx(self.mobjs[mo as usize].floorz);
        let bz = fx(pz);
        if reset {
            v.center_z = floor;
        } else {
            let d = floor - v.center_z;
            let mut step = d / 4.0;
            if step.abs() < 4.0 {
                step = d.signum() * d.abs().min(4.0);
            }
            v.center_z += step;
        }
        v.center_z = v.center_z.clamp(bz - 64.0, bz + 64.0);
        // third person camera
        third::update_camera(self, &mut v, reset);
        if !self.nodraw && v.known.len() == 4 {
            // known squares of every player; the line of sight of the viewed one is kept for drawing
            for i in 0..4 {
                let m = match self.players[i].mo {
                    Some(m) if self.playeringame[i] => m,
                    _ => continue,
                };
                let (ox, oy) = (fx(self.mobjs[m as usize].x), fx(self.mobjs[m as usize].y));
                let vis = self.compute_vis(ox, oy, 2048.0);
                if self.players[i].powers[PW_ALLMAP] == 0 {
                    let mut k = std::mem::take(&mut v.known[i]);
                    self.update_known(&mut k, &v.links, &v.pts, &vis, ox, oy);
                    v.known[i] = k;
                }
                if i == pn {
                    v.vis = vis;
                }
            }
        }
        self.views = v;
    }

    fn update_known(&self, k: &mut Known, links: &std::collections::HashMap<(u32, u16), Vec<u32>>, pts: &[[u16; 9]], vis: &Vis, ox: f64, oy: f64) {
        let r = 1024.0;
        let cx0 = (((ox - r) as i32 - k.x0).div_euclid(SQ)).max(0);
        let cx1 = (((ox + r) as i32 - k.x0).div_euclid(SQ)).min(k.w - 1);
        let cy0 = (((oy - r) as i32 - k.y0).div_euclid(SQ)).max(0);
        let cy1 = (((oy + r) as i32 - k.y0).div_euclid(SQ)).min(k.h - 1);
        let mut adds = vec![];
        let maxd = vis.dist.iter().fold(0f32, |a, &b| a.max(b)) as f64 + 24.0;
        for cy in cy0..=cy1 {
            let by = (k.y0 + cy * SQ) as f64;
            if (by + 8.0 - oy).abs() > maxd {
                continue;
            }
            for cx in cx0..=cx1 {
                let ci = (cy * k.w + cx) as usize;
                let ps = &pts[ci];
                let cell = &k.cells[ci];
                // all sectors of its points already known: nothing to do
                if ps.iter().all(|s| cell.contains(s)) {
                    continue;
                }
                let bx = (k.x0 + cx * SQ) as f64;
                if (bx + 8.0 - ox).abs() > maxd {
                    continue;
                }
                let mut last = u16::MAX;
                for (n, (dx, dy)) in PTS.iter().enumerate() {
                    let s = ps[n];
                    if s == last || cell.contains(&s) {
                        continue;
                    }
                    if vis.visible(bx + dx, by + dy) {
                        adds.push((cx, cy, s as usize));
                        last = s;
                    }
                }
            }
        }
        for (cx, cy, s) in adds {
            k.add(cx, cy, s, links);
        }
    }
}

/// Drawing state of views 1 to 3.
pub struct ViewRender {
    pub third: third::Third,
    pub top: top::Top,
}

impl Default for ViewRender {
    fn default() -> Self {
        Self::new()
    }
}

impl ViewRender {
    pub fn new() -> ViewRender {
        ViewRender { third: third::Third::new(), top: top::Top::default() }
    }
    /// Draws the level into rows 0..336 of the 640x400 picture.
    pub fn render(&mut self, g: &mut Game, out: &mut [u8]) {
        match g.views.view {
            1 => self.third.render(g, out),
            _ => self.top.render(g, out),
        }
    }
}
