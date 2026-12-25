//! Third-person chase camera (presentation only; does not affect the game).
use super::View;
use crate::game::{norm_angle, World};
use crate::level::{point_seg_dist, seg_intersect};

pub const CAM_DIST: f64 = 132.0;
pub const CAM_HEIGHT: f64 = 50.0;
pub const CAM_PITCH: f64 = 0.17; // fraction of half screen height the horizon is raised

#[derive(Clone, Default)]
pub struct ChaseCam {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: f64,
    pub init: bool,
    pub dist: f64,
    pub kz: f64,
    /// 0 = full distance, 1 = pulled right in against a wall behind
    pub pull: f64,
}

impl ChaseCam {
    pub fn update(&mut self, w: &World, kart: usize, lookback: bool) {
        let k = &w.karts[kart];
        let mut target_ang = if k.spin > 0 { self.angle } else { k.angle };
        // look a bit into the slide direction while drifting
        if k.speed() > 4.0 && k.spin == 0 {
            let vang = k.vy.atan2(k.vx);
            let d = norm_angle(vang - k.angle);
            if d.abs() < 1.2 && k.fwd_speed() > 0.0 {
                target_ang = norm_angle(k.angle + d * 0.5);
            }
        }
        if lookback {
            target_ang = norm_angle(target_ang + std::f64::consts::PI);
        }
        if !self.init || (self.x - k.x).hypot(self.y - k.y) > 600.0 {
            self.angle = target_ang;
            self.kz = k.z;
            self.dist = CAM_DIST;
            self.init = true;
        } else if lookback {
            self.angle = target_ang;
        } else {
            self.angle = norm_angle(self.angle + norm_angle(target_ang - self.angle) * 0.18);
        }
        // smooth vertical following (steps, lifts)
        self.kz += (k.z - self.kz) * 0.35;
        if (k.z - self.kz).abs() > 64.0 {
            self.kz = k.z;
        }
        // pull the camera in when a wall is behind the kart
        let want = CAM_DIST + k.speed() * 1.2;
        let (dx, dy) = (-self.angle.cos(), -self.angle.sin());
        let mut d = want;
        let eye_z = self.kz + CAM_HEIGHT;
        let lv = &w.level;
        let (x1, y1) = (k.x + dx * (want + 16.0), k.y + dy * (want + 16.0));
        lv.lines_in_box(k.x.min(x1) - 1.0, k.y.min(y1) - 1.0, k.x.max(x1) + 1.0, k.y.max(y1) + 1.0, |l| {
            let ln = &lv.lines[l];
            let blocks = match lv.opening(l) {
                None => true,
                Some((top, bottom)) => top - 6.0 < eye_z || bottom + 6.0 > eye_z || top - bottom < 16.0,
            };
            if !blocks {
                return;
            }
            let _ = ln;
            let (lx, ly, ldx, ldy) = lv.line_vec(l);
            if let Some(t) = seg_intersect(k.x, k.y, x1 - k.x, y1 - k.y, lx, ly, ldx, ldy) {
                let hit = t * (want + 16.0) - 16.0;
                if hit < d {
                    d = hit;
                }
            }
        });
        let d = d.max(8.0);
        if d < self.dist {
            self.dist = d;
        } else {
            self.dist += (d - self.dist) * 0.15;
        }
        self.x = k.x + dx * self.dist;
        self.y = k.y + dy * self.dist;
        // pulled in close: rise up and look down over the kart instead
        self.pull = (1.0 - self.dist / CAM_DIST).clamp(0.0, 1.0);
        // keep clear of walls sideways
        let mut px = self.x;
        let mut py = self.y;
        lv.lines_in_box(px - 8.0, py - 8.0, px + 8.0, py + 8.0, |l| {
            if lv.lines[l].back.is_some() {
                return;
            }
            let (lx, ly, ldx, ldy) = lv.line_vec(l);
            let (dd, t) = point_seg_dist(px, py, lx, ly, ldx, ldy);
            if dd < 6.0 {
                let (cx, cy) = (lx + ldx * t, ly + ldy * t);
                let len = dd.max(0.01);
                px = cx + (px - cx) / len * 6.0;
                py = cy + (py - cy) / len * 6.0;
            }
        });
        self.x = px;
        self.y = py;
        let s = lv.sector_at(self.x, self.y);
        let sec = &lv.sectors[s];
        let mut z = eye_z + self.pull * 34.0;
        if z > sec.ceil - 6.0 {
            z = sec.ceil - 6.0;
        }
        if z < sec.floor + 8.0 {
            z = sec.floor + 8.0;
        }
        self.z = z;
    }

    pub fn view(&self, screen_h: usize) -> View {
        View { x: self.x, y: self.y, z: self.z, angle: self.angle, pitch: -(screen_h as f64 / 2.0) * (CAM_PITCH + self.pull * 0.35) }
    }
}
