//! Paint: squares, splats, the meter and winning (the variant).
use super::moving::ShotPaint;
use super::*;

#[derive(Default, Clone)]
pub struct Paint {
    pub col0: i32,
    pub row0: i32,
    pub cols: i32,
    pub rows: i32,
    /// 0 bare, 1 yours, 2 theirs; row by row from south to north
    pub sq: Vec<u8>,
    pub inside: Vec<bool>,
    pub n_inside: i32,
    pub n_yours: i32,
    pub n_theirs: i32,
    /// countdown after the last surrender, -1 if it isn't running
    pub countdown: i32,
    pub has_monsters: bool,
    pub has_icon: bool,
    /// damage is being dealt by a ray of the storm
    pub storm_ray: bool,
    /// raised by each splat, so that the display can notice changes
    pub serial: u32,
    pub wall: std::collections::VecDeque<WallSplat>,
    pub wallseed: u32,
}

/// Is (px, py) strictly to the left of the way from a to b? A point exactly on it counts as right.
#[inline]
fn left_of(ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32) -> bool {
    let (ax, ay) = (ax as i64, ay as i64);
    let c = (bx as i64 - ax) as i128 * (py as i64 - ay) as i128 - (by as i64 - ay) as i128 * (px as i64 - ax) as i128;
    c > 0
}

fn crosses(l: &Line, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
    left_of(x1, y1, x2, y2, l.x1, l.y1) != left_of(x1, y1, x2, y2, l.x2, l.y2)
        && left_of(l.x1, l.y1, l.x2, l.y2, x1, y1) != left_of(l.x1, l.y1, l.x2, l.y2, x2, y2)
}

impl Paint {
    #[inline]
    pub fn index(&self, col: i32, row: i32) -> Option<usize> {
        let (c, r) = (col - self.col0, row - self.row0);
        (c >= 0 && r >= 0 && c < self.cols && r < self.rows).then(|| (r * self.cols + c) as usize)
    }
    /// Color at a place of the map.
    #[inline]
    pub fn at(&self, x: i32, y: i32) -> u8 {
        self.index(x >> 20, y >> 20).map_or(0, |i| self.sq[i])
    }
    pub fn share(&self) -> i32 {
        if self.n_inside == 0 { 0 } else { (self.n_yours as i64 * 100 / self.n_inside as i64) as i32 }
    }
}

impl Game {
    /// Works out the squares of a level, before its things are placed.
    pub fn paint_start_level(&mut self) {
        let mut p = Paint { countdown: -1, ..Default::default() };
        if !self.lines.is_empty() {
            let fx = |f: fn(i32, i32) -> i32, i: i32, g: fn(&Line) -> (i32, i32)| {
                self.lines.iter().fold(i, |a, l| { let (u, v) = g(l); f(f(a, u), v) })
            };
            let x0 = fx(i32::min, MAXINT, |l| (l.x1, l.x2));
            let x1 = fx(i32::max, MININT, |l| (l.x1, l.x2));
            let y0 = fx(i32::min, MAXINT, |l| (l.y1, l.y2));
            let y1 = fx(i32::max, MININT, |l| (l.y1, l.y2));
            p.col0 = x0 >> 20;
            p.row0 = y0 >> 20;
            p.cols = (x1 >> 20) - p.col0 + 1;
            p.rows = (y1 >> 20) - p.row0 + 1;
        }
        let n = (p.cols * p.rows) as usize;
        p.sq = vec![0; n];
        p.inside = vec![false; n];
        // In each row: where each line crosses it, as an exact fraction. All positions are in whole units.
        let mut byrow: Vec<Vec<usize>> = vec![Vec::new(); p.rows as usize];
        for (i, l) in self.lines.iter().enumerate() {
            if l.dy == 0 {
                continue;
            }
            for r in l.bbox[BOTTOM] >> 20..=l.bbox[TOP] >> 20 {
                byrow[(r - p.row0) as usize].push(i);
            }
        }
        for (r, ls) in byrow.iter().enumerate() {
            let y2 = (r as i64 + p.row0 as i64) * 32 + 17; // twice the height of the point
            let mut hits: Vec<(i64, i64, usize)> = Vec::new(); // x = num / den
            for &i in ls {
                let l = &self.lines[i];
                let (ax, ay, dx, dy) = ((l.x1 >> 16) as i64, (l.y1 >> 16) as i64, (l.dx >> 16) as i64, (l.dy >> 16) as i64);
                if (2 * ay < y2) == (2 * (ay + dy) < y2) {
                    continue;
                }
                let (mut num, mut den) = (ax * 2 * dy + (y2 - 2 * ay) * dx, 2 * dy);
                if den < 0 {
                    num = -num;
                    den = -den;
                }
                hits.push((num, den, i));
            }
            hits.sort_by(|a, b| (a.0 as i128 * b.1 as i128).cmp(&(b.0 as i128 * a.1 as i128)).then(a.2.cmp(&b.2)));
            let mut k = 0;
            for c in 0..p.cols as i64 {
                let x = (c + p.col0 as i64) * 16 + 8;
                while k < hits.len() && hits[k].0 < x * hits[k].1 {
                    k += 1;
                }
                let Some(h) = hits.get(k) else { break };
                let l = &self.lines[h.2];
                // the point lies to the west: in front of a line to the south, behind one to the north
                if l.dy < 0 || l.side[1] != NONE {
                    p.inside[r * p.cols as usize + c as usize] = true;
                    p.n_inside += 1;
                }
            }
        }
        self.paint = p;
        for p in self.players.iter_mut() {
            p.diving = false;
            p.protect = 0;
            p.giveup = 0;
            p.usehold = 0;
            p.under = 0;
        }
    }

    /// After everything is placed: does the level have monsters, or an Icon of Sin?
    pub fn paint_count_start(&mut self) {
        self.paint.has_monsters = self.monsters_left() > 0;
        self.paint.has_icon = self.mo.iter().any(|o| !o.removed && o.ty == mt::ICON_OF_SIN);
    }

    /// The number of monsters that haven't surrendered.
    pub fn monsters_left(&self) -> i32 {
        self.thinkers
            .iter()
            .filter(|t| match t {
                Thinker::Mobj(m) => {
                    let o = &self.mo[*m];
                    !o.removed && o.flags & MF_SURRENDERED == 0 && self.is_monster_type(o.ty)
                }
                _ => false,
            })
            .count() as i32
    }

    /// Is a line without a back side or with a closed opening in between?
    pub fn way_blocked(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        let b = [y1.max(y2), y1.min(y2), x1.min(x2), x1.max(x2)];
        self.lines.iter().enumerate().any(|(i, l)| overlap(l, &b) && self.opening_height(i) <= 0 && crosses(l, x1, y1, x2, y2))
    }

    /// Paint on the floor (§2.2). `owner` is the player who gets the points, or -1.
    pub fn splat(&mut self, x: i32, y: i32, radius: i32, theirs: bool, owner: i32) {
        let r = radius * FU;
        let b = [y.saturating_add(r), y.saturating_sub(r), x.saturating_sub(r), x.saturating_add(r)];
        let near: Vec<usize> = (0..self.lines.len()).filter(|&i| overlap(&self.lines[i], &b) && self.opening_height(i) <= 0).collect();
        let color = 1 + theirs as u8;
        let rr = r as i64 * r as i64;
        let mut gained = 0;
        for row in b[BOTTOM] >> 20..=b[TOP] >> 20 {
            for col in b[LEFT] >> 20..=b[RIGHT] >> 20 {
                let Some(i) = self.paint.index(col, row) else { continue };
                if !self.paint.inside[i] || self.paint.sq[i] == color {
                    continue;
                }
                let (cx, cy) = ((col << 20) + 8 * FU, (row << 20) + 8 * FU);
                let (dx, dy) = (cx as i64 - x as i64, cy as i64 - y as i64);
                if dx * dx + dy * dy > rr || near.iter().any(|&l| crosses(&self.lines[l], x, y, cx, cy)) {
                    continue;
                }
                match self.paint.sq[i] {
                    1 => self.paint.n_yours -= 1,
                    2 => self.paint.n_theirs -= 1,
                    _ => {}
                }
                self.paint.sq[i] = color;
                if theirs {
                    self.paint.n_theirs += 1;
                } else {
                    self.paint.n_yours += 1;
                    gained += 1;
                }
            }
        }
        self.paint.serial = self.paint.serial.wrapping_add(1);
        if owner >= 0 && self.edition != Edition::Shareware {
            let p = &mut self.players[owner as usize];
            for _ in 0..gained {
                if p.storm >= 100 {
                    break;
                }
                p.points += 1;
                if p.points >= 40 {
                    p.points = 0;
                    p.storm += 1;
                    if p.storm == 100 {
                        p.message = Some("STORM READY".into());
                    }
                }
            }
        }
    }

    /// The paint of a bullet that hit at a place (fraction, x, y), or nothing.
    pub fn bullet_paint(&mut self, p: &ShotPaint, range: i32, hit: Option<(i32, i32, i32)>) {
        if let Some((x, y, an)) = p.drip {
            for d in [64, 128, 192, 256] {
                let d = d * FU;
                if hit.is_none_or(|h| d <= fmul(h.0, range)) {
                    self.splat(x + fmul(d, cos(an)), y + fmul(d, sin(an)), 16, p.theirs, p.owner);
                }
            }
        }
        if let Some((_, x, y)) = hit {
            self.splat(x, y, p.radius, p.theirs, p.owner);
        }
    }

    /// The splat of a missile that explodes.
    pub fn paint_explosion(&mut self, m: usize) {
        let o = &self.mo[m];
        let (x, y, z, ty, t) = (o.x, o.y, o.z, o.ty, o.target);
        let player = if t != NONE { self.mo[t].player } else { -1 };
        let (r, theirs) = match ty {
            mt::ROCKET => {
                if t == NONE {
                    return;
                }
                (128, player < 0)
            }
            mt::PLASMA_SHOT => (40, false),
            mt::BFG_SHOT => (192, false),
            mt::IMP_SHOT | mt::CACODEMON_SHOT => (32, true),
            mt::BARON_SHOT | mt::REVENANT_MISSILE => (40, true),
            mt::ARACHNOTRON_SHOT => (24, true),
            mt::MANCUBUS_SHOT => (56, true),
            _ => return,
        };
        let owner = if theirs || ty == mt::BFG_SHOT { -1 } else { player };
        self.splat(x, y, r, theirs, owner);
        self.missile_wall_splat(x, y, z, r, theirs);
    }

    /// Plasma and the storm paint the floor under their flight.
    #[inline]
    pub fn paint_flight(&mut self, m: usize) {
        let o = &self.mo[m];
        if o.flags & MF_MISSILE == 0 {
            return;
        }
        let r = match o.ty {
            mt::PLASMA_SHOT => 16,
            mt::BFG_SHOT => 48,
            _ => return,
        };
        let owner = if o.ty == mt::PLASMA_SHOT && o.target != NONE { self.mo[o.target].player } else { -1 };
        let (x, y) = (o.x, o.y);
        self.splat(x, y, r, false, owner);
    }

    /// Giving up (§1) and the list of §5, right before step 4 of the player's tic.
    pub fn paint_player(&mut self, n: usize) {
        let c = self.players[n].cmd.buttons;
        let special = c & BT_SPECIAL != 0;
        if !self.netgame && !special && c & BT_USE != 0 && c & BT_DIVE != 0 {
            self.players[n].giveup += 1;
            if self.players[n].giveup >= 70 {
                self.players[n].life = Life::Reborn;
            }
        } else {
            self.players[n].giveup = 0;
        }
        if self.players[n].protect != 0 {
            self.players[n].protect -= 1;
        }
        let m = self.players[n].mo;
        let o = &self.mo[m];
        let under = if o.z > o.floorz { 0 } else { self.paint.at(o.x, o.y) };
        let clock = self.leveltime;
        let p = &mut self.players[n];
        p.under = under;
        p.diving = c & BT_DIVE != 0 && under == 1 && !special;
        if under == 2 && clock & 15 == 0 && p.health > 50 && p.powers[PW_SUIT] == 0 {
            p.health -= 1;
            self.mo[m].health -= 1;
        }
        if p.diving && clock & 7 == 0 && p.health < 100 {
            p.health += 1;
            self.mo[m].health += 1;
        }
        if clock & 15 == 0 {
            p.ammo[0] += 1;
        }
        if p.diving {
            p.ammo[0] += 2;
        }
        p.ammo[0] = p.ammo[0].min(p.maxammo[0]);
    }

    /// The strength of a push on this ground.
    pub fn paint_push(&self, n: usize, push: i32) -> i32 {
        let p = &self.players[n];
        match p.under {
            1 if p.diving => (push * 7) >> 2,
            1 => (push * 5) >> 2,
            2 if p.powers[PW_SUIT] == 0 => push >> 1,
            _ => push,
        }
    }

    /// Speed of a step on this ground (§4.3).
    pub fn step_speed(&self, m: usize) -> i32 {
        let o = &self.mo[m];
        let s = self.info[o.ty].speed;
        if o.flags & MF_FLOAT == 0 && self.is_monster_type(o.ty) && self.paint.at(o.x, o.y) == 1 { (s >> 1).max(1) } else { s }
    }

    /// Have all surrendered? Checked after everything else in a tic (§1).
    pub fn paint_check_won(&mut self) {
        if !self.paint.has_monsters || self.paint.has_icon {
            return;
        }
        if self.monsters_left() > 0 {
            if self.paint.countdown != -1 {
                self.paint.countdown = -1;
                for p in self.players.iter_mut() {
                    p.usehold = 0;
                }
            }
            return;
        }
        if self.paint.countdown == -1 {
            self.paint.countdown = 1050;
            for p in self.players.iter_mut() {
                p.usehold = 0;
            }
            return;
        }
        self.paint.countdown -= 1;
        let mut done = self.paint.countdown <= 0;
        for n in 0..4 {
            if self.playeringame[n] {
                let p = &mut self.players[n];
                p.usehold = if p.cmd.buttons & BT_USE != 0 { p.usehold + 1 } else { 0 };
                done |= p.usehold >= 35;
            }
        }
        if done && self.pending != Pending::Completed {
            self.exit_level();
        }
    }

    // ---- splats on walls, only for the eye ----

    pub fn wall_splat(&mut self, line: usize, side: usize, x: i32, y: i32, z: i32, radius: i32, theirs: bool) {
        if self.opt.nodraw {
            return;
        }
        let l = &self.lines[line];
        let side = if l.side[side] == NONE { 0 } else { side };
        let (own, other) = if side == 0 { (l.front, l.back) } else { (l.back, l.front) };
        let (dx, dy) = (l.dx as f64 / 65536.0, l.dy as f64 / 65536.0);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let along = ((x as f64 - l.x1 as f64) / 65536.0 * dx + (y as f64 - l.y1 as f64) / 65536.0 * dy) / len;
        let o = &self.sectors[own];
        // which part was hit, and what does it move with?
        let (part, rel, base) = if other == NONE {
            let low = l.flags & ML_DONTPEGBOTTOM != 0;
            (1, if low { 4 } else { 3 }, if low { o.floor } else { o.ceil })
        } else {
            let b = &self.sectors[other];
            if z >= o.ceil.min(b.ceil) || b.ceil <= o.floor {
                if l.flags & ML_DONTPEGTOP != 0 { (0, 3, o.ceil) } else { (0, 1, b.ceil) }
            } else if l.flags & ML_DONTPEGBOTTOM != 0 {
                (2, 3, o.ceil)
            } else {
                (2, 2, b.floor)
            }
        };
        self.paint.wallseed = self.paint.wallseed.wrapping_mul(1103515245).wrapping_add(12345);
        let s = WallSplat {
            line, side: side as u8, along: along as f32, z: (z.wrapping_sub(base)) as f32 / 65536.0, rel, part,
            radius: radius.min(32) as f32, theirs, seed: self.paint.wallseed >> 8,
        };
        // one that is hidden behind the new one anyway
        self.paint.wall.retain(|o| {
            o.line != line || o.side != s.side || o.part != part || o.radius > s.radius || (o.along - s.along).abs() > 2.0 || (o.z - s.z).abs() > 2.0
        });
        if self.paint.wall.len() >= 512 {
            self.paint.wall.pop_front();
        }
        self.paint.wall.push_back(s);
    }

    /// A missile exploded here: splat the wall it touches, if there is one.
    pub fn missile_wall_splat(&mut self, x: i32, y: i32, z: i32, radius: i32, theirs: bool) {
        if self.opt.nodraw {
            return;
        }
        let reach = 40.0f64;
        let (px, py) = (x as f64 / 65536.0, y as f64 / 65536.0);
        let b = [y + 40 * FU, y - 40 * FU, x - 40 * FU, x + 40 * FU];
        let mut best = (reach, NONE, 0.0, 0.0);
        for (i, l) in self.lines.iter().enumerate() {
            if !overlap(l, &b) {
                continue;
            }
            let solid = l.back == NONE || {
                let (f, k) = (&self.sectors[l.front], &self.sectors[l.back]);
                z + 4 * FU < f.floor.max(k.floor) || z + 4 * FU > f.ceil.min(k.ceil)
            };
            if !solid {
                continue;
            }
            let (ax, ay, dx, dy) = (l.x1 as f64 / 65536.0, l.y1 as f64 / 65536.0, l.dx as f64 / 65536.0, l.dy as f64 / 65536.0);
            let ll = dx * dx + dy * dy;
            if ll == 0.0 {
                continue;
            }
            let t = (((px - ax) * dx + (py - ay) * dy) / ll).clamp(0.0, 1.0);
            let (qx, qy) = (ax + t * dx, ay + t * dy);
            let d = ((px - qx).powi(2) + (py - qy).powi(2)).sqrt();
            if d < best.0 {
                best = (d, i, qx, qy);
            }
        }
        if best.1 != NONE {
            let l = &self.lines[best.1];
            let side = moving::point_on_line_side(x, y, l);
            let own = if side == 0 { l.front } else { l.back };
            if own != NONE {
                let s = &self.sectors[own];
                let top = s.ceilpic == self.res.skyflat && l.back != NONE && self.sectors[if side == 0 { l.back } else { l.front }].ceilpic == self.res.skyflat;
                let other = if side == 0 { l.back } else { l.front };
                if top && z > self.sectors[other].floor {
                    return;
                }
                self.wall_splat(best.1, side, (best.2 * 65536.0) as i32, (best.3 * 65536.0) as i32, z + 4 * FU, radius, theirs);
            }
        }
    }
}

#[inline]
fn overlap(l: &Line, b: &[i32; 4]) -> bool {
    l.bbox[RIGHT] >= b[LEFT] && l.bbox[LEFT] <= b[RIGHT] && l.bbox[TOP] >= b[BOTTOM] && l.bbox[BOTTOM] <= b[TOP]
}
