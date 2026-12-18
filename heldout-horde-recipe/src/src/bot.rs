//! A simple test pilot: walks to the exit, fights, holds the horde. Only produces commands
//! (as a player would); used with -record to make test recordings. Reads the game, never changes it.
use crate::game::fixed::*;
use crate::game::info::{mf, mt};
use crate::game::level::*;
use crate::game::*;
use std::collections::BinaryHeap;

pub struct Bot {
    path: Vec<(f64, f64)>,
    goal: Option<(f64, f64, bool)>, // x, y, is switch
    last_pos: (i32, i32),
    stuck: i32,
    tic: i32,
    replan: i32,
    level_id: (i32, i32, i32),
}

fn fx(v: Fixed) -> f64 {
    v as f64 / 65536.0
}

impl Bot {
    pub fn new() -> Bot {
        Bot { path: vec![], goal: None, last_pos: (0, 0), stuck: 0, tic: 0, replan: 0, level_id: (-1, -1, -1) }
    }

    fn sub_center(l: &Level, ss: usize) -> (f64, f64) {
        let s = &l.subsectors[ss];
        let (mut x, mut y) = (0.0, 0.0);
        for i in 0..s.numlines {
            let v = &l.vertexes[l.segs[s.firstline + i].v1];
            x += fx(v.x);
            y += fx(v.y);
        }
        let n = s.numlines.max(1) as f64;
        (x / n, y / n)
    }

    /// Line of sight between two points (simple: blocked by one-sided lines and closed openings).
    fn los(l: &Level, a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
        for line in &l.lines {
            let v1 = &l.vertexes[line.v1];
            let v2 = &l.vertexes[line.v2];
            let (x1, y1, x2, y2) = (fx(v1.x), fx(v1.y), fx(v2.x), fx(v2.y));
            let d = (b.0 - a.0) * (y2 - y1) - (b.1 - a.1) * (x2 - x1);
            if d.abs() < 1e-9 {
                continue;
            }
            let t = ((x1 - a.0) * (y2 - y1) - (y1 - a.1) * (x2 - x1)) / d;
            let u = ((x1 - a.0) * (b.1 - a.1) - (y1 - a.1) * (b.0 - a.0)) / d;
            if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&u) {
                continue;
            }
            let Some(bs) = line.backsector else { return false };
            let fs = &l.sectors[line.frontsector];
            let bs = &l.sectors[bs];
            let top = fx(fs.ceilingheight.min(bs.ceilingheight));
            let bot = fx(fs.floorheight.max(bs.floorheight));
            let z = a.2 + (b.2 - a.2) * t;
            if top - bot < 1.0 || z > top || z < bot {
                return false;
            }
        }
        true
    }

    fn is_door(special: i32) -> bool {
        matches!(special, 1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118)
    }

    fn plan(&mut self, g: &Game, from: (f64, f64), to: (f64, f64)) {
        let l = &g.lvl;
        let n = l.subsectors.len();
        let start = l.point_in_subsector((from.0 * 65536.0) as i32, (from.1 * 65536.0) as i32);
        let target = l.point_in_subsector((to.0 * 65536.0) as i32, (to.1 * 65536.0) as i32);
        let mut dist = vec![f64::INFINITY; n];
        let mut prev: Vec<Option<(usize, (f64, f64))>> = vec![None; n];
        let mut heap = BinaryHeap::new();
        dist[start] = 0.0;
        heap.push((std::cmp::Reverse(0u64), start));
        while let Some((std::cmp::Reverse(dk), u)) = heap.pop() {
            let du = dk as f64 / 16.0;
            if du > dist[u] + 1e-6 {
                continue;
            }
            if u == target {
                break;
            }
            let ss = &l.subsectors[u];
            let pu = prev[u].map(|p| p.1).unwrap_or(from);
            for i in 0..ss.numlines {
                let seg = &l.segs[ss.firstline + i];
                let line = &l.lines[seg.linedef];
                let Some(back) = seg.backsector else { continue };
                if back == FAKE_SECTOR || line.flags & ML_BLOCKING != 0 {
                    continue;
                }
                let v1 = &l.vertexes[seg.v1];
                let v2 = &l.vertexes[seg.v2];
                let (x1, y1, x2, y2) = (fx(v1.x), fx(v1.y), fx(v2.x), fx(v2.y));
                let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
                if len < 1.0 {
                    continue;
                }
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                // left of v1->v2 is the back side
                let (nx, ny) = (-(y2 - y1) / len, (x2 - x1) / len);
                let bx = mx + nx * 4.0;
                let by = my + ny * 4.0;
                let v = l.point_in_subsector((bx * 65536.0) as i32, (by * 65536.0) as i32);
                if v == u {
                    continue;
                }
                let fsec = &l.sectors[seg.frontsector];
                let bsec = &l.sectors[back];
                let step = fx(bsec.floorheight - fsec.floorheight);
                let gap = fx(bsec.ceilingheight.min(fsec.ceilingheight) - bsec.floorheight.max(fsec.floorheight));
                let door = Self::is_door(line.special) || line.special != 0 || bsec.tag != 0 || fsec.tag != 0 || l.sectors[back].specialdata.is_some();
                let mut cost = ((mx - pu.0).powi(2) + (my - pu.1).powi(2)).sqrt();
                if step > 24.0 || gap < 56.0 {
                    if !door && std::env::var_os("BOT_DEBUG2").is_some() {
                        eprintln!("[blocked] line {} special {} tag {} step {} gap {} at {:?}", seg.linedef, line.special, line.tag, step, gap, (mx, my));
                    }
                    if !door {
                        continue;
                    }
                    cost += 200.0;
                }
                if len < 34.0 {
                    cost += 300.0;
                }
                // damaging floors
                if matches!(bsec.special, 4 | 5 | 7 | 11 | 16) {
                    cost += 400.0;
                }
                let nd = dist[u] + cost;
                if std::env::var_os("BOT_DEBUG3").is_some() { eprintln!("  u {} -> v {} cost {} nd {} distv {}", u, v, cost, nd, dist[v]); }
                if nd < dist[v] {
                    dist[v] = nd;
                    prev[v] = Some((u, (mx, my)));
                    heap.push((std::cmp::Reverse((nd * 16.0) as u64), v));
                }
            }
        }
        let mut pts = vec![to];
        let mut c = target;
        let mut guard = 0;
        while let Some((p, pt)) = prev[c] {
            pts.push(pt);
            c = p;
            guard += 1;
            if guard > 10000 {
                break;
            }
        }
        if std::env::var_os("BOT_DEBUG").is_some() {
            let reach = dist.iter().filter(|d| d.is_finite()).count();
            let mut shown = 0;
            for u in 0..n {
                if !dist[u].is_finite() { continue; }
                let ss = &l.subsectors[u];
                for i in 0..ss.numlines {
                    let seg = &l.segs[ss.firstline + i];
                    let line = &l.lines[seg.linedef];
                    if seg.backsector.is_none() || shown > 12 { continue; }
                    let v1 = &l.vertexes[seg.v1];
                    let v2 = &l.vertexes[seg.v2];
                    let (x1, y1, x2, y2) = (fx(v1.x), fx(v1.y), fx(v2.x), fx(v2.y));
                    let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
                    let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                    let (nx, ny) = (-(y2 - y1) / len, (x2 - x1) / len);
                    let v = l.point_in_subsector(((mx + nx * 4.0) * 65536.0) as i32, ((my + ny * 4.0) * 65536.0) as i32);
                    if !dist[v].is_finite() {
                        shown += 1;
                        eprintln!("  edge u {} -> v {} line {} flags {} back {:?} seg ({},{})-({},{})", u, v, seg.linedef, line.flags, seg.backsector, x1, y1, x2, y2);
                    }
                }
            }
            let mut bb = (1e9f64, 1e9f64, -1e9f64, -1e9f64);
            for u in 0..n { if dist[u].is_finite() { let c = Self::sub_center(l, u); bb = (bb.0.min(c.0), bb.1.min(c.1), bb.2.max(c.0), bb.3.max(c.1)); } }
            eprintln!("bbox {:?} target center {:?}", bb, Self::sub_center(l, target));
            eprintln!("[plan] start {} target {} reached {} of {} found {}", start, target, reach, n, c == start);
        }
        if c != start {
            pts = vec![to];
        }
        pts.reverse();
        self.path = pts;
    }

    fn find_exit(g: &Game) -> Option<(f64, f64, bool)> {
        let l = &g.lvl;
        let mut best = None;
        for line in &l.lines {
            if matches!(line.special, 11 | 51 | 52 | 124 | 39 | 97 | 35) {
                let v1 = &l.vertexes[line.v1];
                let v2 = &l.vertexes[line.v2];
                let (x1, y1, x2, y2) = (fx(v1.x), fx(v1.y), fx(v2.x), fx(v2.y));
                let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt().max(1.0);
                let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                let switch = matches!(line.special, 11 | 51);
                // front side is right of v1->v2
                let (nx, ny) = ((y2 - y1) / len, -(x2 - x1) / len);
                let d = if switch { 24.0 } else { -8.0 };
                let p = (mx + nx * d, my + ny * d, switch);
                if best.is_none() || line.special == 11 || line.special == 52 {
                    best = Some(p);
                }
            }
        }
        best
    }

    pub fn think(&mut self, g: &Game) -> Ticcmd {
        self.tic += 1;
        if let Some(t) = g.opts.value("-botsave").and_then(|v| v.parse::<i32>().ok()) {
            if self.tic == t {
                let mut c = Ticcmd::default();
                c.buttons = BT_SPECIAL | crate::game::flow::BTS_SAVEGAME;
                return c;
            }
        }
        let mut cmd = Ticcmd::default();
        let pn = g.consoleplayer;
        let p = &g.players[pn];
        if g.gamestate != GameState::Level {
            if self.tic % 20 == 0 {
                cmd.buttons = BT_USE;
            }
            return cmd;
        }
        let Some(mo) = p.mo else { return cmd };
        let m = &g.lvl.mobjs[mo];
        if p.playerstate == PlayerState::Dead {
            if self.tic % 30 == 0 {
                cmd.buttons = BT_USE;
            }
            return cmd;
        }
        let lid = (g.gameepisode, g.gamemap, g.levelstarttic);
        if lid != self.level_id {
            self.level_id = lid;
            self.goal = Self::find_exit(g);
            self.path.clear();
            self.replan = 0;
        }
        let pos = (fx(m.x), fx(m.y));
        let eye = fx(m.z) + 41.0;
        // weapon choice
        let order = [(6, 3), (4, 3), (8, 1), (2, 1), (3, 0), (5, 2), (1, 0)];
        for (w, ammo) in order {
            let need = if w == 8 { 2 } else if w == 6 { 40 } else { 1 };
            if p.weaponowned[w] && p.ammo[ammo] >= need {
                if p.readyweapon != w as i32 && p.pendingweapon == WP_NOCHANGE && self.tic % 8 == 0 {
                    let num = if w == 8 { 2 } else { w };
                    cmd.buttons |= BT_CHANGE | ((num as u8) << BT_WEAPONSHIFT);
                }
                break;
            }
        }
        // target
        let mut target: Option<(f64, f64, f64)> = None;
        let mut bestd = 1500.0;
        for (i, o) in g.lvl.mobjs.iter().enumerate() {
            if o.removed || o.health <= 0 || i == mo {
                continue;
            }
            let shootable = o.flags & mf::COUNTKILL != 0 || o.type_ == mt::SKULL || o.type_ == mt::BOSSBRAIN;
            if !shootable {
                continue;
            }
            let d = ((fx(o.x) - pos.0).powi(2) + (fx(o.y) - pos.1).powi(2)).sqrt();
            if d < bestd && Self::los(&g.lvl, (pos.0, pos.1, eye), (fx(o.x), fx(o.y), fx(o.z) + fx(o.height) / 2.0)) {
                bestd = d;
                target = Some((fx(o.x), fx(o.y), d));
            }
        }
        let horde = g.horde.state != horde::HordeState::NotBegun;
        let mut want_angle: Option<f64> = None;
        let mut forward = 0i32;
        let mut side = 0i32;
        if let Some((tx, ty, d)) = target {
            want_angle = Some((ty - pos.1).atan2(tx - pos.0));
            if d < 160.0 {
                forward = -30;
            } else if d > 400.0 && self.goal.is_none() && !horde {
                forward = 40;
            }
            side = if (self.tic / 40) % 2 == 0 { 24 } else { -24 };
        }
        let p_health = p.health;
        let mut health_goal: Option<(f64, f64, bool)> = None;
        if p_health < 50 || p.ammo[2] < 40 {
            let mut bd = 2000.0;
            for o in &g.lvl.mobjs {
                let want = if p_health < 50 {
                    matches!(o.type_, mt::STIM | mt::MEDI | mt::SOULSPHERE | 62 | mt::INV)
                } else {
                    matches!(o.type_, mt::CELL | mt::CELLPACK)
                };
                if !o.removed && want {
                    let d = ((fx(o.x) - pos.0).powi(2) + (fx(o.y) - pos.1).powi(2)).sqrt();
                    if d < bd {
                        bd = d;
                        health_goal = Some((fx(o.x), fx(o.y), false));
                    }
                }
            }
        }
        if target.is_none() || !horde || health_goal.is_some() {
            // walk
            let goal = if health_goal.is_some() && horde {
                health_goal
            } else if horde {
                // pick up the nearest item
                let mut best: Option<(f64, f64)> = None;
                let mut bd = 1200.0;
                for o in &g.lvl.mobjs {
                    if !o.removed && o.flags & mf::SPECIAL != 0 {
                        let d = ((fx(o.x) - pos.0).powi(2) + (fx(o.y) - pos.1).powi(2)).sqrt();
                        if d < bd {
                            bd = d;
                            best = Some((fx(o.x), fx(o.y)));
                        }
                    }
                }
                best.map(|b| (b.0, b.1, false))
            } else {
                self.goal
            };
            if let Some(goal) = goal {
                self.replan -= 1;
                if self.path.is_empty() || self.replan <= 0 {
                    self.plan(g, pos, (goal.0, goal.1));
                    self.replan = 70;
                }
                while let Some(&w) = self.path.first() {
                    let d = ((w.0 - pos.0).powi(2) + (w.1 - pos.1).powi(2)).sqrt();
                    if d < 20.0 && self.path.len() > 1 {
                        self.path.remove(0);
                    } else {
                        break;
                    }
                }
                if let Some(&w) = self.path.first() {
                    let a = (w.1 - pos.1).atan2(w.0 - pos.0);
                    if target.is_none() {
                        want_angle = Some(a);
                        forward = 50;
                    } else {
                        // move toward waypoint while facing the target
                        let me = want_angle.unwrap();
                        let rel = a - me;
                        forward = (50.0 * rel.cos()) as i32;
                        side = (-40.0 * rel.sin()) as i32;
                    }
                    let gd = ((goal.0 - pos.0).powi(2) + (goal.1 - pos.1).powi(2)).sqrt();
                    if goal.2 && gd < 60.0 && self.tic % 2 == 0 {
                        cmd.buttons |= BT_USE;
                    }
                }
            }
        }
        // stuck: use and wiggle
        let ip = (m.x >> 16, m.y >> 16);
        if ip == self.last_pos && forward != 0 {
            self.stuck += 1;
        } else {
            self.stuck = 0;
        }
        self.last_pos = ip;
        if self.stuck > 6 {
            if self.tic % 2 == 0 {
                cmd.buttons |= BT_USE;
            }
            side = if (self.tic / 25) % 2 == 0 { 40 } else { -40 };
            if self.stuck > 60 {
                self.path.clear();
                self.stuck = 0;
            }
        }
        if let Some(a) = want_angle {
            let cur = m.angle as f64 / 4294967296.0 * std::f64::consts::TAU;
            let mut diff = a - cur;
            while diff > std::f64::consts::PI {
                diff -= std::f64::consts::TAU;
            }
            while diff < -std::f64::consts::PI {
                diff += std::f64::consts::TAU;
            }
            let units = diff / std::f64::consts::TAU * 65536.0;
            let turn = (units / 256.0).round().clamp(-6.0, 6.0) as i32 * 256;
            cmd.angleturn = turn as i16;
            if target.is_some() && diff.abs() < 0.06 && (self.tic % 4 != 0) {
                cmd.buttons |= BT_ATTACK;
            }
            if target.is_none() && diff.abs() > 1.0 {
                forward /= 4;
            }
        }
        if std::env::var_os("BOT_DEBUG").is_some() && self.tic % 35 == 0 {
            eprintln!("[bot] pos {:?} goal {:?} target {:?} fwd {} side {} turn {} buttons {} want {:?} ang {}", pos, self.goal, target, forward, side, cmd.angleturn, cmd.buttons, want_angle, m.angle >> 24);
        }
        cmd.forwardmove = forward.clamp(-50, 50) as i8;
        cmd.sidemove = side.clamp(-40, 40) as i8;
        cmd
    }
}
