//! The kart racing rules of the variant: course, grid, driving, rivals, powers and the race.
#![allow(dead_code)]
use super::defs::*;
use super::sound::{sfx, Source};
use super::*;

pub const POW_NONE: i32 = 0;
pub const POW_SEEKER: i32 = 1;
pub const POW_PLASMA: i32 = 2;
pub const POW_SLICK: i32 = 3;
pub const POW_BURST: i32 = 4;
pub const POW_SHIELD: i32 = 5;
pub const POW_WARP: i32 = 6;
pub const POWER_NAMES: [&str; 7] = ["", "SEEKER", "PLASMA", "SLICK", "BURST", "SHIELD", "WARP"];
pub const POWER_ICONS: [&str; 7] = ["", "ROCKA0", "CELLA0", "POL5A0", "PSTRA0", "PINVA0", "TFOGA0"];
/// §6.2, rows are powers 1..6, columns G 0..3.
const POWER_TABLE: [[i32; 4]; 6] = [[0, 64, 80, 64], [96, 64, 48, 32], [128, 64, 32, 0], [32, 48, 64, 80], [0, 16, 16, 32], [0, 0, 16, 48]];

pub const RIVAL_TYPES: [usize; 7] = [MT_TROOP, MT_SERGEANT, MT_BRUISER, MT_SHOTGUY, MT_SHADOWS, MT_POSSESSED, MT_SKULL];
pub const RIVAL_NAMES: [&str; 7] = ["imp", "demon", "baron", "sergeant", "spectre", "zombieman", "lost soul"];

/// Order of neighbors: E, NE, N, NW, W, SW, S, SE.
pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

const UNIT: i32 = FRACUNIT;

#[derive(Clone, Default, Debug)]
pub struct Racer {
    pub mo: MobjId,
    pub player: Option<usize>,
    pub rival: Option<usize>,
    pub cmd: TicCmd,
    pub prev_buttons: u8,
    pub throttle_count: i32,
    pub burst: i32,
    pub shield: i32,
    pub spin: i32,
    pub roll: i32,
    pub stall: i32,
    pub volley: i32,
    pub spin_angle: Angle,
    pub drifting: bool,
    pub drift_dir: i32,
    pub charge: i32,
    pub air: i32,
    pub power: i32,
    pub power_held: i32,
    pub last_fire: i32,
    pub on_spin_floor: bool,
    pub last_sq: usize,
    pub laps: i32,
    pub finished: bool,
    pub finish_place: i32,
    pub finish_time: i32,
    pub lap_start: i32,
    pub best_lap: Option<i32>,
    pub lap_msg: i32,
    pub finish_msg: i32,
    pub outside: i32,
    pub use_hold: i32,
    pub slow: i32,
    pub wrong: i32,
    pub stuck: i32,
    pub backup: i32,
    pub position: i32,
    /// goes up by 1 at every warp or teleport (the camera snaps)
    pub warps: u32,
}

#[derive(Clone, Default)]
pub struct Race {
    pub racers: Vec<Racer>,
    pub col0: i32,
    pub row0: i32,
    pub ncols: i32,
    pub nrows: i32,
    pub open: Vec<bool>,
    pub sqsector: Vec<usize>,
    pub moves: Vec<u8>,
    pub dist: Vec<i32>,
    pub next: Vec<i32>,
    pub goal: Vec<bool>,
    pub start_sq: usize,
    pub d: i32,
    pub laps: i32,
    pub grid_angle: Angle,
    pub slots: Vec<(Fixed, Fixed)>,
    pub order: Vec<usize>,
    pub first_finish: Option<i32>,
    pub over_at: Option<i32>,
    pub finishers: i32,
    pub exited: bool,
}

fn exact_side(px: i64, py: i64, x1: i64, y1: i64, dx: i64, dy: i64) -> u8 {
    if dx == 0 {
        if px <= x1 {
            return (dy > 0) as u8;
        }
        return (dy < 0) as u8;
    }
    if dy == 0 {
        if py <= y1 {
            return (dx < 0) as u8;
        }
        return (dx > 0) as u8;
    }
    let a = dy * (px - x1);
    let b = (py - y1) * dx;
    if b < a { 0 } else { 1 }
}

/// angle magnitude of a signed angle difference, compared with degrees exactly
fn abs_angle(d: i32) -> u64 {
    (d as i64).unsigned_abs()
}
fn deg_gt(a: u64, deg: u64) -> bool {
    a * 360 > deg << 32
}
fn deg_ge(a: u64, deg: u64) -> bool {
    a * 360 >= deg << 32
}
fn deg_lt(a: u64, deg: u64) -> bool {
    a * 360 < deg << 32
}

impl Race {
    pub fn sq_of(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let c = (x >> 21) - self.col0; // floor(x / 32 units)
        let r = (y >> 21) - self.row0;
        if c < 0 || r < 0 || c >= self.ncols || r >= self.nrows {
            return None;
        }
        Some((r * self.ncols + c) as usize)
    }
    pub fn center(&self, sq: usize) -> (Fixed, Fixed) {
        let c = sq as i32 % self.ncols + self.col0;
        let r = sq as i32 / self.ncols + self.row0;
        ((c * 32 + 16) << 16, (r * 32 + 16) << 16)
    }
    pub fn neighbor(&self, sq: usize, dir: usize) -> Option<usize> {
        let c = sq as i32 % self.ncols + DIRS[dir].0;
        let r = sq as i32 / self.ncols + DIRS[dir].1;
        if c < 0 || r < 0 || c >= self.ncols || r >= self.nrows {
            return None;
        }
        Some((r * self.ncols + c) as usize)
    }
    pub fn is_course(&self, sq: usize) -> bool {
        self.dist[sq] >= 0
    }
    /// Follow next squares up to n times, stopping at a goal.
    pub fn follow(&self, mut sq: usize, n: i32) -> usize {
        for _ in 0..n {
            if self.next[sq] < 0 {
                break;
            }
            sq = self.next[sq] as usize;
        }
        sq
    }
    pub fn progress(&self, r: usize) -> i32 {
        let rc = &self.racers[r];
        let dist = if self.dist.is_empty() { 0 } else { self.dist[rc.last_sq].max(0) };
        rc.laps * self.d + self.d - dist
    }
}

impl Game {
    // ---- f and g ----
    pub fn racer_f(&self, id: MobjId) -> Fixed {
        let m = self.mo(id);
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        fixed_mul(m.momx, finecosine(an)).wrapping_add(fixed_mul(m.momy, finesine(an)))
    }
    pub fn racer_g(&self, id: MobjId) -> Fixed {
        let m = self.mo(id);
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        fixed_mul(m.momy, finecosine(an)).wrapping_sub(fixed_mul(m.momx, finesine(an)))
    }
    pub fn racer_set_fg(&mut self, id: MobjId, f: Fixed, g: Fixed) {
        let m = self.mo_mut(id);
        let an = (m.angle >> ANGLETOFINESHIFT) as usize;
        m.momx = fixed_mul(f, finecosine(an)).wrapping_sub(fixed_mul(g, finesine(an)));
        m.momy = fixed_mul(f, finesine(an)).wrapping_add(fixed_mul(g, finecosine(an)));
    }
    pub fn race_clock(&self) -> i32 {
        self.leveltime - 105
    }
    fn on_ground(&self, id: MobjId) -> bool {
        let m = self.mo(id);
        m.z <= m.floorz
    }
    pub fn flat_is_slow(&self, pic: i32) -> bool {
        pic >= 0 && (pic as usize) < self.slow_flat.len() && self.slow_flat[pic as usize]
    }
    fn sector_slow(&self, s: usize) -> bool {
        let sec = &self.sectors[s];
        self.flat_is_slow(sec.floorpic) || matches!(sec.special, 4 | 5 | 7 | 11 | 16)
    }
    fn sector_spinning(&self, s: usize) -> bool {
        matches!(self.sectors[s].special, 4 | 11 | 16)
    }

    // ---- §2.1 step 1 ----
    pub fn kart_open_doors(&mut self) {
        let back_specials = [1, 26, 27, 28, 31, 32, 33, 34, 117, 118];
        let tag_specials = [2, 4, 29, 46, 61, 63, 86, 90, 99, 103, 105, 106, 108, 109, 111, 112, 114, 115, 133, 134, 135, 136, 137];
        let other = [3, 16, 42, 50, 75, 76, 107, 110, 113, 116];
        let mut targets: Vec<usize> = Vec::new();
        for li in 0..self.lines.len() {
            let sp = self.lines[li].special;
            if back_specials.contains(&sp) {
                let sn = self.lines[li].sidenum[1];
                if sn >= 0 {
                    targets.push(self.sides[sn as usize].sector);
                }
            } else if tag_specials.contains(&sp) {
                let tag = self.lines[li].tag;
                for s in 0..self.sectors.len() {
                    if self.sectors[s].tag == tag {
                        targets.push(s);
                    }
                }
            }
        }
        for s in targets {
            let h = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
            if h > self.sectors[s].ceilingheight {
                self.sectors[s].ceilingheight = h;
            }
        }
        for li in 0..self.lines.len() {
            let sp = self.lines[li].special;
            if back_specials.contains(&sp) || tag_specials.contains(&sp) || other.contains(&sp) {
                self.lines[li].special = 0;
            }
        }
        for s in self.sectors.iter_mut() {
            if s.special == 10 || s.special == 14 {
                s.special = 0;
            }
        }
    }

    // ---- §2.2 ----
    pub fn kart_build_course(&mut self) {
        let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for &(x, y) in &self.vertexes {
            minx = minx.min(x >> 16);
            miny = miny.min(y >> 16);
            maxx = maxx.max(x >> 16);
            maxy = maxy.max(y >> 16);
        }
        if self.vertexes.is_empty() {
            minx = 0;
            miny = 0;
            maxx = 0;
            maxy = 0;
        }
        let col0 = minx.div_euclid(32);
        let row0 = miny.div_euclid(32);
        let ncols = maxx.div_euclid(32) - col0 + 1;
        let nrows = maxy.div_euclid(32) - row0 + 1;
        let n = (ncols * nrows) as usize;
        let mut race = std::mem::take(&mut self.race);
        race.col0 = col0;
        race.row0 = row0;
        race.ncols = ncols;
        race.nrows = nrows;
        race.open = vec![false; n];
        race.sqsector = vec![0; n];
        race.moves = vec![0; n];
        race.dist = vec![-1; n];
        race.next = vec![-1; n];
        race.goal = vec![false; n];

        // line geometry in whole units
        struct L {
            x1: i64,
            y1: i64,
            x2: i64,
            y2: i64,
        }
        let ls: Vec<L> = self
            .lines
            .iter()
            .map(|l| L { x1: (l.v1.0 >> 16) as i64, y1: (l.v1.1 >> 16) as i64, x2: (l.v2.0 >> 16) as i64, y2: (l.v2.1 >> 16) as i64 })
            .collect();
        let fl = |s: usize| (self.sectors[s].floorheight >> 16) as i64;
        let cl = |s: usize| (self.sectors[s].ceilingheight >> 16) as i64;

        // inside test, row by row (doubled coordinates)
        for r in 0..nrows {
            let py2 = 2 * (((r + row0) * 32 + 16) as i64) + 1;
            // hits: (num, den, line) with x*2 = num/den
            let mut hits: Vec<(i64, i64, usize)> = Vec::new();
            for (i, l) in ls.iter().enumerate() {
                if l.y1 == l.y2 {
                    continue;
                }
                let (ya, yb) = (2 * l.y1.min(l.y2), 2 * l.y1.max(l.y2));
                if !(py2 > ya && py2 < yb) {
                    continue;
                }
                let mut num = 2 * l.x1 * (l.y2 - l.y1) + (py2 - 2 * l.y1) * (l.x2 - l.x1);
                let mut den = l.y2 - l.y1;
                if den < 0 {
                    num = -num;
                    den = -den;
                }
                hits.push((num, den, i));
            }
            for c in 0..ncols {
                let cx2 = 2 * (((c + col0) * 32 + 16) as i64);
                let mut best: Option<(i64, i64, usize)> = None;
                for &(num, den, i) in &hits {
                    if (num as i128) < (cx2 as i128) * (den as i128) {
                        continue;
                    }
                    match best {
                        None => best = Some((num, den, i)),
                        Some((bn, bd, bi)) => {
                            let lhs = num as i128 * bd as i128;
                            let rhs = bn as i128 * den as i128;
                            if lhs < rhs || (lhs == rhs && i < bi) {
                                best = Some((num, den, i));
                            }
                        }
                    }
                }
                let Some((_, _, li)) = best else { continue };
                let l = &ls[li];
                let cross = (l.x2 - l.x1) * (py2 - 2 * l.y1) - (l.y2 - l.y1) * (cx2 - 2 * l.x1);
                let sn = if cross <= 0 { self.lines[li].sidenum[0] } else { self.lines[li].sidenum[1] };
                if sn < 0 {
                    continue;
                }
                let s = self.sides[sn as usize].sector;
                let sq = (r * ncols + c) as usize;
                race.sqsector[sq] = s;
                if cl(s) - fl(s) >= 56 {
                    race.open[sq] = true;
                }
            }
        }

        // index lines by squares
        let mut cells: Vec<Vec<u32>> = vec![Vec::new(); n];
        for (i, l) in ls.iter().enumerate() {
            let c1 = (l.x1.min(l.x2) as i32).div_euclid(32) - col0;
            let c2 = (l.x1.max(l.x2) as i32).div_euclid(32) - col0;
            let r1 = (l.y1.min(l.y2) as i32).div_euclid(32) - row0;
            let r2 = (l.y1.max(l.y2) as i32).div_euclid(32) - row0;
            for r in r1.max(0)..=r2.min(nrows - 1) {
                for c in c1.max(0)..=c2.min(ncols - 1) {
                    cells[(r * ncols + c) as usize].push(i as u32);
                }
            }
        }
        let mut stamp = vec![0u32; ls.len()];
        let mut stampv = 0u32;
        // orthogonal and diagonal moves
        let mut ortho_ok = vec![[false; 8]; n];
        for pass in 0..2 {
            for sq in 0..n {
                if !race.open[sq] {
                    continue;
                }
                for dir in 0..8 {
                    let diag = dir % 2 == 1;
                    if (pass == 0) == diag {
                        continue;
                    }
                    let Some(nb) = race.neighbor(sq, dir) else { continue };
                    if !race.open[nb] {
                        continue;
                    }
                    let (s0, s1) = (race.sqsector[sq], race.sqsector[nb]);
                    if fl(s1) > fl(s0) + 24 {
                        continue;
                    }
                    if diag {
                        // both orthogonal moves that make the same corner
                        let a = (dir + 7) % 8;
                        let b = (dir + 1) % 8;
                        if !ortho_ok[sq][a] || !ortho_ok[sq][b] {
                            continue;
                        }
                    }
                    let (ax, ay) = race.center(sq);
                    let (bx, by) = race.center(nb);
                    let (ax, ay, bx, by) = ((ax >> 16) as i64, (ay >> 16) as i64, (bx >> 16) as i64, (by >> 16) as i64);
                    stampv += 1;
                    let mut blocked = false;
                    let mut cellset = vec![sq, nb];
                    if diag {
                        let c = sq as i32 % ncols;
                        let r = sq as i32 / ncols;
                        let (dc, dr) = DIRS[dir];
                        cellset.push((r * ncols + c + dc) as usize);
                        cellset.push(((r + dr) * ncols + c) as usize);
                    }
                    'outer: for &cell in &cellset {
                        for &li in &cells[cell] {
                            let li = li as usize;
                            if stamp[li] == stampv {
                                continue;
                            }
                            stamp[li] = stampv;
                            let l = &ls[li];
                            let (ldx, ldy) = (l.x2 - l.x1, l.y2 - l.y1);
                            let sa = exact_side(ax, ay, l.x1, l.y1, ldx, ldy);
                            let sb = exact_side(bx, by, l.x1, l.y1, ldx, ldy);
                            if sa == sb {
                                continue;
                            }
                            let e1 = exact_side(l.x1, l.y1, ax, ay, bx - ax, by - ay);
                            let e2 = exact_side(l.x2, l.y2, ax, ay, bx - ax, by - ay);
                            if e1 == e2 {
                                continue;
                            }
                            let line = &self.lines[li];
                            if line.sidenum[1] < 0 || line.flags & 3 != 0 {
                                blocked = true;
                                break 'outer;
                            }
                            let fs = self.sides[line.sidenum[0] as usize].sector;
                            let bs = self.sides[line.sidenum[1] as usize].sector;
                            let open = cl(fs).min(cl(bs)) - fl(fs).max(fl(bs));
                            if open < 56 {
                                blocked = true;
                                break 'outer;
                            }
                            let (dsec, ssec) = if sb == 0 { (fs, bs) } else { (bs, fs) };
                            if fl(dsec) > fl(ssec) + 24 {
                                blocked = true;
                                break 'outer;
                            }
                        }
                    }
                    if !blocked {
                        ortho_ok[sq][dir] = true;
                        race.moves[sq] |= 1 << dir;
                    }
                }
            }
        }
        let costs: Vec<[i32; 8]> = (0..n)
            .map(|sq| {
                let mut c = [0; 8];
                for dir in 0..8 {
                    if race.moves[sq] & (1 << dir) != 0 {
                        let nb = race.neighbor(sq, dir).unwrap();
                        let s = race.sqsector[nb];
                        let base = if dir % 2 == 1 { 45 } else { 32 };
                        let mult = if self.sector_spinning(s) { 3 } else if self.sector_slow(s) { 2 } else { 1 };
                        c[dir] = base * mult;
                    }
                }
                c
            })
            .collect();

        // start square
        let st = self.playerstarts[0].unwrap();
        let (sx, sy) = ((st.x as i32) << 16, (st.y as i32) << 16);
        let mut start = None;
        let mut bestd = i32::MAX;
        for sq in 0..n {
            if !race.open[sq] {
                continue;
            }
            let (cx, cy) = race.center(sq);
            let d = approx_distance(cx.wrapping_sub(sx), cy.wrapping_sub(sy));
            if d < bestd {
                bestd = d;
                start = Some(sq);
            }
        }
        let start = start.unwrap_or_else(|| crate::fatal("kart: the map has no open square"));
        race.start_sq = start;

        // forward Dijkstra from the start (reachability and highest cost)
        let fwd = dijkstra(n, &[start], |u, out: &mut Vec<(usize, i32)>| {
            for dir in 0..8 {
                if race.moves[u] & (1 << dir) != 0 {
                    out.push((race.neighbor(u, dir).unwrap(), costs[u][dir]));
                }
            }
        });
        // reverse adjacency: for u, which v have a move v->u
        let back = |u: usize, out: &mut Vec<(usize, i32)>| {
            for dir in 0..8 {
                // v = neighbor of u in dir; move v -> u is in direction (dir+4)%8
                if let Some(v) = race.neighbor(u, dir) {
                    let rd = (dir + 4) % 8;
                    if race.moves[v] & (1 << rd) != 0 {
                        out.push((v, costs[v][rd]));
                    }
                }
            }
        };
        let near_line = |sq: usize, specials: &[i32]| -> bool {
            let (cx, cy) = race.center(sq);
            let (px, py) = ((cx >> 16) as i64, (cy >> 16) as i64);
            for (i, l) in self.lines.iter().enumerate() {
                if !specials.contains(&l.special) {
                    continue;
                }
                let g = &ls[i];
                if px < g.x1.min(g.x2) - 64 || px > g.x1.max(g.x2) + 64 || py < g.y1.min(g.y2) - 64 || py > g.y1.max(g.y2) + 64 {
                    continue;
                }
                let (dx, dy) = ((g.x2 - g.x1) as i128, (g.y2 - g.y1) as i128);
                let (ox, oy) = ((px - g.x1) as i128, (py - g.y1) as i128);
                let dd = dx * dx + dy * dy;
                let t = ox * dx + oy * dy;
                let d2_ok = if dd == 0 || t <= 0 {
                    ox * ox + oy * oy <= 4096
                } else if t >= dd {
                    let (ex, ey) = ((px - g.x2) as i128, (py - g.y2) as i128);
                    ex * ex + ey * ey <= 4096
                } else {
                    let cr = ox * dy - oy * dx;
                    cr * cr <= 4096 * dd
                };
                if d2_ok {
                    return true;
                }
            }
            false
        };
        let mut goals: Vec<usize> = Vec::new();
        for pass in 0..2 {
            let specials: &[i32] = if pass == 0 { &[11, 52] } else { &[51, 124] };
            goals = (0..n)
                .filter(|&sq| race.open[sq] && (near_line(sq, specials) || (pass == 0 && self.sectors[race.sqsector[sq]].special == 11)))
                .collect();
            if goals.iter().any(|&g| fwd[g] >= 0) {
                break;
            }
            goals.clear();
        }
        let mut dist = if goals.is_empty() { vec![-1; n] } else { dijkstra(n, &goals, back) };
        if goals.is_empty() || dist[start] < 2048 {
            let mut best = start;
            for sq in 0..n {
                if fwd[sq] > fwd[best] {
                    best = sq;
                }
            }
            goals = vec![best];
            dist = dijkstra(n, &goals, back);
        }
        for &g in &goals {
            race.goal[g] = true;
        }
        for sq in 0..n {
            if dist[sq] < 0 || race.goal[sq] {
                continue;
            }
            let mut bestv = i32::MAX;
            let mut bestn = -1;
            for dir in 0..8 {
                if race.moves[sq] & (1 << dir) != 0 {
                    let nb = race.neighbor(sq, dir).unwrap();
                    if dist[nb] >= 0 && costs[sq][dir] + dist[nb] < bestv {
                        bestv = costs[sq][dir] + dist[nb];
                        bestn = nb as i32;
                    }
                }
            }
            race.next[sq] = bestn;
        }
        race.dist = dist;
        race.d = race.dist[start].max(1);
        race.laps = if race.d >= 8192 { 3 } else { ((24576 + race.d - 1) / race.d).min(9) };
        self.race = race;

        // specials that ended the level are gone
        for l in self.lines.iter_mut() {
            if matches!(l.special, 11 | 51 | 52 | 124) {
                l.special = 0;
            }
        }
        for s in self.sectors.iter_mut() {
            if s.special == 11 {
                s.special = 0;
            }
        }
    }

    // ---- §2.4 ----
    fn slot_point(&self, s: usize, back: i32) -> (Fixed, Fixed) {
        let st = self.playerstarts[0].unwrap();
        let (sx, sy) = ((st.x as i32) << 16, (st.y as i32) << 16);
        let an = (self.race.grid_angle >> ANGLETOFINESHIFT) as usize;
        let (c, sn) = (finecosine(an), finesine(an));
        let b = 72 * (s as i32 / 2) + back;
        let side = if s % 2 == 0 { 24 } else { -24 };
        let x = sx.wrapping_sub(b.wrapping_mul(c)).wrapping_sub(side * sn);
        let y = sy.wrapping_sub(b.wrapping_mul(sn)).wrapping_add(side * c);
        (x, y)
    }

    /// The point test of §2.4. On success the found heights stay for place_at.
    fn point_fails(&mut self, id: MobjId, x: Fixed, y: Fixed) -> bool {
        match self.race.sq_of(x, y) {
            Some(sq) if self.race.open[sq] => {}
            _ => return true,
        }
        if !self.check_position(id, x, y) {
            return true;
        }
        self.tmceilingz.wrapping_sub(self.tmfloorz) < 56 * FRACUNIT
    }

    pub fn kart_fill_grid(&mut self) {
        let race = &mut self.race;
        let a = race.start_sq;
        let b = race.follow(a, 4);
        let (ax, ay) = race.center(a);
        let (bx, by) = race.center(b);
        race.grid_angle = point_to_angle2(ax, ay, bx, by);
        race.racers.clear();
        race.order.clear();
        race.first_finish = None;
        race.over_at = None;
        race.finishers = 0;
        race.exited = false;
        let ga = race.grid_angle;
        let nrivals = self.num_rivals;
        let nplayers = (0..4).filter(|&p| self.playeringame[p]).count();
        // racer order: players, then rivals
        for p in 0..4 {
            if self.playeringame[p] {
                self.race.racers.push(Racer { player: Some(p), mo: NONE, ..Default::default() });
            }
        }
        for i in 0..nrivals {
            self.race.racers.push(Racer { rival: Some(i), mo: NONE, ..Default::default() });
        }
        let start = self.race.start_sq;
        for r in 0..self.race.racers.len() {
            let rc = &mut self.race.racers[r];
            rc.last_sq = start;
            rc.position = r as i32 + 1;
        }
        // grid order: rivals in slots 0.., then players
        let mut grid: Vec<usize> = (nplayers..nplayers + nrivals).collect();
        grid.extend(0..nplayers);
        // creation: players first in number order, then rivals
        for k in 0..nplayers {
            let p = self.race.racers[k].player.unwrap();
            let slot = nrivals + k;
            let (x, y) = self.slot_point(slot, 0);
            self.player_starting_values(p);
            let id = self.spawn_player_body(p, x, y, ga);
            self.mo_mut(id).racer = Some(k);
            self.race.racers[k].mo = id;
            self.put_on_slot(id, slot);
        }
        for i in 0..nrivals {
            let r = nplayers + i;
            let (x, y) = self.slot_point(i, 0);
            let ty = RIVAL_TYPES[i];
            let id = self.spawn_mobj(x, y, ONFLOORZ, ty);
            {
                let m = self.mo_mut(id);
                m.radius = 16 * FRACUNIT;
                m.height = 56 * FRACUNIT;
                m.health = 100;
                m.flags = MF_SOLID | MF_SHOOTABLE | MF_PICKUP_ITEMS | MF_DROPOFF | if ty == MT_SHADOWS { MF_SHADOW } else { 0 };
                m.angle = ga;
                m.racer = Some(r);
            }
            self.race.racers[r].mo = id;
            self.put_on_slot(id, i);
        }
        self.race.order = grid;
        for (k, &r) in self.race.order.clone().iter().enumerate() {
            self.race.racers[r].position = k as i32 + 1;
        }
    }

    fn put_on_slot(&mut self, id: MobjId, slot: usize) {
        for t in 0..9 {
            let (x, y) = self.slot_point(slot, 32 * t);
            if !self.point_fails(id, x, y) {
                self.place_at(id, x, y);
                let fz = self.mo(id).floorz;
                self.mo_mut(id).z = fz;
                return;
            }
        }
        let (x, y) = self.slot_point(slot, 0);
        self.check_position(id, x, y);
        self.place_at(id, x, y);
        let fz = self.mo(id).floorz;
        self.mo_mut(id).z = fz;
    }

    /// Chapter 04 §7.4.
    pub fn player_starting_values(&mut self, p: usize) {
        let pl = &mut self.players[p];
        let (frags, k, i, s) = (pl.frags, pl.killcount, pl.itemcount, pl.secretcount);
        *pl = Player::default();
        pl.frags = frags;
        pl.killcount = k;
        pl.itemcount = i;
        pl.secretcount = s;
        pl.usedown = true;
        pl.attackdown = true;
        pl.playerstate = PlayerState::Live;
        pl.health = self.flow.initial_health;
        pl.readyweapon = 1;
        pl.pendingweapon = 1;
        pl.weaponowned[0] = true;
        pl.weaponowned[1] = true;
        pl.ammo[0] = self.flow.initial_bullets;
        pl.maxammo = [200, 50, 300, 50];
        pl.mo = NONE;
    }

    /// Chapter 04 §7.1 steps 2-9.
    pub fn spawn_player_body(&mut self, p: usize, x: Fixed, y: Fixed, angle: Angle) -> MobjId {
        let id = self.spawn_mobj(x, y, ONFLOORZ, MT_PLAYER);
        {
            let health = self.players[p].health;
            let m = self.mo_mut(id);
            if p > 0 {
                m.flags |= (p as i32) << MF_TRANSSHIFT;
            }
            m.angle = angle;
            m.player = Some(p);
            m.health = health;
            m.radius = 16 * FRACUNIT;
            m.height = 56 * FRACUNIT;
        }
        let deathmatch = self.deathmatch != 0;
        let pl = &mut self.players[p];
        pl.mo = id;
        pl.playerstate = PlayerState::Live;
        pl.refire = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.message = None;
        pl.viewheight = VIEWHEIGHT;
        if deathmatch {
            pl.cards = [true; 6];
        }
        id
    }

    // ---- warps ----
    fn fog_at(&mut self, x: Fixed, y: Fixed, z: Fixed) {
        let fog = self.spawn_mobj(x, y, z, MT_TFOG);
        self.start_sound_mobj(fog, sfx("telept"));
    }

    /// §2.3: warp after a lap.
    fn lap_warp(&mut self, r: usize) {
        let id = self.race.racers[r].mo;
        let f = self.racer_f(id);
        let (ox, oy, oz) = (self.mo(id).x, self.mo(id).y, self.mo(id).z);
        let above = oz.wrapping_sub(self.mo(id).floorz);
        let mut chosen = None;
        for s in 0..12 {
            let (x, y) = self.slot_point(s, 0);
            if !self.point_fails(id, x, y) {
                chosen = Some((x, y));
                break;
            }
        }
        let (x, y) = match chosen {
            Some(p) => p,
            None => {
                let p = self.slot_point(0, 0);
                self.check_position(id, p.0, p.1);
                p
            }
        };
        self.place_at(id, x, y);
        let ga = self.race.grid_angle;
        {
            let m = self.mo_mut(id);
            m.z = m.floorz.wrapping_add(above);
            m.angle = ga;
        }
        self.racer_set_fg(id, f, 0);
        self.tr(format_args!("lapwarp racer {} f {} to {},{} z {}", r, f, x >> 16, y >> 16, self.mo(id).z >> 16));
        let rc = &mut self.race.racers[r];
        rc.last_sq = self.race.start_sq;
        rc.warps = rc.warps.wrapping_add(1);
        if rc.spin != 0 {
            rc.spin_angle = ga;
        }
        let nz = self.mo(id).z;
        self.fog_at(ox, oy, oz);
        self.fog_at(x, y, nz);
    }

    /// §4.1 step 3 and the warp power: move to a course square, facing its next one.
    /// Tries the square and then up to 8 next squares. Returns false if all fail.
    fn warp_to_square(&mut self, r: usize, sq: usize, keep_f: bool) -> bool {
        let id = self.race.racers[r].mo;
        let f = self.racer_f(id);
        let (ox, oy, oz) = (self.mo(id).x, self.mo(id).y, self.mo(id).z);
        let mut s = sq;
        let mut found = None;
        for _ in 0..9 {
            let (x, y) = self.race.center(s);
            if !self.point_fails(id, x, y) {
                found = Some((s, x, y));
                break;
            }
            if self.race.next[s] < 0 {
                break;
            }
            s = self.race.next[s] as usize;
        }
        let Some((s, x, y)) = found else {
            self.tr(format_args!("warpfail racer {}", r));
            return false;
        };
        self.tr(format_args!("warp racer {} keepf {} to sq {} ({},{})", r, keep_f, s, x >> 16, y >> 16));
        self.place_at(id, x, y);
        let face = if self.race.next[s] >= 0 {
            let (nx, ny) = self.race.center(self.race.next[s] as usize);
            point_to_angle2(x, y, nx, ny)
        } else {
            self.mo(id).angle
        };
        {
            let m = self.mo_mut(id);
            m.z = m.floorz;
            m.angle = face;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        if keep_f {
            self.racer_set_fg(id, f, 0);
        }
        let rc = &mut self.race.racers[r];
        rc.last_sq = s;
        rc.warps = rc.warps.wrapping_add(1);
        rc.outside = 0;
        rc.use_hold = 0;
        rc.slow = 0;
        rc.wrong = 0;
        if rc.spin != 0 {
            rc.spin_angle = face;
        }
        let nz = self.mo(id).z;
        self.fog_at(ox, oy, oz);
        self.fog_at(x, y, nz);
        true
    }

    // ---- §3.4 ----
    pub fn racer_start_spin(&mut self, r: usize) {
        let rc = &mut self.race.racers[r];
        if rc.spin != 0 || rc.shield != 0 || rc.finished {
            return;
        }
        let id = rc.mo;
        let a = self.mobjs[id as usize].angle;
        let rc = &mut self.race.racers[r];
        rc.spin = 35;
        rc.spin_angle = a;
        rc.drifting = false;
        rc.charge = 0;
        rc.burst = 0;
        self.tr(format_args!("spin racer {}", r));
        let ps = self.info.mobjinfo[self.mo(id).ty].painsound;
        if ps != 0 {
            self.start_sound_mobj(id, ps as usize);
        }
    }

    /// Chapter 07 §6 with the variant's rule for racers.
    pub fn damage_mobj(&mut self, target: MobjId, inflictor: Option<MobjId>, source: Option<MobjId>, damage: i32, direct_missile: bool) {
        let t = self.mo(target);
        if t.flags & MF_SHOOTABLE == 0 || t.health <= 0 {
            return;
        }
        if let Some(r) = t.racer {
            let was = self.race.racers[r].spin;
            self.racer_start_spin(r);
            if direct_missile && was == 0 && self.race.racers[r].spin == 35 {
                self.mo_mut(target).momz = 6 * FRACUNIT;
            }
            return;
        }
        let mut damage = damage;
        if t.flags & MF_SKULLFLY != 0 {
            let m = self.mo_mut(target);
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
        }
        let player = self.mo(target).player;
        if player.is_some() && self.gameskill == 0 {
            damage >>= 1;
        }
        if let Some(inf) = inflictor {
            if self.mo(target).flags & MF_NOCLIP == 0 {
                let saw = source
                    .and_then(|s| self.mo(s).player)
                    .map(|p| self.players[p].readyweapon == 7)
                    .unwrap_or(false);
                if !saw {
                    let (ix, iy, iz) = (self.mo(inf).x, self.mo(inf).y, self.mo(inf).z);
                    let tm = self.mo(target).clone();
                    let mut ang = point_to_angle2(ix, iy, tm.x, tm.y);
                    let mass = self.info.mobjinfo[tm.ty].mass;
                    let mut thrust = (damage.wrapping_mul(FRACUNIT >> 3).wrapping_mul(100)) / mass.max(1);
                    if damage < 40 && damage > tm.health && tm.z - iz > 64 * FRACUNIT && (self.p_random() & 1) != 0 {
                        ang = ang.wrapping_add(ANG180);
                        thrust = thrust.wrapping_mul(4);
                    }
                    let an = (ang >> ANGLETOFINESHIFT) as usize;
                    let m = self.mo_mut(target);
                    m.momx = m.momx.wrapping_add(fixed_mul(thrust, finecosine(an)));
                    m.momy = m.momy.wrapping_add(fixed_mul(thrust, finesine(an)));
                }
            }
        }
        let m = self.mo_mut(target);
        m.health -= damage;
        if m.health <= 0 {
            self.kill_mobj(source, target);
            return;
        }
        let pc = self.info.mobjinfo[self.mo(target).ty].painchance;
        if self.p_random() < pc && self.mo(target).flags & MF_SKULLFLY == 0 {
            self.mo_mut(target).flags |= MF_JUSTHIT;
            let ps = self.info.mobjinfo[self.mo(target).ty].painstate as usize;
            self.set_mobj_state(target, ps);
        }
        self.mo_mut(target).reactiontime = 0;
        let tty = self.mo(target).ty;
        if self.mo(target).threshold == 0 || tty == MT_VILE {
            if let Some(s) = source {
                if s != target && self.mo(s).ty != MT_VILE {
                    self.mo_mut(target).target = Some(s);
                    self.mo_mut(target).threshold = 100;
                    let info = &self.info.mobjinfo[tty];
                    if self.mo(target).state == info.spawnstate as usize && info.seestate != 0 {
                        let ss = info.seestate as usize;
                        self.set_mobj_state(target, ss);
                    }
                }
            }
        }
    }

    /// Chapter 07 §7.
    pub fn kill_mobj(&mut self, source: Option<MobjId>, target: MobjId) {
        {
            let m = self.mo_mut(target);
            m.flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
            if m.ty != MT_SKULL {
                m.flags &= !MF_NOGRAVITY;
            }
            m.flags |= MF_CORPSE | MF_DROPOFF;
            m.height >>= 2;
        }
        let counts = self.mo(target).flags & MF_COUNTKILL != 0;
        if let Some(p) = source.and_then(|s| self.mo(s).player) {
            if counts {
                self.players[p].killcount += 1;
            }
        } else if !self.netgame && counts {
            self.players[0].killcount += 1;
        }
        let ty = self.mo(target).ty;
        let info = self.info.mobjinfo[ty].clone();
        let st = if self.mo(target).health < -info.spawnhealth && info.xdeathstate != 0 { info.xdeathstate } else { info.deathstate };
        self.set_mobj_state(target, st as usize);
        let r = self.p_random() & 3;
        let m = self.mo_mut(target);
        m.tics -= r;
        if m.tics < 1 {
            m.tics = 1;
        }
    }

    // ---- §6.1 ----
    pub fn touch_special_thing(&mut self, item: MobjId, toucher: MobjId) {
        let (iz, tz, th) = (self.mo(item).z, self.mo(toucher).z, self.mo(toucher).height);
        let delta = iz.wrapping_sub(tz);
        if delta > th || delta < -8 * FRACUNIT {
            return;
        }
        if self.mo(toucher).health <= 0 {
            return;
        }
        if self.mo(item).ty != MT_MISC71_BACKPACK {
            return;
        }
        let Some(r) = self.mo(toucher).racer else { return };
        if self.race.racers[r].power != POW_NONE || self.race.racers[r].roll != 0 || self.race.racers[r].finished {
            return;
        }
        let rnd = self.p_random();
        let n = self.race.racers.len() as i32;
        let g = ((self.race.racers[r].position - 1) * 4 / n.max(1)).clamp(0, 3) as usize;
        let mut sum = 0;
        let mut power = POW_WARP;
        for (k, row) in POWER_TABLE.iter().enumerate() {
            sum += row[g];
            if sum > rnd {
                power = k as i32 + 1;
                break;
            }
        }
        {
            let rc = &mut self.race.racers[r];
            rc.power = power;
            rc.power_held = 0;
            rc.roll = 35;
        }
        self.tr(format_args!("pickup racer {} pos {} G {} r {} power {}", r, self.race.racers[r].position, g, rnd, power));
        if let Some(p) = self.mo(toucher).player {
            self.players[p].bonuscount += 6;
            if p == self.consoleplayer {
                self.start_sound(Source::Nowhere, sfx("itemup"));
            }
        }
        let m = self.mo_mut(item);
        m.flags &= !MF_PICKUP;
        m.resting = true;
        m.reactiontime = 350;
    }

    // ---- §6.3 ----
    fn racer_shot(&mut self, r: usize, ty: usize, speed: Fixed) -> MobjId {
        let body = self.race.racers[r].mo;
        let (x, y, z, angle) = { let m = self.mo(body); (m.x, m.y, m.z, m.angle) };
        let th = self.spawn_mobj(x, y, z.wrapping_add(24 * FRACUNIT), ty);
        let ss = self.info.mobjinfo[ty].seesound;
        if ss != 0 {
            self.start_sound_mobj(th, ss as usize);
        }
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        {
            let m = self.mo_mut(th);
            m.target = Some(body);
            m.angle = angle;
            m.momx = fixed_mul(speed, finecosine(an));
            m.momy = fixed_mul(speed, finesine(an));
            m.momz = 0;
        }
        self.check_missile_spawn(th);
        th
    }

    fn fire_power(&mut self, r: usize) {
        let power = self.race.racers[r].power;
        if power == POW_NONE {
            return;
        }
        let lt = self.leveltime;
        {
            let rc = &mut self.race.racers[r];
            rc.power = POW_NONE;
            rc.power_held = 0;
            rc.last_fire = lt;
        }
        let body = self.race.racers[r].mo;
        self.tr(format_args!("fire racer {} power {}", r, power));
        match power {
            POW_SEEKER => {
                let pos = self.race.racers[r].position;
                let ahead = if pos >= 2 {
                    let o = self.race.order[(pos - 2) as usize];
                    if self.race.racers[o].finished { None } else { Some(self.race.racers[o].mo) }
                } else {
                    None
                };
                let th = self.racer_shot(r, MT_ROCKET, 24 * FRACUNIT);
                let m = self.mo_mut(th);
                m.tracer = ahead;
                m.reactiontime = 175;
                m.seeker = true;
            }
            POW_PLASMA => {
                self.race.racers[r].volley = 9;
                let sp = self.info.mobjinfo[MT_PLASMA].speed;
                self.racer_shot(r, MT_PLASMA, sp);
            }
            POW_SLICK => {
                let (x, y, a) = { let m = self.mo(body); (m.x, m.y, m.angle.wrapping_add(ANG180)) };
                let an = (a >> ANGLETOFINESHIFT) as usize;
                let id = self.spawn_mobj(x.wrapping_add(40 * finecosine(an)), y.wrapping_add(40 * finesine(an)), ONFLOORZ, MT_GIBS);
                let m = self.mo_mut(id);
                m.flags |= MF_DROPPED;
                m.target = Some(body);
                m.reactiontime = 1050;
                m.slick = true;
            }
            POW_BURST => {
                let rc = &mut self.race.racers[r];
                rc.burst = rc.burst.max(52);
            }
            POW_SHIELD => self.race.racers[r].shield = 175,
            POW_WARP => {
                let mut sq = self.race.racers[r].last_sq;
                let mut cost = 0;
                while cost < 1024 {
                    let nx = self.race.next[sq];
                    if nx < 0 {
                        break;
                    }
                    let nx = nx as usize;
                    if self.race.goal[nx] {
                        break;
                    }
                    let c = self.race.dist[sq] - self.race.dist[nx];
                    cost += c;
                    sq = nx;
                }
                self.warp_to_square(r, sq, true);
            }
            _ => {}
        }
    }

    /// A seeker in flight (§6.3), at the start of its turn.
    pub fn seeker_turn(&mut self, id: MobjId) {
        self.mo_mut(id).reactiontime -= 1;
        if self.mo(id).reactiontime <= 0 {
            self.explode_missile(id);
            return;
        }
        if let Some(t) = self.mo(id).tracer {
            let tm = self.mo(t);
            if !tm.removed && tm.racer.map(|r| !self.race.racers[r].finished).unwrap_or(false) {
                let (tx, ty, tz) = (tm.x, tm.y, tm.z);
                let m = self.mo(id);
                let b = point_to_angle2(m.x, m.y, tx, ty);
                let d = b.wrapping_sub(m.angle) as i32;
                let lim = 0x0400_0000i32;
                let na = if d.unsigned_abs() <= lim as u32 { b } else if d > 0 { m.angle.wrapping_add(lim as u32) } else { m.angle.wrapping_sub(lim as u32) };
                let mz = tz.wrapping_add(24 * FRACUNIT).wrapping_sub(m.z).clamp(-4 * FRACUNIT, 4 * FRACUNIT);
                let mm = self.mo_mut(id);
                mm.angle = na;
                mm.momz = mz;
            }
        }
        let an = (self.mo(id).angle >> ANGLETOFINESHIFT) as usize;
        let m = self.mo_mut(id);
        m.momx = fixed_mul(24 * FRACUNIT, finecosine(an));
        m.momy = fixed_mul(24 * FRACUNIT, finesine(an));
    }

    // ---- bump ----
    pub fn racer_bump(&mut self, mover: MobjId, other: MobjId) {
        let mass = |g: &Game, id: MobjId| -> i64 {
            let m = g.mo(id);
            if let Some(r) = m.racer {
                if g.race.racers[r].shield != 0 {
                    return 2000;
                }
            }
            g.info.mobjinfo[m.ty].mass as i64
        };
        let m = mass(self, mover);
        let n = mass(self, other);
        let (vx, vy) = (self.mo(mover).momx as i64, self.mo(mover).momy as i64);
        let tot = (m + n).max(1);
        {
            let o = self.mo_mut(other);
            o.momx = o.momx.wrapping_add((vx * m / tot) as i32);
            o.momy = o.momy.wrapping_add((vy * m / tot) as i32);
        }
        {
            let mm = self.mo_mut(mover);
            mm.momx = (vx * n / tot) as i32;
            mm.momy = (vy * n / tot) as i32;
        }
        self.tr(format_args!("bump {} -> {} m {} n {}", mover, other, m, n));
        if vx.abs().max(vy.abs()) >= 8 * FRACUNIT as i64 {
            self.tr(format_args!("punch {}", other));
            self.start_sound_mobj(other, sfx("punch"));
        }
    }

    // ---- §5 ----
    fn rival_top_speed(&self, r: usize) -> i32 {
        let mut t = 14 + self.gameskill.clamp(0, 4) + if self.fastparm { 2 } else { 0 };
        let mut best: Option<i32> = None;
        for (i, rc) in self.race.racers.iter().enumerate() {
            if rc.player.is_some() && !rc.finished {
                let p = self.race.progress(i);
                best = Some(best.map_or(p, |b: i32| b.max(p)));
            }
        }
        if let Some(b) = best {
            let l = self.race.progress(r) - b;
            if l > 2048 {
                t -= 2;
            } else if l > 1024 {
                t -= 1;
            } else if l < -2048 {
                t += 2;
            } else if l < -1024 {
                t += 1;
            }
        }
        t
    }

    /// Make a rival's command (§5 steps 1-6).
    fn rival_command(&mut self, r: usize) -> TicCmd {
        let id = self.race.racers[r].mo;
        let tgt = self.race.follow(self.race.racers[r].last_sq, 4);
        let (tx, ty) = self.race.center(tgt);
        let (x, y, angle) = { let m = self.mo(id); (m.x, m.y, m.angle) };
        let delta = point_to_angle2(x, y, tx, ty).wrapping_sub(angle) as i32;
        let ad = abs_angle(delta);
        let f = self.racer_f(id);
        let started = self.race_clock() >= 0;
        let mut cmd = TicCmd::default();
        let turn = (delta / 65536).clamp(-640, 640);
        cmd.angleturn = turn as i16;
        cmd.forwardmove = if deg_gt(ad, 60) && f > 10 * UNIT { -50 } else { 50 };
        let rc = &self.race.racers[r];
        let use_ = if !rc.drifting {
            deg_ge(ad, 25) && f >= 12 * UNIT
        } else {
            !(deg_lt(ad, 8) || (delta as i64).signum() == -(rc.drift_dir as i64))
        };
        if use_ {
            cmd.buttons |= BT_USE;
        }
        // stuck
        let rc = &mut self.race.racers[r];
        if rc.backup > 0 {
            rc.backup -= 1;
            cmd.forwardmove = -50;
            cmd.angleturn = if delta > 0 { -640 } else { 640 };
        } else if started {
            if f < 2 * UNIT {
                rc.stuck += 1;
                if rc.stuck >= 35 {
                    rc.stuck = 0;
                    rc.backup = 23;
                    cmd.forwardmove = -50;
                    cmd.angleturn = if delta > 0 { -640 } else { 640 };
                }
            } else {
                rc.stuck = 0;
            }
        }
        // fire
        let rc = &self.race.racers[r];
        if rc.power != POW_NONE && rc.roll == 0 && !rc.finished {
            let my = self.race.progress(r);
            let mypos = rc.position;
            let fire = match rc.power {
                POW_SEEKER | POW_WARP => true,
                POW_PLASMA => self.race.racers.iter().enumerate().any(|(i, o)| {
                    i != r && !o.finished && o.position < mypos && self.race.progress(i) - my <= 1024
                }),
                POW_SLICK => self.race.racers.iter().enumerate().any(|(i, o)| {
                    i != r && !o.finished && o.position > mypos && my - self.race.progress(i) <= 768
                }),
                POW_BURST => deg_lt(ad, 10),
                POW_SHIELD => self.thinkers.iter().any(|t| {
                    if let Thinker::Mobj(s) = t {
                        let sm = self.mo(*s);
                        !sm.removed && sm.seeker && sm.flags & MF_MISSILE != 0 && sm.tracer == Some(id)
                            && approx_distance(sm.x.wrapping_sub(x), sm.y.wrapping_sub(y)) <= 384 * FRACUNIT
                    } else {
                        false
                    }
                }),
                _ => false,
            } || rc.power_held >= 350;
            if fire {
                cmd.buttons |= BT_ATTACK;
            }
        }
        cmd
    }

    /// §4.1 after step 1: the rivals' tics, and the racer tic of a finished player (§4.2).
    pub fn rivals_tic(&mut self) {
        for r in 0..self.race.racers.len() {
            if self.race.racers[r].rival.is_some() {
                let cmd = self.rival_command(r);
                self.race.racers[r].cmd = cmd;
                self.racer_tic(r);
            }
        }
    }

    /// A command made by the rivals' rules for a player's racer (for testing and the -autodrive option).
    pub fn ai_cmd_for_player(&mut self, p: usize) -> TicCmd {
        match self.race.racers.iter().position(|rc| rc.player == Some(p)) {
            Some(r) if self.gamestate == GameState::Level => self.rival_command(r),
            _ => TicCmd::default(),
        }
    }

    /// The player's part: replaces chapter 04 §9.2 step 4.
    pub fn player_racer_tic(&mut self, p: usize) {
        let Some(r) = self.race.racers.iter().position(|rc| rc.player == Some(p)) else { return };
        if self.race.racers[r].mo != self.players[p].mo {
            return;
        }
        if self.race.racers[r].finished {
            let cmd = self.rival_command(r);
            self.players[p].cmd = cmd;
        }
        self.race.racers[r].cmd = self.players[p].cmd;
        self.racer_tic(r);
    }

    /// §3.3.
    pub fn racer_tic(&mut self, r: usize) {
        let id = self.race.racers[r].mo;
        let mut cmd = self.race.racers[r].cmd;
        if cmd.buttons & BT_SPECIAL != 0 {
            cmd.buttons = 0;
        }
        let clock = self.race_clock();
        let is_player = self.race.racers[r].player.is_some();
        // step 1
        if clock < 0 {
            let rc = &mut self.race.racers[r];
            if cmd.forwardmove > 0 {
                rc.throttle_count += 1;
            } else {
                rc.throttle_count = 0;
            }
            rc.prev_buttons = cmd.buttons;
            return;
        }
        if clock == 0 && is_player {
            let rc = &mut self.race.racers[r];
            let tc = rc.throttle_count;
            if (1..=15).contains(&rc.throttle_count) {
                rc.burst = rc.burst.max(35);
            } else if rc.throttle_count >= 36 {
                rc.stall = 18;
            }
            self.tr(format_args!("start racer {} count {} burst {} stall {}", r, tc, self.race.racers[r].burst, self.race.racers[r].stall));
        }
        let on_ground = self.on_ground(id);
        self.onground = on_ground;
        let sec = self.subsectors[self.mo(id).subsector].sector;
        // spinning floor
        let on_spin = on_ground && self.sector_spinning(sec);
        let entered = on_spin && !self.race.racers[r].on_spin_floor;
        self.race.racers[r].on_spin_floor = on_spin;
        if entered {
            self.racer_start_spin(r);
        }
        let slow = on_ground && self.sector_slow(sec);
        // step 2
        let rc = &self.race.racers[r];
        let mut t = if rc.player.is_some() && !rc.finished { 18 } else { self.rival_top_speed(r) } * UNIT;
        if slow {
            t /= 2;
        }
        if rc.burst != 0 {
            t = 26 * UNIT;
        }
        let mass = self.info.mobjinfo[self.mo(id).ty].mass;
        let a = if rc.burst != 0 {
            UNIT
        } else if mass <= 100 {
            UNIT * 3 / 8
        } else if mass <= 400 {
            UNIT * 5 / 16
        } else {
            UNIT / 4
        };
        let stalled = rc.stall != 0;
        let throttle = cmd.forwardmove > 0 && !stalled;
        let brake = cmd.forwardmove < 0;
        // step 3
        if self.race.racers[r].spin != 0 {
            let m = self.mo_mut(id);
            m.angle = m.angle.wrapping_add(ANG45 / 2);
            if on_ground {
                let f = self.racer_f(id);
                let g = self.racer_g(id);
                self.racer_set_fg(id, ((f as i64) * 7 / 8) as i32, ((g as i64) * 7 / 8) as i32);
            }
        } else {
            // step 4
            let f = self.racer_f(id);
            let use_ = cmd.buttons & BT_USE != 0;
            let turn = cmd.angleturn as i32;
            {
                let rc = &mut self.race.racers[r];
                if rc.drifting {
                    if !use_ {
                        let ch = rc.charge;
                        if rc.charge >= 80 {
                            rc.burst = rc.burst.max(40);
                        } else if rc.charge >= 35 {
                            rc.burst = rc.burst.max(18);
                        }
                        rc.drifting = false;
                        if self.trace { println!("T{} driftend racer {} charge {} burst {}", self.leveltime, r, ch, rc.burst); }
                        rc.charge = 0;
                    } else if f < 6 * UNIT {
                        if self.trace { println!("T{} driftend racer {} slow charge {}", self.leveltime, r, rc.charge); }
                        rc.drifting = false;
                        rc.charge = 0;
                    }
                } else if use_ && on_ground && f >= 10 * UNIT && turn != 0 {
                    rc.drifting = true;
                    rc.drift_dir = if turn > 0 { 1 } else { -1 };
                    if self.trace { println!("T{} driftstart racer {} dir {} f {}", self.leveltime, r, rc.drift_dir, f); }
                    rc.charge = 0;
                }
                if rc.drifting && on_ground {
                    rc.charge += 1;
                }
            }
            // step 5
            let mut q = (f.unsigned_abs() / 8192).min(64) as i32;
            if !on_ground {
                q /= 2;
            }
            let rc = &self.race.racers[r];
            let steer = if rc.drifting {
                let d = rc.drift_dir;
                let k = (turn * d).clamp(-320, 480);
                d * (480 + k)
            } else {
                turn.clamp(-640, 640)
            };
            let drifting = rc.drifting;
            let m = self.mo_mut(id);
            m.angle = m.angle.wrapping_add((steer.wrapping_mul(1024).wrapping_mul(q)) as u32);
            // step 6
            if on_ground {
                let mut f = self.racer_f(id);
                let mut g = self.racer_g(id);
                if throttle {
                    if f < t {
                        f = (f + a).min(t);
                    } else if f > t {
                        f = (f - if slow { UNIT / 2 } else { UNIT / 8 }).max(t);
                    }
                } else if brake {
                    if f > 0 {
                        f = (f - UNIT).max(0);
                    } else {
                        f = (f - UNIT / 4).max(-6 * UNIT);
                    }
                } else if f > 0 {
                    f = (f - UNIT / 8).max(0);
                } else if f < 0 {
                    f = (f + UNIT / 8).min(0);
                }
                g = if drifting { g * 3 / 4 } else { g / 4 };
                self.racer_set_fg(id, f, g);
            }
            // step 7
            let rc = &mut self.race.racers[r];
            if !on_ground {
                rc.air += 1;
            } else {
                if rc.air >= 18 && throttle {
                    rc.burst = rc.burst.max(18);
                    if self.trace { println!("T{} landing racer {} air {}", self.leveltime, r, rc.air); }
                }
                rc.air = 0;
            }
            // step 8
            let rc = &self.race.racers[r];
            if cmd.buttons & BT_ATTACK != 0 && rc.prev_buttons & BT_ATTACK == 0 && rc.roll == 0 && !rc.finished {
                self.fire_power(r);
            }
        }
        // step 9
        let rc = &mut self.race.racers[r];
        rc.prev_buttons = cmd.buttons;
        if rc.power != POW_NONE {
            rc.power_held += 1;
        }
        for c in [&mut rc.burst, &mut rc.shield, &mut rc.roll, &mut rc.stall, &mut rc.volley] {
            if *c != 0 {
                *c -= 1;
            }
        }
        if rc.spin != 0 {
            rc.spin -= 1;
            if rc.spin == 0 {
                let sa = rc.spin_angle;
                self.mo_mut(id).angle = sa;
            }
        }
        let rc = &self.race.racers[r];
        if (rc.volley == 5 || rc.volley == 1) && rc.spin == 0 {
            let sp = self.info.mobjinfo[MT_PLASMA].speed;
            self.racer_shot(r, MT_PLASMA, sp);
            self.race.racers[r].last_fire = self.leveltime;
        }
    }

    /// §4.1 after step 2.
    pub fn race_tic(&mut self) {
        let clock = self.race_clock();
        match clock {
            -105 | -70 | -35 => self.start_sound(Source::Nowhere, sfx("stnmov")),
            0 => self.start_sound(Source::Nowhere, sfx("getpow")),
            _ => {}
        }
        let n = self.race.racers.len();
        for r in 0..n {
            let id = self.race.racers[r].mo;
            if id == NONE || self.mo(id).removed {
                continue;
            }
            // step 1
            let (x, y) = (self.mo(id).x, self.mo(id).y);
            let sq = self.race.sq_of(x, y);
            let in_course = sq.map(|s| self.race.is_course(s)).unwrap_or(false);
            if in_course {
                let s = sq.unwrap();
                self.race.racers[r].last_sq = s;
                self.race.racers[r].outside = 0;
                if self.race.goal[s] {
                    self.lap_end(r);
                }
            } else {
                self.race.racers[r].outside += 1;
            }
            // step 2: slicks
            if self.on_ground(id) {
                let (x, y) = (self.mo(id).x, self.mo(id).y);
                let mut hit = None;
                for t in 0..self.thinkers.len() {
                    if let Thinker::Mobj(s) = self.thinkers[t] {
                        let sm = self.mo(s);
                        if sm.removed || !sm.slick {
                            continue;
                        }
                        if sm.target == Some(id) && sm.reactiontime > 1050 - 35 {
                            continue;
                        }
                        if iabs(sm.x.wrapping_sub(x)) < 36 * FRACUNIT && iabs(sm.y.wrapping_sub(y)) < 36 * FRACUNIT {
                            hit = Some(s);
                            break;
                        }
                    }
                }
                if let Some(s) = hit {
                    self.tr(format_args!("slick {} hits racer {}", s, r));
                    let (sx, sy) = (self.mo(s).x, self.mo(s).y);
                    self.remove_mobj(s);
                    self.start_sound(Source::Pos(sx, sy), sfx("slop"));
                    self.racer_start_spin(r);
                }
            }
            // step 3: rescue
            let f = self.racer_f(id);
            let is_player = self.race.racers[r].player.is_some();
            let use_ = self.race.racers[r].cmd.buttons & BT_USE != 0 && self.race.racers[r].cmd.buttons & BT_SPECIAL == 0;
            let started = clock >= 0;
            {
                let rc = &mut self.race.racers[r];
                if is_player {
                    if use_ && f < UNIT {
                        rc.use_hold += 1;
                    } else {
                        rc.use_hold = 0;
                    }
                } else if started && f < UNIT {
                    rc.slow += 1;
                } else {
                    rc.slow = 0;
                }
            }
            let rc = &self.race.racers[r];
            let mut rescue = rc.outside >= 105 || (is_player && rc.use_hold >= 35) || (!is_player && rc.slow >= 105);
            // step 4: wrong way
            if is_player && !rescue {
                let ls = self.race.racers[r].last_sq;
                let nx = self.race.next[ls];
                let wrong = if nx >= 0 {
                    let (ax, ay) = self.race.center(ls);
                    let (bx, by) = self.race.center(nx as usize);
                    let dir = point_to_angle2(ax, ay, bx, by);
                    let d = dir.wrapping_sub(self.mo(id).angle) as i32;
                    deg_gt(abs_angle(d), 120) && f > 2 * UNIT
                } else {
                    false
                };
                let rc = &mut self.race.racers[r];
                if wrong {
                    rc.wrong += 1;
                } else {
                    rc.wrong = 0;
                }
                if rc.wrong % 35 == 0 && rc.wrong > 0 && self.trace {
                    println!("T{} wrongway racer {} count {}", self.leveltime, r, rc.wrong);
                }
                if rc.wrong >= 175 {
                    rescue = true;
                }
            }
            if rescue {
                let ls = self.race.racers[r].last_sq;
                let rc = &self.race.racers[r];
                self.tr(format_args!("rescue racer {} outside {} usehold {} slow {} wrong {}", r, rc.outside, rc.use_hold, rc.slow, rc.wrong));
                let rc = &mut self.race.racers[r];
                rc.outside = 0;
                rc.use_hold = 0;
                rc.slow = 0;
                rc.wrong = 0;
                self.warp_to_square(r, ls, false);
            }
            // engine sound
            if self.race.racers[r].player == Some(self.consoleplayer) && self.leveltime % 8 == 0 && iabs(self.racer_f(id)) >= 4 * UNIT {
                self.start_sound_mobj(id, sfx("sawidl"));
            }
        }
        // positions
        if self.race.over_at.is_none() {
            let prev = self.race.order.clone();
            let mut fin: Vec<usize> = prev.iter().copied().filter(|&r| self.race.racers[r].finished).collect();
            fin.sort_by_key(|&r| self.race.racers[r].finish_place);
            let mut rest: Vec<usize> = prev.iter().copied().filter(|&r| !self.race.racers[r].finished).collect();
            let progs: Vec<i32> = (0..n).map(|r| self.race.progress(r)).collect();
            rest.sort_by(|&a, &b| progs[b].cmp(&progs[a])); // stable: keeps the previous order on ties
            fin.extend(rest);
            self.race.order = fin;
            for (k, &r) in self.race.order.clone().iter().enumerate() {
                self.race.racers[r].position = k as i32 + 1;
            }
        }
        // §4.2
        if self.race.over_at.is_none() {
            let all = self.race.racers.iter().filter(|rc| rc.player.is_some()).all(|rc| rc.finished);
            let timeout = self.race.first_finish.map(|t| self.leveltime - t >= 1050).unwrap_or(false);
            if all || timeout {
                self.tr(format_args!("raceover all {} timeout {}", all, timeout));
                self.race.over_at = Some(self.leveltime);
            }
        }
        if let Some(t) = self.race.over_at {
            if self.leveltime - t >= 140 && !self.race.exited {
                self.tr(format_args!("exit"));
                self.race.exited = true;
                self.exit_level();
            }
        }
    }

    fn lap_end(&mut self, r: usize) {
        let clock = self.race_clock();
        if self.race.racers[r].finished {
            self.lap_warp(r);
            return;
        }
        let total = self.race.laps;
        let lt = self.leveltime;
        let rc = &mut self.race.racers[r];
        let lap_time = clock - rc.lap_start;
        rc.best_lap = Some(rc.best_lap.map_or(lap_time, |b| b.min(lap_time)));
        rc.lap_start = clock;
        rc.laps += 1;
        let laps = rc.laps;
        self.tr(format_args!("lap racer {} laps {} time {}", r, laps, lap_time));
        let rc = &mut self.race.racers[r];
        if rc.laps >= total {
            self.race.finishers += 1;
            let place = self.race.finishers;
            let rc = &mut self.race.racers[r];
            rc.finished = true;
            if self.trace { println!("T{} finish racer {} place {} time {}", lt, r, place, clock); }
            rc.finish_place = place;
            rc.finish_time = clock;
            rc.finish_msg = lt;
            rc.power = POW_NONE;
            rc.drifting = false;
            rc.charge = 0;
            let id = rc.mo;
            self.mo_mut(id).flags &= !(MF_SOLID | MF_SHOOTABLE | MF_PICKUP_ITEMS);
            if self.race.first_finish.is_none() {
                self.race.first_finish = Some(lt);
            }
        } else {
            rc.lap_msg = lt;
            self.lap_warp(r);
        }
    }

    /// The local player's qualification (§4.2).
    pub fn qualified(&self) -> bool {
        self.race
            .racers
            .iter()
            .find(|rc| rc.player == Some(self.consoleplayer))
            .map(|rc| rc.position <= 3)
            .unwrap_or(false)
    }
}

/// Multi-source Dijkstra; returns the distance of each node or -1.
fn dijkstra(n: usize, sources: &[usize], mut adj: impl FnMut(usize, &mut Vec<(usize, i32)>)) -> Vec<i32> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut dist = vec![-1i32; n];
    let mut heap = BinaryHeap::new();
    for &s in sources {
        dist[s] = 0;
        heap.push(Reverse((0, s)));
    }
    let mut buf = Vec::new();
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        buf.clear();
        adj(u, &mut buf);
        for &(v, c) in &buf {
            let nd = d + c;
            if dist[v] < 0 || nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}
