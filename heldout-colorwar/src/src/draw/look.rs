//! What paint looks like (§7 of the variant): wavy edges, wet spots, splats on walls, colors of objects.
use super::gfx::Gfx;
use crate::game::*;

/// Smooth noise that repeats every 64 steps, from 0 to 1.
pub struct Noise {
    v: Vec<f32>,
}
impl Noise {
    pub fn new() -> Noise {
        let mut s = 0x2545F491u32;
        Noise {
            v: (0..4096)
                .map(|_| {
                    s ^= s << 13;
                    s ^= s >> 17;
                    s ^= s << 5;
                    (s >> 8) as f32 / (1 << 24) as f32
                })
                .collect(),
        }
    }
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let (fx, fy) = (x.floor(), y.floor());
        let (u, w) = (x - fx, y - fy);
        let (u, w) = (u * u * (3.0 - 2.0 * u), w * w * (3.0 - 2.0 * w));
        let g = |i: i32, j: i32| self.v[((j & 63) * 64 + (i & 63)) as usize];
        let (i, j) = (fx as i32, fy as i32);
        let a = g(i, j) * (1.0 - u) + g(i + 1, j) * u;
        let b = g(i, j + 1) * (1.0 - u) + g(i + 1, j + 1) * u;
        a * (1.0 - w) + b * w
    }
}

/// The pattern repeats every 512 units.
const N: usize = 512;

/// One diving player: place, and where the body was before, newest first.
#[derive(Clone, Default)]
pub struct Diver {
    pub x: f32,
    pub y: f32,
    pub trail: Vec<(f32, f32)>,
}

pub struct Look {
    /// how far the color of a place is fetched from, in units
    warp: Vec<(i8, i8)>,
    /// how much lighter a place is
    gloss: Vec<u8>,
    pub divers: Vec<Diver>,
}

impl Look {
    pub fn new() -> Look {
        let n = Noise::new();
        let mut warp = Vec::with_capacity(N * N);
        let mut gloss = Vec::with_capacity(N * N);
        for y in 0..N {
            for x in 0..N {
                let (x, y) = (x as f32, y as f32);
                // two sizes of waves: 16 and 8 units; 512 / 16 = 32 and 512 / 8 = 64 steps, so the pattern closes
                let f = |o: f32| (n.at(x / 8.0 + o, y / 8.0 + 2.0 * o) - 0.5) * 2.0 * 2.2 + (n.at(x / 16.0 * 2.0 + o + 31.0, y / 16.0 * 2.0 + 7.0) - 0.5) * 2.0 * 3.8;
                warp.push((f(3.0).round().clamp(-6.0, 6.0) as i8, f(29.0).round().clamp(-6.0, 6.0) as i8));
                let s = n.at(x / 8.0 + 13.0, y / 8.0 + 41.0);
                let big = n.at(x / 8.0 + 50.0, y / 8.0 + 20.0);
                gloss.push(if s > 0.86 { 4 } else if s > 0.80 { 2 } else if big < 0.12 { 1 } else { 0 });
            }
        }
        Look { warp, gloss, divers: vec![] }
    }

    /// The color of the floor at a place of the map (in units): the flat's color, or a shade of paint.
    #[inline]
    pub fn floor(&self, p: &paint::Paint, tint: &[[u8; 256]; 2], c: u8, x: i32, y: i32) -> u8 {
        let i = ((y as usize & (N - 1)) * N) + (x as usize & (N - 1));
        let (dx, dy) = self.warp[i];
        let (col, row) = (((x + dx as i32) >> 4) - p.col0, ((y + dy as i32) >> 4) - p.row0);
        if col < 0 || row < 0 || col >= p.cols || row >= p.rows {
            return c;
        }
        let s = p.sq[(row * p.cols + col) as usize];
        if s == 0 {
            return c;
        }
        let base = tint[s as usize - 1][c as usize];
        let first = if s == 1 { 208 } else { 192 };
        let mut k = base as i32 - first - self.gloss[i] as i32;
        for d in &self.divers {
            k = d.shade(k, x as f32, y as f32);
        }
        (first + k.clamp(0, 15)) as u8
    }
}

impl Diver {
    /// The bulge, 32 units wide, lit from the north-west, with rings and a wake behind it.
    fn shade(&self, k: i32, x: f32, y: f32) -> i32 {
        let (dx, dy) = (x - self.x, y - self.y);
        if dx.abs() > 140.0 || dy.abs() > 140.0 {
            return k;
        }
        let d = (dx * dx + dy * dy).sqrt();
        if d < 16.0 {
            let light = (-dx + dy) / 16.0;
            let edge = if d > 13.0 { 3.0 } else { 0.0 };
            return (k as f32 * 0.35 + 3.5 - light * 4.5 + edge).round() as i32;
        }
        if d < 21.0 {
            return k + 3;
        }
        // the wake: two lines that spread behind the body
        for (i, w) in self.trail.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let (vx, vy) = (a.0 - b.0, a.1 - b.1);
            let l2 = vx * vx + vy * vy;
            if l2 < 0.5 {
                continue;
            }
            let t = ((x - b.0) * vx + (y - b.1) * vy) / l2;
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let side = ((x - b.0) * vy - (y - b.1) * vx).abs() / l2.sqrt();
            let spread = 9.0 + (i as f32 + 1.0 - t) * 1.3;
            let off = (side - spread).abs();
            if off < 2.5 {
                return k - if i < 8 { 4 } else { 2 };
            }
            if side < spread {
                return k + if (i / 2) % 2 == 0 { 1 } else { 0 };
            }
        }
        k
    }
}

impl Default for Look {
    fn default() -> Self {
        Look::new()
    }
}

/// The part of a wall splat in one column of a wall.
pub struct Strip<'a> {
    s: &'a WallSplat,
    du: f32,
    /// height of its middle, and between which heights it can cover something
    mid: f32,
    lo: f32,
    hi: f32,
}

/// Finds out which splats touch a column, newest first. `base` is the height they are counted from.
pub fn strips<'a>(out: &mut Vec<Strip<'a>>, all: &[(&'a WallSplat, f32)], along: f32) {
    out.clear();
    for &(s, base) in all.iter().rev() {
        let (du, r) = (along - s.along, s.radius);
        if du.abs() > r {
            continue;
        }
        let hi = (r * r - du * du).max(0.0).sqrt();
        let mid = base + s.z;
        let mut lo = hi;
        for (x, w, len) in drops(s) {
            if (du - x).abs() < w * 1.5 {
                lo = lo.max(len);
            }
        }
        out.push(Strip { s, du, mid, lo: mid - lo, hi: mid + hi });
    }
}

/// The side whose paint is on a place of the column: 0 yours, 1 theirs.
#[inline]
pub fn strip_side(strips: &[Strip], part: u8, h: f32) -> Option<usize> {
    strips.iter().find(|t| h >= t.lo && h <= t.hi && t.s.part == part && wall_mask(t.s, t.du, h - t.mid)).map(|t| t.s.theirs as usize)
}

#[inline]
fn chance(s: &WallSplat, k: u32) -> f32 {
    ((s.seed.wrapping_mul(0x9E3779B1).wrapping_add(k.wrapping_mul(0x85EBCA6B)) >> 9) & 1023) as f32 / 1023.0
}

/// The drops that run down: place, half width, length.
fn drops(s: &WallSplat) -> impl Iterator<Item = (f32, f32, f32)> + '_ {
    let (r, n) = (s.radius, 2 + (s.seed >> 5 & 1));
    (0..n).map(move |k| {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * r * 0.55 + (chance(s, 10 + k) - 0.5) * r * 0.3;
        (x, 1.2 + chance(s, 20 + k) * 1.4 + r * 0.02, r * (0.9 + chance(s, 30 + k) * 0.9))
    })
}

/// Does a wall splat cover a place? `du` along the wall, `dv` up, both from its middle.
fn wall_mask(s: &WallSplat, du: f32, dv: f32) -> bool {
    let r = s.radius;
    let h = |k: u32| chance(s, k);
    if du.abs() > r {
        return false;
    }
    let d2 = du * du + dv * dv;
    if d2 < r * r * 0.27 {
        return true;
    }
    if d2 < r * r {
        let a = dv.atan2(du);
        let e = 0.76 + 0.10 * (3.0 * a + h(1) * 6.28).sin() + 0.08 * (7.0 * a + h(2) * 6.28).sin() + 0.06 * (13.0 * a + h(3) * 6.28).sin();
        if d2 < r * r * e * e {
            return true;
        }
    }
    drops(s).any(|(x, w, len)| {
        let dx = (du - x).abs();
        if dv > 0.0 || dv < -len {
            return false;
        }
        // a drop at the lower end
        let end = dv + len - w * 1.3;
        dx < w || (end.abs() < w * 1.5 && dx * dx + end * end < (w * 1.5) * (w * 1.5))
    })
}

/// How an object is colored.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paintwork {
    Plain,
    /// all of it: 0 yours, 1 theirs
    Side(usize),
    /// this many of 256 pixels are yours
    Blotches(u8),
    /// left out of the picture
    Hidden,
}

/// Things that show blood or flesh, by their thing numbers.
const GORE: [i32; 37] = [
    10, 12, 15, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 36, 41, 42, 49, 50, 51, 52, 53, 59, 60, 61, 62, 63, 73, 74, 75, 76, 77, 78, 79, 80, 81,
];

pub fn paintwork(g: &Game, o: &Mobj) -> Paintwork {
    if o.flags & MF_SURRENDERED != 0 {
        return Paintwork::Side(0);
    }
    if o.player >= 0 && g.players[o.player as usize].mo < g.mo.len() && std::ptr::eq(&g.mo[g.players[o.player as usize].mo], o) && g.players[o.player as usize].diving {
        return Paintwork::Hidden;
    }
    let by_owner = |other: usize| {
        if o.target < g.mo.len() {
            Paintwork::Side((g.mo[o.target].player < 0) as usize)
        } else {
            Paintwork::Side(other)
        }
    };
    match o.ty {
        mt::PLASMA_SHOT | mt::BFG_SHOT | mt::BFG_HIT => return Paintwork::Side(0),
        mt::ROCKET => return by_owner(1),
        mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT | mt::REVENANT_MISSILE | mt::ARACHNOTRON_SHOT | mt::MANCUBUS_SHOT | mt::ARCH_VILE_FIRE
        | mt::SPAWN_CUBE | mt::SPAWN_FIRE => return Paintwork::Side(1),
        mt::SMOKE => return if o.tint == 1 { Paintwork::Side(0) } else { Paintwork::Side(1) },
        mt::BULLET_PUFF | mt::BLOOD => return Paintwork::Side(if o.tint == 2 { 1 } else { 0 }),
        _ => {}
    }
    let i = &g.info[o.ty];
    if GORE.contains(&i.doomednum) || o.state == st::CRUSHED_REMAINS {
        return Paintwork::Hidden;
    }
    if (g.is_monster_type(o.ty) || o.ty == mt::ICON_OF_SIN) && i.health > 0 && o.health < i.health {
        let gone = (i.health - o.health.max(0)) as i64 * 255 / i.health as i64;
        return Paintwork::Blotches(gone as u8);
    }
    Paintwork::Plain
}

/// Colors of a body, ready to use for each pixel.
pub struct Coat<'a> {
    pub work: Paintwork,
    tint: &'a [[u8; 256]; 2],
    /// the first of the 16 colors that stand for the greens, or 0
    green: u8,
}
impl<'a> Coat<'a> {
    pub fn new(gfx: &'a Gfx, lump: u32, work: Paintwork, flags: u32) -> Coat<'a> {
        Coat { work, tint: &gfx.sprite_tint[lump as usize], green: [0, 0x60, 0x40, 0x20][(flags >> MF_TRANSSHIFT & 3) as usize] }
    }
    #[inline]
    pub fn color(&self, c: u8, rank: u8) -> u8 {
        match self.work {
            Paintwork::Side(s) => self.tint[s][c as usize],
            Paintwork::Blotches(n) if rank < n => self.tint[0][c as usize],
            _ if self.green != 0 && c & 0xF0 == 0x70 => self.green + (c & 15),
            _ => c,
        }
    }
}

/// The blue splats on the screen after being covered: they run off within 35 tics. `r`: left, top, width, height of the view.
pub fn cover(px: &mut [u8], stride: i32, r: [i32; 4], t: i32, seed: u32) {
    let [left, top, w, h] = r;
    let k = w as f32 / 320.0;
    let mut s = seed | 1;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s >> 8 & 0xFFFF) as f32 / 65535.0
    };
    struct Blob {
        x: f32,
        y: f32,
        r: f32,
        speed: f32,
        /// waves of the edge: how many, how high, where they begin
        edge: [(f32, f32, f32); 4],
        /// drops that hang below: place, width, length
        drips: [(f32, f32, f32); 4],
    }
    let blobs: Vec<Blob> = (0..22)
        .map(|i| {
            let big = i < 15;
            Blob {
                x: ((i % 5) as f32 + 0.1 + 0.8 * rnd()) * 320.0 / 5.0,
                y: ((i / 5 % 3) as f32 + 0.05 + 0.8 * rnd()) * h as f32 / k / 3.0,
                r: if big { 20.0 + 26.0 * rnd() } else { 4.0 + 7.0 * rnd() },
                speed: 0.75 + 0.6 * rnd(),
                edge: [(2.0, 0.10), (3.0, 0.07), (5.0, 0.05), (9.0, 0.035)].map(|(n, a): (f32, f32)| (n + (2.0 * rnd()).floor(), a * (0.6 + 0.8 * rnd()), 6.28 * rnd())),
                drips: std::array::from_fn(|j| ((j as f32 - 1.5) * 0.42 + 0.2 * (rnd() - 0.5), 0.06 + 0.07 * rnd(), 0.5 + 1.1 * rnd())),
            }
        })
        .collect();
    let u = t as f32 / 35.0;
    for b in &blobs {
        let (x, r) = (b.x, b.r * (1.0 - 0.2 * u));
        let fall = b.speed * (u * 0.2 + u * u * 1.45) * (h as f32 / k + 60.0);
        let y = b.y + fall;
        // what it leaves on its way gets shorter and thinner
        let tail = (fall * 0.7).min(80.0 * (1.0 - u));
        for py in ((y - tail - r) * k).max(0.0) as i32..((y + r * 2.6) * k).clamp(0.0, h as f32) as i32 {
            for p in ((x - r) * k).max(0.0) as i32..((x + r) * k).clamp(0.0, w as f32) as i32 {
                let (dx, dy) = ((p as f32 + 0.5) / k - x, (py as f32 + 0.5) / k - y);
                let a = dy.atan2(dx);
                let e = r * b.edge.iter().fold(0.8, |e, w| e + w.1 * (w.0 * a + w.2).sin());
                let d = (dx * dx + dy * dy).sqrt();
                let inside = d < e;
                let drip = !inside
                    && b.drips.iter().any(|&(at, wide, long)| {
                        let (q, wide) = ((dx - at * r).abs(), wide * r + 0.6);
                        if dy >= 0.0 {
                            let end = long * r * (0.7 + 0.6 * u.min(0.5)) + r * 0.5 - dy;
                            q < wide * (0.75 + 0.25 * (dy / r).min(1.0)) && (end > wide || end * end + q * q < wide * wide && end > -wide)
                        } else {
                            let up = tail * (0.4 + long * 0.35);
                            -dy < up && q < wide * 1.3 * (1.0 + dy / up)
                        }
                    });
                if !inside && !drip {
                    continue;
                }
                let shine = ((dx + r * 0.3).powi(2) + (dy + r * 0.38).powi(2) * 2.2).sqrt() / r;
                let c = if inside && shine < 0.13 { 193 } else if inside && shine < 0.22 { 196 } else if inside && d < e - r * 0.14 { 199 } else if inside { 201 } else { 200 };
                px[((top + py) * stride + left + p) as usize] = c;
            }
        }
    }
}
