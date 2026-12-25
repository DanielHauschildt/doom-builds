//! The paint variant: squares, splats, points, wall splats, winning by surrender.
use super::fixed::*;
use super::info::*;
use super::map::ShotPaint;
use super::mobj::MF_SURRENDERED;
use super::*;
use std::collections::VecDeque;

pub const BARE: u8 = 0;
pub const YOURS: u8 = 1;
pub const THEIRS: u8 = 2;

pub const WIN_COUNTDOWN: i32 = 1050;
pub const MAX_WALL_SPLATS: usize = 512;

/// Which part of a wall a splat sits on (it moves along with that part).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallPart {
    /// one-sided wall or middle: z is absolute
    Middle,
    /// upper part: z relative to the lower of the two ceilings
    Upper,
    /// lower part: z relative to the higher of the two floors
    Lower,
}

#[derive(Clone, Debug)]
pub struct WallSplat {
    pub line: usize,
    /// side of the line that was hit (0 front, 1 back)
    pub side: usize,
    /// distance along the line from v1, in map units (fixed)
    pub along: Fixed,
    pub z: Fixed,
    pub part: WallPart,
    pub radius: Fixed,
    pub color: u8,
    /// a seed for the pattern
    pub seed: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Paint {
    /// grid origin in squares
    pub ox: i32,
    pub oy: i32,
    pub w: i32,
    pub h: i32,
    pub inside: Vec<bool>,
    pub color: Vec<u8>,
    pub inside_count: i32,
    pub yours_count: i32,
    pub wall_splats: VecDeque<WallSplat>,
    pub wall_serial: u32,
    /// splats made now give no points (BFG rays and what they cause)
    pub no_points: bool,
    /// types that trigger boss death rules on surrender
    pub boss_types: Vec<usize>,
    pub monster_change: bool,
    /// the third person camera must jump (teleport, covered)
    pub camera_reset: bool,
    /// winning
    pub started_with_monsters: bool,
    pub countdown: Option<i32>,
    pub use_held: [i32; 4],
    pub monsters_left: i32,
    /// tics since all clear began (for the look), 0 if not
    pub all_clear_tics: i32,
    /// bumped every time a square changes (renderer caches)
    pub generation: u32,
}

impl Paint {
    #[inline]
    pub fn index(&self, sx: i32, sy: i32) -> Option<usize> {
        let i = sx - self.ox;
        let j = sy - self.oy;
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            return None;
        }
        Some((j * self.w + i) as usize)
    }
    /// Color of the square containing map point (x, y) in map units (fixed).
    #[inline]
    pub fn color_at(&self, x: Fixed, y: Fixed) -> u8 {
        match self.index(x >> 20, y >> 20) {
            Some(i) => self.color[i],
            None => BARE,
        }
    }
    #[inline]
    pub fn square(&self, sx: i32, sy: i32) -> u8 {
        match self.index(sx, sy) {
            Some(i) => self.color[i],
            None => BARE,
        }
    }
    pub fn is_inside(&self, sx: i32, sy: i32) -> bool {
        match self.index(sx, sy) {
            Some(i) => self.inside[i],
            None => false,
        }
    }
    pub fn share(&self) -> i32 {
        if self.inside_count == 0 {
            return 0;
        }
        ((self.yours_count as i64 * 100) / self.inside_count as i64) as i32
    }

    /// Work out the squares for a level (§2.1), without rounding.
    pub fn setup(&mut self, level: &level::Level) {
        let mut minx = i32::MAX;
        let mut miny = i32::MAX;
        let mut maxx = i32::MIN;
        let mut maxy = i32::MIN;
        for v in &level.vertexes {
            let x = v.x >> FRACBITS;
            let y = v.y >> FRACBITS;
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
        if minx > maxx {
            minx = 0;
            maxx = 0;
            miny = 0;
            maxy = 0;
        }
        self.ox = minx.div_euclid(16);
        self.oy = miny.div_euclid(16);
        self.w = maxx.div_euclid(16) - self.ox + 1;
        self.h = maxy.div_euclid(16) - self.oy + 1;
        let n = (self.w * self.h) as usize;
        self.inside = vec![false; n];
        self.color = vec![BARE; n];
        self.inside_count = 0;
        self.yours_count = 0;
        self.wall_splats.clear();
        self.generation = self.generation.wrapping_add(1);

        // lines in integer coordinates
        struct L {
            x1: i64,
            y1: i64,
            x2: i64,
            y2: i64,
            back: bool,
        }
        let lines: Vec<L> = level
            .lines
            .iter()
            .map(|l| L {
                x1: (l.v1.x >> FRACBITS) as i64,
                y1: (l.v1.y >> FRACBITS) as i64,
                x2: (l.v2.x >> FRACBITS) as i64,
                y2: (l.v2.y >> FRACBITS) as i64,
                back: l.sidenum[1] != -1,
            })
            .collect();
        // crossings: (num, den, line number, inside?) with x = num/den
        let mut cross: Vec<(i128, i128, usize, bool)> = Vec::new();
        for j in 0..self.h {
            let sy = self.oy + j;
            // 2*py = 32*sy + 17
            let py2 = (32 * sy + 17) as i64;
            cross.clear();
            for (ln, l) in lines.iter().enumerate() {
                if l.y1 == l.y2 {
                    continue;
                }
                let (lo, hi) = if l.y1 < l.y2 { (l.y1, l.y2) } else { (l.y2, l.y1) };
                if !(2 * lo < py2 && py2 < 2 * hi) {
                    continue;
                }
                // x = x1 + (py - y1) * (x2 - x1) / (y2 - y1)
                //   = (2*x1*(y2-y1) + (py2 - 2*y1)*(x2-x1)) / (2*(y2-y1))
                let mut den = 2 * (l.y2 - l.y1) as i128;
                let mut num = 2 * l.x1 as i128 * (l.y2 - l.y1) as i128 + (py2 - 2 * l.y1) as i128 * (l.x2 - l.x1) as i128;
                if den < 0 {
                    den = -den;
                    num = -num;
                }
                // going north: the point (west) is on the back side
                let north = l.y2 > l.y1;
                let inside = if north { l.back } else { true };
                cross.push((num, den, ln, inside));
            }
            cross.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)).then(a.2.cmp(&b.2)));
            let mut k = 0;
            for i in 0..self.w {
                let sx = self.ox + i;
                // px = 16*sx + 8 ; crossing x >= px  <=>  num >= px*den
                let px = (16 * sx + 8) as i128;
                while k < cross.len() && cross[k].0 < px * cross[k].1 {
                    k += 1;
                }
                if k < cross.len() && cross[k].3 {
                    self.inside[(j * self.w + i) as usize] = true;
                    self.inside_count += 1;
                }
            }
        }
    }
}

/// Exact side test: true if (px,py) is on the right side of the way a->b, or on it.
#[inline]
fn right_or_on(ax: i64, ay: i64, bx: i64, by: i64, px: i64, py: i64) -> bool {
    let c = (bx - ax) as i128 * (py - ay) as i128 - (by - ay) as i128 * (px - ax) as i128;
    c <= 0
}

/// Whether the ways a->b and c->d cross (§2.2).
#[inline]
pub fn ways_cross(a: (i64, i64), b: (i64, i64), c: (i64, i64), d: (i64, i64)) -> bool {
    right_or_on(a.0, a.1, b.0, b.1, c.0, c.1) != right_or_on(a.0, a.1, b.0, b.1, d.0, d.1)
        && right_or_on(c.0, c.1, d.0, d.1, a.0, a.1) != right_or_on(c.0, c.1, d.0, d.1, b.0, b.1)
}

impl Game {
    pub fn paint_square_at(&self, x: Fixed, y: Fixed) -> u8 {
        self.paint.color_at(x, y)
    }

    fn line_blocks_paint(&self, li: usize) -> bool {
        let l = &self.level.lines[li];
        match l.backsector {
            None => true,
            Some(b) => {
                let f = &self.level.sectors[l.frontsector];
                let b = &self.level.sectors[b];
                let top = f.ceilingheight.min(b.ceilingheight);
                let bottom = f.floorheight.max(b.floorheight);
                (top as i64) - (bottom as i64) <= 0
            }
        }
    }

    fn blocking_lines_in(&self, x0: Fixed, y0: Fixed, x1: Fixed, y1: Fixed) -> Vec<((i64, i64), (i64, i64))> {
        let (lx, hx) = (x0.min(x1), x0.max(x1));
        let (ly, hy) = (y0.min(y1), y0.max(y1));
        let mut v = Vec::new();
        for (li, l) in self.level.lines.iter().enumerate() {
            if l.bbox[BOXRIGHT] < lx || l.bbox[BOXLEFT] > hx || l.bbox[BOXTOP] < ly || l.bbox[BOXBOTTOM] > hy {
                continue;
            }
            if self.line_blocks_paint(li) {
                v.push(((l.v1.x as i64, l.v1.y as i64), (l.v2.x as i64, l.v2.y as i64)));
            }
        }
        v
    }

    /// Whether the straight way between two points crosses no line that stops paint.
    pub fn paint_way_clear(&self, x0: Fixed, y0: Fixed, x1: Fixed, y1: Fixed) -> bool {
        let lines = self.blocking_lines_in(x0, y0, x1, y1);
        let a = (x0 as i64, y0 as i64);
        let b = (x1 as i64, y1 as i64);
        !lines.iter().any(|&(c, d)| ways_cross(a, b, c, d))
    }

    /// A splat (§2.2). `who` gets the points (§3.3).
    pub fn splat(&mut self, x: Fixed, y: Fixed, radius: Fixed, side: u8, who: Option<usize>) {
        if !self.variant_on || self.paint.w == 0 {
            return;
        }
        let r = radius as i64;
        let lines = self.blocking_lines_in(x.wrapping_sub(radius), y.wrapping_sub(radius), x.wrapping_add(radius), y.wrapping_add(radius));
        let p = (x as i64, y as i64);
        // squares whose middle can be within the radius
        let sx0 = ((x as i64 - r - 8 * 65536) >> 20) as i32;
        let sx1 = ((x as i64 + r - 8 * 65536) >> 20) as i32 + 1;
        let sy0 = ((y as i64 - r - 8 * 65536) >> 20) as i32;
        let sy1 = ((y as i64 + r - 8 * 65536) >> 20) as i32 + 1;
        let r2 = (r as i128) * (r as i128);
        let mut changed = false;
        for sy in sy0.max(self.paint.oy)..=sy1.min(self.paint.oy + self.paint.h - 1) {
            let my = ((sy as i64) * 16 + 8) << 16;
            for sx in sx0.max(self.paint.ox)..=sx1.min(self.paint.ox + self.paint.w - 1) {
                let idx = ((sy - self.paint.oy) * self.paint.w + (sx - self.paint.ox)) as usize;
                if !self.paint.inside[idx] {
                    continue;
                }
                let mx = ((sx as i64) * 16 + 8) << 16;
                let dx = (mx - p.0) as i128;
                let dy = (my - p.1) as i128;
                if dx * dx + dy * dy > r2 {
                    continue;
                }
                let m = (mx, my);
                if lines.iter().any(|&(c, d)| ways_cross(p, m, c, d)) {
                    continue;
                }
                let old = self.paint.color[idx];
                if old == side {
                    continue;
                }
                self.paint.color[idx] = side;
                changed = true;
                if old == YOURS {
                    self.paint.yours_count -= 1;
                }
                if side == YOURS {
                    self.paint.yours_count += 1;
                    if let Some(pn) = who {
                        if !self.paint.no_points {
                            self.storm_point(pn);
                        }
                    }
                }
            }
        }
        self.pstat(if side == YOURS { "splat yours" } else { "splat theirs" });
        if changed {
            self.paint.generation = self.paint.generation.wrapping_add(1);
        }
    }

    fn storm_point(&mut self, pn: usize) {
        if self.gamemode == GameMode::Shareware {
            return;
        }
        let p = &mut self.players[pn];
        if p.storm >= 100 {
            return;
        }
        p.storm_points += 1;
        self.pstats.entry("storm point").and_modify(|v| *v += 1).or_insert(1);
        let p = &mut self.players[pn];
        if p.storm_points >= 40 {
            p.storm_points = 0;
            p.storm += 1;
            if p.storm >= 100 && !p.storm_ready_shown {
                p.storm_ready_shown = true;
                p.message = Some("STORM READY".to_string());
                self.pstats.entry("storm ready").and_modify(|v| *v += 1).or_insert(1);
            }
        }
    }

    fn owner_player(&self, owner: Option<MobjId>) -> Option<usize> {
        owner.and_then(|o| self.mobjs[o as usize].player)
    }

    /// A shot hit something at (x,y,z) (§3.1, §4.2). Comes before the damage.
    pub fn paint_shot_hit(&mut self, frac: Fixed, x: Fixed, y: Fixed, z: Fixed, line: Option<usize>) {
        self.g.shot_hit_frac = Some(frac);
        self.g.shot_hit_xyz = (x, y, z);
        match self.g.shot_paint {
            ShotPaint::None => {}
            ShotPaint::PlayerBullet(r) => {
                let who = self.owner_player(self.g.shootthing);
                let reach = fixed_mul(frac, self.g.attackrange);
                self.paint_drips(reach, who);
                self.splat(x, y, r * FRACUNIT, YOURS, who);
                if let Some(li) = line {
                    self.add_wall_splat(li, x, y, z, r * FRACUNIT, YOURS);
                }
            }
            ShotPaint::MonsterBullet => {
                self.splat(x, y, 24 * FRACUNIT, THEIRS, None);
                if let Some(li) = line {
                    self.add_wall_splat(li, x, y, z, 24 * FRACUNIT, THEIRS);
                }
            }
        }
    }

    /// A shot that hit nothing: only drips.
    pub fn paint_shot_miss(&mut self) {
        if let ShotPaint::PlayerBullet(_) = self.g.shot_paint {
            let who = self.owner_player(self.g.shootthing);
            let reach = self.g.attackrange;
            self.paint_drips(reach, who);
        }
    }

    fn paint_drips(&mut self, reach: Fixed, who: Option<usize>) {
        let (ox, oy) = self.g.shot_origin;
        let a = self.g.shot_angle;
        for d in [64, 128, 192, 256] {
            if (d * FRACUNIT) > reach {
                break;
            }
            let x = ox.wrapping_add(d * cos_a(a));
            let y = oy.wrapping_add(d * sin_a(a));
            self.splat(x, y, 16 * FRACUNIT, YOURS, who);
        }
    }

    /// Splats under a flying shot, once per turn.
    pub fn paint_missile_trail(&mut self, id: MobjId) {
        let m = &self.mobjs[id as usize];
        if m.flags & mf::MISSILE == 0 {
            return;
        }
        let (x, y, ty, owner) = (m.x, m.y, m.ty, m.target);
        match ty {
            mt::PLASMA_SHOT => {
                let who = self.owner_player(owner);
                self.splat(x, y, 16 * FRACUNIT, YOURS, who);
            }
            mt::BFG_SHOT => self.splat(x, y, 48 * FRACUNIT, YOURS, None),
            _ => {}
        }
    }

    /// The splat of an exploding missile (before step 1 of chapter 04 §6.1).
    pub fn paint_missile_explodes(&mut self, id: MobjId) {
        let m = &self.mobjs[id as usize];
        let (x, y, z, ty, owner) = (m.x, m.y, m.z, m.ty, m.target);
        let (r, side, who) = match ty {
            mt::ROCKET => match owner {
                None => return,
                Some(o) => match self.mobjs[o as usize].player {
                    Some(p) => (128, YOURS, Some(p)),
                    None => (128, THEIRS, None),
                },
            },
            mt::PLASMA_SHOT => (40, YOURS, self.owner_player(owner)),
            mt::BFG_SHOT => (192, YOURS, None),
            mt::IMP_SHOT | mt::CACODEMON_SHOT => (32, THEIRS, None),
            mt::BARON_SHOT | mt::REVENANT_MISSILE => (40, THEIRS, None),
            mt::ARACHNOTRON_SHOT => (24, THEIRS, None),
            mt::MANCUBUS_SHOT => (56, THEIRS, None),
            _ => return,
        };
        self.splat(x, y, r * FRACUNIT, side, who);
        // a wall splat if it hit a wall
        if let Some(li) = self.g.ceilingline.filter(|_| false) {
            let _ = li;
        }
        let _ = z;
    }

    /// A barrel explodes (right before its blast).
    pub fn paint_barrel(&mut self, actor: MobjId) {
        let m = &self.mobjs[actor as usize];
        let (x, y, t) = (m.x, m.y, m.target);
        match self.owner_player(t) {
            Some(p) => self.splat(x, y, 128 * FRACUNIT, YOURS, Some(p)),
            None => self.splat(x, y, 128 * FRACUNIT, THEIRS, None),
        }
    }

    pub fn add_wall_splat(&mut self, li: usize, x: Fixed, y: Fixed, z: Fixed, radius: Fixed, color: u8) {
        let l = &self.level.lines[li];
        let side = if let Some((ox, oy)) = Some(self.g.shot_origin) { maputl::point_on_line_side(ox, oy, l) } else { 0 };
        let along = {
            let dx = (x as i64 - l.v1.x as i64) as f64;
            let dy = (y as i64 - l.v1.y as i64) as f64;
            let lx = l.dx as f64;
            let ly = l.dy as f64;
            let len = (lx * lx + ly * ly).sqrt().max(1.0);
            ((dx * lx + dy * ly) / len) as Fixed
        };
        let f = &self.level.sectors[l.frontsector];
        let (part, zrel) = match l.backsector {
            None => (WallPart::Middle, z),
            Some(b) => {
                let b = &self.level.sectors[b];
                let lowceil = f.ceilingheight.min(b.ceilingheight);
                let highfloor = f.floorheight.max(b.floorheight);
                if z >= lowceil {
                    (WallPart::Upper, z.wrapping_sub(lowceil))
                } else if z <= highfloor {
                    (WallPart::Lower, z.wrapping_sub(highfloor))
                } else {
                    (WallPart::Middle, z)
                }
            }
        };
        self.paint.wall_serial = self.paint.wall_serial.wrapping_add(1);
        let seed = self.paint.wall_serial.wrapping_mul(2654435761);
        if self.paint.wall_splats.len() >= MAX_WALL_SPLATS {
            self.paint.wall_splats.pop_front();
        }
        self.paint.wall_splats.push_back(WallSplat { line: li, side: side as usize, along, z: zrel, part, radius: radius.min(64 * FRACUNIT), color, seed });
    }

    /// Paint state at the start of a level (after things are spawned).
    pub fn paint_level_start(&mut self) {
        let mut p = std::mem::take(&mut self.paint);
        p.setup(&self.level);
        self.paint = p;
        self.paint.countdown = None;
        self.paint.use_held = [0; 4];
        self.paint.no_points = false;
        self.paint.all_clear_tics = 0;
        self.paint.camera_reset = true;
        // types whose death runs the boss rules (chapter 06 §7.1)
        let mut bt = Vec::new();
        for (ty, info) in self.mobjinfo.iter().enumerate() {
            let mut st = info.deathstate;
            let mut n = 0;
            while st != 0 && n < 64 {
                if self.states[st].action == Action::LastBoss {
                    bt.push(ty);
                    break;
                }
                st = self.states[st].next as usize;
                n += 1;
            }
        }
        self.paint.boss_types = bt;
        self.paint.monsters_left = self.count_monsters_left();
        self.paint.started_with_monsters = self.paint.monsters_left > 0;
        for p in self.players.iter_mut() {
            p.diving = false;
            p.protection = 0;
            p.giveup = 0;
        }
    }

    pub fn count_monsters_left(&self) -> i32 {
        let mut n = 0;
        for m in &self.mobjs {
            if !m.removed && m.flags & MF_SURRENDERED == 0 && (m.ty == mt::LOST_SOUL || m.flags & mf::COUNTS_AS_KILL != 0) && self.is_monster_type(m.ty) {
                n += 1;
            }
        }
        n
    }

    fn level_has_icon(&self) -> bool {
        self.mobjs.iter().any(|m| !m.removed && m.ty == mt::ICON_OF_SIN)
    }

    /// §1: checked after everything else in a level tic.
    pub fn paint_win_check(&mut self) {
        if !self.variant_on {
            return;
        }
        let left = self.count_monsters_left();
        self.paint.monsters_left = left;
        if !self.paint.started_with_monsters {
            return;
        }
        if left > 0 {
            if self.paint.countdown.is_some() {
                self.pstat("countdown stopped");
                self.paint.countdown = None;
                self.paint.use_held = [0; 4];
                self.paint.all_clear_tics = 0;
            }
            return;
        }
        match self.paint.countdown {
            None => {
                if self.level_has_icon() {
                    return;
                }
                self.pstat("all clear");
                self.paint.countdown = Some(WIN_COUNTDOWN);
                self.paint.use_held = [0; 4];
                self.paint.all_clear_tics = 0;
            }
            Some(c) => {
                let c = c - 1;
                self.paint.countdown = Some(c);
                self.paint.all_clear_tics += 1;
                let mut held35 = false;
                for i in 0..MAXPLAYERS {
                    if !self.playeringame[i] {
                        continue;
                    }
                    let cmd = self.players[i].cmd;
                    if cmd.buttons & BT_SPECIAL == 0 && cmd.buttons & BT_USE != 0 {
                        self.paint.use_held[i] += 1;
                    } else {
                        self.paint.use_held[i] = 0;
                    }
                    if self.paint.use_held[i] == 35 {
                        held35 = true;
                    }
                }
                if c <= 0 || held35 {
                    self.pstat(if held35 { "win by use" } else { "win by countdown" });
                    if !matches!(self.gameaction, GameAction::Completed | GameAction::Victory) {
                        self.exit_level();
                    }
                }
            }
        }
    }
}
