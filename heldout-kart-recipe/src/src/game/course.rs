//! Kart §2.2 to §2.4: squares, moves, distances, laps.
use super::level::*;
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Neighbor order for ties: E, NE, N, NW, W, SW, S, SE as (drow, dcol)
pub const DIRS: [(i32, i32); 8] = [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];

#[derive(Clone, Default)]
pub struct Course {
    pub row0: i32,
    pub col0: i32,
    pub rows: i32,
    pub cols: i32,
    pub open: Vec<bool>,
    pub sector: Vec<usize>,
    /// cost factor of entering the square: 1, 2 or 3
    pub factor: Vec<i32>,
    /// allowed moves as bits in DIRS order
    pub moves: Vec<u8>,
    pub dist: Vec<i32>,
    pub next: Vec<i32>,
    pub goal: Vec<bool>,
    pub start: usize,
    pub d: i32,
    pub laps: i32,
    pub valid: bool,
}

fn floor_div(a: i64, b: i64) -> i64 {
    a.div_euclid(b)
}

impl Course {
    pub fn idx(&self, row: i32, col: i32) -> Option<usize> {
        let r = row - self.row0;
        let c = col - self.col0;
        if r < 0 || c < 0 || r >= self.rows || c >= self.cols {
            return None;
        }
        Some((r * self.cols + c) as usize)
    }
    pub fn rc(&self, i: usize) -> (i32, i32) {
        (i as i32 / self.cols + self.row0, i as i32 % self.cols + self.col0)
    }
    /// center in map units
    pub fn center(&self, i: usize) -> (i64, i64) {
        let (r, c) = self.rc(i);
        (c as i64 * 32 + 16, r as i64 * 32 + 16)
    }
    pub fn center_fixed(&self, i: usize) -> (Fixed, Fixed) {
        let (x, y) = self.center(i);
        ((x as i32) << 16, (y as i32) << 16)
    }
    /// the square that contains a fixed-point position
    pub fn square_at(&self, x: Fixed, y: Fixed) -> Option<usize> {
        self.idx(y >> 21, x >> 21)
    }
    pub fn is_course(&self, i: usize) -> bool {
        self.dist.get(i).map(|&d| d >= 0).unwrap_or(false)
    }
    pub fn neighbor(&self, i: usize, dir: usize) -> Option<usize> {
        let (r, c) = self.rc(i);
        self.idx(r + DIRS[dir].0, c + DIRS[dir].1)
    }
    pub fn move_cost(&self, to: usize, dir: usize) -> i32 {
        (if dir & 1 == 1 { 45 } else { 32 }) * self.factor[to]
    }
    /// follow next squares n times, fewer if a goal comes first
    pub fn follow(&self, i: usize, n: usize) -> usize {
        let mut s = i;
        for _ in 0..n {
            if self.next[s] < 0 {
                break;
            }
            s = self.next[s] as usize;
        }
        s
    }
}

/// chapter 05 §1.1 side of a point, whole units; true = back
fn side(x1: i64, y1: i64, x2: i64, y2: i64, px: i64, py: i64) -> bool {
    let (dx, dy) = (x2 - x1, y2 - y1);
    if dx == 0 && dy == 0 {
        return false;
    }
    if dx == 0 {
        return if dy > 0 { px <= x1 } else { px > x1 };
    }
    if dy == 0 {
        return if dx > 0 { py > y1 } else { py <= y1 };
    }
    let a = dy * (px - x1);
    let b = (py - y1) * dx;
    !(b < a)
}

#[allow(dead_code)]
fn cross(ax: i64, ay: i64, bx: i64, by: i64, px: i64, py: i64) -> i64 {
    (bx - ax) * (py - ay) - (by - ay) * (px - ax)
}

impl Game {
    pub fn sector_is_slow(&self, s: usize) -> bool {
        let sec = &self.level.sectors[s];
        if matches!(sec.special, 4 | 5 | 7 | 11 | 16) {
            return true;
        }
        let l = self.assets.firstflat as i64 + sec.floorpic as i64;
        if l >= 0 && (l as usize) < self.wad.lumps.len() {
            let n = self.wad.lumps[l as usize].name_str().to_ascii_lowercase();
            for p in ["nukage", "fwater", "swater", "lava", "blood", "slime"] {
                if n.starts_with(p) {
                    return true;
                }
            }
        }
        false
    }

    pub fn sector_is_spinning(&self, s: usize) -> bool {
        matches!(self.level.sectors[s].special, 4 | 11 | 16)
    }

    pub fn build_course(&mut self) {
        let lv = &self.level;
        let mut c = Course::default();
        if lv.vertexes.is_empty() {
            self.course = c;
            return;
        }
        let minx = lv.vertexes.iter().map(|v| (v.x >> 16) as i64).min().unwrap();
        let maxx = lv.vertexes.iter().map(|v| (v.x >> 16) as i64).max().unwrap();
        let miny = lv.vertexes.iter().map(|v| (v.y >> 16) as i64).min().unwrap();
        let maxy = lv.vertexes.iter().map(|v| (v.y >> 16) as i64).max().unwrap();
        c.col0 = floor_div(minx, 32) as i32;
        c.row0 = floor_div(miny, 32) as i32;
        c.cols = (floor_div(maxx, 32) - c.col0 as i64 + 1) as i32;
        c.rows = (floor_div(maxy, 32) - c.row0 as i64 + 1) as i32;
        let n = (c.rows * c.cols) as usize;
        c.open = vec![false; n];
        c.sector = vec![0; n];
        c.factor = vec![1; n];
        c.moves = vec![0; n];
        c.dist = vec![-1; n];
        c.next = vec![-1; n];
        c.goal = vec![false; n];
        let lines: Vec<(i64, i64, i64, i64)> = lv
            .lines
            .iter()
            .map(|l| ((l.x1 >> 16) as i64, (l.y1 >> 16) as i64, (l.x2 >> 16) as i64, (l.y2 >> 16) as i64))
            .collect();

        // inside test, row by row: ray east from (xc, yc + 1/2), everything doubled
        for r in 0..c.rows {
            let row = r + c.row0;
            let yc2 = (row as i64 * 32 + 16) * 2 + 1; // doubled
            // crossings: (num, den) of doubled x, den > 0, and line index
            let mut xs: Vec<(i64, i64, usize)> = Vec::new();
            for (li, &(x1, y1, x2, y2)) in lines.iter().enumerate() {
                if y1 == y2 {
                    continue;
                }
                let (lo, hi) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
                if !(lo * 2 < yc2 && yc2 < hi * 2) {
                    continue;
                }
                // x2d = 2*x1 + (yc2 - 2*y1) * (x2-x1) / (y2-y1)
                let mut den = y2 - y1;
                let mut num = 2 * x1 * den + (yc2 - 2 * y1) * (x2 - x1);
                if den < 0 {
                    den = -den;
                    num = -num;
                }
                xs.push((num, den, li));
            }
            for col in 0..c.cols {
                let cc = col + c.col0;
                let xc2 = (cc as i64 * 32 + 16) * 2;
                let mut best: Option<(i64, i64, usize)> = None;
                for &(num, den, li) in &xs {
                    // x >= xc  <=> num >= xc2 * den
                    if (num as i128) < (xc2 as i128) * (den as i128) {
                        continue;
                    }
                    match best {
                        None => best = Some((num, den, li)),
                        Some((bn, bd, bl)) => {
                            let a = num as i128 * bd as i128;
                            let b = bn as i128 * den as i128;
                            if a < b || (a == b && li < bl) {
                                best = Some((num, den, li));
                            }
                        }
                    }
                }
                let i = (r * c.cols + col) as usize;
                let inside = match best {
                    None => false,
                    Some((_, _, li)) => {
                        let (_, y1, _, y2) = lines[li];
                        let sidx = if y2 > y1 { 1 } else { 0 };
                        lv.lines[li].sidenum[sidx] != -1
                    }
                };
                if !inside {
                    continue;
                }
                let fx = ((cc * 32 + 16) as i32) << 16;
                let fy = ((row * 32 + 16) as i32) << 16;
                let s = lv.sector_at(fx, fy);
                c.sector[i] = s;
                let sec = &lv.sectors[s];
                if sec.ceilingheight.wrapping_sub(sec.floorheight) >= 56 * FRACUNIT {
                    c.open[i] = true;
                }
            }
        }
        for i in 0..n {
            if c.open[i] {
                let s = c.sector[i];
                let slow = self.sector_is_slow(s);
                let spin = self.sector_is_spinning(s);
                c.factor[i] = if spin { 3 } else if slow { 2 } else { 1 };
            }
        }
        // lines bucketed by squares their box touches
        let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); n];
        for (li, &(x1, y1, x2, y2)) in lines.iter().enumerate() {
            let c0 = floor_div(x1.min(x2), 32) as i32;
            let c1 = floor_div(x1.max(x2), 32) as i32;
            let r0 = floor_div(y1.min(y2), 32) as i32;
            let r1 = floor_div(y1.max(y2), 32) as i32;
            for rr in r0..=r1 {
                for cc in c0..=c1 {
                    if let Some(i) = c.idx(rr, cc) {
                        buckets[i].push(li as u32);
                    }
                }
            }
        }
        let lvl = &self.level;
        let blocks = |a: usize, b: usize| -> bool {
            // does the way between the centers cross a blocking line?
            let (ax, ay) = c.center(a);
            let (bx, by) = c.center(b);
            let mut seen: Vec<u32> = Vec::new();
            for &bucket in [a, b].iter() {
                for &li in &buckets[bucket] {
                    if seen.contains(&li) {
                        continue;
                    }
                    seen.push(li);
                    let (x1, y1, x2, y2) = lines[li as usize];
                    // chapter 05 §1.1 sides: a point on a line is on one of its sides
                    let s1 = side(x1, y1, x2, y2, ax, ay);
                    if s1 == side(x1, y1, x2, y2, bx, by) {
                        continue;
                    }
                    if side(ax, ay, bx, by, x1, y1) == side(ax, ay, bx, by, x2, y2) {
                        continue;
                    }
                    let l = &lvl.lines[li as usize];
                    if l.sidenum[1] == -1 || l.flags & (ML_BLOCKING | ML_BLOCKMONSTERS) != 0 {
                        return true;
                    }
                    let fs = &lvl.sectors[l.frontsector];
                    let bs = &lvl.sectors[l.backsector.unwrap()];
                    let opening = fs.ceilingheight.min(bs.ceilingheight) as i64 - fs.floorheight.max(bs.floorheight) as i64;
                    if opening < 56 * FRACUNIT as i64 {
                        return true;
                    }
                    // s1: start on the back side
                    let (startf, destf) = if s1 { (bs.floorheight, fs.floorheight) } else { (fs.floorheight, bs.floorheight) };
                    if destf as i64 - startf as i64 > 24 * FRACUNIT as i64 {
                        return true;
                    }
                }
            }
            false
        };
        let mut orth = vec![0u8; n];
        let mut moves_v = vec![0u8; n];
        for i in 0..n {
            if !c.open[i] {
                continue;
            }
            for d in [0usize, 2, 4, 6] {
                if let Some(j) = c.neighbor(i, d) {
                    if !c.open[j] {
                        continue;
                    }
                    let fi = lvl.sectors[c.sector[i]].floorheight as i64;
                    let fj = lvl.sectors[c.sector[j]].floorheight as i64;
                    if fj - fi > 24 * FRACUNIT as i64 {
                        continue;
                    }
                    if blocks(i, j) {
                        continue;
                    }
                    orth[i] |= 1 << d;
                }
            }
        }
        for i in 0..n {
            if !c.open[i] {
                continue;
            }
            let mut m = orth[i];
            for d in [1usize, 3, 5, 7] {
                let (a, b) = ((d + 7) % 8, (d + 1) % 8);
                if orth[i] & (1 << a) == 0 || orth[i] & (1 << b) == 0 {
                    continue;
                }
                if let Some(j) = c.neighbor(i, d) {
                    if !c.open[j] {
                        continue;
                    }
                    let fi = lvl.sectors[c.sector[i]].floorheight as i64;
                    let fj = lvl.sectors[c.sector[j]].floorheight as i64;
                    if fj - fi > 24 * FRACUNIT as i64 {
                        continue;
                    }
                    if blocks(i, j) {
                        continue;
                    }
                    m |= 1 << d;
                }
            }
            moves_v[i] = m;
        }
        c.moves = moves_v;
        // start square
        let st = self.playerstarts[0].unwrap_or_default();
        let (sx, sy) = ((st.x as i32) << 16, (st.y as i32) << 16);
        let mut best: Option<(i32, usize)> = None;
        for i in 0..n {
            if !c.open[i] {
                continue;
            }
            let (cx, cy) = c.center_fixed(i);
            let d = approx_distance(cx.wrapping_sub(sx), cy.wrapping_sub(sy));
            // index order is row-major from the lowest row, so the first wins ties
            if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                best = Some((d, i));
            }
        }
        let start = match best {
            Some((_, i)) => i,
            None => {
                self.course = c;
                return;
            }
        };
        c.start = start;
        // forward costs from the start
        let fwd = dijkstra_forward(&c, start);
        let goals_for = |g: &Game, c: &Course, specials: &[i32], sector11: bool| -> Vec<usize> {
            let mut v = Vec::new();
            for i in 0..n {
                if !c.open[i] {
                    continue;
                }
                let (cx, cy) = c.center(i);
                let mut ok = sector11 && g.level.sectors[c.sector[i]].special == 11;
                if !ok {
                    for (li, l) in g.level.lines.iter().enumerate() {
                        if !specials.contains(&l.special) {
                            continue;
                        }
                        let (x1, y1, x2, y2) = lines[li];
                        if point_seg_within(cx, cy, x1, y1, x2, y2, 64) {
                            ok = true;
                            break;
                        }
                    }
                }
                if ok {
                    v.push(i);
                }
            }
            v
        };
        let mut goals = goals_for(self, &c, &[11, 52], true);
        if !goals.iter().any(|&g| fwd[g] >= 0) {
            goals = goals_for(self, &c, &[51, 124], false);
        }
        let mut use_far = !goals.iter().any(|&g| fwd[g] >= 0);
        if !use_far {
            let dist = dijkstra_reverse(&c, &goals);
            if dist[start] < 2048 {
                use_far = true;
            } else {
                c.dist = dist;
                for &g in &goals {
                    c.goal[g] = true;
                }
            }
        }
        if use_far {
            let mut far = start;
            let mut fc = -1;
            for i in 0..n {
                if fwd[i] > fc {
                    fc = fwd[i];
                    far = i;
                }
            }
            c.goal = vec![false; n];
            c.goal[far] = true;
            c.dist = dijkstra_reverse(&c, &[far]);
        }
        // next squares
        for i in 0..n {
            if c.dist[i] < 0 || c.goal[i] {
                continue;
            }
            let mut bestv = i32::MAX;
            for d in 0..8 {
                if c.moves[i] & (1 << d) == 0 {
                    continue;
                }
                let j = c.neighbor(i, d).unwrap();
                if c.dist[j] < 0 {
                    continue;
                }
                let v = c.move_cost(j, d) + c.dist[j];
                if v < bestv {
                    bestv = v;
                    c.next[i] = j as i32;
                }
            }
        }
        c.d = c.dist[start].max(1);
        c.laps = if c.d >= 8192 { 3 } else { ((24576 + c.d - 1) / c.d).min(9) };
        c.valid = true;
        self.course = c;
    }
}

fn point_seg_within(px: i64, py: i64, x1: i64, y1: i64, x2: i64, y2: i64, r: i64) -> bool {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len2 = dx * dx + dy * dy;
    let t = (px - x1) * dx + (py - y1) * dy;
    let d2 = |ax: i64, ay: i64| (px - ax) * (px - ax) + (py - ay) * (py - ay);
    if len2 == 0 || t <= 0 {
        return d2(x1, y1) <= r * r;
    }
    if t >= len2 {
        return d2(x2, y2) <= r * r;
    }
    let cr = (dx * (py - y1) - dy * (px - x1)) as i128;
    cr * cr <= (r * r) as i128 * len2 as i128
}

fn dijkstra_forward(c: &Course, start: usize) -> Vec<i32> {
    let n = c.open.len();
    let mut dist = vec![-1i32; n];
    let mut heap = BinaryHeap::new();
    dist[start] = 0;
    heap.push(Reverse((0i32, start)));
    while let Some(Reverse((d, i))) = heap.pop() {
        if d > dist[i] {
            continue;
        }
        for dir in 0..8 {
            if c.moves[i] & (1 << dir) == 0 {
                continue;
            }
            let j = c.neighbor(i, dir).unwrap();
            let nd = d + c.move_cost(j, dir);
            if dist[j] < 0 || nd < dist[j] {
                dist[j] = nd;
                heap.push(Reverse((nd, j)));
            }
        }
    }
    dist
}

fn dijkstra_reverse(c: &Course, goals: &[usize]) -> Vec<i32> {
    let n = c.open.len();
    let mut dist = vec![-1i32; n];
    let mut heap = BinaryHeap::new();
    for &g in goals {
        dist[g] = 0;
        heap.push(Reverse((0i32, g)));
    }
    while let Some(Reverse((d, j))) = heap.pop() {
        if d > dist[j] {
            continue;
        }
        // predecessors i with a move i -> j
        for dir in 0..8 {
            let back = (dir + 4) % 8;
            let i = match c.neighbor(j, back) {
                Some(i) => i,
                None => continue,
            };
            if c.moves[i] & (1 << dir) == 0 {
                continue;
            }
            let nd = d + c.move_cost(j, dir);
            if dist[i] < 0 || nd < dist[i] {
                dist[i] = nd;
                heap.push(Reverse((nd, i)));
            }
        }
    }
    dist
}
