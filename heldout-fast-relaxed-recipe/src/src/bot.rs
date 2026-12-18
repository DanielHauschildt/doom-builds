// A simple player for making test recordings (-record with -bot): walks to the nearest exit,
// opens doors, shoots monsters it sees. It only reads the game; its commands are recorded.
use crate::defs::*;
use crate::fixed::*;
use crate::flow::WiState;
use crate::game::Game;
use crate::tables::mf;
use std::collections::BinaryHeap;

pub struct Bot {
    pub limit: i32,
    path: Vec<(Fixed, Fixed)>,
    wp: usize,
    plan_tic: i32,
    last_pos: (Fixed, Fixed),
    still: i32,
    dodge: i32,
    dodge_dir: i8,
    map: i32,
    seed: u32,
    /// exit lines already tried without success
    pub skip_exit: Vec<usize>,
    pub want: Option<usize>,
    /// head for the nearest thing of this type first (e.g. a power-up)
    pub thing: Option<usize>,
}

const EXITS: [i32; 6] = [11, 51, 52, 124, 197, 198];
const DOORS: [i32; 10] = [1, 26, 27, 28, 31, 32, 33, 34, 117, 118];

impl Bot {
    pub fn new(limit: i32) -> Bot {
        Bot {
            limit,
            path: Vec::new(),
            wp: 0,
            plan_tic: -1000,
            last_pos: (0, 0),
            still: 0,
            dodge: 0,
            dodge_dir: 1,
            map: -1,
            seed: 12345,
            skip_exit: Vec::new(),
            want: None,
            thing: None,
        }
    }
    fn rnd(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
        self.seed >> 16
    }
}

fn mid(g: &Game, l: usize) -> (Fixed, Fixed) {
    let ln = &g.lines[l];
    let a = g.vertexes[ln.v1];
    let b = g.vertexes[ln.v2];
    (a.x / 2 + b.x / 2, a.y / 2 + b.y / 2)
}

impl Game {
    fn bot_plan(&mut self, b: &mut Bot) {
        let p = &self.players[self.consoleplayer];
        let mo = &self.mobjs[p.mo as usize];
        let (px, py) = (mo.x, mo.y);
        // goal: nearest exit line by straight distance, among those not skipped
        let mut goal = None;
        let mut bestd = i64::MAX;
        for (i, l) in self.lines.iter().enumerate() {
            if EXITS.contains(&l.special) && !b.skip_exit.contains(&i) {
                let (mx, my) = mid(self, i);
                let d = ((mx - px) as i64 >> 16).pow(2) + ((my - py) as i64 >> 16).pow(2);
                if d < bestd {
                    bestd = d;
                    goal = Some(i);
                }
            }
        }
        let Some(goal) = goal else { return };
        b.want = Some(goal);
        let gl = &self.lines[goal];
        let (gx, gy) = mid(self, goal);
        // point in front of the line (right side of v1 -> v2)
        let len = (((gl.dx as f64) * (gl.dx as f64) + (gl.dy as f64) * (gl.dy as f64)).sqrt()).max(1.0);
        let walk = gl.special == 52 || gl.special == 124 || gl.special == 198;
        let dist = if walk { -24.0 } else { 24.0 };
        let tx = gx + ((gl.dy as f64) / len * dist * 65536.0) as i32;
        let ty = gy - ((gl.dx as f64) / len * dist * 65536.0) as i32;
        let (mut tx, mut ty) = (tx, ty);
        if let Some(tt) = b.thing {
            let mut bd = i64::MAX;
            for m in self.mobjs.iter() {
                if !m.removed && m.type_ == tt {
                    let d = (((m.x - px) >> 16) as i64).pow(2) + (((m.y - py) >> 16) as i64).pow(2);
                    if d < bd {
                        bd = d;
                        tx = m.x;
                        ty = m.y;
                    }
                }
            }
        }
        // grid search, cells of 16 units
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for v in &self.vertexes {
            x0 = x0.min(v.x >> 16);
            y0 = y0.min(v.y >> 16);
            x1 = x1.max(v.x >> 16);
            y1 = y1.max(v.y >> 16);
        }
        const CS: i32 = 16;
        let gw = ((x1 - x0) / CS + 2) as usize;
        let gh = ((y1 - y0) / CS + 2) as usize;
        let cell_pt = |i: usize| -> (i32, i32) { (x0 + (i % gw) as i32 * CS + CS / 2, y0 + (i / gw) as i32 * CS + CS / 2) };
        let mut csec = vec![0usize; gw * gh];
        for i in 0..gw * gh {
            let (x, y) = cell_pt(i);
            csec[i] = self.subsectors[self.point_in_subsector(x << 16, y << 16)].sector;
        }
        // lines per bucket of 128 units
        let bw = gw / 8 + 1;
        let bh = gh / 8 + 1;
        let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); bw * bh];
        for (li, l) in self.lines.iter().enumerate() {
            let a = self.vertexes[l.v1];
            let bb = self.vertexes[l.v2];
            let bx0 = (((a.x.min(bb.x) >> 16) - x0 - 24) / (CS * 8)).max(0) as usize;
            let bx1 = ((((a.x.max(bb.x) >> 16) - x0 + 24) / (CS * 8)).max(0) as usize).min(bw - 1);
            let by0 = (((a.y.min(bb.y) >> 16) - y0 - 24) / (CS * 8)).max(0) as usize;
            let by1 = ((((a.y.max(bb.y) >> 16) - y0 + 24) / (CS * 8)).max(0) as usize).min(bh - 1);
            for by in by0..=by1 {
                for bx in bx0..=bx1 {
                    buckets[by * bw + bx].push(li);
                }
            }
        }
        let cross = |ax: i32, ay: i32, bx: i32, by: i32| -> Option<(bool, i32)> {
            // returns None if blocked, else (crossed any line, extra cost)
            let bi = (((ax - x0) / (CS * 8)) as usize).min(bw - 1) + (((ay - y0) / (CS * 8)) as usize).min(bh - 1) * bw;
            let mut extra = 0;
            for &li in &buckets[bi] {
                let l = &self.lines[li];
                let p = self.vertexes[l.v1];
                let q = self.vertexes[l.v2];
                let (px, py, qx, qy) = ((p.x >> 16) as i64, (p.y >> 16) as i64, (q.x >> 16) as i64, (q.y >> 16) as i64);
                let (ax, ay, bx, by) = (ax as i64, ay as i64, bx as i64, by as i64);
                let d1 = (qx - px) * (ay - py) - (qy - py) * (ax - px);
                let d2 = (qx - px) * (by - py) - (qy - py) * (bx - px);
                let d3 = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
                let d4 = (bx - ax) * (qy - ay) - (by - ay) * (qx - ax);
                if (d1 > 0) != (d2 > 0) && (d3 > 0) != (d4 > 0) && d1 != 0 && d2 != 0 {
                    if [26, 27, 28, 32, 33, 34, 99, 133, 134, 135, 136, 137].contains(&l.special) {
                        return None;
                    }
                    let special = l.special != 0 && !EXITS.contains(&l.special);
                    if l.backsector.is_none() {
                        return None;
                    }
                    if l.flags & ML_BLOCKING != 0 && !special {
                        return None;
                    }
                    if special {
                        extra += 32;
                    }
                }
            }
            Some((true, extra))
        };
        let to_cell = |x: Fixed, y: Fixed| -> usize {
            let cx = (((x >> 16) - x0) / CS).clamp(0, gw as i32 - 1) as usize;
            let cy = (((y >> 16) - y0) / CS).clamp(0, gh as i32 - 1) as usize;
            cy * gw + cx
        };
        // solid things that don't move
        let mut solid = vec![false; gw * gh];
        for m in self.mobjs.iter() {
            if m.removed || m.flags & mf::SOLID == 0 || m.flags & mf::SHOOTABLE != 0 {
                continue;
            }
            let r = (m.radius >> 16) + 16;
            let (mx, my) = (m.x >> 16, m.y >> 16);
            let mut yy = my - r;
            while yy <= my + r {
                let mut xx = mx - r;
                while xx <= mx + r {
                    solid[to_cell(xx << 16, yy << 16)] = true;
                    xx += CS / 2;
                }
                yy += CS / 2;
            }
        }
        let start = to_cell(px, py);
        let target = to_cell(tx, ty);
        let n = gw * gh;
        let mut dist = vec![i64::MAX; n];
        let mut prev = vec![usize::MAX; n];
        let mut heap = BinaryHeap::new();
        dist[start] = 0;
        heap.push(std::cmp::Reverse((0i64, start)));
        while let Some(std::cmp::Reverse((d, c))) = heap.pop() {
            if d > dist[c] {
                continue;
            }
            if c == target {
                break;
            }
            let (cx, cy) = ((c % gw) as i32, (c / gw) as i32);
            let (ax, ay) = cell_pt(c);
            let fs = &self.sectors[csec[c]];
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= gw as i32 || ny >= gh as i32 {
                    continue;
                }
                let t = ny as usize * gw + nx as usize;
                if solid[t] && t != target {
                    continue;
                }
                let (bx, by) = cell_pt(t);
                let Some((_, extra)) = cross(ax, ay, bx, by) else { continue };
                let tight = extra == 0
                    && [(12, 0), (-12, 0), (0, 12), (0, -12)].iter().any(|&(ox, oy)| match cross(bx, by, bx + ox, by + oy) {
                        None => true,
                        Some((_, e)) => e > 0,
                    });
                let extra = extra + if tight { 100 } else { 0 };
                let bk = &self.sectors[csec[t]];
                let special_cross = extra % 100 > 0;
                let open = bk.ceilingheight.min(fs.ceilingheight) - bk.floorheight.max(fs.floorheight);
                if !special_cross && (bk.floorheight - fs.floorheight > 24 * FRACUNIT || open < 56 * FRACUNIT) {
                    continue;
                }
                let nd = d + 16 + extra as i64;
                if nd < dist[t] {
                    dist[t] = nd;
                    prev[t] = c;
                    heap.push(std::cmp::Reverse((nd, t)));
                }
            }
        }
        let mut s = target;
        if dist[target] == i64::MAX {
            let mut bd = i64::MAX;
            for i in 0..n {
                if dist[i] != i64::MAX {
                    let (x, y) = cell_pt(i);
                    let d = ((x - (tx >> 16)) as i64).pow(2) + ((y - (ty >> 16)) as i64).pow(2);
                    if d < bd {
                        bd = d;
                        s = i;
                    }
                }
            }
            if std::env::var_os("BOTDBG").is_some() {
                eprintln!("unreachable: {} of {} cells reached", dist.iter().filter(|&&d| d != i64::MAX).count(), n);
            }
        }
        let mut cells = Vec::new();
        while s != start && s != usize::MAX {
            cells.push(s);
            s = prev[s];
        }
        cells.reverse();
        // every 3rd cell as waypoint, and the last
        let mut path: Vec<(Fixed, Fixed)> = Vec::new();
        for (k, &c) in cells.iter().enumerate() {
            if k % 2 == 1 || k + 1 == cells.len() {
                let (x, y) = cell_pt(c);
                path.push((x << 16, y << 16));
            }
        }
        if dist[target] != i64::MAX {
            path.push((tx, ty));
        }
        b.path = path;
        b.wp = 0;
    }

    /// The command for this tic.
    pub fn bot_cmd(&mut self, b: &mut Bot) -> TicCmd {
        let mut c = TicCmd::default();
        match self.gamestate {
            GameState::Level => {}
            GameState::Intermission => {
                // hurry only where the intermission waits for it
                if self.inter.state == WiState::StatCount && (self.inter.sp_state >= 10 || (self.deathmatch != 0 && self.inter.sp_state >= 4)) && self.inter.bcnt % 40 == 0 {
                    c.buttons = BT_ATTACK;
                }
                return c;
            }
            _ => {
                if self.gametic % 40 == 0 {
                    c.buttons = BT_USE;
                }
                return c;
            }
        }
        let cp = self.consoleplayer;
        if self.players[cp].playerstate != PlayerState::Live {
            if self.gametic % 20 == 0 {
                c.buttons = BT_USE;
            }
            b.plan_tic = -1000;
            return c;
        }
        if b.map != self.gamemap || self.gametic - b.plan_tic > 70 || b.wp >= b.path.len() {
            if b.map != self.gamemap {
                b.skip_exit.clear();
                b.map = self.gamemap;
            }
            self.bot_plan(b);
            b.plan_tic = self.gametic;
        }
        let pmo = self.players[cp].mo;
        let (px, py, pang) = {
            let m = &self.mobjs[pmo as usize];
            (m.x, m.y, m.angle)
        };
        if std::env::var_os("BOTDBG").is_some() && self.gametic % 100 == 0 {
            eprintln!("tic {} pos ({},{}) wp {}/{} next {:?} goal {:?} skip {:?}", self.gametic, px >> 16, py >> 16, b.wp, b.path.len(),
                b.path.get(b.wp).map(|p| (p.0 >> 16, p.1 >> 16)), b.want, b.skip_exit);
        }
        // stuck?
        let moved = ((px - b.last_pos.0).abs() + (py - b.last_pos.1).abs()) >> 16;
        b.last_pos = (px, py);
        if moved < 1 {
            b.still += 1;
        } else {
            b.still = 0;
        }
        if b.still > 12 && b.dodge == 0 {
            b.dodge = 10 + (b.rnd() % 15) as i32;
            b.dodge_dir = if b.rnd() & 1 == 0 { 1 } else { -1 };
            b.still = 0;
        }
        // enemies
        let mut target = None;
        let mut best = i64::MAX;
        for i in 0..self.mobjs.len() {
            let m = &self.mobjs[i];
            if m.removed || m.flags & mf::COUNTS_AS_KILL == 0 || m.health <= 0 || m.flags & mf::SHOOTABLE == 0 {
                continue;
            }
            let d = (((m.x - px) >> 16) as i64).pow(2) + (((m.y - py) >> 16) as i64).pow(2);
            if d < best && d < 900 * 900 {
                if self.check_sight(pmo, i as MobjId) {
                    best = d;
                    target = Some(i);
                }
            }
        }
        let aim = if let Some(t) = target {
            let m = &self.mobjs[t];
            Some(point_to_angle2(px, py, m.x, m.y))
        } else {
            None
        };
        // waypoint
        while b.wp < b.path.len() {
            let (wx, wy) = b.path[b.wp];
            let d = (((wx - px) >> 16) as i64).pow(2) + (((wy - py) >> 16) as i64).pow(2);
            if d < 20 * 20 && b.wp + 1 < b.path.len() {
                b.wp += 1;
            } else {
                break;
            }
        }
        let walk_ang = b.path.get(b.wp).map(|&(wx, wy)| point_to_angle2(px, py, wx, wy));
        let want = aim.or(walk_ang);
        if let Some(a) = want {
            let diff = a.wrapping_sub(pang) as i32;
            c.angleturn = ((diff >> 16).clamp(-1280, 1280) as i16) & !0xff;
            if let Some(a2) = aim {
                let d2 = a2.wrapping_sub(pang) as i32;
                if d2.unsigned_abs() < ANG45 / 4 {
                    c.buttons |= BT_ATTACK;
                }
            }
            if let Some(wa) = walk_ang {
                let wd = wa.wrapping_sub(pang) as i32;
                if aim.is_none() {
                    c.forwardmove = if wd.unsigned_abs() < ANG45 { 50 } else { 8 };
                } else {
                    // move along while aiming
                    let f = finecosine(fine(wd as u32));
                    let s = finesine(fine(wd as u32));
                    c.forwardmove = ((f as i64 * 40) >> 16) as i8;
                    c.sidemove = (-((s as i64 * 40) >> 16)) as i8;
                }
            }
        }
        if b.dodge > 0 {
            b.dodge -= 1;
            c.sidemove = 40 * b.dodge_dir;
            c.forwardmove = if b.dodge > 5 { -25 } else { 25 };
        }
        // use doors and switches near us, every other tic
        if self.gametic & 1 == 0 {
            for (i, l) in self.lines.iter().enumerate() {
                if l.special == 0 || !(DOORS.contains(&l.special) || EXITS.contains(&l.special) || b.still > 4) {
                    continue;
                }
                let (mx, my) = mid(self, i);
                let d = (((mx - px) >> 16) as i64).pow(2) + (((my - py) >> 16) as i64).pow(2);
                if d < 72 * 72 {
                    c.buttons |= BT_USE;
                    break;
                }
            }
        }
        c
    }
}
