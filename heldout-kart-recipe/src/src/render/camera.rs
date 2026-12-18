//! Views §3: the third-person camera. Display state only; reads the game, never changes it.
use crate::fixed::*;
use crate::game::*;

#[derive(Clone, Default)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: Angle,
    zbase: f64,
    dist: f64,
    snaps: u32,
    body: Option<MobjId>,
    level_tic: i32,
    pub valid: bool,
    /// distance from the body's center on the map
    pub body_dist: f64,
}

const BACK: f64 = 112.0;
const RIGHT: f64 = 20.0;
const UP: f64 = 53.0;

fn f(v: Fixed) -> f64 {
    v as f64 / 65536.0
}

impl Camera {
    /// Called once after every game tic (and at the first picture).
    pub fn update(&mut self, g: &Game) {
        let p = g.displayplayer;
        let Some(mo) = g.players[p].mo else {
            self.valid = false;
            return;
        };
        if mo as usize >= g.mobjs.len() {
            self.valid = false;
            return;
        }
        let m = &g.mobjs[mo as usize];
        let racer = m.racer.and_then(|r| g.kart.racers.get(r));
        let snaps = racer.map(|r| r.camera_snap).unwrap_or(0);
        let angle = match racer {
            Some(r) if r.spin != 0 => r.spin_angle,
            _ => m.angle,
        };
        let snap = !self.valid || self.body != Some(mo) || snaps != self.snaps || g.leveltime < self.level_tic;
        self.snaps = snaps;
        self.body = Some(mo);
        self.level_tic = g.leveltime;
        let bz = f(m.z);
        if snap {
            self.zbase = bz;
        } else {
            let d = bz - self.zbase;
            let step = (d.abs() / 4.0).max(1.0).min(d.abs());
            self.zbase += step * d.signum();
            self.zbase = self.zbase.clamp(bz - 24.0, bz + 24.0);
        }
        let (bx, by) = (f(m.x), f(m.y));
        let a = angle as f64 * std::f64::consts::TAU / 4294967296.0;
        let (c, s) = (a.cos(), a.sin());
        let wx = bx - c * BACK + s * RIGHT;
        let wy = by - s * BACK - c * RIGHT;
        let cz = self.zbase + UP;
        let full = ((wx - bx).powi(2) + (wy - by).powi(2)).sqrt();
        let allowed = self.trace(g, bx, by, wx, wy, cz, full);
        if snap || allowed < self.dist {
            self.dist = allowed;
        } else {
            self.dist = (self.dist + 8.0).min(allowed);
        }
        let k = if full > 0.0 { self.dist / full } else { 0.0 };
        self.x = bx + (wx - bx) * k;
        self.y = by + (wy - by) * k;
        self.body_dist = self.dist;
        // height limits of the sector the camera is in
        let sec = g.level.sector_at((self.x * 65536.0) as i32, (self.y * 65536.0) as i32);
        let fl = f(g.level.sectors[sec].floorheight) + 8.0;
        let ce = f(g.level.sectors[sec].ceilingheight) - 8.0;
        self.z = if fl > ce { (fl + ce) / 2.0 } else { cz.clamp(fl, ce) };
        self.angle = angle;
        self.valid = true;
    }

    /// Distance along the way to the wanted place until 8 units before the first blocking line.
    fn trace(&self, g: &Game, bx: f64, by: f64, wx: f64, wy: f64, cz: f64, full: f64) -> f64 {
        let (dx, dy) = (wx - bx, wy - by);
        let mut best = 1.0f64;
        for l in &g.level.lines {
            let (x1, y1, x2, y2) = (f(l.x1), f(l.y1), f(l.x2), f(l.y2));
            let (ex, ey) = (x2 - x1, y2 - y1);
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-9 {
                continue;
            }
            let t = ((x1 - bx) * ey - (y1 - by) * ex) / den;
            let u = ((x1 - bx) * dy - (y1 - by) * dx) / den;
            if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&u) || t >= best {
                continue;
            }
            let blocks = match l.backsector {
                None => true,
                Some(b) => {
                    let fs = &g.level.sectors[l.frontsector];
                    let bs = &g.level.sectors[b];
                    let top = f(fs.ceilingheight.min(bs.ceilingheight));
                    let bot = f(fs.floorheight.max(bs.floorheight));
                    !(cz > bot && cz < top)
                }
            };
            if blocks {
                best = t;
            }
        }
        if best >= 1.0 { full } else { (best * full - 8.0).max(0.0) }
    }
}
