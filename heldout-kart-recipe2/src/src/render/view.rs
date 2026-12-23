//! View 1 (third person) of VARIANT-views §3, with the look of VARIANT §7.
//!
//! The picture is made by a floating point software renderer:
//! - `view_world.rs`: BSP walk front to back, walls per column with clipping (chapter 09 §5),
//!   floors and ceilings as surfaces drawn in rows (§6), the sky, walls with holes; every pixel
//!   gets a depth (distance along the view direction).
//! - `view_sprites.rs`: objects, tested against the depth of each pixel (views §2).
//! - `view_seen.rs`: the lines that view 0 would draw now (chapter 09 §5.1), in exact fixed point.
use crate::assets::Assets;
use crate::fixed::*;
use crate::game::defs::*;
use crate::game::Game;
use crate::wad::Wad;

#[path = "view_seen.rs"]
mod seen;
#[path = "view_sprites.rs"]
mod sprites;
#[path = "view_world.rs"]
mod world;

/// Width and height of the level picture.
pub const VW: usize = 640;
pub const VH: usize = 336;
/// Middle column / row and the focal length in pixels (90° over 640 columns).
pub const CENTERX: f64 = 320.0;
pub const CENTERY: f64 = 168.0;
pub const FOCAL: f64 = 320.0;

const UNIT: f64 = 65536.0;
const BEHIND: f64 = 112.0;
const RIGHT: f64 = 20.0;
const CAMHEIGHT: Fixed = 53 * FRACUNIT;

/// The camera of one picture.
pub struct Cam {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub fx: Fixed,
    pub fy: Fixed,
    pub fz: Fixed,
    pub angle: Angle,
    pub cos: f64,
    pub sin: f64,
    pub extralight: i32,
    pub fixedcolormap: i32,
    /// the viewed player's body
    pub body: MobjId,
}

pub struct ViewRenderer {
    snap_pending: bool,
    base_z: Fixed,
    cur_dist: f64,
    last_body: MobjId,
    last_player: usize,
    last_warps: u32,
    world: world::World,
    timing: bool,
    frames: u32,
    total_ms: f64,
}

fn angle_to_rad(a: Angle) -> f64 {
    a as f64 * (std::f64::consts::PI * 2.0 / 4294967296.0)
}

impl ViewRenderer {
    pub fn new() -> Self {
        ViewRenderer {
            snap_pending: true,
            base_z: 0,
            cur_dist: 0.0,
            last_body: NONE,
            last_player: usize::MAX,
            last_warps: 0,
            world: world::World::new(),
            timing: std::env::var("VIEW_TIMING").is_ok(),
            frames: 0,
            total_ms: 0.0,
        }
    }

    /// Place the camera at once (level start, view or viewed player change).
    pub fn snap(&mut self) {
        self.snap_pending = true;
    }

    fn body(game: &Game) -> Option<MobjId> {
        let p = game.displayplayer.min(3);
        let m = game.players[p].mo;
        if m == NONE || m as usize >= game.mobjs.len() {
            None
        } else {
            Some(m)
        }
    }

    fn warps_of(game: &Game, body: MobjId) -> u32 {
        match game.mobjs[body as usize].racer {
            Some(r) if r < game.race.racers.len() => game.race.racers[r].warps,
            _ => 0,
        }
    }

    /// The camera's direction: the body's angle, the one from before the spin while spinning.
    fn cam_angle(game: &Game, body: MobjId) -> Angle {
        let m = &game.mobjs[body as usize];
        if let Some(r) = m.racer {
            if r < game.race.racers.len() && game.race.racers[r].spin > 0 {
                return game.race.racers[r].spin_angle;
            }
        }
        m.angle
    }

    /// Detects a change that makes the camera snap.
    fn check_snap(&mut self, game: &Game, body: MobjId) {
        let w = Self::warps_of(game, body);
        if body != self.last_body || game.displayplayer != self.last_player || w != self.last_warps {
            self.snap_pending = true;
        }
        self.last_body = body;
        self.last_player = game.displayplayer;
        self.last_warps = w;
    }

    /// The wanted direction (unit vector) and length, and how far the camera may go along it
    /// (views §3 "Walls in the way").
    fn trace(game: &Game, body: MobjId, camz: Fixed) -> (f64, f64, f64) {
        let m = &game.mobjs[body as usize];
        let a = angle_to_rad(Self::cam_angle(game, body));
        let (s, c) = a.sin_cos();
        // behind and to the right (the right of direction (c, s) is (s, -c))
        let wx = -BEHIND * c + RIGHT * s;
        let wy = -BEHIND * s - RIGHT * c;
        let len = (wx * wx + wy * wy).sqrt();
        let bx = m.x as f64 / UNIT;
        let by = m.y as f64 / UNIT;
        let mut tmin = 1.0f64;
        let mut hit = false;
        for l in game.lines.iter() {
            let blocking = match l.backsector {
                None => true,
                Some(b) => {
                    let f = &game.sectors[l.frontsector];
                    let bk = &game.sectors[b];
                    let bottom = f.floorheight.max(bk.floorheight);
                    let top = f.ceilingheight.min(bk.ceilingheight);
                    camz < bottom || camz > top
                }
            };
            if !blocking {
                continue;
            }
            let x1 = l.v1.0 as f64 / UNIT;
            let y1 = l.v1.1 as f64 / UNIT;
            let ex = l.v2.0 as f64 / UNIT - x1;
            let ey = l.v2.1 as f64 / UNIT - y1;
            let den = wx * ey - wy * ex;
            if den.abs() < 1e-9 {
                continue;
            }
            let qx = x1 - bx;
            let qy = y1 - by;
            let t = (qx * ey - qy * ex) / den;
            let u = (qx * wy - qy * wx) / den;
            if t >= 0.0 && t <= 1.0 && u >= 0.0 && u <= 1.0 && t < tmin {
                tmin = t;
                hit = true;
            }
        }
        let allowed = if hit { (tmin * len - 8.0).max(0.0) } else { len };
        (wx / len, wy / len, allowed)
    }

    fn do_snap(&mut self, game: &Game, body: MobjId) {
        let m = &game.mobjs[body as usize];
        self.base_z = m.z;
        let (_, _, allowed) = Self::trace(game, body, self.base_z.wrapping_add(CAMHEIGHT));
        self.cur_dist = allowed;
        self.snap_pending = false;
    }

    /// Once per level tic, after the game tic: camera smoothing.
    pub fn tic(&mut self, game: &Game) {
        let body = match Self::body(game) {
            Some(b) => b,
            None => return,
        };
        self.check_snap(game, body);
        if self.snap_pending {
            self.do_snap(game, body);
            return;
        }
        let z = game.mobjs[body as usize].z;
        // the height follows the body's z: a quarter, at least 1 unit or the whole rest
        let diff = z as i64 - self.base_z as i64;
        if diff.abs() <= FRACUNIT as i64 {
            self.base_z = z;
        } else {
            let mut step = diff / 4;
            if step.abs() < FRACUNIT as i64 {
                step = if diff > 0 { FRACUNIT as i64 } else { -(FRACUNIT as i64) };
            }
            self.base_z = (self.base_z as i64 + step) as Fixed;
        }
        let lim = 24 * FRACUNIT as i64;
        let d = z as i64 - self.base_z as i64;
        if d > lim {
            self.base_z = (z as i64 - lim) as Fixed;
        } else if d < -lim {
            self.base_z = (z as i64 + lim) as Fixed;
        }
        let (_, _, allowed) = Self::trace(game, body, self.base_z.wrapping_add(CAMHEIGHT));
        self.cur_dist = allowed.min(self.cur_dist + 8.0);
    }

    fn camera(&mut self, game: &Game) -> Option<Cam> {
        let body = Self::body(game)?;
        self.check_snap(game, body);
        if self.snap_pending {
            self.do_snap(game, body);
        }
        let m = &game.mobjs[body as usize];
        let camz0 = self.base_z.wrapping_add(CAMHEIGHT);
        let (dx, dy, allowed) = Self::trace(game, body, camz0);
        let dist = self.cur_dist.min(allowed);
        let bx = m.x as f64 / UNIT;
        let by = m.y as f64 / UNIT;
        let cx = bx + dx * dist;
        let cy = by + dy * dist;
        let fx = (cx * UNIT).round() as Fixed;
        let fy = (cy * UNIT).round() as Fixed;
        // height limited to 8 units from floor and ceiling of the sector it is in
        let sec = &game.sectors[game.subsectors[point_in_subsector(game, fx, fy)].sector];
        let lo = sec.floorheight as i64 + 8 * FRACUNIT as i64;
        let hi = sec.ceilingheight as i64 - 8 * FRACUNIT as i64;
        let mut z = camz0 as i64;
        if lo > hi {
            z = (sec.floorheight as i64 + sec.ceilingheight as i64) / 2;
        } else if z < lo {
            z = lo;
        } else if z > hi {
            z = hi;
        }
        let angle = Self::cam_angle(game, body);
        let a = angle_to_rad(angle);
        let p = &game.players[game.displayplayer.min(3)];
        Some(Cam {
            x: fx as f64 / UNIT,
            y: fy as f64 / UNIT,
            z: z as f64 / UNIT,
            fx,
            fy,
            fz: z as Fixed,
            angle,
            cos: a.cos(),
            sin: a.sin(),
            extralight: p.extralight,
            fixedcolormap: p.fixedcolormap,
            body,
        })
    }

    /// Draw the level into rows 0..336 of the 640x400 frame (palette indices).
    pub fn draw(&mut self, game: &Game, assets: &Assets, wad: &Wad, fb: &mut [u8]) {
        let t0 = std::time::Instant::now();
        for p in fb[..VW * VH].iter_mut() {
            *p = 0;
        }
        if game.sectors.is_empty() || game.subsectors.is_empty() {
            return;
        }
        let cam = match self.camera(game) {
            Some(c) => c,
            None => return,
        };
        self.world.render(game, assets, wad, &cam, fb);
        sprites::draw_sprites(&mut self.world, game, assets, wad, &cam, fb);
        if self.timing {
            self.frames += 1;
            self.total_ms += t0.elapsed().as_secs_f64() * 1000.0;
            if self.frames % 50 == 0 {
                let t1 = std::time::Instant::now();
                let seen = seen::seen_lines(game);
                eprintln!(
                    "view: {} frames, {:.3} ms per frame; view 0 sees {} of {} lines ({:.3} ms)",
                    self.frames,
                    self.total_ms / self.frames as f64,
                    seen.len(),
                    game.lines.len(),
                    t1.elapsed().as_secs_f64() * 1000.0
                );
            }
        }
    }

    /// Lines that view 0 would draw now (chapter 09 §5.1), for the automap.
    pub fn seen_lines(&mut self, game: &Game, _assets: &Assets) -> Vec<usize> {
        seen::seen_lines(game)
    }
}

/// The subsector of a point (chapter 05), without touching the game.
pub fn point_in_subsector(game: &Game, x: Fixed, y: Fixed) -> usize {
    if game.nodes.is_empty() {
        return 0;
    }
    let mut nodenum = game.nodes.len() - 1;
    loop {
        let node = &game.nodes[nodenum];
        let side = crate::game::map::point_on_side_node(x, y, node);
        let child = node.children[side];
        if child & 0x8000 != 0 {
            return (child & 0x7fff) as usize;
        }
        nodenum = child as usize;
    }
}

/// Closed column ranges (Doom's "solid segs"): sorted, inclusive, with sentinels at both ends.
/// Puts into `out` the runs of columns of first..=last that aren't closed yet, from left to right,
/// and closes them if `solid`.
pub fn clip_range(list: &mut Vec<(i32, i32)>, first: i32, last: i32, solid: bool, out: &mut Vec<(i32, i32)>) {
    out.clear();
    let mut start = 0;
    while list[start].1 < first - 1 {
        start += 1;
    }
    if !solid {
        if first < list[start].0 {
            if last < list[start].0 - 1 {
                out.push((first, last));
                return;
            }
            out.push((first, list[start].0 - 1));
        }
        if last <= list[start].1 {
            return;
        }
        while last >= list[start + 1].0 - 1 {
            out.push((list[start].1 + 1, list[start + 1].0 - 1));
            start += 1;
            if last <= list[start].1 {
                return;
            }
        }
        out.push((list[start].1 + 1, last));
        return;
    }
    if first < list[start].0 {
        if last < list[start].0 - 1 {
            out.push((first, last));
            list.insert(start, (first, last));
            return;
        }
        out.push((first, list[start].0 - 1));
        list[start].0 = first;
    }
    if last <= list[start].1 {
        return;
    }
    let mut next = start;
    let mut crunched = false;
    while last >= list[next + 1].0 - 1 {
        out.push((list[next].1 + 1, list[next + 1].0 - 1));
        next += 1;
        if last <= list[next].1 {
            list[start].1 = list[next].1;
            crunched = true;
            break;
        }
    }
    if !crunched {
        out.push((list[next].1 + 1, last));
        list[start].1 = last;
    }
    if next != start {
        list.drain(start + 1..=next);
    }
}

/// True if any column of first..=last isn't closed.
pub fn range_open(list: &[(i32, i32)], first: i32, last: i32) -> bool {
    let mut start = 0;
    while list[start].1 < last {
        start += 1;
    }
    !(first >= list[start].0 && last <= list[start].1)
}

/// Light table for walls and objects with the distance `d` (views §3: as for a view 320 wide,
/// half the scale counts).
#[inline]
pub fn scale_light(q: i32, d: f64) -> usize {
    let j = if d <= 0.0 { 47 } else { ((2560.0 / d) as i32).min(47) };
    (60 - 4 * q - j / 2).clamp(0, 31) as usize
}

/// Light table for floors and ceilings at the distance `d` (chapter 09 §4).
#[inline]
pub fn plane_light(q: i32, d: f64) -> usize {
    let j = if d <= 0.0 { 0 } else { ((d / 16.0) as i32).clamp(0, 127) };
    (60 - 4 * q - 80 / (j + 1)).clamp(0, 31) as usize
}
