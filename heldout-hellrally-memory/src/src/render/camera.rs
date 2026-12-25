//! The third person camera (Views §3): place, walls in the way, smooth movement.
use crate::game::Game;
use crate::level::ML_TWOSIDED;

#[derive(Clone, Copy, Default, Debug)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: u32,
    pub base_z: f64,
    pub dist: f64,
    pub valid: bool,
    pub body: usize,
}

fn fx(v: i32) -> f64 {
    v as f64 / 65536.0
}

impl Camera {
    /// The camera's angle: the body's, but during a spin the one from before.
    pub fn view_angle(g: &Game, body: usize) -> u32 {
        let m = g.mo(body);
        if let Some(r) = m.racer {
            let rc = &g.kart.racers[r];
            if rc.spin != 0 {
                return rc.spin_angle;
            }
        }
        m.angle
    }

    /// Bring the camera up to date after a tic. `snap` places it at once.
    pub fn update(&mut self, g: &Game, body: usize, snap: bool) {
        if !g.mobj_alive(body) {
            return;
        }
        let snap = snap || !self.valid || self.body != body || g.snapped.contains(&body);
        self.body = body;
        let m = g.mo(body);
        let bz = fx(m.z);
        if snap {
            self.base_z = bz;
        } else {
            let d = bz - self.base_z;
            let step = (d.abs() / 4.0).max(1.0).min(d.abs());
            self.base_z += step * d.signum();
            if self.base_z < bz - 24.0 {
                self.base_z = bz - 24.0;
            }
            if self.base_z > bz + 24.0 {
                self.base_z = bz + 24.0;
            }
        }
        let angle = Self::view_angle(g, body);
        let a = angle as f64 / 4294967296.0 * std::f64::consts::TAU;
        let (bx, by) = (fx(m.x), fx(m.y));
        let cz = self.base_z + 53.0;
        // wanted place: 112 behind, 20 to the right
        let wx = bx - 112.0 * a.cos() + 20.0 * a.sin();
        let wy = by - 112.0 * a.sin() - 20.0 * a.cos();
        let full = ((wx - bx).powi(2) + (wy - by).powi(2)).sqrt();
        let mut tmax = 1.0f64;
        for l in &g.level.lines {
            let (x1, y1, x2, y2) = (fx(l.v1.x), fx(l.v1.y), fx(l.v2.x), fx(l.v2.y));
            let (dx, dy) = (wx - bx, wy - by);
            let (ex, ey) = (x2 - x1, y2 - y1);
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-12 {
                continue;
            }
            let t = ((x1 - bx) * ey - (y1 - by) * ex) / den;
            let u = ((x1 - bx) * dy - (y1 - by) * dx) / den;
            if t < 0.0 || t > 1.0 || u < 0.0 || u > 1.0 {
                continue;
            }
            let blocks = match (l.frontsector, l.backsector) {
                (Some(f), Some(b)) if l.flags & ML_TWOSIDED != 0 => {
                    let (f, b) = (&g.level.sectors[f], &g.level.sectors[b]);
                    let top = fx(f.ceilingheight.min(b.ceilingheight));
                    let bot = fx(f.floorheight.max(b.floorheight));
                    !(cz > bot && cz < top)
                }
                _ => true,
            };
            if blocks && t < tmax {
                tmax = t;
            }
        }
        let mut dist = if tmax < 1.0 { (tmax * full - 8.0).max(0.0) } else { full };
        if !snap && dist > self.dist + 8.0 {
            dist = self.dist + 8.0;
        }
        self.dist = dist;
        let k = if full > 0.0 { dist / full } else { 0.0 };
        self.x = bx + (wx - bx) * k;
        self.y = by + (wy - by) * k;
        let sec = &g.level.sectors[g.level.sector_at((self.x * 65536.0) as i32, (self.y * 65536.0) as i32)];
        let (fl, ce) = (fx(sec.floorheight) + 8.0, fx(sec.ceilingheight) - 8.0);
        self.z = if fl > ce { (fl + ce) / 2.0 } else { cz.clamp(fl, ce) };
        self.angle = angle;
        self.valid = true;
    }
}
