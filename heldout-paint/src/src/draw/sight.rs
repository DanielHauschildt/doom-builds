//! What a player can see and knows of the map (§4 of the views). Only for the pictures.
use crate::game::*;

const BINS: usize = 4096;

/// For each direction the nearest line that blocks the sight. The directions form four fans; in each one, 1 ÷ depth of a straight
/// line is a straight function of the position in the fan, so the edges are exact.
pub struct Sight {
    pub x: f32,
    pub y: f32,
    fan: [Vec<[f32; 2]>; 4],
    /// the area that can be seen at most: left, bottom, right, top
    pub area: [f32; 4],
}

impl Default for Sight {
    fn default() -> Self {
        Sight { x: 0.0, y: 0.0, fan: std::array::from_fn(|_| vec![[0.0; 2]; BINS]), area: [0.0; 4] }
    }
}

#[inline]
fn turn(f: usize, x: f32, y: f32) -> (f32, f32) {
    match f {
        0 => (x, y),
        1 => (y, -x),
        2 => (-x, -y),
        _ => (-y, x),
    }
}

impl Sight {
    pub fn look(&mut self, g: &Game, x: i32, y: i32) {
        (self.x, self.y) = (x as f32 / 65536.0, y as f32 / 65536.0);
        for f in &mut self.fan {
            f.fill([0.0; 2]);
        }
        for (i, l) in g.lines.iter().enumerate() {
            if l.back != NONE && g.opening_height(i) > 0 {
                continue;
            }
            let p = ((l.x1 - x) as f32 / 65536.0, (l.y1 - y) as f32 / 65536.0);
            let q = ((l.x2 - x) as f32 / 65536.0, (l.y2 - y) as f32 / 65536.0);
            for f in 0..4 {
                let (mut a, mut b) = (turn(f, p.0, p.1), turn(f, q.0, q.1));
                // cut to the fan: depth − side ≥ 0, depth + side ≥ 0, depth ≥ a little
                let mut gone = false;
                for k in 0..3 {
                    let d = |v: (f32, f32)| match k {
                        0 => v.0 - v.1,
                        1 => v.0 + v.1,
                        _ => v.0 - 0.01,
                    };
                    let (da, db) = (d(a), d(b));
                    if da < 0.0 && db < 0.0 {
                        gone = true;
                        break;
                    }
                    if (da < 0.0) != (db < 0.0) {
                        let t = da / (da - db);
                        let m = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                        if da < 0.0 { a = m } else { b = m }
                    }
                }
                if gone || a.0 <= 0.0 || b.0 <= 0.0 {
                    continue;
                }
                let (mut u1, mut i1, mut u2, mut i2) = (a.1 / a.0, 1.0 / a.0, b.1 / b.0, 1.0 / b.0);
                if u1 > u2 {
                    (u1, i1, u2, i2) = (u2, i2, u1, i1);
                }
                let pos = |u: f32| (u + 1.0) * (BINS as f32 / 2.0) - 0.5;
                let (c1, c2) = ((pos(u1) - 0.001).ceil().max(0.0) as usize, (pos(u2) + 0.001).floor().min(BINS as f32 - 1.0) as i32);
                if c1 as i32 > c2 {
                    continue;
                }
                let s = if u2 - u1 > 1e-9 { (i2 - i1) / (u2 - u1) } else { 0.0 };
                let o = i1 - u1 * s;
                for (k, v) in self.fan[f][c1..=c2 as usize].iter_mut().enumerate() {
                    let u = ((c1 + k) as f32 + 0.5) * (2.0 / BINS as f32) - 1.0;
                    if o + s * u > v[0] + v[1] * u {
                        *v = [o, s];
                    }
                }
            }
        }
        let mut a = [self.x, self.y, self.x, self.y];
        for f in 0..4 {
            for (k, v) in self.fan[f].iter().enumerate().step_by(4) {
                let u = (k as f32 + 0.5) * (2.0 / BINS as f32) - 1.0;
                let i = v[0] + v[1] * u;
                let d = if i > 1.0 / 32768.0 { 1.0 / i + 16.0 } else { 32768.0 };
                let (dx, dy) = turn((4 - f) & 3, d, d * u);
                a[0] = a[0].min(self.x + dx);
                a[1] = a[1].min(self.y + dy);
                a[2] = a[2].max(self.x + dx);
                a[3] = a[3].max(self.y + dy);
            }
        }
        self.area = [a[0] - 8.0, a[1] - 8.0, a[2] + 8.0, a[3] + 8.0];
    }

    /// Is a place visible?
    #[inline]
    pub fn sees(&self, x: f32, y: f32) -> bool {
        let (dx, dy) = (x - self.x, y - self.y);
        let (f, d, s) = if dx.abs() >= dy.abs() {
            if dx >= 0.0 { (0, dx, dy) } else { (2, -dx, -dy) }
        } else if dy >= 0.0 {
            (1, dy, -dx)
        } else {
            (3, -dy, dx)
        };
        if d < 1.0 {
            return true;
        }
        let u = s / d;
        let k = (((u + 1.0) * (BINS as f32 / 2.0)) as usize).min(BINS - 1);
        let v = self.fan[f][k];
        // a quarter of a unit is allowed for the thickness of a wall
        (v[0] + v[1] * u) * (d - 0.25) <= 1.0
    }
}

#[derive(Clone, Copy)]
struct Part {
    sector: u16,
    /// which of the 9 points lie in the sector
    points: u16,
    /// one bit for each player
    known: u8,
}

/// The squares that each player knows, for each sector by itself.
#[derive(Default)]
pub struct Known {
    first: Vec<u32>,
    part: Vec<Part>,
    any: Vec<u8>,
    col0: i32,
    row0: i32,
    cols: i32,
    rows: i32,
}

impl Known {
    pub fn start(&mut self, g: &Game) {
        let p = &g.paint;
        (self.col0, self.row0, self.cols, self.rows) = (p.col0, p.row0, p.cols, p.rows);
        let w = p.cols * 2 + 1;
        // the sectors of all middles, corners and edges, 8 units apart
        let grid: Vec<u16> = (0..(p.rows * 2 + 1) * w)
            .map(|i| g.sector_at(((p.col0 * 2 + i % w) * 8) << 16, ((p.row0 * 2 + i / w) * 8) << 16) as u16)
            .collect();
        self.first.clear();
        self.part.clear();
        for r in 0..p.rows {
            for c in 0..p.cols {
                let s = self.part.len();
                self.first.push(s as u32);
                for k in 0..9 {
                    let sec = grid[((r * 2 + k / 3) * w + c * 2 + k % 3) as usize];
                    match self.part[s..].iter_mut().find(|e| e.sector == sec) {
                        Some(e) => e.points |= 1 << k,
                        None => self.part.push(Part { sector: sec, points: 1 << k, known: 0 }),
                    }
                }
            }
        }
        self.first.push(self.part.len() as u32);
        self.any = vec![0; (p.rows * p.cols) as usize];
    }
    pub fn forget(&mut self) {
        self.any.fill(0);
        for p in &mut self.part {
            p.known = 0;
        }
    }
    /// Adds what a player sees now.
    pub fn update(&mut self, n: usize, s: &Sight) {
        let bit = 1 << n;
        let col = |v: f32| ((v / 16.0).floor() as i32 - self.col0).clamp(0, self.cols - 1);
        let row = |v: f32| ((v / 16.0).floor() as i32 - self.row0).clamp(0, self.rows - 1);
        for r in row(s.area[1])..=row(s.area[3]) {
            for c in col(s.area[0])..=col(s.area[2]) {
                let i = (r * self.cols + c) as usize;
                for p in &mut self.part[self.first[i] as usize..self.first[i + 1] as usize] {
                    if p.known & bit != 0 {
                        continue;
                    }
                    let (x, y) = (((c + self.col0) * 16) as f32, ((r + self.row0) * 16) as f32);
                    if (0..9).any(|k| p.points >> k & 1 != 0 && s.sees(x + (k % 3 * 8) as f32, y + (k / 3 * 8) as f32)) {
                        p.known |= bit;
                        self.any[i] |= bit;
                    }
                }
            }
        }
    }
    pub fn square_known(&self, n: usize, i: usize) -> bool {
        self.any.get(i).is_some_and(|k| k >> n & 1 != 0)
    }
    /// Is a place of a sector known?
    pub fn knows(&self, n: usize, sector: usize, x: i32, y: i32) -> bool {
        let (c, r) = ((x >> 4) - self.col0, (y >> 4) - self.row0);
        let at = |c: i32, r: i32| -> Option<bool> {
            if c < 0 || r < 0 || c >= self.cols || r >= self.rows {
                return None;
            }
            let i = (r * self.cols + c) as usize;
            self.part[self.first[i] as usize..self.first[i + 1] as usize].iter().find(|p| p.sector as usize == sector).map(|p| p.known >> n & 1 != 0)
        };
        if let Some(k) = at(c, r) {
            return k;
        }
        // a narrow piece: the nearest square that has a point of the sector
        for d in 1..6 {
            let mut best = (i32::MAX, false);
            for (dc, dr) in (-d..=d).flat_map(|i| [(i, -d), (i, d), (-d, i), (d, i)]) {
                if let Some(k) = at(c + dc, r + dr) {
                    let (mx, my) = (((c + dc + self.col0) * 16 + 8) - x, ((r + dr + self.row0) * 16 + 8) - y);
                    let q = mx * mx + my * my;
                    if q < best.0 {
                        best = (q, k);
                    }
                }
            }
            if best.0 < i32::MAX {
                return best.1;
            }
        }
        false
    }
}
