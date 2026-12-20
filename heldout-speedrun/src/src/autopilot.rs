//! A test-only player: finds a path over the map geometry to an exit (or a
//! point) and produces input reports to walk it. Not part of the game; it
//! only reads game values and feeds the same reports a keyboard would.
//!
//! Script lines: `seq auto [run]` walks to the nearest reachable exit line and
//! uses it; `seq goto x y [run]` walks to a point.
use crate::game::event::Event;
use crate::game::fixed::*;
use crate::game::level::*;
use crate::game::Game;
use std::collections::VecDeque;

const CELL: i32 = 16;

const DOOR_SPECIALS: [i32; 9] = [1, 26, 27, 28, 31, 32, 33, 34, 117];

/// Key needed for a door special: card or skull index pairs (blue, yellow, red).
fn door_key(sp: i32) -> Option<usize> {
    match sp {
        26 | 32 => Some(0),
        27 | 34 => Some(1),
        28 | 33 => Some(2),
        _ => None,
    }
}

fn door_open_for(g: &Game, sp: i32) -> bool {
    if !DOOR_SPECIALS.contains(&sp) {
        return false;
    }
    match door_key(sp) {
        None => true,
        Some(k) => {
            let p = &g.players[g.consoleplayer];
            p.cards[k] || p.cards[k + 3]
        }
    }
}

pub struct Plan {
    pub waypoints: Vec<(f64, f64)>,
    pub use_at_end: bool,
    /// point to face at the end (the switch)
    pub face: (f64, f64),
}

struct Grid {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    /// sector per cell, usize::MAX if outside or unusable
    sec: Vec<usize>,
}

fn seg_intersect(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, dx: f64, dy: f64) -> bool {
    let d = (bx - ax) * (dy - cy) - (by - ay) * (dx - cx);
    if d.abs() < 1e-9 {
        return false;
    }
    let t = ((cx - ax) * (dy - cy) - (cy - ay) * (dx - cx)) / d;
    let u = ((cx - ax) * (by - ay) - (cy - ay) * (bx - ax)) / d;
    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}

fn point_seg_dist(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let (qx, qy) = (ax + t * dx, ay + t * dy);
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

fn lines_near(g: &Game, x: f64, y: f64, r: f64) -> Vec<usize> {
    let l = &g.lvl;
    let ox = (l.bmaporgx >> 16) as f64;
    let oy = (l.bmaporgy >> 16) as f64;
    let bx0 = ((x - r - ox) / 128.0).floor() as i32;
    let bx1 = ((x + r - ox) / 128.0).floor() as i32;
    let by0 = ((y - r - oy) / 128.0).floor() as i32;
    let by1 = ((y + r - oy) / 128.0).floor() as i32;
    let mut out = Vec::new();
    for by in by0.max(0)..=by1.min(l.bmapheight - 1) {
        for bx in bx0.max(0)..=bx1.min(l.bmapwidth - 1) {
            let off = l.blockmap[(4 + by * l.bmapwidth + bx) as usize] as u16 as usize;
            let mut i = off + 1;
            while i < l.blockmap.len() && l.blockmap[i] != -1 {
                let ld = l.blockmap[i] as u16 as usize;
                if ld < l.lines.len() && !out.contains(&ld) {
                    out.push(ld);
                }
                i += 1;
            }
        }
    }
    out
}

fn vtx(g: &Game, v: usize) -> (f64, f64) {
    let p = g.lvl.vertexes[v];
    ((p.x >> 16) as f64, (p.y >> 16) as f64)
}

fn floor(g: &Game, s: usize) -> i32 {
    g.lvl.sectors[s].floorheight >> 16
}
fn ceil(g: &Game, s: usize) -> i32 {
    g.lvl.sectors[s].ceilingheight >> 16
}

/// Can the player go over line `ld` from sector `a` into sector `b`?
fn movable(g: &Game, s: usize) -> bool {
    let tag = g.lvl.sectors[s].tag;
    if tag == 0 {
        return false;
    }
    g.lvl.lines.iter().any(|l| l.special != 0 && l.tag == tag)
}

fn crossable(g: &Game, ld: usize, a: usize, b: usize) -> bool {
    let line = &g.lvl.lines[ld];
    if line.backsector.is_some() && line.flags & ML_BLOCKING == 0 && (movable(g, a) || movable(g, b)) {
        return true;
    }
    let door = door_open_for(g, line.special);
    if line.backsector.is_none() {
        return false;
    }
    if line.flags & ML_BLOCKING != 0 {
        return false;
    }
    if door {
        return true;
    }
    if a == b {
        return true;
    }
    let step = floor(g, b) - floor(g, a);
    let open = ceil(g, a).min(ceil(g, b)) - floor(g, a).max(floor(g, b));
    step <= 24 && open >= 56
}

impl Grid {
    fn build(g: &Game) -> Grid {
        let l = &g.lvl;
        let x0 = l.bmaporgx >> 16;
        let y0 = l.bmaporgy >> 16;
        let w = l.bmapwidth * 128 / CELL;
        let h = l.bmapheight * 128 / CELL;
        let mut sec = vec![usize::MAX; (w * h) as usize];
        let mut doorsec = vec![false; l.sectors.len()];
        for line in &l.lines {
            if door_open_for(g, line.special) {
                if let Some(b) = line.backsector {
                    doorsec[b] = true;
                }
            }
        }
        for cy in 0..h {
            for cx in 0..w {
                let x = x0 + cx * CELL + CELL / 2;
                let y = y0 + cy * CELL + CELL / 2;
                let ss = l.point_in_subsector(x << 16, y << 16);
                let s = l.subsectors[ss].sector;
                // inside the map: the point must be on the front of the nearest seg area;
                // check clearance from walls and steps
                let (fx, fy) = (x as f64, y as f64);
                let mut ok = doorsec[s] || movable(g, s) || ceil(g, s) - floor(g, s) >= 56;
                if ok {
                    for ld in lines_near(g, fx, fy, 17.0) {
                        let line = &l.lines[ld];
                        let (ax, ay) = vtx(g, line.v1);
                        let (bx, by) = vtx(g, line.v2);
                        if point_seg_dist(fx, fy, ax, ay, bx, by) >= 17.0 {
                            continue;
                        }
                        if door_open_for(g, line.special) {
                            continue;
                        }
                        let other = match line.backsector {
                            None => {
                                ok = false;
                                break;
                            }
                            Some(b) => {
                                if b == s {
                                    line.frontsector
                                } else {
                                    b
                                }
                            }
                        };
                        if line.flags & ML_BLOCKING != 0 || !crossable(g, ld, s, other) && floor(g, other) > floor(g, s) {
                            ok = false;
                            break;
                        }
                    }
                }
                // the point must really be inside its sector: check that the
                // subsector's sector is on a line's side (cheap check: skip cells
                // whose sector has no height)
                if ok {
                    sec[(cy * w + cx) as usize] = s;
                }
            }
        }
        Grid { x0, y0, w, h, sec }
    }

    fn center(&self, c: usize) -> (f64, f64) {
        let cx = c as i32 % self.w;
        let cy = c as i32 / self.w;
        ((self.x0 + cx * CELL + CELL / 2) as f64, (self.y0 + cy * CELL + CELL / 2) as f64)
    }

    fn cell_of(&self, x: f64, y: f64) -> Option<usize> {
        let cx = ((x as i32) - self.x0) / CELL;
        let cy = ((y as i32) - self.y0) / CELL;
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
            return None;
        }
        Some((cy * self.w + cx) as usize)
    }

    fn edge_ok(&self, g: &Game, a: usize, b: usize) -> bool {
        let (sa, sb) = (self.sec[a], self.sec[b]);
        if sa == usize::MAX || sb == usize::MAX {
            return false;
        }
        let (ax, ay) = self.center(a);
        let (bx, by) = self.center(b);
        for ld in lines_near(g, (ax + bx) / 2.0, (ay + by) / 2.0, 24.0) {
            let line = &g.lvl.lines[ld];
            let (cx, cy) = vtx(g, line.v1);
            let (dx, dy) = vtx(g, line.v2);
            if !seg_intersect(ax, ay, bx, by, cx, cy, dx, dy) {
                continue;
            }
            // side we come from decides the sectors
            let from_front = (dx - cx) * (ay - cy) - (dy - cy) * (ax - cx) <= 0.0;
            let (s1, s2) = match line.backsector {
                None => return false,
                Some(bk) => {
                    if from_front {
                        (line.frontsector, bk)
                    } else {
                        (bk, line.frontsector)
                    }
                }
            };
            if !crossable(g, ld, s1, s2) {
                return false;
            }
        }
        true
    }
}

/// Path from the player to the nearest of the goal points.
pub fn plan(g: &Game, goals: &[(f64, f64, bool)]) -> Option<Plan> {
    let mo = g.players[g.consoleplayer].mo?;
    let m = &g.mobjs[mo];
    let grid = Grid::build(g);
    let (px, py) = ((m.x >> 16) as f64, (m.y >> 16) as f64);
    let start = grid.cell_of(px, py)?;
    let n = grid.sec.len();
    let mut prev = vec![usize::MAX; n];
    let mut seen = vec![false; n];
    let mut q = VecDeque::new();
    seen[start] = true;
    q.push_back(start);
    let is_goal = |c: usize| -> Option<bool> {
        let (x, y) = grid.center(c);
        for &(gx, gy, u) in goals {
            if ((x - gx).powi(2) + (y - gy).powi(2)).sqrt() < 20.0 {
                return Some(u);
            }
        }
        None
    };
    let mut found = None;
    let mut sec_start = grid.sec[start];
    if sec_start == usize::MAX {
        sec_start = 0;
    }
    let _ = sec_start;
    while let Some(c) = q.pop_front() {
        if let Some(u) = is_goal(c) {
            found = Some((c, u));
            break;
        }
        let cx = c as i32 % grid.w;
        let cy = c as i32 / grid.w;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (nx, ny) = (cx + dx, cy + dy);
            if nx < 0 || ny < 0 || nx >= grid.w || ny >= grid.h {
                continue;
            }
            let nc = (ny * grid.w + nx) as usize;
            if seen[nc] {
                continue;
            }
            let ok = if c == start && grid.sec[c] == usize::MAX {
                grid.sec[nc] != usize::MAX
            } else {
                grid.edge_ok(g, c, nc)
            };
            if !ok {
                continue;
            }
            seen[nc] = true;
            prev[nc] = c;
            q.push_back(nc);
        }
    }
    if std::env::var("AUTOPILOT_DEBUG").is_ok() {
        let walk = grid.sec.iter().filter(|&&s| s != usize::MAX).count();
        let vis = seen.iter().filter(|&&s| s).count();
        eprintln!("autopilot: cells {} walkable {} visited {} start {:?} startsec {} goals {}", n, walk, vis, (px, py), grid.sec[start] as i64, goals.len());
    }
    if let Ok(path) = std::env::var("AUTOPILOT_PNG") {
        const Z: i32 = 4;
        let goalcells: Vec<usize> = goals.iter().filter_map(|&(x, y, _)| grid.cell_of(x, y)).collect();
        let pc = grid.cell_of(px, py);
        let mut raw = Vec::new();
        for ry in (0..grid.h * Z).rev() {
            raw.push(0);
            let cy = ry / Z;
            for rx in 0..grid.w * Z {
                let cx = rx / Z;
                let c = (cy * grid.w + cx) as usize;
                let px = if goalcells.contains(&c) || Some(c) == pc {
                    [255u8, 0, 0]
                } else if seen[c] {
                    [0u8, 200, 0]
                } else if grid.sec[c] != usize::MAX {
                    let f = (floor(g, grid.sec[c]) / 4 + 100).clamp(20, 250) as u8;
                    [f, f, f]
                } else {
                    [0, 0, 0]
                };
                raw.extend_from_slice(&px);
            }
        }
        let _ = std::fs::write(path, crate::draw::display::encode_png((grid.w * Z) as u32, (grid.h * Z) as u32, &raw));
    }
    let (end, use_at_end) = found?;
    let mut cells = vec![end];
    let mut c = end;
    while prev[c] != usize::MAX {
        c = prev[c];
        cells.push(c);
    }
    cells.reverse();
    let mut waypoints: Vec<(f64, f64)> = cells.iter().step_by(2).map(|&c| grid.center(c)).collect();
    waypoints.push(grid.center(end));
    let (ex, ey) = grid.center(end);
    let mut face = (ex, ey);
    let mut bestd = f64::MAX;
    for &(gx, gy, _) in goals {
        let d = (gx - ex).powi(2) + (gy - ey).powi(2);
        if d < bestd {
            bestd = d;
            face = (gx, gy);
        }
    }
    // the switch line is 24 units behind the goal point; find it
    let mut best = (f64::MAX, face);
    for line in &g.lvl.lines {
        if line.special == 0 {
            continue;
        }
        let (ax, ay) = vtx(g, line.v1);
        let (bx, by) = vtx(g, line.v2);
        let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
        let d = (mx - face.0).powi(2) + (my - face.1).powi(2);
        if d < best.0 {
            best = (d, (mx, my));
        }
    }
    Some(Plan { waypoints, use_at_end, face: best.1 })
}

/// Goal points for the exits of the current map: in front of exit switches
/// (used) and just past walk-over exit lines.
pub fn exit_goals(g: &Game) -> Vec<(f64, f64, bool)> {
    let mut out = Vec::new();
    for line in &g.lvl.lines {
        let (ax, ay) = vtx(g, line.v1);
        let (bx, by) = vtx(g, line.v2);
        let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
        let (dx, dy) = (bx - ax, by - ay);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        // front side normal points right of v1->v2
        let (nx, ny) = (dy / len, -dx / len);
        match line.special {
            11 | 51 => {
                out.push((mx + nx * 24.0, my + ny * 24.0, true));
                out.push((mx - nx * 24.0, my - ny * 24.0, true));
            }
            52 | 124 => {
                out.push((mx + nx * 24.0, my + ny * 24.0, false));
                out.push((mx - nx * 24.0, my - ny * 24.0, false));
            }
            _ => {}
        }
    }
    out
}

/// Turns plans into input reports, tic by tic.
pub struct Driver {
    pub plan: Option<Plan>,
    pub idx: usize,
    pub run: bool,
    last_pos: (f64, f64),
    last_move_tic: i32,
    pub done: bool,
    goal_kind: GoalKind,
    replans: i32,
    pub seen_level: bool,
    use_toggle: bool,
    last_use: i32,
}

#[derive(Clone, Copy)]
pub enum GoalKind {
    Exit,
    Point(f64, f64),
}

impl Driver {
    pub fn new(kind: GoalKind, run: bool) -> Driver {
        Driver {
            plan: None,
            idx: 0,
            run,
            last_pos: (0.0, 0.0),
            last_move_tic: 0,
            done: false,
            goal_kind: kind,
            replans: 0,
            seen_level: false,
            use_toggle: false,
            last_use: -1000,
        }
    }

    fn goals(&self, g: &Game) -> Vec<(f64, f64, bool)> {
        match self.goal_kind {
            GoalKind::Exit => exit_goals(g),
            GoalKind::Point(x, y) => vec![(x, y, false)],
        }
    }

    pub fn events(&mut self, g: &Game) -> Vec<Event> {
        let mut ev = Vec::new();
        if self.done || g.gamestate != crate::game::GameState::Level {
            return ev;
        }
        let Some(mo) = g.players[g.consoleplayer].mo else { return ev };
        if g.players[g.consoleplayer].health <= 0 {
            // dead: press use to come back
            self.use_toggle = !self.use_toggle;
            ev.push(if self.use_toggle { Event::KeyDown(g.cfg.key_use) } else { Event::KeyUp(g.cfg.key_use) });
            self.plan = None;
            return ev;
        }
        if self.plan.is_none() {
            self.plan = plan(g, &self.goals(g));
            self.idx = 0;
            self.last_move_tic = g.gametic;
            if self.plan.is_none() {
                self.done = true;
                eprintln!("autopilot: no path at tic {}", g.gametic);
                return ev;
            }
        }
        let m = &g.mobjs[mo];
        let (px, py) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
        if ((px - self.last_pos.0).powi(2) + (py - self.last_pos.1).powi(2)).sqrt() > 6.0 {
            self.last_pos = (px, py);
            self.last_move_tic = g.gametic;
        }
        let plan = self.plan.as_ref().unwrap();
        // skip waypoints already reached
        while self.idx < plan.waypoints.len() {
            let (wx, wy) = plan.waypoints[self.idx];
            if ((wx - px).powi(2) + (wy - py).powi(2)).sqrt() < 20.0 {
                self.idx += 1;
            } else {
                break;
            }
        }
        if self.idx >= plan.waypoints.len() {
            let use_end = plan.use_at_end;
            ev.push(Event::KeyUp(g.cfg.key_up));
            if use_end {
                let (fx, fy) = plan.face;
                let want = ((fy - py).atan2(fx - px) / (2.0 * std::f64::consts::PI) * 4294967296.0) as i64 as u32;
                let delta = want.wrapping_sub(m.angle) as i32;
                let s = g.cfg.mouse_sensitivity + 5;
                ev.push(Event::Mouse { buttons: 0, dx: -(delta >> 16) / 8 * 10 / s, dy: 0 });
                if g.gametic - self.last_use > 20 && (delta >> 16).abs() < 200 {
                    ev.push(Event::KeyDown(g.cfg.key_use));
                    self.last_use = g.gametic;
                } else {
                    ev.push(Event::KeyUp(g.cfg.key_use));
                }
                if g.gametic - self.last_move_tic > 200 {
                    self.plan = None;
                }
            } else {
                self.done = true;
            }
            return ev;
        }
        let (wx, wy) = plan.waypoints[self.idx];
        // stuck: use (doors) and fire; then plan again
        let stuck = g.gametic - self.last_move_tic;
        if stuck > 105 {
            self.plan = None;
            self.replans += 1;
            self.last_move_tic = g.gametic;
            return ev;
        }
        let want = ((wy - py).atan2(wx - px) / (2.0 * std::f64::consts::PI) * 4294967296.0) as i64 as u32;
        let delta = want.wrapping_sub(m.angle) as i32;
        let turn = delta >> 16;
        let s = g.cfg.mouse_sensitivity + 5;
        let mdx = -turn / 8 * 10 / s;
        ev.push(Event::Mouse { buttons: 0, dx: mdx, dy: 0 });
        ev.push(Event::KeyDown(g.cfg.key_up));
        if self.run {
            ev.push(Event::KeyDown(g.cfg.key_speed));
        }
        // fire at anything ahead, use doors when slowed down
        ev.push(Event::KeyDown(g.cfg.key_fire));
        if stuck > 10 && g.gametic - self.last_use > 60 {
            ev.push(Event::KeyDown(g.cfg.key_use));
            self.last_use = g.gametic;
        } else {
            ev.push(Event::KeyUp(g.cfg.key_use));
        }
        let _ = (fixed_mul as fn(i32, i32) -> i32, ANG90);
        ev
    }
}
