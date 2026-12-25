//! The kart racing game simulation. Deterministic, independent of drawing and the window.
pub mod ai;
pub mod demo;
pub mod nav;
pub mod rng;

use crate::info::{mf, Info};
use crate::level::{point_seg_dist, seg_intersect, Level, ML_BLOCKING};
use nav::{Nav, Teleport, KART_HEIGHT, KART_RADIUS, STEP_UP};
use rng::Rng;
use std::f64::consts::PI;
use std::sync::Arc;

pub const TICRATE: u32 = 35;
pub const BT_FIRE: u8 = 1;
pub const BT_DRIFT: u8 = 2;
pub const BT_LOOKBACK: u8 = 4;
pub const BT_RESCUE: u8 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TicCmd {
    /// 1 accelerate, -1 brake/reverse, 0 coast
    pub throttle: i8,
    /// -127 (full left) .. 127 (full right)
    pub steer: i8,
    pub buttons: u8,
}

// ---------------------------------------------------------------- rules (all numbers in map units and tics)
pub const LAPS: i32 = 3;
pub const NUM_RACERS: usize = 8;
pub const COUNTDOWN: i32 = 140; // 3-2-1-GO at 35/70/105/140
pub const MAX_SPEED: f64 = 14.0;
pub const BOOST_SPEED: f64 = 20.0;
pub const ACCEL: f64 = 0.38;
pub const BOOST_ACCEL: f64 = 1.1;
pub const BRAKE: f64 = 0.8;
pub const REVERSE_MAX: f64 = 5.0;
pub const COAST_DRAG: f64 = 0.15;
pub const TURN_RATE: f64 = 3.6 * PI / 180.0; // per tic at full lock
pub const GRIP: f64 = 0.5; // fraction of sideways speed removed per tic
pub const DRIFT_GRIP: f64 = 0.2;
pub const DRIFT_MIN_SPEED: f64 = 8.0;
pub const DRIFT_TIER1: i32 = 20;
pub const DRIFT_TIER2: i32 = 50;
pub const DRIFT_BOOST1: i32 = 25;
pub const DRIFT_BOOST2: i32 = 50;
pub const GRAVITY: f64 = 1.0;
pub const HAZARD_SLOW: f64 = 0.75;
pub const SPIN_ROCKET: i32 = 52;
pub const SPIN_PLASMA: i32 = 24;
pub const SPIN_SLICK: i32 = 40;
pub const SPIN_BARREL: i32 = 52;
pub const EXPLODE_RADIUS: f64 = 96.0;
pub const BARREL_RADIUS: f64 = 128.0;
pub const ROCKET_SPEED: f64 = 24.0;
pub const ROCKET_TURN: f64 = 7.0 * PI / 180.0;
pub const ROCKET_LIFE: i32 = 245;
pub const PLASMA_SPEED: f64 = 30.0;
pub const PLASMA_LIFE: i32 = 70;
pub const PLASMA_SHOTS: i32 = 6;
pub const PLASMA_REFIRE: i32 = 5;
pub const SLICK_COUNT: i32 = 2;
pub const SLICK_LIFE: i32 = 35 * 40;
pub const TURBO_TICS: i32 = 70;
pub const PACK_RESPAWN: i32 = 105;
pub const PACK_SPACING: f64 = 1400.0;
pub const ROCKET_START_WINDOW: i32 = 18; // throttle held only during the last 18 tics before GO
pub const ROCKET_START_BOOST: i32 = 35;
pub const STALL_TICS: i32 = 30;
pub const GHOST_TICS: i32 = 70;
pub const OFF_COURSE_GAP: f64 = 640.0;
pub const OFF_COURSE_TICS: i32 = 35;
pub const RESCUE_TICS: i32 = 140; // no progress for this long -> rescued (AI) / allowed (player)
pub const LAST_KART_TICS: i32 = 35 * 30;
pub const FINISH_LINGER: i32 = 35 * 5;
pub const FINISH_REACH: f64 = 80.0;
pub const MIN_COURSE: f64 = 1200.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    None,
    Rocket,
    Plasma,
    Slick,
    Turbo,
}

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Item::None => "",
            Item::Rocket => "SEEKER ROCKET",
            Item::Plasma => "PLASMA",
            Item::Slick => "GORE SLICK",
            Item::Turbo => "TURBO",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Kart {
    pub name: String,
    pub mobjtype: usize,
    pub color: u8, // palette ramp start
    pub is_player: bool,
    pub skill: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub momz: f64,
    pub angle: f64,
    pub vx: f64,
    pub vy: f64,
    pub floorz: f64,
    pub ceilz: f64,
    pub sector: usize,
    // driving state
    pub drifting: i32, // 0 none, -1 left, +1 right
    pub drift_charge: i32,
    pub boost: i32,
    pub spin: i32,
    pub spin_total: i32,
    pub spin_angle: f64,
    pub stall: i32,
    pub throttle_since: i32,
    pub item: Item,
    pub item_count: i32,
    pub refire: i32,
    pub prev_buttons: u8,
    pub on_hazard: bool,
    pub bump: f64,
    // race state
    pub lap: i32,
    pub progress: f64, // total progress over the race (laps * route + current)
    pub best_lap_progress: f64,
    pub last_progress_tic: i32,
    pub finished: bool,
    pub finish_tic: i32,
    pub place: usize,
    pub lap_tics: Vec<i32>,
    pub wrong_way: i32,
    /// tics spent far behind this lap's best progress (cut off from the course)
    pub off_course: i32,
    // rider animation
    pub anim_state: usize,
    pub anim_tics: i32,
    pub anim_mode: u8, // 0 idle/run, 1 attack, 2 pain
    // ai
    pub ai: ai::AiState,
}

impl Kart {
    pub fn speed(&self) -> f64 {
        (self.vx * self.vx + self.vy * self.vy).sqrt()
    }
    pub fn fwd_speed(&self) -> f64 {
        self.vx * self.angle.cos() + self.vy * self.angle.sin()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MKind {
    Decor,
    Barrel,
    Pack,
    Rocket,
    Plasma,
    Slick,
    Fx,
    TeleDest,
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub kind: MKind,
    pub mtype: usize,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub radius: f64,
    pub height: f64,
    pub state: usize,
    pub tics: i32,
    pub flags: u32,
    pub owner: i32,
    pub target: i32,
    pub ttl: i32,
    pub respawn: i32, // packs: tics until available
    pub alive: bool,
    pub sector: usize,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub ttl: i32,
    pub color: u8,
    pub size: f64,
}

#[derive(Clone, Debug)]
pub struct Lift {
    pub sector: usize,
    pub low: f64,
    pub high: f64,
    pub speed: f64,
    pub state: i32, // 0 idle at top, 1 going down, 2 waiting, 3 going up
    pub wait: i32,
}

#[derive(Clone, Debug)]
pub struct LightFx {
    pub sector: usize,
    pub kind: i32,
    pub max: i32,
    pub min: i32,
    pub count: i32,
    pub dir: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct SoundEv {
    pub sfx: usize,
    pub x: f64,
    pub y: f64,
    /// kart index for sounds attached to a racer
    pub kart: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Countdown,
    Racing,
    Done,
}

pub struct RaceSetup {
    pub game: u8, // 1 or 2
    pub episode: u8,
    pub map: u8,
    pub skill: u8, // 0..4
    pub seed: u32,
}

#[derive(Clone)]
pub struct World {
    pub info: Arc<Info>,
    pub level: Level,
    pub nav: Nav,
    pub karts: Vec<Kart>,
    pub mobjs: Vec<Mobj>,
    pub particles: Vec<Particle>,
    pub lifts: Vec<Lift>,
    pub lights: Vec<LightFx>,
    pub teleports: Vec<Teleport>,
    pub finish_lines: Vec<(usize, bool)>,
    /// how the finish was chosen: exit, near-exit, boss or farthest
    pub finish_kind: &'static str,
    pub finish_points: Vec<(f64, f64)>,
    pub start: (f64, f64, f64),
    pub grid: Vec<(f64, f64)>,
    pub rng: Rng,
    pub tic: i32,
    pub phase: Phase,
    pub race_tic: i32,
    pub finish_order: Vec<usize>,
    pub player_finish_tic: i32,
    pub sounds: Vec<SoundEv>,
    pub messages: Vec<(i32, String)>,
    pub setup_game: u8,
    pub skill: u8,
    pub map_name: String,
    pub switched_lines: Vec<usize>,
    /// when set, the player's kart is driven by the AI (attract mode, tests)
    pub autopilot: bool,
    /// the computer drives the player's kart through the normal command path
    pub player_ai: bool,
    pub last_player_cmd: TicCmd,
    /// number of rescues so far (statistics for tests)
    pub rescues: u32,
    /// tic when the last rival finished (-1 before)
    pub all_rivals_tic: i32,
    /// how often each kart rule fired (statistics for tests and reports)
    pub stats: std::collections::BTreeMap<String, u32>,
    pub rescue_log: Vec<(f64, f64)>,
}

/// Is (x,y) close enough to touch line `l` (exit switches may sit in recesses)?
pub fn near_line(lv: &Level, x: f64, y: f64, l: usize, front_only: bool) -> bool {
    let (lx, ly, dx, dy) = lv.line_vec(l);
    let (d, t) = point_seg_dist(x, y, lx, ly, dx, dy);
    if d > FINISH_REACH || (front_only && lv.line_side(l, x, y) != 0) {
        return false;
    }
    let len = dx.hypot(dy).max(1e-6);
    let (nx, ny) = (dy / len, -dx / len);
    let side = if lv.line_side(l, x, y) == 0 { 1.0 } else { -1.0 };
    for tt in [t.clamp(0.15, 0.85), 0.5] {
        let (px, py) = (lx + dx * tt + nx * 2.0 * side, ly + dy * tt + ny * 2.0 * side);
        let mut ok = true;
        lv.lines_in_box(x.min(px), y.min(py), x.max(px), y.max(py), |m| {
            if m == l || !ok {
                return;
            }
            let (mx, my, mdx, mdy) = lv.line_vec(m);
            // like DOOM's use traversal: only closed lines stop it
            let closed = match lv.opening(m) {
                None => true,
                Some((top, bottom)) => top - bottom <= 0.0,
            };
            if closed && seg_intersect(x, y, px - x, py - y, mx, my, mdx, mdy).is_some() {
                ok = false;
            }
        });
        if ok {
            return true;
        }
    }
    false
}

pub fn norm_angle(a: f64) -> f64 {
    let mut a = a % (2.0 * PI);
    if a > PI {
        a -= 2.0 * PI;
    }
    if a <= -PI {
        a += 2.0 * PI;
    }
    a
}

const DOOR_OPEN_MANUAL: [i32; 10] = [1, 26, 27, 28, 31, 32, 33, 34, 117, 118];
const DOOR_OPEN_TAGGED: [i32; 23] = [2, 4, 29, 46, 61, 63, 86, 90, 99, 103, 105, 106, 108, 109, 111, 112, 114, 115, 133, 134, 135, 136, 137];
const FLOOR_LOWER_LOWEST: [i32; 6] = [23, 38, 60, 82, 37, 84];
const FLOOR_LOWER_HIGHEST: [i32; 8] = [19, 102, 45, 83, 36, 70, 71, 98];
const CEIL_RAISE: [i32; 1] = [40];
const STAIRS8: [i32; 2] = [7, 8];
const STAIRS16: [i32; 2] = [100, 127];
const FLOOR_RAISE_NEXT: [i32; 9] = [18, 20, 22, 119, 128, 129, 130, 131, 132];
const FLOOR_RAISE_CEIL: [i32; 3] = [5, 101, 91];
const LIFTS: [i32; 8] = [10, 21, 62, 88, 120, 121, 122, 123];
const TELEPORT_LINES: [i32; 2] = [39, 97];
const EXIT_NORMAL: [i32; 2] = [11, 52];
const EXIT_SECRET: [i32; 2] = [51, 124];
pub const HAZARD_SECTORS: [i32; 5] = [4, 5, 7, 11, 16];

fn lowest_neighbor_floor(lv: &Level, s: usize) -> f64 {
    let mut f = lv.sectors[s].floor;
    for n in lv.neighbours(s) {
        f = f.min(lv.sectors[n].floor);
    }
    f
}
fn highest_neighbor_floor(lv: &Level, s: usize) -> Option<f64> {
    let n = lv.neighbours(s);
    if n.is_empty() {
        return None;
    }
    Some(n.iter().map(|&k| lv.sectors[k].floor).fold(f64::MIN, f64::max))
}
fn lowest_neighbor_ceil(lv: &Level, s: usize) -> f64 {
    let mut c = f64::MAX;
    for n in lv.neighbours(s) {
        c = c.min(lv.sectors[n].ceil);
    }
    if c == f64::MAX {
        lv.sectors[s].ceil
    } else {
        c
    }
}
fn highest_neighbor_ceil(lv: &Level, s: usize) -> f64 {
    let mut c = lv.sectors[s].ceil;
    for n in lv.neighbours(s) {
        c = c.max(lv.sectors[n].ceil);
    }
    c
}
fn next_higher_floor(lv: &Level, s: usize) -> f64 {
    let f = lv.sectors[s].floor;
    let mut best = f64::MAX;
    for n in lv.neighbours(s) {
        let h = lv.sectors[n].floor;
        if h > f && h < best {
            best = h;
        }
    }
    if best == f64::MAX {
        f
    } else {
        best
    }
}

/// Opens the course: doors open, floors lowered, stairs built. `raises` also applies floor raises.
fn prepare_course(lv: &mut Level, raises: bool, start: (f64, f64)) {
    let start_sec = lv.sector_at(start.0, start.1);
    let tags_for = |lv: &Level, specials: &[i32]| -> Vec<i32> {
        let mut t: Vec<i32> = lv.lines.iter().filter(|l| specials.contains(&l.special) && l.tag != 0).map(|l| l.tag).collect();
        t.sort();
        t.dedup();
        t
    };
    let secs_with_tag = |lv: &Level, tag: i32| -> Vec<usize> { (0..lv.sectors.len()).filter(|&s| lv.sectors[s].tag == tag).collect() };
    // manual doors
    let manual: Vec<usize> = lv.lines.iter().filter(|l| DOOR_OPEN_MANUAL.contains(&l.special)).filter_map(|l| l.back).collect();
    for s in manual {
        let c = lowest_neighbor_ceil(lv, s) - 4.0;
        if c > lv.sectors[s].ceil {
            lv.sectors[s].ceil = c;
        }
    }
    for tag in tags_for(lv, &DOOR_OPEN_TAGGED) {
        for s in secs_with_tag(lv, tag) {
            let c = lowest_neighbor_ceil(lv, s) - 4.0;
            if c > lv.sectors[s].ceil {
                lv.sectors[s].ceil = c;
            }
        }
    }
    for tag in tags_for(lv, &CEIL_RAISE) {
        for s in secs_with_tag(lv, tag) {
            lv.sectors[s].ceil = highest_neighbor_ceil(lv, s);
        }
    }
    let mut lower_lowest = tags_for(lv, &FLOOR_LOWER_LOWEST);
    // boss specials: tag 666 lowers floors (E1M8, MAP07)
    if lv.sectors.iter().any(|s| s.tag == 666) {
        lower_lowest.push(666);
    }
    for tag in lower_lowest {
        for s in secs_with_tag(lv, tag) {
            lv.sectors[s].floor = lowest_neighbor_floor(lv, s);
        }
    }
    for tag in tags_for(lv, &FLOOR_LOWER_HIGHEST) {
        for s in secs_with_tag(lv, tag) {
            if let Some(h) = highest_neighbor_floor(lv, s) {
                if h < lv.sectors[s].floor {
                    lv.sectors[s].floor = h;
                }
            }
        }
    }
    // stairs
    for (list, step) in [(&STAIRS8[..], 8.0), (&STAIRS16[..], 16.0)] {
        for tag in tags_for(lv, list) {
            for s0 in secs_with_tag(lv, tag) {
                let pic = lv.sectors[s0].floorpic;
                let mut s = s0;
                let mut h = lv.sectors[s].floor + step;
                lv.sectors[s].floor = h;
                let mut visited = vec![s];
                loop {
                    let mut found = None;
                    for &l in &lv.sectors[s].lines {
                        let ln = &lv.lines[l];
                        if ln.front != s {
                            continue;
                        }
                        if let Some(b) = ln.back {
                            if lv.sectors[b].floorpic == pic && !visited.contains(&b) {
                                found = Some(b);
                                break;
                            }
                        }
                    }
                    let Some(b) = found else { break };
                    h += step;
                    lv.sectors[b].floor = h;
                    visited.push(b);
                    s = b;
                }
            }
        }
    }
    // raises always apply when the start itself sits on a raising floor (the
    // player has to raise it to get out, e.g. MAP28's start pit)
    for tag in tags_for(lv, &FLOOR_RAISE_NEXT) {
        let secs = secs_with_tag(lv, tag);
        if raises || secs.contains(&start_sec) {
            for s in secs {
                lv.sectors[s].floor = next_higher_floor(lv, s);
            }
        }
    }
    for tag in tags_for(lv, &FLOOR_RAISE_CEIL) {
        let secs = secs_with_tag(lv, tag);
        if raises || secs.contains(&start_sec) {
            for s in secs {
                let c = lowest_neighbor_ceil(lv, s);
                lv.sectors[s].floor = c.min(lv.sectors[s].ceil) - if c > lv.sectors[s].floor { 0.0 } else { 0.0 };
            }
        }
    }
}

pub struct Roster {
    pub name: &'static str,
    pub mobj: &'static str,
    pub color: u8,
}

pub const PLAYER_COLOR: u8 = 112; // green
/// Rule statistics: every event is counted, and again as "player.*" when the
/// player's kart caused it.
pub fn bump_stat(stats: &mut std::collections::BTreeMap<String, u32>, name: &str, player: bool) {
    *stats.entry(name.to_string()).or_insert(0) += 1;
    if player {
        *stats.entry(format!("player.{}", name)).or_insert(0) += 1;
    }
}

pub fn roster(game: u8) -> [Roster; 7] {
    if game == 2 {
        [
            Roster { name: "MINIGUNNER", mobj: "MT_CHAINGUY", color: 176 },
            Roster { name: "SERPENTIPEDE", mobj: "MT_TROOP", color: 128 },
            Roster { name: "FLESH WORM", mobj: "MT_SERGEANT", color: 16 },
            Roster { name: "TRILOBITE", mobj: "MT_HEAD", color: 192 },
            Roster { name: "PAIN LORD", mobj: "MT_KNIGHT", color: 160 },
            Roster { name: "COMBAT SLUG", mobj: "MT_FATSO", color: 80 },
            Roster { name: "NECROMANCER", mobj: "MT_VILE", color: 208 },
        ]
    } else {
        [
            Roster { name: "ZOMBIE", mobj: "MT_POSSESSED", color: 80 },
            Roster { name: "SHOTGUNNER", mobj: "MT_SHOTGUY", color: 176 },
            Roster { name: "SERPENTIPEDE", mobj: "MT_TROOP", color: 128 },
            Roster { name: "FLESH WORM", mobj: "MT_SERGEANT", color: 16 },
            Roster { name: "TRILOBITE", mobj: "MT_HEAD", color: 192 },
            Roster { name: "PAIN BRINGER", mobj: "MT_BRUISER", color: 160 },
            Roster { name: "DEADFLARE", mobj: "MT_SKULL", color: 208 },
        ]
    }
}

pub fn skill_factor(skill: u8) -> f64 {
    [0.86, 0.92, 0.97, 1.0, 1.04][skill.min(4) as usize]
}

impl World {
    pub fn new(info: Arc<Info>, mut level: Level, setup: &RaceSetup) -> World {
        let mut rng = Rng::new(setup.seed as u64);
        // ---- course preparation
        let start_thing = level.things.iter().find(|t| t.kind == 1).cloned();
        let (sx, sy, sa) = match &start_thing {
            Some(t) => (t.x, t.y, t.angle as f64 * PI / 180.0),
            None => (0.0, 0.0, 0.0),
        };
        let pristine = level.clone();
        prepare_course(&mut level, false, (sx, sy));
        let mut lifts = Self::find_lifts(&level);
        let teleports = Self::find_teleports(&level);
        let hazard = |lv: &Level| {
            let v: Vec<bool> = lv.sectors.iter().map(|s| HAZARD_SECTORS.contains(&s.special)).collect();
            v
        };
        let mut finish_lines: Vec<(usize, bool)> = level.lines.iter().enumerate().filter(|(_, l)| EXIT_NORMAL.contains(&l.special)).map(|(i, l)| (i, l.special == 11)).collect();
        let secret_lines: Vec<(usize, bool)> = level.lines.iter().enumerate().filter(|(_, l)| EXIT_SECRET.contains(&l.special)).map(|(i, l)| (i, l.special == 51)).collect();
        let mut finish_points: Vec<(f64, f64)> = Vec::new();
        let exit_sectors: Vec<(f64, f64)> = level
            .sectors
            .iter()
            .filter(|s| s.special == 11)
            .map(|s| ((s.bbox[0] + s.bbox[2]) / 2.0, (s.bbox[1] + s.bbox[3]) / 2.0))
            .collect();
        finish_points.extend(exit_sectors);
        // solid decorations are obstacles for the course
        let obstacles: Vec<(f64, f64, f64)> = level
            .things
            .iter()
            .filter_map(|t| {
                let mt = info.by_doomednum(t.kind)?;
                let mi = &info.mobjs[mt];
                if mi.flags & mf::SOLID != 0 && mi.flags & (mf::COUNTKILL | mf::SPAWNCEILING) == 0 && t.kind > 4 && (mi.flags & mf::SHOOTABLE == 0 || t.kind == 2035) {
                    Some((t.x, t.y, mi.radius as f64))
                } else {
                    None
                }
            })
            .collect();
        let lift_ranges = |lifts: &Vec<Lift>| -> Vec<(usize, f64, f64)> { lifts.iter().map(|l| (l.sector, l.low, l.high)).collect() };
        let build = |lv: &Level, lifts: &Vec<Lift>, fl: &[(usize, bool)], fp: &[(f64, f64)]| {
            let hz = hazard(lv);
            Nav::build(lv, &lift_ranges(lifts), &teleports, fl, fp, &|s| hz[s], (sx, sy), &obstacles)
        };
        let mut nav = build(&level, &lifts, &finish_lines, &finish_points);
        let reachable = |n: &Nav| n.route_len > 0.0;
        let mut near_exit = false;
        let mut boss_finish = false;
        if !reachable(&nav) && !secret_lines.is_empty() {
            let n2 = build(&level, &lifts, &secret_lines, &finish_points);
            if reachable(&n2) {
                nav = n2;
                finish_lines = secret_lines.clone();
            }
        }
        if !reachable(&nav) {
            let mut lv2 = pristine.clone();
            prepare_course(&mut lv2, true, (sx, sy));
            let lifts2 = Self::find_lifts(&lv2);
            let mut all = finish_lines.clone();
            all.extend(secret_lines.iter().cloned());
            let n2 = build(&lv2, &lifts2, &all, &finish_points);
            if reachable(&n2) {
                level = lv2;
                lifts = lifts2;
                nav = n2;
                finish_lines = all;
            }
        }
        if !reachable(&nav) {
            // no reachable exit: finish at a boss, or at the farthest reachable place
            let boss = level.things.iter().find(|t| t.kind == 16 || t.kind == 7).map(|t| (t.x, t.y));
            let mut pts = Vec::new();
            if let Some(b) = boss {
                pts.push(b);
                let n2 = build(&level, &lifts, &[], &pts);
                if reachable(&n2) {
                    nav = n2;
                    finish_lines.clear();
                    finish_points = pts.clone();
                    boss_finish = true;
                }
            }
            // otherwise race to the reachable spot nearest the exit
            if !reachable(&nav) {
                let exits: Vec<usize> = finish_lines.iter().map(|f| f.0).chain(secret_lines.iter().map(|f| f.0)).collect();
                if let Some(p) = Nav::nearest_to_lines(&level, &lift_ranges(&lifts), (sx, sy), &obstacles, &exits) {
                    let n2 = build(&level, &lifts, &[], &[p]);
                    if n2.route_len >= MIN_COURSE {
                        nav = n2;
                        finish_lines.clear();
                        finish_points = vec![p];
                        near_exit = true;
                    }
                }
            }
            if !reachable(&nav) {
                let far = Nav::farthest_from(&level, &lift_ranges(&lifts), (sx, sy), &obstacles);
                finish_lines.clear();
                finish_points = vec![far];
                nav = build(&level, &lifts, &[], &finish_points);
            }
        }
        // very short courses (exit next to the start) race to the farthest reachable place instead
        if nav.route_len < MIN_COURSE {
            let far = Nav::farthest_from(&level, &lift_ranges(&lifts), (sx, sy), &obstacles);
            let n2 = build(&level, &lifts, &[], &[far]);
            if n2.route_len > nav.route_len {
                nav = n2;
                finish_lines.clear();
                finish_points = vec![far];
                near_exit = false;
                boss_finish = false;
            }
        }
        // ---- things
        let skill_bit = match setup.skill {
            0 | 1 => 1,
            2 => 2,
            _ => 4,
        };
        let mut mobjs = Vec::new();
        for t in &level.things {
            if t.flags & 16 != 0 || t.flags & skill_bit == 0 {
                continue;
            }
            let Some(mt) = info.by_doomednum(t.kind) else { continue };
            let mi = &info.mobjs[mt];
            if mi.flags & (mf::COUNTKILL | mf::SPECIAL) != 0 || t.kind <= 4 || t.kind == 11 {
                continue;
            }
            if mi.flags & mf::SHOOTABLE != 0 && t.kind != 2035 {
                continue; // other monsters (lost souls, bosses' brains)
            }
            let kind = if t.kind == 2035 {
                MKind::Barrel
            } else if t.kind == 14 {
                MKind::TeleDest
            } else {
                MKind::Decor
            };
            let sec = level.sector_at(t.x, t.y);
            let z = if mi.flags & mf::SPAWNCEILING != 0 { level.sectors[sec].ceil - mi.height as f64 } else { level.sectors[sec].floor };
            let st = mi.spawnstate;
            let mut tics = info.states[st].tics;
            if tics > 0 {
                tics = 1 + (rng.below(tics as u32) as i32); // desynchronise animations
            }
            mobjs.push(Mobj {
                kind,
                mtype: mt,
                x: t.x,
                y: t.y,
                z,
                angle: t.angle as f64 * PI / 180.0,
                vx: 0.0,
                vy: 0.0,
                vz: 0.0,
                radius: mi.radius as f64,
                height: mi.height as f64,
                state: st,
                tics,
                flags: mi.flags,
                owner: -1,
                target: -1,
                ttl: -1,
                respawn: 0,
                alive: true,
                sector: sec,
            });
        }
        let mut w = World {
            info: info.clone(),
            nav,
            karts: Vec::new(),
            mobjs,
            particles: Vec::new(),
            lifts,
            lights: Vec::new(),
            teleports,
            finish_kind: if !finish_lines.is_empty() { "exit" } else if near_exit { "near-exit" } else if boss_finish { "boss" } else { "farthest" },
            finish_lines,
            finish_points,
            start: (sx, sy, sa),
            grid: Vec::new(),
            rng,
            tic: 0,
            phase: Phase::Countdown,
            race_tic: 0,
            finish_order: Vec::new(),
            player_finish_tic: -1,
            sounds: Vec::new(),
            messages: Vec::new(),
            setup_game: setup.game,
            skill: setup.skill,
            map_name: level.name.clone(),
            switched_lines: Vec::new(),
            autopilot: false,
            player_ai: false,
            last_player_cmd: TicCmd::default(),
            rescues: 0,
            all_rivals_tic: -1,
            stats: Default::default(),
            rescue_log: Vec::new(),
            level,
        };
        w.init_lights();
        // the grid faces down the course, not necessarily the way the map's
        // player start faces
        {
            let (sx, sy, _) = w.start;
            let ((tx, ty), _) = w.nav.lookahead(sx, sy, 128.0);
            if (tx - sx).hypot(ty - sy) > 24.0 {
                w.start.2 = (ty - sy).atan2(tx - sx);
            }
        }
        let sa = w.start.2;
        w.compute_grid();
        w.place_packs();
        // ---- racers: player starts in slot 5 (row 3)
        let ros = roster(setup.game);
        let order: Vec<usize> = {
            let mut v: Vec<usize> = (0..7).collect();
            for i in (1..v.len()).rev() {
                let j = w.rng.below(i as u32 + 1) as usize;
                v.swap(i, j);
            }
            v
        };
        let player_slot = 5;
        let mut rival = 0;
        for slot in 0..NUM_RACERS {
            let is_player = slot == player_slot;
            let (name, mobj, color) = if is_player {
                ("YOU".to_string(), info.mobj("MT_PLAYER"), PLAYER_COLOR)
            } else {
                let r = &ros[order[rival]];
                rival += 1;
                (r.name.to_string(), info.mobj(r.mobj), r.color)
            };
            let (gx, gy) = w.grid[slot.min(w.grid.len() - 1)];
            let k = w.new_kart(name, mobj, color, is_player, gx, gy, sa);
            w.karts.push(k);
        }
        // the player is always kart 0
        let p = w.karts.iter().position(|k| k.is_player).unwrap();
        w.karts.swap(0, p);
        for i in 0..w.karts.len() {
            let sk = skill_factor(setup.skill) * (0.965 + 0.01 * (i % 4) as f64);
            w.karts[i].skill = if w.karts[i].is_player { 1.0 } else { sk };
            w.karts[i].place = i + 1;
        }
        w.update_places();
        w
    }

    fn find_lifts(lv: &Level) -> Vec<Lift> {
        let mut lifts: Vec<Lift> = Vec::new();
        for l in &lv.lines {
            if !LIFTS.contains(&l.special) || l.tag == 0 {
                continue;
            }
            let turbo = l.special >= 120;
            for s in 0..lv.sectors.len() {
                if lv.sectors[s].tag == l.tag && !lifts.iter().any(|x| x.sector == s) {
                    let low = lowest_neighbor_floor(lv, s);
                    let high = lv.sectors[s].floor;
                    if high - low > 1.0 {
                        lifts.push(Lift { sector: s, low, high, speed: if turbo { 8.0 } else { 4.0 }, state: 0, wait: 0 });
                    }
                }
            }
        }
        lifts
    }

    fn find_teleports(lv: &Level) -> Vec<Teleport> {
        let mut v = Vec::new();
        for (i, l) in lv.lines.iter().enumerate() {
            if !TELEPORT_LINES.contains(&l.special) {
                continue;
            }
            for t in &lv.things {
                if t.kind != 14 {
                    continue;
                }
                let s = lv.sector_at(t.x, t.y);
                if lv.sectors[s].tag == l.tag {
                    v.push(Teleport { line: i, dest: (t.x, t.y, t.angle as f64 * PI / 180.0) });
                    break;
                }
            }
        }
        v
    }

    fn init_lights(&mut self) {
        for (s, sec) in self.level.sectors.iter().enumerate() {
            let kind = sec.special;
            if matches!(kind, 1 | 2 | 3 | 4 | 8 | 12 | 13 | 17) {
                let mut min = sec.light;
                for n in self.level.neighbours(s) {
                    min = min.min(self.level.sectors[n].light);
                }
                if min == sec.light {
                    min = 0;
                }
                if kind == 8 && min == 0 {
                    min = (sec.light - 64).max(0);
                }
                self.lights.push(LightFx { sector: s, kind, max: sec.light, min, count: 1 + self.rng.below(32) as i32, dir: -1 });
            }
        }
    }

    fn tick_lights(&mut self) {
        for i in 0..self.lights.len() {
            let mut l = self.lights[i].clone();
            let sec = l.sector;
            let cur = self.level.sectors[sec].light;
            match l.kind {
                1 => {
                    l.count -= 1;
                    if l.count <= 0 {
                        if cur == l.max {
                            self.level.sectors[sec].light = l.min;
                            l.count = 1 + self.rng.below(8) as i32;
                        } else {
                            self.level.sectors[sec].light = l.max;
                            l.count = 1 + self.rng.below(64) as i32;
                        }
                    }
                }
                2 | 3 | 4 | 12 | 13 => {
                    let dark = if l.kind == 3 || l.kind == 13 { 35 } else { 15 };
                    l.count -= 1;
                    if l.count <= 0 {
                        if cur == l.min {
                            self.level.sectors[sec].light = l.max;
                            l.count = 5;
                        } else {
                            self.level.sectors[sec].light = l.min;
                            l.count = dark;
                        }
                    }
                }
                8 => {
                    let mut v = cur + l.dir * 8;
                    if v <= l.min {
                        v = l.min;
                        l.dir = 1;
                    } else if v >= l.max {
                        v = l.max;
                        l.dir = -1;
                    }
                    self.level.sectors[sec].light = v;
                }
                17 => {
                    l.count -= 1;
                    if l.count <= 0 {
                        let amount = (self.rng.below(4) as i32) * 16;
                        if cur - amount < l.min {
                            self.level.sectors[sec].light = l.min;
                            l.count = 4;
                        } else {
                            self.level.sectors[sec].light = l.max - amount;
                            l.count = 4;
                        }
                    }
                }
                _ => {}
            }
            self.lights[i] = l;
        }
    }

    /// Starting grid: two columns behind the player start, validated against the course.
    fn compute_grid(&mut self) {
        let (sx, sy, sa) = self.start;
        let (fx, fy) = (sa.cos(), sa.sin());
        let (rx, ry) = (sa.sin(), -sa.cos());
        let mut cands: Vec<(f64, f64, f64)> = Vec::new();
        let rows: Vec<i32> = vec![0, -1, -2, -3, -4, -5, 1, -6, -7, 2, -8, -9, 3, -10, -11, -12];
        for (ri, &r) in rows.iter().enumerate() {
            for (ci, &c) in [-26.0, 26.0, -78.0, 78.0, 0.0, -130.0, 130.0].iter().enumerate() {
                let rr = r as f64 * 52.0;
                let x = sx + fx * rr + rx * c;
                let y = sy + fy * rr + ry * c;
                cands.push((x, y, ri as f64 * 10.0 + ci as f64));
            }
        }
        let base_floor = self.level.sectors[self.level.sector_at(sx, sy)].floor;
        let mut grid: Vec<(f64, f64)> = Vec::new();
        for &(x, y, _) in &cands {
            if grid.len() >= NUM_RACERS {
                break;
            }
            if !self.spot_ok(x, y, base_floor, &grid) {
                continue;
            }
            grid.push((x, y));
        }
        // fallback: spiral search
        let mut r = 32.0;
        while grid.len() < NUM_RACERS && r < 1024.0 {
            for i in 0..16 {
                let a = i as f64 * PI / 8.0;
                let (x, y) = (sx + a.cos() * r, sy + a.sin() * r);
                if grid.len() < NUM_RACERS && self.spot_ok(x, y, base_floor, &grid) {
                    grid.push((x, y));
                }
            }
            r += 24.0;
        }
        while grid.len() < NUM_RACERS {
            grid.push((sx, sy));
        }
        // pole position is the spot nearest the finish
        grid.sort_by(|a, b| self.nav.dist_smooth(a.0, a.1).partial_cmp(&self.nav.dist_smooth(b.0, b.1)).unwrap_or(std::cmp::Ordering::Equal));
        self.grid = grid;
    }

    fn spot_ok(&self, x: f64, y: f64, base_floor: f64, taken: &[(f64, f64)]) -> bool {
        let Some(c) = self.nav.cell_of(x, y) else { return false };
        if !self.nav.valid[c as usize] || self.nav.clear[c as usize] < KART_RADIUS as f32 + 2.0 || !self.nav.dist[c as usize].is_finite() {
            return false;
        }
        let s = self.level.sector_at(x, y);
        if (self.level.sectors[s].floor - base_floor).abs() > STEP_UP {
            return false;
        }
        if taken.iter().any(|&(tx, ty)| (tx - x).hypot(ty - y) < 44.0) {
            return false;
        }
        // not inside solid decorations
        if self.mobjs.iter().any(|m| m.flags & mf::SOLID != 0 && (m.x - x).hypot(m.y - y) < m.radius + KART_RADIUS) {
            return false;
        }
        // straight line from start must not cross walls
        let (sx, sy, _) = self.start;
        let mut ok = true;
        self.level.lines_in_box(sx.min(x), sy.min(y), sx.max(x), sy.max(y), |l| {
            let (lx, ly, dx, dy) = self.level.line_vec(l);
            if seg_intersect(sx, sy, x - sx, y - sy, lx, ly, dx, dy).is_some() && nav::wall_line(&self.level, l) {
                ok = false;
            }
        });
        ok
    }

    fn place_packs(&mut self) {
        let route = self.nav.route.clone();
        if route.len() < 4 {
            return;
        }
        let total = self.nav.route_len;
        let rows = ((total / PACK_SPACING).floor() as usize).clamp(1, 12);
        let pack_type = self.info.mobj("MT_MEGA");
        let mut acc = 0.0;
        let mut next_row = 1;
        for i in 1..route.len() {
            let (ax, ay) = route[i - 1];
            let (bx, by) = route[i];
            acc += (bx - ax).hypot(by - ay);
            if next_row > rows {
                break;
            }
            if acc >= total * next_row as f64 / (rows as f64 + 1.0) {
                next_row += 1;
                // direction from a few cells back to a few ahead
                let j0 = i.saturating_sub(4);
                let j1 = (i + 4).min(route.len() - 1);
                let (dx, dy) = (route[j1].0 - route[j0].0, route[j1].1 - route[j0].1);
                let l = dx.hypot(dy).max(1.0);
                let (px, py) = (-dy / l, dx / l);
                let cs = self.level.sector_at(bx, by);
                let cf = self.level.sectors[cs].floor;
                for off in [0.0, 44.0, -44.0, 88.0, -88.0] {
                    let (x, y) = (bx + px * off, by + py * off);
                    let Some(c) = self.nav.cell_of(x, y) else { continue };
                    if !self.nav.valid[c as usize] || self.nav.clear[c as usize] < 20.0 {
                        continue;
                    }
                    let s = self.level.sector_at(x, y);
                    if (self.level.sectors[s].floor - cf).abs() > 8.0 {
                        continue;
                    }
                    let mi = &self.info.mobjs[pack_type];
                    self.mobjs.push(Mobj {
                        kind: MKind::Pack,
                        mtype: pack_type,
                        x,
                        y,
                        z: self.level.sectors[s].floor,
                        angle: 0.0,
                        vx: 0.0,
                        vy: 0.0,
                        vz: 0.0,
                        radius: 20.0,
                        height: 32.0,
                        state: mi.spawnstate,
                        tics: self.info.states[mi.spawnstate].tics,
                        flags: 0,
                        owner: -1,
                        target: -1,
                        ttl: -1,
                        respawn: 0,
                        alive: true,
                        sector: s,
                    });
                }
            }
        }
    }

    fn new_kart(&mut self, name: String, mobj: usize, color: u8, is_player: bool, x: f64, y: f64, angle: f64) -> Kart {
        let sec = self.level.sector_at(x, y);
        let fz = self.level.sectors[sec].floor;
        let st = self.info.mobjs[mobj].spawnstate;
        Kart {
            name,
            mobjtype: mobj,
            color,
            is_player,
            skill: 1.0,
            x,
            y,
            z: fz,
            momz: 0.0,
            angle,
            vx: 0.0,
            vy: 0.0,
            floorz: fz,
            ceilz: self.level.sectors[sec].ceil,
            sector: sec,
            drifting: 0,
            drift_charge: 0,
            boost: 0,
            spin: 0,
            spin_total: 1,
            spin_angle: 0.0,
            stall: 0,
            throttle_since: -1,
            item: Item::None,
            item_count: 0,
            refire: 0,
            prev_buttons: 0,
            on_hazard: false,
            bump: 0.0,
            lap: 1,
            progress: 0.0,
            best_lap_progress: 0.0,
            last_progress_tic: 0,
            finished: false,
            finish_tic: 0,
            place: 1,
            lap_tics: Vec::new(),
            wrong_way: 0,
            off_course: 0,
            anim_state: st,
            anim_tics: self.info.states[st].tics,
            anim_mode: 0,
            ai: ai::AiState { start_press: -1, ..Default::default() },
        }
    }

    pub fn sound(&mut self, sfx: &str, x: f64, y: f64, kart: i32) {
        let n = self.info.sfxnames.iter().position(|s| s == sfx).or_else(|| crate::info::SFXNAMES.iter().position(|s| *s == sfx)).unwrap_or(0);
        self.sounds.push(SoundEv { sfx: n, x, y, kart });
    }

    pub fn message(&mut self, s: &str) {
        self.messages.push((self.tic, s.to_string()));
    }

    // ------------------------------------------------------------------ main tick
    pub fn tick(&mut self, player_cmd: TicCmd) {
        self.tic += 1;
        self.tick_lights();
        self.tick_lifts();
        // countdown
        if self.phase == Phase::Countdown {
            self.race_tic += 1;
            let t = self.race_tic;
            if t == 35 || t == 70 || t == 105 {
                self.sound("tink", self.start.0, self.start.1, -2);
            }
            if t >= COUNTDOWN {
                self.phase = Phase::Racing;
                self.race_tic = 0;
                let route = self.nav.route_len;
                for k in self.karts.iter_mut() {
                    let d = self.nav.dist_smooth(k.x, k.y);
                    k.best_lap_progress = if d.is_finite() { route - d as f64 } else { 0.0 };
                    k.last_progress_tic = self.tic;
                }
                self.sound("pstart", self.start.0, self.start.1, -2);
                self.message("GO!");
                for i in 0..self.karts.len() {
                    let k = &mut self.karts[i];
                    let held = if k.is_player && !self.autopilot { k.throttle_since } else { k.ai.start_press };
                    if held >= 0 {
                        if held >= COUNTDOWN - ROCKET_START_WINDOW {
                            k.boost = ROCKET_START_BOOST;
                            bump_stat(&mut self.stats, "rocket_start", k.is_player);
                            if k.is_player {
                                self.messages.push((self.tic, "ROCKET START!".into()));
                            }
                        } else if held < 105 {
                            k.stall = STALL_TICS;
                            bump_stat(&mut self.stats, "stall", k.is_player);
                            if k.is_player {
                                self.messages.push((self.tic, "ENGINE FLOODED".into()));
                            }
                        }
                    }
                }
            }
        } else {
            self.race_tic += 1;
        }
        // commands
        let mut cmds = Vec::with_capacity(self.karts.len());
        for i in 0..self.karts.len() {
            // the computer driver always thinks, even for a human-driven kart, so
            // its state is identical whether the commands come from a person, a
            // demo or the computer itself ("-autoplay" recordings)
            let ai_c = ai::think(self, i);
            let c = if self.karts[i].is_player && !self.karts[i].finished && !self.autopilot {
                if self.player_ai {
                    let mut c = ai_c;
                    if self.phase == Phase::Racing && self.tic - self.karts[i].last_progress_tic > RESCUE_TICS {
                        c.buttons |= BT_RESCUE;
                    }
                    c
                } else {
                    player_cmd
                }
            } else {
                ai_c
            };
            if self.karts[i].is_player {
                self.last_player_cmd = c;
            }
            cmds.push(c);
        }
        if self.phase == Phase::Countdown {
            for i in 0..self.karts.len() {
                let k = &mut self.karts[i];
                if k.is_player && !self.autopilot {
                    if cmds[i].throttle > 0 {
                        if k.throttle_since < 0 {
                            k.throttle_since = self.race_tic;
                        }
                    } else {
                        k.throttle_since = -1;
                    }
                }
                k.prev_buttons = cmds[i].buttons;
            }
            self.tick_anims();
            self.tick_mobjs();
            self.tick_particles();
            return;
        }
        for i in 0..self.karts.len() {
            self.drive(i, cmds[i]);
        }
        self.kart_collisions();
        for i in 0..self.karts.len() {
            self.use_items(i, cmds[i]);
            self.karts[i].prev_buttons = cmds[i].buttons;
        }
        self.tick_mobjs();
        self.tick_particles();
        self.tick_anims();
        self.race_progress();
        if self.player_finish_tic >= 0 && self.phase == Phase::Racing && self.tic - self.player_finish_tic >= FINISH_LINGER {
            self.phase = Phase::Done;
        }
        // everyone else is home: the player gets a last 30 seconds
        if self.player_finish_tic < 0 && self.phase == Phase::Racing && self.finish_order.len() + 1 >= self.karts.len() {
            if self.all_rivals_tic < 0 {
                self.all_rivals_tic = self.tic;
                self.message("LAST ONE OUT - 30 SECONDS");
            } else if self.tic - self.all_rivals_tic >= LAST_KART_TICS {
                self.phase = Phase::Done;
            }
        }
    }

    fn tick_lifts(&mut self) {
        for i in 0..self.lifts.len() {
            let mut l = self.lifts[i].clone();
            let old = self.level.sectors[l.sector].floor;
            let mut f = old;
            match l.state {
                1 => {
                    f = (f - l.speed).max(l.low);
                    if f <= l.low {
                        l.state = 2;
                        l.wait = 105;
                        self.sound("pstop", self.level.sectors[l.sector].bbox[0], self.level.sectors[l.sector].bbox[1], -1);
                    }
                }
                2 => {
                    l.wait -= 1;
                    if l.wait <= 0 {
                        l.state = 3;
                        self.sound("pstart", self.level.sectors[l.sector].bbox[0], self.level.sectors[l.sector].bbox[1], -1);
                    }
                }
                3 => {
                    f = (f + l.speed).min(l.high);
                    if f >= l.high {
                        l.state = 0;
                        self.sound("pstop", self.level.sectors[l.sector].bbox[0], self.level.sectors[l.sector].bbox[1], -1);
                    }
                }
                _ => {}
            }
            if f != old {
                self.level.sectors[l.sector].floor = f;
                for k in self.karts.iter_mut() {
                    if k.sector == l.sector && (k.z - old).abs() < 1.0 {
                        k.z = f;
                        k.floorz = f;
                    }
                }
                for m in self.mobjs.iter_mut() {
                    if m.sector == l.sector && m.flags & mf::SPAWNCEILING == 0 && (m.z - old).abs() < 1.0 {
                        m.z = f;
                    }
                }
            }
            self.lifts[i] = l;
        }
    }

    fn trigger_lift(&mut self, sector: usize) {
        if let Some(l) = self.lifts.iter_mut().find(|l| l.sector == sector) {
            if l.state == 0 {
                l.state = 1;
                bump_stat(&mut self.stats, "lift", false);
                let b = self.level.sectors[sector].bbox;
                self.sounds.push(SoundEv { sfx: crate::info::sfx_num("pstart"), x: (b[0] + b[2]) / 2.0, y: (b[1] + b[3]) / 2.0, kart: -1 });
            }
        }
    }

    // ------------------------------------------------------------------ movement
    /// Check a position for a body of radius r at height z. Returns (ok, floorz, ceilz, blocking line)
    pub fn check_pos(&self, x: f64, y: f64, z: f64, r: f64, h: f64, step: f64, ignore_kart: i32, things: bool) -> (bool, f64, f64, Option<usize>, Option<usize>) {
        let sec = self.level.sector_at(x, y);
        let mut floorz = self.level.sectors[sec].floor;
        let mut ceilz = self.level.sectors[sec].ceil;
        let mut block: Option<usize> = None;
        let mut lift_hit = None;
        let lv = &self.level;
        lv.lines_in_box(x - r, y - r, x + r, y + r, |l| {
            if block.is_some() {
                return;
            }
            let ln = &lv.lines[l];
            if x + r <= ln.bbox[0] || x - r >= ln.bbox[2] || y + r <= ln.bbox[1] || y - r >= ln.bbox[3] {
                return;
            }
            let (lx, ly, dx, dy) = lv.line_vec(l);
            let (d, _) = point_seg_dist(x, y, lx, ly, dx, dy);
            if d >= r {
                return;
            }
            if ln.back.is_none() || ln.flags & ML_BLOCKING != 0 {
                block = Some(l);
                return;
            }
            let (top, bottom) = lv.opening(l).unwrap();
            if bottom - z > step {
                // blocked by a step; note lifts on the other side
                let b = ln.back.unwrap();
                let other = if lv.sectors[ln.front].floor > lv.sectors[b].floor { ln.front } else { b };
                lift_hit = Some(other);
            }
            if top < ceilz {
                ceilz = top;
            }
            if bottom > floorz {
                floorz = bottom;
            }
        });
        if block.is_some() {
            return (false, floorz, ceilz, block, lift_hit);
        }
        if ceilz - floorz < h || floorz - z > step || ceilz - z < h.min(ceilz - floorz) {
            return (false, floorz, ceilz, None, lift_hit);
        }
        if things {
            let from = if ignore_kart >= 0 { (self.karts[ignore_kart as usize].x, self.karts[ignore_kart as usize].y) } else { (x, y) };
            for m in &self.mobjs {
                if !m.alive || m.flags & mf::SOLID == 0 {
                    continue;
                }
                if m.kind != MKind::Decor && m.kind != MKind::Barrel {
                    continue;
                }
                // hanging things above the kart do not block
                if m.z > z + h || m.z + m.height < z && m.flags & mf::SPAWNCEILING != 0 {
                    continue;
                }
                let dd = (m.x - x).hypot(m.y - y);
                if dd < m.radius + r {
                    // allow moving out of an overlap
                    let od = (m.x - from.0).hypot(m.y - from.1);
                    if !(od < m.radius + r && dd > od) {
                        return (false, floorz, ceilz, None, None);
                    }
                }
            }
        }
        (true, floorz, ceilz, None, lift_hit)
    }

    fn drive(&mut self, i: usize, cmd: TicCmd) {
        let info = self.info.clone();
        let _ = &info;
        let racing = self.phase != Phase::Countdown;
        let mut k = self.karts[i].clone();
        let (ca, sa) = (k.angle.cos(), k.angle.sin());
        let mut fwd = k.vx * ca + k.vy * sa;
        let mut lat = -k.vx * sa + k.vy * ca; // left-positive lateral
        let on_ground = k.z <= k.floorz + 0.5;
        k.on_hazard = HAZARD_SECTORS.contains(&self.level.sectors[k.sector].special) && on_ground;
        let mut maxs = MAX_SPEED * k.skill;
        if k.on_hazard {
            maxs *= HAZARD_SLOW;
        }
        if k.boost > 0 {
            maxs = BOOST_SPEED * k.skill.max(1.0);
            k.boost -= 1;
        }
        if k.stall > 0 {
            k.stall -= 1;
        }
        let steer = cmd.steer as f64 / 127.0;
        let drift_held = cmd.buttons & BT_DRIFT != 0;
        if k.spin > 0 {
            k.spin -= 1;
            let frac = 1.0 / k.spin_total as f64;
            k.spin_angle += 2.0 * PI * 2.0 * frac;
            if k.spin == 0 {
                k.spin_angle = 0.0;
            }
            fwd *= 0.92;
            lat *= 0.85;
            k.drifting = 0;
            k.drift_charge = 0;
        } else if racing && on_ground {
            // steering
            // full lock needs some speed; with the throttle on the kart can still pivot slowly
            let pivot = if cmd.throttle != 0 { 0.4 } else { 0.0 };
            let turn_scale = (fwd.abs() / 5.0).max(pivot).min(1.0) * if fwd < -0.1 || (cmd.throttle < 0 && fwd < 0.5) { -1.0 } else { 1.0 };
            // drifting
            if k.drifting == 0 && drift_held && steer.abs() > 0.3 && fwd > DRIFT_MIN_SPEED {
                k.drifting = if steer > 0.0 { 1 } else { -1 };
                k.drift_charge = 0;
                k.momz = 2.0; // little hop
                bump_stat(&mut self.stats, "drift", k.is_player);
            }
            if k.is_player && std::env::var("DRIFT_DEBUG").is_ok() {
                eprintln!("tic {} drifting {} charge {} fwd {:.1} lat {:.1} held {} steer {:.2}", self.tic, k.drifting, k.drift_charge, fwd, lat, drift_held, steer);
            }
            if k.drifting != 0 && (!drift_held || fwd.hypot(lat) < DRIFT_MIN_SPEED * 0.6) {
                // release: mini turbo
                if drift_held == false && fwd.hypot(lat) >= DRIFT_MIN_SPEED * 0.6 {
                    if k.drift_charge >= DRIFT_TIER2 {
                        k.boost = k.boost.max(DRIFT_BOOST2);
                        bump_stat(&mut self.stats, "drift_boost2", k.is_player);
                        self.sounds.push(SoundEv { sfx: crate::info::sfx_num("sawup"), x: k.x, y: k.y, kart: i as i32 });
                    } else if k.drift_charge >= DRIFT_TIER1 {
                        k.boost = k.boost.max(DRIFT_BOOST1);
                        bump_stat(&mut self.stats, "drift_boost1", k.is_player);
                        self.sounds.push(SoundEv { sfx: crate::info::sfx_num("sawup"), x: k.x, y: k.y, kart: i as i32 });
                    }
                }
                k.drifting = 0;
                k.drift_charge = 0;
            }
            let turn = if k.drifting != 0 {
                let d = k.drifting as f64;
                // steering into the drift tightens it, counter-steer widens it
                let amount = 0.55 + 0.6 * (steer * d);
                k.drift_charge += 1;
                d * amount.clamp(0.2, 1.15) * TURN_RATE * 1.15
            } else {
                -0.0 + steer * TURN_RATE * turn_scale
            };
            // positive steer = right = clockwise = decreasing angle
            // the kart turns; its momentum keeps going the old way and only the
            // tyres' grip pulls it round (little grip while drifting = a slide)
            let (wvx, wvy) = (fwd * ca - lat * sa, fwd * sa + lat * ca);
            k.angle = norm_angle(k.angle - turn);
            let (c2, s2) = (k.angle.cos(), k.angle.sin());
            fwd = wvx * c2 + wvy * s2;
            lat = -wvx * s2 + wvy * c2;
            // engine
            let throttle = if k.stall > 0 { 0 } else { cmd.throttle };
            if k.boost > 0 {
                fwd = (fwd + BOOST_ACCEL).min(maxs);
            } else if throttle > 0 {
                if fwd < maxs {
                    let a = if fwd < 0.0 { BRAKE } else { ACCEL * (1.0 - 0.35 * (fwd / maxs).max(0.0)) };
                    fwd = (fwd + a).min(maxs);
                } else {
                    fwd = (fwd - 0.25).max(maxs);
                }
            } else if throttle < 0 {
                if fwd > 0.0 {
                    fwd = (fwd - BRAKE).max(0.0);
                } else {
                    fwd = (fwd - 0.25).max(-REVERSE_MAX);
                }
            } else if fwd > 0.0 {
                fwd = (fwd - COAST_DRAG).max(0.0);
            } else {
                fwd = (fwd + COAST_DRAG).min(0.0);
            }
            if fwd > maxs + 0.01 && k.boost == 0 {
                fwd = (fwd - 0.3).max(maxs);
            }
            let grip = if k.drifting != 0 { DRIFT_GRIP } else { GRIP };
            lat *= 1.0 - grip;
            if k.drifting != 0 {
                let col = if k.drift_charge >= DRIFT_TIER2 { 216 } else if k.drift_charge >= DRIFT_TIER1 { 200 } else { 4 };
                self.spark(&k, col);
            }
        } else if !on_ground {
            // airborne: keep momentum
        } else {
            fwd *= 0.9;
            lat *= 0.5;
        }
        // recompute angle basis (angle may have changed)
        let (ca2, sa2) = (k.angle.cos(), k.angle.sin());
        if k.spin > 0 {
            // during spin, velocity stays in world space
            k.vx = fwd * ca + -lat * sa;
            k.vy = fwd * sa + lat * ca;
        } else {
            k.vx = fwd * ca2 - lat * sa2;
            k.vy = fwd * sa2 + lat * ca2;
        }
        if k.boost > 0 && self.tic % 2 == 0 {
            self.exhaust(&k);
        }
        self.karts[i] = k;
        self.move_kart(i);
    }

    fn spark(&mut self, k: &Kart, color: u8) {
        let (ca, sa) = (k.angle.cos(), k.angle.sin());
        for side in [-1.0, 1.0] {
            let x = k.x - ca * 22.0 + sa * side * 14.0;
            let y = k.y - sa * 22.0 - ca * side * 14.0;
            let r1 = self.rng.sym();
            let r2 = self.rng.sym();
            self.particles.push(Particle { x, y, z: k.z + 2.0, vx: -ca * 2.0 + r1, vy: -sa * 2.0 + r2, vz: 2.0 + self.rng.unit() * 2.0, ttl: 8, color, size: 2.5 });
        }
    }
    fn exhaust(&mut self, k: &Kart) {
        let (ca, sa) = (k.angle.cos(), k.angle.sin());
        let r1 = self.rng.sym();
        self.particles.push(Particle { x: k.x - ca * 28.0, y: k.y - sa * 28.0, z: k.z + 10.0, vx: -ca * 3.0 + r1, vy: -sa * 3.0, vz: 0.6, ttl: 10, color: 216, size: 4.0 });
    }

    fn move_kart(&mut self, i: usize) {
        let (mut vx, mut vy) = (self.karts[i].vx, self.karts[i].vy);
        let speed = vx.hypot(vy);
        let steps = ((speed / 8.0).ceil() as i32).max(1);
        let r = KART_RADIUS;
        let mut hit_wall = 0.0f64;
        for _ in 0..steps {
            let k = &self.karts[i];
            let (ox, oy, z) = (k.x, k.y, k.z);
            let (sx, sy) = (vx / steps as f64, vy / steps as f64);
            let (nx, ny) = (ox + sx, oy + sy);
            let (ok, fz, cz, line, lift) = self.check_pos(nx, ny, z, r, KART_HEIGHT, STEP_UP, i as i32, true);
            if let Some(ls) = lift {
                if ls != self.karts[i].sector {
                    self.trigger_lift(ls);
                }
            }
            if ok {
                self.set_kart_pos(i, ox, oy, nx, ny, fz, cz);
                continue;
            }
            // slide along the blocking wall
            let (wx, wy) = if let Some(l) = line {
                let (_, _, dx, dy) = self.level.line_vec(l);
                let len = dx.hypot(dy).max(1e-6);
                (dx / len, dy / len)
            } else {
                // find a best slide direction among axis-aligned moves
                (if sx.abs() > sy.abs() { 1.0 } else { 0.0 }, if sx.abs() > sy.abs() { 0.0 } else { 1.0 })
            };
            let dot = sx * wx + sy * wy;
            let (tx, ty) = (ox + wx * dot, oy + wy * dot);
            let (ok2, fz2, cz2, _, lift2) = self.check_pos(tx, ty, z, r, KART_HEIGHT, STEP_UP, i as i32, true);
            if let Some(ls) = lift2 {
                if ls != self.karts[i].sector {
                    self.trigger_lift(ls);
                }
            }
            // remove velocity into the wall, small bounce
            let vdot = vx * wx + vy * wy;
            let (nvx, nvy) = (vx - wx * vdot, vy - wy * vdot);
            hit_wall = hit_wall.max(nvx.hypot(nvy));
            vx = wx * vdot * 0.92 - nvx * 0.25;
            vy = wy * vdot * 0.92 - nvy * 0.25;
            if ok2 {
                self.set_kart_pos(i, ox, oy, tx, ty, fz2, cz2);
            } else {
                // try the other axis-only moves
                let mut moved = false;
                for (ax, ay) in [(sx, 0.0), (0.0, sy)] {
                    if ax == 0.0 && ay == 0.0 {
                        continue;
                    }
                    let (ok3, fz3, cz3, _, _) = self.check_pos(ox + ax, oy + ay, z, r, KART_HEIGHT, STEP_UP, i as i32, true);
                    if ok3 {
                        self.set_kart_pos(i, ox, oy, ox + ax, oy + ay, fz3, cz3);
                        moved = true;
                        break;
                    }
                }
                if !moved {
                    vx *= 0.5;
                    vy *= 0.5;
                    break;
                }
            }
        }
        let k = &mut self.karts[i];
        k.vx = vx;
        k.vy = vy;
        if hit_wall > 7.0 {
            k.bump = hit_wall;
            bump_stat(&mut self.stats, "wall_hit", k.is_player);
            let (x, y) = (k.x, k.y);
            if k.is_player {
                self.sounds.push(SoundEv { sfx: crate::info::sfx_num("oof"), x, y, kart: i as i32 });
            }
        }
        // vertical
        let k = &mut self.karts[i];
        if k.z > k.floorz {
            k.momz -= GRAVITY;
            k.z += k.momz;
            if k.z <= k.floorz {
                k.z = k.floorz;
                k.momz = 0.0;
            }
        } else {
            if k.momz > 0.0 {
                k.z += k.momz;
            } else {
                k.z = k.floorz;
                k.momz = 0.0;
            }
        }
        if k.z + KART_HEIGHT > k.ceilz && k.ceilz - k.floorz >= KART_HEIGHT {
            k.z = (k.ceilz - KART_HEIGHT).max(k.floorz);
            k.momz = 0.0;
        }
    }

    fn set_kart_pos(&mut self, i: usize, ox: f64, oy: f64, nx: f64, ny: f64, fz: f64, cz: f64) {
        {
            let k = &mut self.karts[i];
            k.x = nx;
            k.y = ny;
            k.floorz = fz;
            k.ceilz = cz;
            k.sector = self.level.sector_at(nx, ny);
            if k.z < fz {
                k.z = fz; // step up
            }
        }
        // teleport lines
        for t in self.teleports.clone() {
            let l = t.line;
            let (lx, ly, dx, dy) = self.level.line_vec(l);
            if self.level.line_side(l, ox, oy) == 0 && self.level.line_side(l, nx, ny) == 1 && seg_intersect(ox, oy, nx - ox, ny - oy, lx, ly, dx, dy).is_some() {
                self.stat("teleport", i);
                self.teleport_kart(i, t.dest.0, t.dest.1, t.dest.2);
                return;
            }
        }
    }

    pub fn teleport_kart(&mut self, i: usize, x: f64, y: f64, angle: f64) {
        let (ox, oy, oz) = (self.karts[i].x, self.karts[i].y, self.karts[i].z);
        self.spawn_fx("MT_TFOG", ox, oy, oz);
        let sec = self.level.sector_at(x, y);
        // stand on the highest floor under the kart's footprint
        let (_, fz, cz, _, _) = self.check_pos(x, y, self.level.sectors[sec].floor, KART_RADIUS, KART_HEIGHT, 1.0e6, i as i32, false);
        let k = &mut self.karts[i];
        let sp = k.fwd_speed().max(0.0);
        k.x = x;
        k.y = y;
        k.angle = angle;
        k.vx = angle.cos() * sp;
        k.vy = angle.sin() * sp;
        k.sector = sec;
        k.floorz = fz;
        k.ceilz = cz;
        k.z = k.floorz;
        k.momz = 0.0;
        k.drifting = 0;
        let (fx, fy) = (x + angle.cos() * 20.0, y + angle.sin() * 20.0);
        let fz = k.z;
        self.spawn_fx("MT_TFOG", fx, fy, fz);
        self.sounds.push(SoundEv { sfx: crate::info::sfx_num("telept"), x, y, kart: i as i32 });
        self.karts[i].ai.teleported = 1;
    }

    pub fn spawn_fx(&mut self, mt: &str, x: f64, y: f64, z: f64) {
        let t = self.info.mobj(mt);
        let st = self.info.mobjs[t].spawnstate;
        let sec = self.level.sector_at(x, y);
        self.mobjs.push(Mobj {
            kind: MKind::Fx,
            mtype: t,
            x,
            y,
            z,
            angle: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            radius: 0.0,
            height: 0.0,
            state: st,
            tics: self.info.states[st].tics,
            flags: mf::NOBLOCKMAP,
            owner: -1,
            target: -1,
            ttl: -1,
            respawn: 0,
            alive: true,
            sector: sec,
        });
    }

    fn kart_collisions(&mut self) {
        let n = self.karts.len();
        let r2 = KART_RADIUS * 2.0;
        // karts held up for a while (jams in narrow passages) drive through others
        let ghost: Vec<bool> = self.karts.iter().map(|k| self.phase == Phase::Racing && self.tic - k.last_progress_tic > GHOST_TICS).collect();
        for a in 0..n {
            for b in a + 1..n {
                if ghost[a] || ghost[b] {
                    continue;
                }
                let (ax, ay, az) = (self.karts[a].x, self.karts[a].y, self.karts[a].z);
                let (bx, by, bz) = (self.karts[b].x, self.karts[b].y, self.karts[b].z);
                if (az - bz).abs() > KART_HEIGHT {
                    continue;
                }
                let dx = bx - ax;
                let dy = by - ay;
                let d = dx.hypot(dy);
                if d >= r2 || d < 1e-6 {
                    continue;
                }
                let (nx, ny) = (dx / d, dy / d);
                let push = (r2 - d) / 2.0 + 0.5;
                // velocity exchange along the normal
                let va = self.karts[a].vx * nx + self.karts[a].vy * ny;
                let vb = self.karts[b].vx * nx + self.karts[b].vy * ny;
                if va - vb > 0.0 {
                    let imp = (va - vb) * 0.75;
                    if imp > 2.0 {
                        bump_stat(&mut self.stats, "kart_bump", self.karts[a].is_player || self.karts[b].is_player);
                    }
                    self.karts[a].vx -= nx * imp;
                    self.karts[a].vy -= ny * imp;
                    self.karts[b].vx += nx * imp;
                    self.karts[b].vy += ny * imp;
                    if imp > 4.0 && (self.karts[a].is_player || self.karts[b].is_player) {
                        self.sounds.push(SoundEv { sfx: crate::info::sfx_num("punch"), x: ax, y: ay, kart: a as i32 });
                    }
                }
                for (k, s) in [(a, -1.0), (b, 1.0)] {
                    let (kx, ky, kz) = (self.karts[k].x, self.karts[k].y, self.karts[k].z);
                    let (tx, ty) = (kx + nx * push * s, ky + ny * push * s);
                    let (ok, fz, cz, _, _) = self.check_pos(tx, ty, kz, KART_RADIUS, KART_HEIGHT, STEP_UP, k as i32, true);
                    if ok {
                        self.set_kart_pos(k, kx, ky, tx, ty, fz, cz);
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------ items
    fn roll_item(&mut self, place: usize) -> (Item, i32) {
        let p = (place.max(1) - 1).min(7);
        let w_rocket: i32 = [8, 22, 32, 38, 40, 40, 38, 34][p];
        let w_plasma = [27, 32, 30, 26, 24, 20, 17, 14][p];
        let w_slick = [55, 32, 20, 12, 8, 6, 5, 4][p];
        let w_turbo = [10, 14, 18, 24, 28, 34, 40, 48][p];
        let total = w_rocket + w_plasma + w_slick + w_turbo;
        let r = self.rng.below(total as u32) as i32;
        if r < w_rocket {
            (Item::Rocket, 1)
        } else if r < w_rocket + w_plasma {
            (Item::Plasma, PLASMA_SHOTS)
        } else if r < w_rocket + w_plasma + w_slick {
            (Item::Slick, SLICK_COUNT)
        } else {
            (Item::Turbo, 1)
        }
    }

    fn use_items(&mut self, i: usize, cmd: TicCmd) {
        if self.karts[i].refire > 0 {
            self.karts[i].refire -= 1;
        }
        let pressed = cmd.buttons & BT_FIRE != 0;
        let edge = pressed && self.karts[i].prev_buttons & BT_FIRE == 0;
        let k = self.karts[i].clone();
        if k.item == Item::None || k.spin > 0 {
            return;
        }
        let back = cmd.buttons & BT_LOOKBACK != 0;
        let fire = match k.item {
            Item::Plasma => pressed && k.refire == 0,
            _ => edge,
        };
        if !fire {
            return;
        }
        let dir = if back { k.angle + PI } else { k.angle };
        self.stat(match (k.item, back) {
            (Item::Rocket, false) => "fire_rocket",
            (Item::Rocket, true) => "fire_rocket_back",
            (Item::Plasma, false) => "fire_plasma",
            (Item::Plasma, true) => "fire_plasma_back",
            (Item::Slick, false) => "drop_slick",
            (Item::Slick, true) => "throw_slick",
            _ => "use_turbo",
        }, i);
        match k.item {
            Item::Rocket => {
                let target = if back { -1 } else { self.target_ahead(i) };
                self.spawn_missile(i, MKind::Rocket, "MT_ROCKET", dir, ROCKET_SPEED + k.fwd_speed().max(0.0) * if back { 0.0 } else { 0.5 }, target);
                self.karts[i].anim_mode = 1;
            }
            Item::Plasma => {
                self.spawn_missile(i, MKind::Plasma, "MT_PLASMA", dir, PLASMA_SPEED + k.fwd_speed().max(0.0) * if back { 0.0 } else { 0.5 }, -1);
                self.karts[i].refire = PLASMA_REFIRE;
                self.karts[i].anim_mode = 1;
            }
            Item::Slick => {
                let (ca, sa) = (k.angle.cos(), k.angle.sin());
                let (x, y, vx, vy) = if back {
                    // thrown forward
                    (k.x + ca * 30.0, k.y + sa * 30.0, ca * (k.fwd_speed().max(0.0) + 10.0), sa * (k.fwd_speed().max(0.0) + 10.0))
                } else {
                    (k.x - ca * 36.0, k.y - sa * 36.0, 0.0, 0.0)
                };
                let (ok, _, _, _, _) = self.check_pos(x, y, k.z, 8.0, 8.0, 64.0, -1, false);
                let (x, y) = if ok { (x, y) } else { (k.x, k.y) };
                let t = self.info.mobj("MT_MISC71");
                let st = self.info.mobjs[t].spawnstate;
                let sec = self.level.sector_at(x, y);
                self.mobjs.push(Mobj {
                    kind: MKind::Slick,
                    mtype: t,
                    x,
                    y,
                    z: self.level.sectors[sec].floor,
                    angle: 0.0,
                    vx,
                    vy,
                    vz: if back { 4.0 } else { 0.0 },
                    radius: 24.0,
                    height: 8.0,
                    state: st,
                    tics: -1,
                    flags: 0,
                    owner: i as i32,
                    target: -1,
                    ttl: SLICK_LIFE,
                    respawn: 0,
                    alive: true,
                    sector: sec,
                });
                self.sounds.push(SoundEv { sfx: crate::info::sfx_num("slop"), x, y, kart: i as i32 });
            }
            Item::Turbo => {
                let k = &mut self.karts[i];
                k.boost = k.boost.max(TURBO_TICS);
                let (x, y) = (k.x, k.y);
                self.sounds.push(SoundEv { sfx: crate::info::sfx_num("getpow"), x, y, kart: i as i32 });
            }
            Item::None => {}
        }
        let k = &mut self.karts[i];
        k.item_count -= 1;
        if k.item_count <= 0 {
            k.item = Item::None;
            k.item_count = 0;
        }
    }

    /// The racer one place ahead (or -1 when leading).
    pub fn target_ahead(&self, i: usize) -> i32 {
        let p = self.karts[i].place;
        if p <= 1 {
            return -1;
        }
        self.karts.iter().position(|k| k.place == p - 1 && !k.finished).map(|x| x as i32).unwrap_or(-1)
    }

    fn spawn_missile(&mut self, i: usize, kind: MKind, mt: &str, dir: f64, speed: f64, target: i32) {
        let t = self.info.mobj(mt);
        let st = self.info.mobjs[t].spawnstate;
        let k = &self.karts[i];
        let (x, y) = (k.x + dir.cos() * (KART_RADIUS + 6.0), k.y + dir.sin() * (KART_RADIUS + 6.0));
        let z = k.z + 16.0;
        let sec = self.level.sector_at(x, y);
        let snd = self.info.mobjs[t].seesound;
        self.mobjs.push(Mobj {
            kind,
            mtype: t,
            x: k.x,
            y: k.y,
            z,
            angle: dir,
            vx: dir.cos() * speed,
            vy: dir.sin() * speed,
            vz: 0.0,
            radius: if kind == MKind::Rocket { 8.0 } else { 10.0 },
            height: 8.0,
            state: st,
            tics: self.info.states[st].tics,
            flags: mf::MISSILE,
            owner: i as i32,
            target,
            ttl: if kind == MKind::Rocket { ROCKET_LIFE } else { PLASMA_LIFE },
            respawn: 0,
            alive: true,
            sector: sec,
        });
        let _ = (x, y);
        self.sounds.push(SoundEv { sfx: snd, x: k.x, y: k.y, kart: i as i32 });
    }

    pub fn spin_out(&mut self, i: usize, tics: i32, pop: f64) {
        let k = &mut self.karts[i];
        if k.spin > 0 {
            return;
        }
        k.spin = tics;
        k.spin_total = tics;
        k.momz = pop;
        k.drifting = 0;
        k.boost = 0;
        k.anim_mode = 2;
        let ps = self.info.mobjs[k.mobjtype].painstate;
        k.anim_state = ps;
        k.anim_tics = self.info.states[ps].tics;
        let snd = self.info.mobjs[k.mobjtype].painsound;
        let (x, y) = (k.x, k.y);
        self.sounds.push(SoundEv { sfx: snd, x, y, kart: i as i32 });
        if self.karts[i].is_player {
            self.message("SPUN OUT!");
        }
        // blood
        for _ in 0..6 {
            let (a, b, c) = (self.rng.sym(), self.rng.sym(), self.rng.unit());
            let k = &self.karts[i];
            self.particles.push(Particle { x: k.x, y: k.y, z: k.z + 24.0, vx: a * 3.0, vy: b * 3.0, vz: 2.0 + c * 3.0, ttl: 20, color: 180, size: 3.0 });
        }
    }

    fn explode(&mut self, x: f64, y: f64, z: f64, radius: f64, spin: i32, owner: i32) {
        for j in 0..self.karts.len() {
            let k = &self.karts[j];
            let d = (k.x - x).hypot(k.y - y);
            if d < radius && (k.z - z).abs() < 64.0 {
                if self.line_clear(x, y, k.x, k.y) {
                    self.spin_out(j, spin, 5.0);
                    let _ = owner;
                }
            }
        }
        // chain barrels
        for m in 0..self.mobjs.len() {
            let mo = &self.mobjs[m];
            if mo.alive && mo.kind == MKind::Barrel && mo.flags & mf::SHOOTABLE != 0 && (mo.x - x).hypot(mo.y - y) < radius + mo.radius {
                self.kill_barrel(m);
            }
        }
    }

    fn kill_barrel(&mut self, m: usize) {
        let ds = self.info.mobjs[self.mobjs[m].mtype].deathstate;
        let mo = &mut self.mobjs[m];
        mo.flags &= !(mf::SHOOTABLE | mf::SOLID);
        mo.state = ds;
        mo.tics = self.info.states[ds].tics;
    }

    pub fn line_clear(&self, x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
        let mut ok = true;
        self.level.lines_in_box(x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2), |l| {
            if !ok {
                return;
            }
            let (lx, ly, dx, dy) = self.level.line_vec(l);
            if seg_intersect(x1, y1, x2 - x1, y2 - y1, lx, ly, dx, dy).is_some() && nav::wall_line(&self.level, l) {
                ok = false;
            }
        });
        ok
    }

    fn set_mobj_state(&mut self, m: usize, st: usize) -> bool {
        if st == 0 {
            self.mobjs[m].alive = false;
            return false;
        }
        let s = &self.info.states[st];
        let action = s.action.clone();
        self.mobjs[m].state = st;
        self.mobjs[m].tics = s.tics;
        match action.as_str() {
            "Scream" => {
                let snd = self.info.mobjs[self.mobjs[m].mtype].deathsound;
                let (x, y) = (self.mobjs[m].x, self.mobjs[m].y);
                self.sounds.push(SoundEv { sfx: snd, x, y, kart: -1 });
            }
            "Explode" => {
                let (x, y, z) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].z);
                self.stat("barrel_explode", usize::MAX);
                self.explode(x, y, z, BARREL_RADIUS, SPIN_BARREL, -1);
            }
            _ => {}
        }
        true
    }

    fn tick_mobjs(&mut self) {
        let n = self.mobjs.len();
        for m in 0..n {
            if !self.mobjs[m].alive {
                continue;
            }
            match self.mobjs[m].kind {
                MKind::Rocket | MKind::Plasma => self.tick_missile(m),
                MKind::Pack => self.tick_pack(m),
                MKind::Slick => self.tick_slick(m),
                _ => {}
            }
            if !self.mobjs[m].alive {
                continue;
            }
            // state animation
            if self.mobjs[m].tics > 0 {
                self.mobjs[m].tics -= 1;
                let mut guard = 0;
                while self.mobjs[m].alive && self.mobjs[m].tics == 0 && guard < 16 {
                    let nx = self.info.states[self.mobjs[m].state].next;
                    if !self.set_mobj_state(m, nx) {
                        break;
                    }
                    guard += 1;
                }
            }
        }
        self.mobjs.retain(|m| m.alive);
    }

    fn tick_pack(&mut self, m: usize) {
        if self.mobjs[m].respawn > 0 {
            self.mobjs[m].respawn -= 1;
            if self.mobjs[m].respawn == 0 {
                let (x, y, z) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].z);
                self.spawn_fx("MT_IFOG", x, y, z);
            }
            return;
        }
        if self.phase != Phase::Racing {
            return;
        }
        let (x, y, z) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].z);
        for i in 0..self.karts.len() {
            let k = &self.karts[i];
            if (k.x - x).hypot(k.y - y) < KART_RADIUS + 14.0 && (k.z - z).abs() < 32.0 {
                self.mobjs[m].respawn = PACK_RESPAWN;
                self.stat("pack_pickup", i);
                if self.karts[i].item == Item::None {
                    let (it, cnt) = self.roll_item(self.karts[i].place);
                    self.karts[i].item = it;
                    self.karts[i].item_count = cnt;
                    self.karts[i].ai.item_hold = 0;
                    if self.karts[i].is_player {
                        self.message(it.name());
                    }
                }
                self.sounds.push(SoundEv { sfx: crate::info::sfx_num("itemup"), x, y, kart: i as i32 });
                break;
            }
        }
    }

    fn tick_slick(&mut self, m: usize) {
        let mo = &mut self.mobjs[m];
        mo.ttl -= 1;
        if mo.ttl <= 0 {
            mo.alive = false;
            return;
        }
        if mo.vx != 0.0 || mo.vy != 0.0 || mo.vz != 0.0 {
            // thrown slick flying
            let (nx, ny) = (mo.x + mo.vx, mo.y + mo.vy);
            let z = mo.z;
            let (ok, fz, _, _, _) = self.check_pos(nx, ny, z, 6.0, 4.0, 64.0, -1, false);
            let mo = &mut self.mobjs[m];
            if ok {
                mo.x = nx;
                mo.y = ny;
            } else {
                mo.vx = 0.0;
                mo.vy = 0.0;
            }
            mo.vz -= GRAVITY;
            mo.z += mo.vz;
            let f = if ok { fz } else { mo.z.min(self.level.sectors[self.level.sector_at(mo.x, mo.y)].floor) };
            if mo.z <= f {
                mo.z = f;
                mo.vx = 0.0;
                mo.vy = 0.0;
                mo.vz = 0.0;
            }
            mo.sector = self.level.sector_at(mo.x, mo.y);
            return;
        }
        let (x, y, z) = (mo.x, mo.y, mo.z);
        let sec = self.level.sector_at(x, y);
        self.mobjs[m].z = self.level.sectors[sec].floor;
        for i in 0..self.karts.len() {
            let k = &self.karts[i];
            if k.spin == 0 && (k.x - x).hypot(k.y - y) < KART_RADIUS + 12.0 && (k.z - z).abs() < 16.0 {
                self.spin_out(i, SPIN_SLICK, 0.0);
                self.stat("slick_hit", i);
                self.sounds.push(SoundEv { sfx: crate::info::sfx_num("slop"), x, y, kart: i as i32 });
                self.mobjs[m].alive = false;
                break;
            }
        }
    }

    fn tick_missile(&mut self, m: usize) {
        if self.mobjs[m].flags & mf::MISSILE == 0 {
            return; // exploding
        }
        self.mobjs[m].ttl -= 1;
        if self.mobjs[m].ttl <= 0 {
            self.missile_explode(m);
            return;
        }
        let mo = self.mobjs[m].clone();
        let speed = mo.vx.hypot(mo.vy);
        let mut ang = mo.angle;
        if mo.kind == MKind::Rocket && ROCKET_LIFE - mo.ttl > 4 {
            // seek: towards the target if visible, else along the course
            let mut aim = None;
            if mo.target >= 0 {
                let t = &self.karts[mo.target as usize];
                if !t.finished && self.line_clear(mo.x, mo.y, t.x, t.y) {
                    aim = Some((t.x, t.y));
                } else {
                    let (p, _) = self.nav.lookahead(mo.x, mo.y, 96.0);
                    aim = Some(p);
                }
            }
            if let Some((ax, ay)) = aim {
                let want = (ay - mo.y).atan2(ax - mo.x);
                let d = norm_angle(want - ang);
                ang = norm_angle(ang + d.clamp(-ROCKET_TURN, ROCKET_TURN));
            }
            // smoke trail
            if self.tic % 2 == 0 {
                self.spawn_fx("MT_SMOKE", mo.x, mo.y, mo.z);
            }
        }
        let (vx, vy) = (ang.cos() * speed, ang.sin() * speed);
        let steps = ((speed / 8.0).ceil() as i32).max(1);
        let (mut x, mut y, mut z) = (mo.x, mo.y, mo.z);
        for _ in 0..steps {
            let (nx, ny) = (x + vx / steps as f64, y + vy / steps as f64);
            // ground hugging: missiles follow floors up to 32 units
            let (ok, fz, cz, _, _) = self.check_pos(nx, ny, z - 16.0, mo.radius, 12.0, 32.0, -1, false);
            if !ok {
                self.mobjs[m].x = x;
                self.mobjs[m].y = y;
                self.missile_explode(m);
                return;
            }
            x = nx;
            y = ny;
            z = (fz + 16.0).min(cz - 10.0);
            // hit karts
            for j in 0..self.karts.len() {
                if j as i32 == mo.owner && ROCKET_LIFE - mo.ttl < 20 && mo.kind == MKind::Rocket {
                    continue;
                }
                if j as i32 == mo.owner && mo.kind == MKind::Plasma {
                    continue;
                }
                let k = &self.karts[j];
                if (k.x - x).hypot(k.y - y) < KART_RADIUS + mo.radius && z >= k.z - 8.0 && z <= k.z + 56.0 {
                    self.mobjs[m].x = x;
                    self.mobjs[m].y = y;
                    self.mobjs[m].z = z;
                    if mo.kind == MKind::Plasma {
                        self.spin_out(j, SPIN_PLASMA, 2.0);
                        self.stat("plasma_hit", mo.owner as usize);
                    } else {
                        self.stat("rocket_hit", mo.owner as usize);
                    }
                    self.missile_explode(m);
                    return;
                }
            }
            // barrels
            for b in 0..self.mobjs.len() {
                let bo = &self.mobjs[b];
                if bo.alive && bo.kind == MKind::Barrel && bo.flags & mf::SHOOTABLE != 0 && (bo.x - x).hypot(bo.y - y) < bo.radius + mo.radius {
                    self.kill_barrel(b);
                    self.mobjs[m].x = x;
                    self.mobjs[m].y = y;
                    self.missile_explode(m);
                    return;
                }
            }
        }
        let mo = &mut self.mobjs[m];
        mo.x = x;
        mo.y = y;
        mo.z = z;
        mo.vx = vx;
        mo.vy = vy;
        mo.angle = ang;
        mo.sector = self.level.sector_at(x, y);
    }

    fn missile_explode(&mut self, m: usize) {
        let mo = self.mobjs[m].clone();
        let mi = &self.info.mobjs[mo.mtype];
        let ds = mi.deathstate;
        let snd = mi.deathsound;
        self.sounds.push(SoundEv { sfx: snd, x: mo.x, y: mo.y, kart: -1 });
        {
            let mo = &mut self.mobjs[m];
            mo.flags &= !mf::MISSILE;
            mo.vx = 0.0;
            mo.vy = 0.0;
            mo.kind = MKind::Fx;
        }
        if mo.kind == MKind::Rocket {
            self.explode(mo.x, mo.y, mo.z, EXPLODE_RADIUS, SPIN_ROCKET, mo.owner);
        }
        // set death state without running the Explode action twice
        self.mobjs[m].state = ds;
        self.mobjs[m].tics = (self.info.states[ds].tics - (self.rng.below(3) as i32)).max(1);
    }

    fn tick_particles(&mut self) {
        for p in self.particles.iter_mut() {
            p.x += p.vx;
            p.y += p.vy;
            p.z += p.vz;
            p.vz -= 0.35;
            p.ttl -= 1;
        }
        self.particles.retain(|p| p.ttl > 0);
    }

    fn tick_anims(&mut self) {
        for i in 0..self.karts.len() {
            let info = &self.info;
            let k = &mut self.karts[i];
            let mi = &info.mobjs[k.mobjtype];
            let moving = k.speed() > 1.0;
            if k.anim_mode == 1 && k.anim_tics >= 0 {
                // entering attack animation
                let ms = mi.missilestate;
                let in_attack = info.state_names[k.anim_state].contains("ATK") || info.state_names[k.anim_state].contains("MISS");
                if !in_attack && ms != 0 {
                    k.anim_state = ms;
                    k.anim_tics = info.states[ms].tics.max(1);
                }
            }
            if k.anim_tics > 0 {
                // run frames faster when driving fast
                k.anim_tics -= 1;
                if k.anim_tics == 0 {
                    let mut nx = info.states[k.anim_state].next;
                    let name = &info.state_names[nx];
                    let back_to_normal = name.contains("RUN") || name.contains("STND") || nx == mi.spawnstate || nx == 0 || name == "S_PLAY";
                    if back_to_normal && k.anim_mode != 0 {
                        k.anim_mode = 0;
                    }
                    // refire loops (e.g. chaingunner) end after one cycle
                    if k.anim_mode == 1 && name.contains("ATK") && info.states[k.anim_state].action.contains("Refire") {
                        k.anim_mode = 0;
                        nx = mi.seestate;
                    }
                    if k.anim_mode == 0 {
                        let want_run = moving && mi.seestate != 0;
                        let nm = &info.state_names[nx];
                        let is_run = nm.contains("RUN") || (mi.seestate == nx);
                        if want_run && !is_run {
                            nx = mi.seestate;
                        } else if !want_run && is_run {
                            nx = mi.spawnstate;
                        }
                    }
                    if nx == 0 {
                        nx = mi.spawnstate;
                    }
                    k.anim_state = nx;
                    k.anim_tics = info.states[nx].tics;
                    if k.anim_tics == 0 {
                        k.anim_tics = 1;
                    }
                }
            } else if k.anim_tics < 0 {
                // static frame (e.g. S_PLAY): switch to running when moving
                if moving && mi.seestate != 0 {
                    k.anim_state = mi.seestate;
                    k.anim_tics = info.states[mi.seestate].tics.max(1);
                } else if k.anim_mode == 1 && mi.missilestate != 0 {
                    k.anim_state = mi.missilestate;
                    k.anim_tics = info.states[mi.missilestate].tics.max(1);
                }
            }
        }
    }

    // ------------------------------------------------------------------ race
    fn race_progress(&mut self) {
        let route = self.nav.route_len.max(1.0);
        for i in 0..self.karts.len() {
            if self.karts[i].finished {
                continue;
            }
            let (x, y) = (self.karts[i].x, self.karts[i].y);
            let d = self.nav.dist_smooth(x, y);
            let lap = self.karts[i].lap;
            if d.is_finite() {
                let lp = (route - d as f64).clamp(-route, route);
                let k = &mut self.karts[i];
                let newp = (lap - 1) as f64 * route + lp;
                // wrong way detection
                if newp < k.progress - 0.5 && k.speed() > 3.0 {
                    k.wrong_way += 1;
                    if k.wrong_way == 35 {
                        bump_stat(&mut self.stats, "wrong_way", k.is_player);
                    }
                } else if newp > k.progress + 0.5 {
                    k.wrong_way = 0;
                }
                k.progress = newp;
                if lp < k.best_lap_progress - OFF_COURSE_GAP {
                    k.off_course += 1;
                } else {
                    k.off_course = 0;
                }
                if lp > k.best_lap_progress + 48.0 {
                    k.best_lap_progress = lp;
                    k.last_progress_tic = self.tic;
                }
            }
            // rescue
            let stuck = self.tic - self.karts[i].last_progress_tic;
            let want = (self.karts[i].is_player && self.karts[i].prev_buttons & BT_RESCUE != 0 && stuck > 70) || ((!self.karts[i].is_player || self.autopilot) && stuck > RESCUE_TICS) || (self.karts[i].is_player && stuck > RESCUE_TICS * 2 && !d.is_finite());
            let off = self.karts[i].off_course > OFF_COURSE_TICS;
            if off {
                self.stat("off_course", i);
                if self.karts[i].is_player {
                    self.message("OFF COURSE!");
                }
            }
            if want || off {
                self.rescue(i);
            }
            // finish detection
            if self.at_finish(i) {
                self.complete_lap(i);
            }
        }
        self.update_places();
    }

    pub fn at_finish(&self, i: usize) -> bool {
        let k = &self.karts[i];
        for &(l, front_only) in &self.finish_lines {
            if self.near_line(k.x, k.y, l, front_only) {
                return true;
            }
        }
        for &(px, py) in &self.finish_points {
            if (k.x - px).hypot(k.y - py) <= 48.0 {
                return true;
            }
        }
        false
    }

    pub fn near_line(&self, x: f64, y: f64, l: usize, front_only: bool) -> bool {
        near_line(&self.level, x, y, l, front_only)
    }

    fn complete_lap(&mut self, i: usize) {
        let tic = self.race_tic;
        // flip exit switch textures for show
        for &(l, sw) in self.finish_lines.clone().iter() {
            if sw && !self.switched_lines.contains(&l) {
                let k = &self.karts[i];
                if self.near_line(k.x, k.y, l, true) {
                    self.switched_lines.push(l);
                    self.sound("swtchx", k.x, k.y, i as i32);
                }
            }
        }
        self.stat("lap", i);
        let k = &mut self.karts[i];
        let prev: i32 = k.lap_tics.iter().sum();
        k.lap_tics.push(tic - prev);
        if k.lap >= LAPS {
            k.finished = true;
            k.finish_tic = tic;
            bump_stat(&mut self.stats, "finish", k.is_player);
            k.progress = LAPS as f64 * self.nav.route_len + 1.0;
            self.finish_order.push(i);
            let place = self.finish_order.len();
            k.place = place;
            if k.is_player {
                self.player_finish_tic = self.tic;
                let msg = if place <= 3 { format!("FINISHED {}! YOU QUALIFY", ordinal(place)) } else { format!("FINISHED {}", ordinal(place)) };
                self.message(&msg);
                self.sound("getpow", 0.0, 0.0, -2);
            }
            // finished karts keep driving the course with the AI (another lap, unseen)
            self.lap_warp(i);
            return;
        }
        k.lap += 1;
        k.best_lap_progress = 0.0;
        k.last_progress_tic = self.tic;
        if k.is_player {
            let msg = if k.lap == LAPS { "FINAL LAP!".to_string() } else { format!("LAP {}", k.lap) };
            self.message(&msg);
            self.sound("wpnup", 0.0, 0.0, -2);
        }
        self.lap_warp(i);
    }

    /// After crossing the exit the racer is teleported back to the start.
    fn lap_warp(&mut self, i: usize) {
        let (_, _, sa) = self.start;
        let mut spot = self.grid[0];
        'outer: for g in self.grid.clone() {
            for (j, k) in self.karts.iter().enumerate() {
                if j != i && (k.x - g.0).hypot(k.y - g.1) < 48.0 {
                    continue 'outer;
                }
            }
            spot = g;
            break;
        }
        self.teleport_kart(i, spot.0, spot.1, sa);
        let k = &mut self.karts[i];
        k.vx *= 0.6;
        k.vy *= 0.6;
        k.last_progress_tic = self.tic;
    }

    fn rescue(&mut self, i: usize) {
        // put the kart back on the course, a little ahead of its best progress this lap
        let target = (self.nav.route_len - self.karts[i].best_lap_progress - 64.0).max(0.0) as f32;
        let mut best: Option<(f32, i32)> = None;
        let (kx, ky) = (self.karts[i].x, self.karts[i].y);
        for (ri, &(rx, ry)) in self.nav.route.iter().enumerate() {
            let Some(c) = self.nav.cell_of(rx, ry) else { continue };
            let d = self.nav.dist[c as usize];
            if !d.is_finite() || self.nav.clear[c as usize] < 24.0 {
                continue;
            }
            let score = (d - target).abs() + ((kx - rx).hypot(ky - ry) as f32) * 0.01;
            if best.map(|b| score < b.0).unwrap_or(true) {
                best = Some((score, ri as i32));
            }
        }
        let Some((_, ri)) = best else { return };
        self.rescues += 1;
        self.stat("rescue", i);
        self.rescue_log.push((self.karts[i].x, self.karts[i].y));
        if std::env::var("RESCUE_DEBUG").is_ok() { let k = &self.karts[i]; eprintln!("rescue tic {} kart {} at ({:.0},{:.0}) speed {:.1} best {:.0} cur {:.0} lastprog {} lap {}", self.tic, i, k.x, k.y, k.speed(), k.best_lap_progress, self.nav.route_len - self.nav.dist_smooth(k.x,k.y) as f64, k.last_progress_tic, k.lap); }
        let ri = ri as usize;
        let (x, y) = self.nav.route[ri];
        let (nx, ny) = self.nav.route[(ri + 3).min(self.nav.route.len() - 1)];
        let ang = (ny - y).atan2(nx - x);
        self.teleport_kart(i, x, y, ang);
        let k = &mut self.karts[i];
        k.vx = 0.0;
        k.vy = 0.0;
        k.spin = 0;
        k.off_course = 0;
        k.wrong_way = 0;
        k.last_progress_tic = self.tic;
        let lp = self.nav.route_len - self.nav.dist_smooth(x, y) as f64;
        if lp.is_finite() {
            k.best_lap_progress = lp;
        }
        k.ai.stuck = 0;
        if k.is_player {
            self.message("RESCUED");
        }
        if std::env::var("RESCUE_DEBUG").is_ok() {
            let k = &self.karts[i];
            let r = self.check_pos(k.x, k.y, k.z, KART_RADIUS, KART_HEIGHT, STEP_UP, i as i32, true);
            eprintln!("  -> placed ({:.0},{:.0},{:.0}) floorz {} check {:?} spin {} stall {} momz {}", k.x, k.y, k.z, k.floorz, (r.0, r.1, r.2, r.3), k.spin, k.stall, k.momz);
        }
    }

    fn update_places(&mut self) {
        let mut order: Vec<usize> = (0..self.karts.len()).collect();
        let fo = self.finish_order.clone();
        order.sort_by(|&a, &b| {
            let ka = &self.karts[a];
            let kb = &self.karts[b];
            match (ka.finished, kb.finished) {
                (true, true) => fo.iter().position(|&x| x == a).cmp(&fo.iter().position(|&x| x == b)),
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => kb.progress.partial_cmp(&ka.progress).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(&b)),
            }
        });
        for (p, &i) in order.iter().enumerate() {
            self.karts[i].place = p + 1;
        }
    }

    pub fn player(&self) -> &Kart {
        &self.karts[0]
    }

    /// Final standings: (kart index, finish tic or -1)
    pub fn standings(&self) -> Vec<(usize, i32)> {
        let mut v: Vec<usize> = (0..self.karts.len()).collect();
        v.sort_by_key(|&i| self.karts[i].place);
        v.iter().map(|&i| (i, if self.karts[i].finished { self.karts[i].finish_tic } else { -1 })).collect()
    }

    pub fn qualified(&self) -> bool {
        self.karts[0].place <= 3
    }

    /// A checksum of the simulation state, for demo verification.
    /// Count a rule event; `kart` (or usize::MAX) tells whether the player caused it.
    pub fn stat(&mut self, name: &str, kart: usize) {
        let player = kart < self.karts.len() && self.karts[kart].is_player;
        bump_stat(&mut self.stats, name, player);
    }

    pub fn checksum(&self) -> u64 {
        let mut h: u64 = 1469598103934665603;
        let mut mix = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(1099511628211);
        };
        for k in &self.karts {
            mix(k.x.to_bits());
            mix(k.y.to_bits());
            mix(k.z.to_bits());
            mix(k.angle.to_bits());
            mix(k.lap as u64);
            mix(k.place as u64);
        }
        mix(self.mobjs.len() as u64);
        mix(self.rng.state());
        h
    }
}

pub fn ordinal(n: usize) -> String {
    let s = match n {
        1 => "ST",
        2 => "ND",
        3 => "RD",
        _ => "TH",
    };
    format!("{}{}", n, s)
}
