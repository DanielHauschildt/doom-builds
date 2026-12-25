//! The cameras of views 1 to 3, and everything that moves them from tic to tic.
use super::geom::{outlines, Poly};
use super::look::Diver;
use super::sight::{Known, Sight};
use super::third::{fl, Camera};
use crate::game::*;

/// How far a straight way on the map goes before it meets a line for which `stop` is true.
pub fn free_way(g: &Game, x: f32, y: f32, dx: f32, dy: f32, len: f32, stop: impl Fn(&Game, usize) -> bool) -> f32 {
    let mut best = len;
    for (i, l) in g.lines.iter().enumerate() {
        let (ax, ay, lx, ly) = (fl(l.x1) - x, fl(l.y1) - y, fl(l.dx), fl(l.dy));
        let den = dx * ly - dy * lx;
        if den.abs() < 1e-9 {
            continue;
        }
        let t = (ax * ly - ay * lx) / den;
        let u = (ax * dy - ay * dx) / den;
        if t >= 0.0 && t < best && (0.0..=1.0).contains(&u) && (l.back == NONE || stop(g, i)) {
            best = t;
        }
    }
    best
}

#[derive(Default)]
pub struct Views {
    pub known: Known,
    pub sight: Sight,
    pub polys: Vec<Poly>,
    pub cam: Camera,
    /// height that the third-person camera follows
    base: f32,
    away: f32,
    /// height of the middle of views 2 and 3
    pub center: f32,
    pub mark: Option<[f32; 3]>,
    /// take the places at once
    pub jump: bool,
    body: usize,
    trails: [Vec<(f32, f32)>; 4],
    dive: [i32; 4],
}

fn follow(v: f32, to: f32, least: f32, most: f32) -> f32 {
    let d = to - v;
    let step = (d.abs() / 4.0).max(least).min(d.abs());
    (v + step * d.signum()).clamp(to - most, to + most)
}

impl Views {
    pub fn start_level(&mut self, g: &Game) {
        self.known.start(g);
        self.polys = outlines(g);
        self.jump = true;
        self.trails = Default::default();
        self.dive = [0; 4];
    }

    /// Once per tic of a level, after the game.
    pub fn tic(&mut self, g: &mut Game, view: u8) {
        for n in (0..4).rev() {
            let n = (n + g.displayplayer + 1) % 4;
            if !g.playeringame[n] || g.players[n].mo == NONE {
                continue;
            }
            // the viewed player comes last, so `sight` is that of this player afterwards
            let (x, y) = (g.mo[g.players[n].mo].x, g.mo[g.players[n].mo].y);
            self.sight.look(g, x, y);
            self.known.update(n, &self.sight);
            let t = &mut self.trails[n];
            let (fx, fy) = (fl(x), fl(y));
            if t.first().is_none_or(|p| (p.0 - fx).abs() + (p.1 - fy).abs() > 64.0) {
                t.clear();
            }
            t.insert(0, (fx, fy));
            t.truncate(12);
            self.dive[n] = (self.dive[n] + if g.players[n].diving { 1 } else { -1 }).clamp(0, 8);
        }
        let n = g.displayplayer;
        let m = g.players[n].mo;
        if self.body != m {
            self.body = m;
            self.jump = true;
        }
        self.third(g, m);
        let o = &g.mo[m];
        let (floor, z) = (fl(o.floorz), fl(o.z));
        self.center = if self.jump { floor } else { follow(self.center, floor, 4.0, f32::MAX) }.clamp(z - 64.0, z + 64.0);
        self.jump = false;
        self.mark = if view == 1 { self.aim(g, n) } else { None };
    }

    /// The camera behind the player.
    fn third(&mut self, g: &Game, m: usize) {
        let o = &g.mo[m];
        let (x, y, z) = (fl(o.x), fl(o.y), fl(o.z));
        self.base = if self.jump { z } else { follow(self.base, z, 1.0, 24.0) };
        let h = self.base + 53.0;
        let a = o.angle as f64 * (std::f64::consts::PI / 2147483648.0);
        let (cs, sn) = (a.cos() as f32, a.sin() as f32);
        let (wx, wy) = (-112.0 * cs + 20.0 * sn, -112.0 * sn - 20.0 * cs);
        let full = (wx * wx + wy * wy).sqrt();
        let (dx, dy) = (wx / full, wy / full);
        let hit = free_way(g, x, y, dx, dy, full + 8.0, |g, i| {
            let l = &g.lines[i];
            let (f, b) = (&g.sectors[l.front], &g.sectors[l.back]);
            h <= fl(f.floor.max(b.floor)) || h >= fl(f.ceil.min(b.ceil))
        });
        let free = (hit - 8.0).clamp(0.0, full);
        self.away = if self.jump { free } else { free.min(self.away + 8.0) };
        let (cx, cy) = (x + dx * self.away, y + dy * self.away);
        let s = &g.sectors[g.sector_at((cx * 65536.0) as i32, (cy * 65536.0) as i32)];
        let (lo, hi) = (fl(s.floor) + 8.0, fl(s.ceil) - 8.0);
        let cz = if lo > hi { (lo + hi) / 2.0 } else { h.clamp(lo, hi) };
        self.cam = Camera { x: cx, y: cy, z: cz, angle: o.angle, away: self.away };
    }

    /// Where a shot would hit.
    fn aim(&self, g: &mut Game, n: usize) -> Option<[f32; 3]> {
        let m = g.players[n].mo;
        if g.players[n].life != Life::Alive || g.players[n].diving {
            return None;
        }
        // aiming, without a trace in the results that other rules read. The number of the search must not go back: lines remember it
        let keep = (g.linetarget, g.trace, std::mem::take(&mut g.intercepts), g.opentop, g.openbottom, g.openrange, g.lowfloor, g.attackrange, g.bulletslope);
        let a = g.mo[m].angle;
        let slope = g.aim_line_attack(m, a, 1024 * FU);
        let slope = if g.linetarget == NONE { 0 } else { slope };
        (g.linetarget, g.trace, g.intercepts, g.opentop, g.openbottom, g.openrange, g.lowfloor, g.attackrange, g.bulletslope) = keep;
        let o = &g.mo[m];
        let slope = fl(slope);
        let rad = a as f64 * (std::f64::consts::PI / 2147483648.0);
        let (cs, sn) = (rad.cos() as f32, rad.sin() as f32);
        let (x, y) = (fl(o.x), fl(o.y));
        let z = fl(o.z) + fl(o.height) / 2.0 + 8.0;
        let mut best = (1024.0f32, None);
        for l in &g.lines {
            let (ax, ay, lx, ly) = (fl(l.x1) - x, fl(l.y1) - y, fl(l.dx), fl(l.dy));
            let den = cs * ly - sn * lx;
            if den.abs() < 1e-9 {
                continue;
            }
            let t = (ax * ly - ay * lx) / den;
            let u = (ax * sn - ay * cs) / den;
            if t < 0.0 || t >= best.0 || !(0.0..=1.0).contains(&u) {
                continue;
            }
            let h = z + slope * t;
            let f = &g.sectors[l.front];
            let sky = g.res.skyflat;
            if l.back == NONE {
                best = (t, if f.ceilpic == sky && h > fl(f.ceil) { None } else { Some(h) });
                continue;
            }
            let b = &g.sectors[l.back];
            let (top, bottom) = (fl(f.ceil.min(b.ceil)), fl(f.floor.max(b.floor)));
            let stops = l.flags & ML_TWOSIDED == 0 || top <= bottom || (f.floor != b.floor && bottom > h) || (f.ceil != b.ceil && top < h);
            if stops {
                let gone = f.ceilpic == sky && (h > fl(f.ceil) || b.ceilpic == sky);
                best = (t, if gone { None } else { Some(h) });
            }
        }
        for (i, q) in g.mo.iter().enumerate() {
            if q.removed || i == m || q.flags & MF_SHOOTABLE == 0 || q.health <= 0 || q.flags & MF_NOBLOCKMAP != 0 {
                continue;
            }
            let (dx, dy, r) = (fl(q.x) - x, fl(q.y) - y, fl(q.radius));
            let (along, side) = (dx * cs + dy * sn, dx * sn - dy * cs);
            // the box as seen along the shot
            if along <= 0.0 || side.abs() > r * (cs.abs() + sn.abs()) {
                continue;
            }
            let t = (along - r).max(0.0);
            let h = z + slope * along;
            if t < best.0 && h >= fl(q.z) && h <= fl(q.z) + fl(q.height) {
                best = (t, Some(h));
            }
        }
        best.1.map(|h| [x + cs * best.0, y + sn * best.0, h])
    }

    /// The players that dive, for the look of the floor. In view 0 one doesn't see the own bulge.
    pub fn divers(&self, g: &Game, view: u8) -> Vec<Diver> {
        (0..4)
            .filter(|&n| g.playeringame[n] && g.players[n].diving && !(view == 0 && n == g.displayplayer))
            .map(|n| {
                let o = &g.mo[g.players[n].mo];
                Diver { x: fl(o.x), y: fl(o.y), trail: self.trails[n].clone() }
            })
            .collect()
    }
    /// Height of the eye in view 0: it sinks when the player dives.
    pub fn eye(&self, g: &Game) -> i32 {
        let n = g.displayplayer;
        let p = &g.players[n];
        let k = self.dive[n];
        if k == 0 {
            return p.viewz;
        }
        let low = g.mo[p.mo].floorz + 12 * FU;
        let d = p.viewz.wrapping_sub(low);
        if d <= 0 { p.viewz } else { low + d / 8 * (8 - k) }
    }
}
