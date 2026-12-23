//! Course analysis: a grid flow field holding the driving distance from every
//! reachable spot to the exit. It gives race progress, lap detection, the
//! "wrong way" check, rescue points and the AI's racing line.

use super::level::*;
use super::world::World;
use crate::fixed::*;
use std::collections::BinaryHeap;

pub const CELL: i32 = 16;
pub const KART_HEIGHT: Fixed = 40 * FRACUNIT;
pub const INF: f32 = f32::INFINITY;

const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// Courses shorter than this run to the farthest reachable spot instead.
pub const MIN_COURSE_DIST: f32 = 1536.0;

#[derive(Clone)]
pub struct Nav {
    pub ox: i32, // map units of cell (0,0) min corner
    pub oy: i32,
    pub w: i32,
    pub h: i32,
    pub dist: Vec<f32>,
    pub edges: Vec<u8>,
    need: Vec<u16>,
    need_line: Vec<u32>,
    pub ledge_lines: Vec<usize>,
    pub ledges: bool,
    pub clear: Vec<u8>,
    /// a wall or impassable step is closer than the kart radius
    pub tight: Vec<bool>,
    pub teleports: Vec<(usize, usize)>, // (from cell, to cell)
    pub exit_cells: Vec<usize>,
    pub exit_lines: Vec<usize>,
    pub max_step: Fixed,
    pub start_cell: usize,
    pub start_dist: f32,
    pub fallback_exit: Option<(i32, i32)>,
}

#[derive(PartialEq)]
struct Item(f32, usize);
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.partial_cmp(&self.0).unwrap_or(std::cmp::Ordering::Equal).then(o.1.cmp(&self.1))
    }
}

pub fn is_exit_special(s: i32) -> bool {
    matches!(s, 11 | 51 | 52 | 124)
}

/// Per-sector reachable floor range (lifts move between two heights).
pub fn sector_floor_ranges(world: &World) -> Vec<(Fixed, Fixed)> {
    let mut r: Vec<(Fixed, Fixed)> = world.level.sectors.iter().map(|s| (s.floorheight, s.floorheight)).collect();
    for t in world.thinkers.iter().flatten() {
        if let super::specials::Thinker::Plat { sector, low, high, .. } = t {
            r[*sector] = (*low.min(high), *high.max(low));
        }
    }
    r
}

impl Nav {
    pub fn cell_of(&self, x: Fixed, y: Fixed) -> Option<usize> {
        let cx = ((x >> FRACBITS) - self.ox).div_euclid(CELL);
        let cy = ((y >> FRACBITS) - self.oy).div_euclid(CELL);
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
            None
        } else {
            Some((cy * self.w + cx) as usize)
        }
    }
    pub fn center(&self, c: usize) -> (Fixed, Fixed) {
        let cx = c as i32 % self.w;
        let cy = c as i32 / self.w;
        ((self.ox + cx * CELL + CELL / 2) << FRACBITS, (self.oy + cy * CELL + CELL / 2) << FRACBITS)
    }
    pub fn neighbor(&self, c: usize, d: usize) -> Option<usize> {
        let cx = c as i32 % self.w + DIRS[d].0;
        let cy = c as i32 / self.w + DIRS[d].1;
        if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
            None
        } else {
            Some((cy * self.w + cx) as usize)
        }
    }

    /// Distance to the exit at a point, bilinear over finite cells.
    pub fn dist_at(&self, x: Fixed, y: Fixed) -> f32 {
        let fx = (x as f32 / 65536.0 - self.ox as f32) / CELL as f32 - 0.5;
        let fy = (y as f32 / 65536.0 - self.oy as f32) / CELL as f32 - 0.5;
        let x0 = fx.floor() as i32;
        let y0 = fy.floor() as i32;
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let mut acc = 0.0;
        let mut wsum = 0.0;
        for (dx, dy, wgt) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
            let cx = x0 + dx;
            let cy = y0 + dy;
            if cx < 0 || cy < 0 || cx >= self.w || cy >= self.h {
                continue;
            }
            let d = self.dist[(cy * self.w + cx) as usize];
            if d.is_finite() && wgt > 0.0 {
                acc += d * wgt;
                wsum += wgt;
            }
        }
        if wsum > 0.0 {
            acc / wsum
        } else {
            match self.cell_of(x, y) {
                Some(c) => self.dist[c],
                None => INF,
            }
        }
    }

    /// Next cell downhill from c (or None at the exit / off course).
    pub fn next_cell(&self, c: usize) -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut bd = self.dist[c];
        for d in 0..8 {
            if self.edges[c] & (1 << d) == 0 {
                continue;
            }
            if let Some(n) = self.neighbor(c, d) {
                if self.dist[n] < bd {
                    bd = self.dist[n];
                    best = Some(n);
                }
            }
        }
        for &(a, b) in &self.teleports {
            if a == c && self.dist[b] < bd {
                bd = self.dist[b];
                best = Some(b);
            }
        }
        best
    }

    /// The cells along the course from (x,y), up to `steps` (stops at teleports).
    pub fn path_ahead(&self, x: Fixed, y: Fixed, steps: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut c = match self.cell_of(x, y) {
            Some(c) => c,
            None => return out,
        };
        if !self.dist[c].is_finite() {
            let mut found = None;
            for d in 0..8 {
                if let Some(n) = self.neighbor(c, d) {
                    if self.dist[n].is_finite() && found.map_or(true, |f: usize| self.dist[n] < self.dist[f]) {
                        found = Some(n);
                    }
                }
            }
            match found {
                Some(f) => c = f,
                None => return out,
            }
        }
        out.push(c);
        while out.len() <= steps {
            match self.next_cell(c) {
                Some(nc) => {
                    let (ax, ay) = self.center(c);
                    let (bx, by) = self.center(nc);
                    if (ax - bx).abs() > CELL * 2 * FRACUNIT || (ay - by).abs() > CELL * 2 * FRACUNIT {
                        break;
                    }
                    c = nc;
                    out.push(c);
                }
                None => break,
            }
        }
        out
    }

    /// Point `steps` cells ahead along the course; stops at teleports.
    pub fn look_ahead(&self, x: Fixed, y: Fixed, steps: usize) -> Option<(Fixed, Fixed, usize)> {
        let mut c = self.cell_of(x, y)?;
        if !self.dist[c].is_finite() {
            // find a finite neighbor
            let mut found = None;
            for d in 0..8 {
                if let Some(n) = self.neighbor(c, d) {
                    if self.dist[n].is_finite() && found.map_or(true, |f: usize| self.dist[n] < self.dist[f]) {
                        found = Some(n);
                    }
                }
            }
            c = found?;
        }
        let mut n = 0;
        while n < steps {
            match self.next_cell(c) {
                Some(nc) => {
                    let (ax, ay) = self.center(c);
                    let (bx, by) = self.center(nc);
                    if (ax - bx).abs() > CELL * 2 * FRACUNIT || (ay - by).abs() > CELL * 2 * FRACUNIT {
                        // teleport ahead: aim at the teleport line itself
                        let (x, y) = self.center(c);
                        return Some((x, y, n));
                    }
                    c = nc;
                }
                None => break,
            }
            n += 1;
        }
        let (x, y) = self.center(c);
        Some((x, y, n))
    }

    pub fn build(world: &mut World, start: (Fixed, Fixed), ledges: bool) -> Nav {
        let lv = &world.level;
        let mut minx = i32::MAX;
        let mut miny = i32::MAX;
        let mut maxx = i32::MIN;
        let mut maxy = i32::MIN;
        for v in &lv.vertexes {
            minx = minx.min(v.0 >> FRACBITS);
            miny = miny.min(v.1 >> FRACBITS);
            maxx = maxx.max(v.0 >> FRACBITS);
            maxy = maxy.max(v.1 >> FRACBITS);
        }
        let ox = minx - CELL;
        let oy = miny - CELL;
        let w = (maxx - ox) / CELL + 2;
        let h = (maxy - oy) / CELL + 2;
        let n = (w * h) as usize;
        let exit_lines: Vec<usize> = (0..lv.lines.len()).filter(|&i| is_exit_special(lv.lines[i].special)).collect();
        let mut nav = Nav {
            ox,
            oy,
            w,
            h,
            dist: vec![INF; n],
            edges: vec![0; n],
            need: vec![u16::MAX; n * 8],
            need_line: vec![u32::MAX; n * 8],
            ledge_lines: Vec::new(),
            ledges,
            clear: vec![0; n],
            tight: vec![false; n],
            teleports: Vec::new(),
            exit_cells: Vec::new(),
            exit_lines,
            max_step: 24 * FRACUNIT,
            start_cell: 0,
            start_dist: 0.0,
            fallback_exit: None,
        };
        nav.start_cell = nav.cell_of(start.0, start.1).unwrap_or(0);
        let ranges = sector_floor_ranges(world);
        let sec_of: Vec<usize> = (0..n).map(|c| {
            let (x, y) = nav.center(c);
            world.level.sector_at(x, y)
        }).collect();
        nav.compute_needs(world, &sec_of, &ranges);
        // Strict: karts climb 24 units. With `ledges`, higher steps are allowed
        // at a heavy cost and become hop ledges for the karts.
        let step: i32 = if ledges { 2048 } else { 24 };
        nav.max_step = step * FRACUNIT;
        for c in 0..n {
            let mut e = 0u8;
            for d in 0..8 {
                if (nav.need[c * 8 + d] as i32) <= step {
                    e |= 1 << d;
                }
            }
            nav.edges[c] = e;
        }
        nav.compute_clearance();
        nav.compute_targets(world);
        nav.dijkstra();
        if ledges && nav.dist[nav.start_cell].is_finite() {
            // collect the ledges along the racing line
            let mut c = nav.start_cell;
            let mut guard = 0;
            while let Some(nc) = nav.next_cell(c) {
                guard += 1;
                if guard > 200000 {
                    break;
                }
                for d in 0..8 {
                    if nav.neighbor(c, d) == Some(nc) && nav.need[c * 8 + d] > 24 {
                        let l = nav.need_line[c * 8 + d];
                        if l != u32::MAX && !nav.ledge_lines.contains(&(l as usize)) {
                            nav.ledge_lines.push(l as usize);
                        }
                    }
                }
                c = nc;
            }
            // the karts may only hop where the course needs it
            for c in 0..n {
                for d in 0..8 {
                    let nd = nav.need[c * 8 + d];
                    if nd > 24 && nd != u16::MAX {
                        let l = nav.need_line[c * 8 + d];
                        if l == u32::MAX || !nav.ledge_lines.contains(&(l as usize)) {
                            nav.edges[c] &= !(1 << d);
                        }
                    }
                }
            }
            nav.dijkstra();
        }
        if !nav.dist[nav.start_cell].is_finite() || nav.dist[nav.start_cell] < MIN_COURSE_DIST {
            // No exit reachable (or it is right next to the start): the
            // course ends at the farthest reachable spot.
            let far = nav.farthest_from(nav.start_cell);
            nav.exit_cells = vec![far];
            let (fx, fy) = nav.center(far);
            nav.fallback_exit = Some((fx, fy));
            nav.exit_lines.clear();
            // grow the target zone a little
            let mut zone = vec![far];
            for d in 0..8 {
                if let Some(nb) = nav.neighbor(far, d) {
                    if nav.edges[far] & (1 << d) != 0 {
                        zone.push(nb);
                    }
                }
            }
            nav.exit_cells = zone;
            nav.dijkstra();
        }
        nav.start_dist = nav.dist[nav.start_cell];
        nav
    }

    fn compute_needs(&mut self, world: &mut World, sec_of: &[usize], ranges: &[(Fixed, Fixed)]) {
        let n = (self.w * self.h) as usize;
        self.teleports.clear();
        let sectors = &world.level.sectors;
        let mut walkable: Vec<bool> = (0..n)
            .map(|c| {
                let s = &sectors[sec_of[c]];
                s.ceilingheight - ranges[sec_of[c]].0 >= KART_HEIGHT
            })
            .collect();
        // solid decorations are obstacles
        for m in world.mobjs.iter().flatten() {
            if m.flags & crate::info::MF_SOLID == 0 || m.role == super::world::Role::Kart {
                continue;
            }
            // a kart centre must stay a kart radius (and a bit) away from the thing
            let r = (m.radius >> FRACBITS) + (super::kart::KART_RADIUS >> FRACBITS) + 1;
            let (mx, my) = (m.x >> FRACBITS, m.y >> FRACBITS);
            for cy in ((my - r - self.oy) / CELL - 1).max(0)..=((my + r - self.oy) / CELL + 1).min(self.h - 1) {
                for cx in ((mx - r - self.ox) / CELL - 1).max(0)..=((mx + r - self.ox) / CELL + 1).min(self.w - 1) {
                    let px = self.ox + cx * CELL + CELL / 2;
                    let py = self.oy + cy * CELL + CELL / 2;
                    if (px - mx).abs() < r && (py - my).abs() < r {
                        walkable[(cy * self.w + cx) as usize] = false;
                    }
                }
            }
        }
        // cells where the kart would touch a wall
        {
            let lv = &world.level;
            let lim = (super::kart::KART_RADIUS >> FRACBITS) as f64 + 1.5;
            for c in 0..n {
                if !walkable[c] {
                    continue;
                }
                let (px, py) = self.center(c);
                let (fx, fy) = (px as f64 / 65536.0, py as f64 / 65536.0);
                let sec = sec_of[c];
                let gx1 = ((px - (16 << FRACBITS)) - lv.bmaporgx) >> MAPBLOCKSHIFT;
                let gx2 = ((px + (16 << FRACBITS)) - lv.bmaporgx) >> MAPBLOCKSHIFT;
                let gy1 = ((py - (16 << FRACBITS)) - lv.bmaporgy) >> MAPBLOCKSHIFT;
                let gy2 = ((py + (16 << FRACBITS)) - lv.bmaporgy) >> MAPBLOCKSHIFT;
                'g: for gx in gx1.max(0)..=gx2.min(lv.bmapwidth - 1) {
                    for gy in gy1.max(0)..=gy2.min(lv.bmapheight - 1) {
                        for &li in &lv.blockmap[(gy * lv.bmapwidth + gx) as usize] {
                            let l = &lv.lines[li];
                            let blocks = match l.backsector {
                                None => true,
                                Some(b) => {
                                    let other = if l.frontsector == sec { b } else { l.frontsector };
                                    l.flags & ML_BLOCKING != 0
                                        || ranges[other].0 - ranges[sec].1 > 24 * FRACUNIT
                                        || sectors[other].ceilingheight.min(sectors[sec].ceilingheight) - ranges[other].0.max(ranges[sec].0) < KART_HEIGHT
                                }
                            };
                            if !blocks {
                                continue;
                            }
                            let d = point_seg_dist(fx, fy, l.v1.0 as f64 / 65536.0, l.v1.1 as f64 / 65536.0, l.v2.0 as f64 / 65536.0, l.v2.1 as f64 / 65536.0);
                            if d < lim {
                                self.tight[c] = true;
                                break 'g;
                            }
                        }
                    }
                }
            }
        }
        for c in 0..n {
            if !walkable[c] {
                continue;
            }
            for d in 0..8 {
                let nb = match self.neighbor(c, d) {
                    Some(nb) => nb,
                    None => continue,
                };
                if !walkable[nb] {
                    continue;
                }
                match self.edge_ok(world, c, nb, sec_of, ranges) {
                    EdgeRes::Ok(need, line) => {
                        self.need[c * 8 + d] = need;
                        self.need_line[c * 8 + d] = line;
                    }
                    EdgeRes::Teleport(dest) => {
                        if let Some(dc) = self.cell_of(dest.0, dest.1) {
                            if walkable[dc] && !self.teleports.contains(&(c, dc)) {
                                self.teleports.push((c, dc));
                            }
                        }
                    }
                    EdgeRes::Blocked => {}
                }
            }
        }
    }

    fn edge_ok(&self, world: &World, a: usize, b: usize, sec_of: &[usize], ranges: &[(Fixed, Fixed)]) -> EdgeRes {
        let (ax, ay) = self.center(a);
        let (bx, by) = self.center(b);
        let lv = &world.level;
        // quick: same sector and no lines between -> ok
        let bx1 = (ax.min(bx) - lv.bmaporgx) >> MAPBLOCKSHIFT;
        let bx2 = (ax.max(bx) - lv.bmaporgx) >> MAPBLOCKSHIFT;
        let by1 = (ay.min(by) - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let by2 = (ay.max(by) - lv.bmaporgy) >> MAPBLOCKSHIFT;
        let (fax, fay, fbx, fby) = (ax as f64, ay as f64, bx as f64, by as f64);
        let mut crossings: Vec<(f64, usize)> = Vec::new();
        for gx in bx1.max(0)..=bx2.min(lv.bmapwidth - 1) {
            for gy in by1.max(0)..=by2.min(lv.bmapheight - 1) {
                for &li in &lv.blockmap[(gy * lv.bmapwidth + gx) as usize] {
                    let l = &lv.lines[li];
                    if let Some(t) = super::world::seg_intersect(fax, fay, fbx, fby, l.v1.0 as f64, l.v1.1 as f64, l.v2.0 as f64, l.v2.1 as f64) {
                        if !crossings.iter().any(|&(_, x)| x == li) {
                            crossings.push((t, li));
                        }
                    }
                }
            }
        }
        crossings.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap());
        let mut need: i32 = 0;
        let mut need_line: u32 = u32::MAX;
        for (_, li) in crossings {
            let l = &lv.lines[li];
            let back = match l.backsector {
                Some(b) => b,
                None => return EdgeRes::Blocked,
            };
            if l.flags & ML_BLOCKING != 0 {
                return EdgeRes::Blocked;
            }
            let side = point_on_line_side(ax, ay, l);
            let (src, dst) = if side == 0 { (l.frontsector, back) } else { (back, l.frontsector) };
            if matches!(l.special, 39 | 97) && side == 0 {
                // teleporter: find destination
                for s in 0..lv.sectors.len() {
                    if lv.sectors[s].tag != l.tag {
                        continue;
                    }
                    let tele = world.info.mobj("TELEPORTMAN");
                    for m in world.mobjs.iter().flatten() {
                        if m.kind == tele && lv.subsectors[m.subsector].sector == s {
                            return EdgeRes::Teleport((m.x, m.y));
                        }
                    }
                }
            }
            let ss = &lv.sectors[src];
            let ds = &lv.sectors[dst];
            let top = ss.ceilingheight.min(ds.ceilingheight);
            let bottom = ranges[src].0.max(ranges[dst].0);
            if top - bottom < KART_HEIGHT {
                return EdgeRes::Blocked;
            }
            let up = (ranges[dst].0 - ranges[src].1) >> FRACBITS;
            if up > need {
                need = up;
                need_line = li as u32;
            }
        }
        let _ = sec_of;
        EdgeRes::Ok(need.clamp(0, 60000) as u16, need_line)
    }

    fn compute_clearance(&mut self) {
        let n = (self.w * self.h) as usize;
        let mut q = std::collections::VecDeque::new();
        for c in 0..n {
            let full = self.edges[c] == 0xff;
            if full {
                self.clear[c] = 255;
            } else {
                self.clear[c] = 0;
                q.push_back(c);
            }
        }
        while let Some(c) = q.pop_front() {
            let cv = self.clear[c];
            for d in 0..8 {
                if let Some(nb) = self.neighbor(c, d) {
                    if self.clear[nb] > cv + 1 {
                        self.clear[nb] = cv + 1;
                        q.push_back(nb);
                    }
                }
            }
        }
    }

    fn compute_targets(&mut self, world: &World) {
        self.exit_cells.clear();
        let n = (self.w * self.h) as usize;
        let lv = &world.level;
        for &li in &self.exit_lines {
            let l = &lv.lines[li];
            let walk = matches!(l.special, 52 | 124);
            let (x1, y1, x2, y2) = (l.v1.0 as f64 / 65536.0, l.v1.1 as f64 / 65536.0, l.v2.0 as f64 / 65536.0, l.v2.1 as f64 / 65536.0);
            let cx1 = ((x1.min(x2) as i32 - 48 - self.ox) / CELL).max(0);
            let cx2 = ((x1.max(x2) as i32 + 48 - self.ox) / CELL).min(self.w - 1);
            let cy1 = ((y1.min(y2) as i32 - 48 - self.oy) / CELL).max(0);
            let cy2 = ((y1.max(y2) as i32 + 48 - self.oy) / CELL).min(self.h - 1);
            for cy in cy1..=cy2 {
                for cx in cx1..=cx2 {
                    let c = (cy * self.w + cx) as usize;
                    if c >= n || self.edges[c] == 0 {
                        continue;
                    }
                    let (px, py) = self.center(c);
                    let (px, py) = (px as f64 / 65536.0, py as f64 / 65536.0);
                    let d = point_seg_dist(px, py, x1, y1, x2, y2);
                    let side = point_on_line_side(px as Fixed * 65536, py as Fixed * 65536, l);
                    let limit = if walk { 20.0 } else { 36.0 };
                    if d <= limit && (walk || side == 0) {
                        self.exit_cells.push(c);
                    }
                }
            }
        }
    }

    fn dijkstra(&mut self) {
        let n = (self.w * self.h) as usize;
        for d in self.dist.iter_mut() {
            *d = INF;
        }
        let mut heap = BinaryHeap::new();
        for &c in &self.exit_cells {
            self.dist[c] = 0.0;
            heap.push(Item(0.0, c));
        }
        // reverse teleport map
        let mut rev_tele: std::collections::HashMap<usize, Vec<usize>> = Default::default();
        for &(a, b) in &self.teleports {
            rev_tele.entry(b).or_default().push(a);
        }
        while let Some(Item(d, c)) = heap.pop() {
            if d > self.dist[c] {
                continue;
            }
            // predecessors p with edge p->c
            for dir in 0..8 {
                let p = match self.neighbor(c, dir) {
                    Some(p) => p,
                    None => continue,
                };
                // direction from p to c is opposite of dir
                let back = (dir + 4) % 8;
                if self.edges[p] & (1 << back) == 0 {
                    continue;
                }
                let base = if dir % 2 == 1 { 22.63 } else { 16.0 };
                let cl = self.clear[p] as f32;
                let pen = if cl < 3.0 { (3.0 - cl) * 1.2 } else { 0.0 } + if self.tight[p] { 8.0 } else { 0.0 };
                let need = self.need[p * 8 + back] as f32;
                let ledge = if need > 24.0 { 3000.0 + (need - 24.0) * 40.0 } else { 0.0 };
                let nd = d + base * (1.0 + pen) + ledge;
                if nd < self.dist[p] {
                    self.dist[p] = nd;
                    heap.push(Item(nd, p));
                }
            }
            if let Some(ps) = rev_tele.get(&c) {
                for &p in ps {
                    let nd = d + 16.0;
                    if nd < self.dist[p] {
                        self.dist[p] = nd;
                        heap.push(Item(nd, p));
                    }
                }
            }
        }
        let _ = n;
    }

    fn farthest_from(&self, s: usize) -> usize {
        let n = (self.w * self.h) as usize;
        let mut seen = vec![false; n];
        let mut q = std::collections::VecDeque::new();
        q.push_back(s);
        seen[s] = true;
        let mut last = s;
        while let Some(c) = q.pop_front() {
            last = c;
            for d in 0..8 {
                if self.edges[c] & (1 << d) == 0 {
                    continue;
                }
                if let Some(nb) = self.neighbor(c, d) {
                    if !seen[nb] {
                        seen[nb] = true;
                        q.push_back(nb);
                    }
                }
            }
            for &(a, b) in &self.teleports {
                if a == c && !seen[b] {
                    seen[b] = true;
                    q.push_back(b);
                }
            }
        }
        last
    }
}

enum EdgeRes {
    Ok(u16, u32),
    Blocked,
    Teleport((Fixed, Fixed)),
}

pub fn point_seg_dist(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((px - x1) * dx + (py - y1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let cx = x1 + t * dx;
    let cy = y1 + t * dy;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}
