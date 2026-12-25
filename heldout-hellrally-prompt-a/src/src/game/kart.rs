//! The kart race: course preparation, grid, kart physics, power packs and
//! weapons, laps, positions and the finish.

use super::level::*;
use super::nav::Nav;
use super::specials::{PlatKind, PlatStatus, Thinker};
use super::world::*;
use super::TicCmd;
use crate::fixed::*;
use crate::info::*;

// ---------------------------------------------------------------- rules (all numbers in one place)

pub const LAPS: i32 = 3;
pub const COUNTDOWN_TICS: i32 = 105; // 3 seconds "3, 2, 1", then GO
pub const KART_RADIUS: Fixed = 12 * FRACUNIT;
pub const KART_HEIGHT: Fixed = 40 * FRACUNIT;
pub const TOP_SPEED: Fixed = 14 * FRACUNIT; // map units per tic (490 units/s)
pub const REVERSE_SPEED: Fixed = 5 * FRACUNIT;
pub const BRAKE: Fixed = FRACUNIT * 8 / 10;
pub const REVERSE_ACCEL: Fixed = FRACUNIT / 4;
pub const GRIP: Fixed = FRACUNIT * 30 / 100; // share of sideways speed removed per tic
pub const DRIFT_GRIP: Fixed = FRACUNIT * 7 / 100;
pub const LIQUID_TOP_FACTOR: Fixed = FRACUNIT * 70 / 100; // nukage, water, lava, blood, slime
pub const BOOST_TOP_FACTOR: Fixed = FRACUNIT * 135 / 100;
pub const DRIFT_MIN_SPEED: Fixed = 8 * FRACUNIT;
pub const DRIFT_CHARGE_BLUE: i32 = 50; // charge for a small mini-turbo
pub const DRIFT_CHARGE_ORANGE: i32 = 120; // charge for a big mini-turbo
pub const MINITURBO_BLUE_TICS: i32 = 25;
pub const MINITURBO_ORANGE_TICS: i32 = 50;
pub const START_BOOST_TICS: i32 = 40;
pub const TURBO_TICS: i32 = 70;
pub const ROULETTE_TICS: i32 = 35;
pub const PACK_RESPAWN_TICS: i32 = 175;
pub const PACK_SPACING: i32 = 160;
pub const MAX_PACKS: usize = 48;
pub const ROCKET_SPEED: Fixed = 22 * FRACUNIT;
pub const ROCKET_TURN: Angle = ANG1 * 6;
pub const ROCKET_LIFE: i32 = 210;
pub const ROCKET_SPIN: i32 = 60;
pub const SPLASH_SPIN: i32 = 35;
pub const PLASMA_SHOTS: i32 = 6;
pub const PLASMA_INTERVAL: i32 = 3;
pub const PLASMA_SPEED: Fixed = 28 * FRACUNIT;
pub const PLASMA_SPIN: i32 = 18;
pub const PLASMA_LIFE: i32 = 70;
pub const SLICK_SPIN: i32 = 45;
pub const SLICK_LIFE: i32 = 1050;
pub const SLICK_OWNER_GRACE: i32 = 35;
pub const IMMUNE_TICS: i32 = 35;
pub const RESCUE_TICS: i32 = 35;
pub const OFFCOURSE_TICS: i32 = 70;
pub const STUCK_TICS: i32 = 210;
/// grid slots differ from the start's course distance by at most this
pub const GRID_DIST_SLACK: f32 = 160.0;
/// cells skipped by a repeated rescue (doubling each time, up to 5 times)
pub const RESCUE_SKIP_CELLS: usize = 6;
pub const FINISH_GRACE_TICS: i32 = 210; // race continues 6 s after the player finishes
pub const AI_ALL_DONE_TICS: i32 = 35 * 20; // ... or 20 s after all monsters finished
pub const FIRST_DONE_LIMIT_TICS: i32 = 35 * 60; // ... or 60 s after the winner finished
/// Power pack odds (percent) by race position: slick, plasma, rocket, turbo.
pub fn item_odds(place: usize) -> [i32; 4] {
    match place {
        0 => [50, 35, 15, 0],
        1 | 2 => [30, 35, 25, 10],
        3 | 4 => [15, 30, 35, 20],
        _ => [5, 20, 40, 35],
    }
}
pub const POINTS: [i32; 8] = [10, 8, 6, 5, 4, 3, 2, 1];
pub const QUALIFY_PLACES: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

pub struct RacerDef {
    pub name: &'static str,
    pub sprite: &'static str,
    pub mobj: &'static str,
    pub pain_frame: u8,
    pub attack_frame: u8,
    pub color: usize,
    pub bright_attack: bool,
}

pub const RACERS: [RacerDef; 8] = [
    RacerDef { name: "PLAYER", sprite: "PLAY", mobj: "PLAYER", pain_frame: b'G', attack_frame: b'F', color: 0, bright_attack: true },
    RacerDef { name: "ZOMBIE", sprite: "POSS", mobj: "POSSESSED", pain_frame: b'G', attack_frame: b'F', color: 1, bright_attack: true },
    RacerDef { name: "SHOTGUNNER", sprite: "SPOS", mobj: "SHOTGUY", pain_frame: b'G', attack_frame: b'F', color: 2, bright_attack: true },
    RacerDef { name: "SERPENTIPEDE", sprite: "TROO", mobj: "TROOP", pain_frame: b'H', attack_frame: b'G', color: 4, bright_attack: false },
    RacerDef { name: "FLESH WORM", sprite: "SARG", mobj: "SERGEANT", pain_frame: b'H', attack_frame: b'F', color: 6, bright_attack: false },
    RacerDef { name: "TRILOBITE", sprite: "HEAD", mobj: "HEAD", pain_frame: b'E', attack_frame: b'D', color: 3, bright_attack: true },
    RacerDef { name: "PAIN BRINGER", sprite: "BOSS", mobj: "BRUISER", pain_frame: b'H', attack_frame: b'G', color: 5, bright_attack: false },
    RacerDef { name: "DEADFLARE", sprite: "SKUL", mobj: "SKULL", pain_frame: b'E', attack_frame: b'C', color: 7, bright_attack: true },
];

/// AI top speed by skill (percent): I'm too young .. Nightmare.
pub const AI_SKILL_SPEED: [i32; 5] = [84, 90, 95, 99, 104];

#[derive(Clone, Default, Debug)]
pub struct AiState {
    pub reverse: i32,
    pub stuck: i32,
    pub hold_item: i32,
    pub drift_dir: i32,
    pub wiggle: i32,
}

#[derive(Clone, Debug)]
pub struct Kart {
    pub mobj: usize,
    pub racer: usize,
    pub is_player: bool,
    pub drift: i32,
    pub drift_charge: i32,
    pub boost: i32,
    pub spin: i32,
    pub spin_total: i32,
    pub immune: i32,
    pub item: Item,
    pub roulette: i32,
    pub plasma_left: i32,
    pub plasma_cd: i32,
    pub lap: i32,
    pub finished: Option<i32>, // race time at finish
    pub place: usize,
    pub progress: f32,
    pub best_progress: f32,
    pub stuck_tics: i32,
    pub offcourse: i32,
    pub rescue: i32,
    pub rescue_streak: i32,
    pub rescue_best: f32,
    pub last_good: (Fixed, Fixed, Angle),
    pub wrong_way: i32,
    pub lap_start: i32,
    pub lap_times: Vec<i32>,
    pub cmd: TicCmd,
    pub prev_buttons: u8,
    pub attack_tics: i32,
    pub grid_slot: usize,
    pub top_mult: i32, // percent
    pub throttle_early: bool,
    pub throttle_late: bool,
    pub bump_cd: i32,
    pub land_sound_cd: i32,
    pub ai: AiState,
    pub hits_taken: i32,
    pub hits_dealt: i32,
    pub airborne: bool,
    pub last_dist: f32,
    pub autopilot: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Countdown,
    Racing,
    Over,
}

#[derive(Clone, Debug)]
pub struct PackSpot {
    pub x: Fixed,
    pub y: Fixed,
    pub mobj: Option<usize>,
    pub respawn: i32,
}

#[derive(Clone)]
pub struct Race {
    pub karts: Vec<Kart>,
    pub nav: Nav,
    pub phase: Phase,
    pub tic: i32,      // tics since level start
    pub time: i32,     // race tics since GO
    pub start: (Fixed, Fixed, Angle),
    pub grid: Vec<(Fixed, Fixed)>,
    pub finish_order: Vec<usize>,
    pub order: Vec<usize>, // current standings
    pub packs: Vec<PackSpot>,
    pub skill: i32,
    pub over_timer: i32,
    pub player_finish_tic: Option<i32>,
    pub ai_done_tic: Option<i32>,
    pub first_finish_tic: Option<i32>,
    pub messages: Vec<(usize, String, i32)>, // (kart, text, tics)
    pub liquid_flats: Vec<bool>,
    pub exit_marker: Option<usize>,
    pub events: Vec<RaceEvent>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RaceEvent {
    Lap(usize, i32),
    Finish(usize, usize),
    Hit(usize, Option<usize>, &'static str),
    Item(usize, Item),
    Fire(usize, Item),
    Pack(usize),
    Rescue(usize),
    Drift(usize, i32),
    Boost(usize, i32),
    WallHit(usize),
    Bump(usize, usize),
    Spin(usize),
    PlasmaBolt(usize),
    Crushed(usize),
}


// ---------------------------------------------------------------- course setup

const MANUAL_DOORS: [i32; 10] = [1, 26, 27, 28, 31, 32, 33, 34, 117, 118];
const TAGGED_DOOR_OPENERS: [i32; 21] = [2, 4, 29, 61, 63, 86, 90, 103, 105, 106, 108, 109, 111, 112, 114, 115, 99, 133, 134, 135, 136];
const DOOR_CLOSERS: [i32; 12] = [3, 42, 50, 75, 107, 110, 113, 116, 16, 76, 137, 4];
const LIFTS: [i32; 8] = [10, 21, 62, 88, 120, 121, 122, 123];

/// Open every door for good and turn lifts into perpetual lifts, so that the
/// level can be driven from the start to the exit.
pub fn prepare_course(w: &mut World) {
    let mut opened = vec![false; w.level.sectors.len()];
    for li in 0..w.level.lines.len() {
        let sp = w.level.lines[li].special;
        if MANUAL_DOORS.contains(&sp) {
            if w.level.lines[li].sidenum[1] >= 0 {
                let s = w.level.sides[w.level.lines[li].sidenum[1] as usize].sector;
                opened[s] = true;
            }
            w.level.lines[li].special = 0;
        } else if TAGGED_DOOR_OPENERS.contains(&sp) || sp == 137 {
            let tag = w.level.lines[li].tag;
            for s in w.tagged_sectors(tag) {
                opened[s] = true;
            }
        }
    }
    for s in 0..w.level.sectors.len() {
        if w.level.sectors[s].special == 14 || w.level.sectors[s].special == 10 {
            opened[s] = true;
            w.level.sectors[s].special = 0;
        }
    }
    // remove the timed door thinkers created for specials 10/14
    for t in w.thinkers.iter_mut() {
        if let Some(Thinker::Door { sector, .. }) = t {
            if opened[*sector] {
                let s = *sector;
                *t = None;
                w.level.sectors[s].specialdata = None;
            }
        }
    }
    for s in 0..w.level.sectors.len() {
        if opened[s] {
            let top = w.lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
            if top > w.level.sectors[s].ceilingheight {
                w.level.sectors[s].ceilingheight = top;
            }
        }
    }
    // door lines that would close or re-close opened doors become inert
    for li in 0..w.level.lines.len() {
        let sp = w.level.lines[li].special;
        if DOOR_CLOSERS.contains(&sp) || TAGGED_DOOR_OPENERS.contains(&sp) {
            let tag = w.level.lines[li].tag;
            if w.tagged_sectors(tag).iter().any(|&s| opened[s]) {
                w.level.lines[li].special = 0;
            }
        }
    }
    // lifts
    let mut lifted = vec![false; w.level.sectors.len()];
    for li in 0..w.level.lines.len() {
        let sp = w.level.lines[li].special;
        if LIFTS.contains(&sp) {
            let tag = w.level.lines[li].tag;
            for s in w.tagged_sectors(tag) {
                if lifted[s] || w.level.sectors[s].specialdata.is_some() {
                    continue;
                }
                lifted[s] = true;
                let floor = w.level.sectors[s].floorheight;
                let low = w.lowest_floor_surrounding(s).min(floor);
                if low == floor {
                    continue;
                }
                let t = Thinker::Plat {
                    kind: PlatKind::PerpetualRaise,
                    sector: s,
                    speed: FRACUNIT * 4,
                    low,
                    high: floor,
                    wait: 35 * 2,
                    count: 35 + (s as i32 * 7) % 70,
                    status: PlatStatus::Waiting,
                    oldstatus: PlatStatus::Waiting,
                    crush: false,
                    tag,
                };
                w.thinkers.push(Some(t));
                w.level.sectors[s].specialdata = Some(w.thinkers.len() - 1);
            }
            w.level.lines[li].special = 0;
        }
    }
}

/// Line specials that raise a floor.
const FLOOR_RAISERS: [i32; 29] = [5, 18, 20, 22, 24, 30, 47, 55, 56, 58, 59, 64, 65, 68, 69, 91, 92, 93, 94, 95, 96, 101, 119, 128, 129, 130, 131, 132, 140];

/// A start in a pit that the player is meant to raise with a switch:
/// raise it to the next floor up before the race.
pub fn raise_start_pit(w: &mut World, start: (Fixed, Fixed)) {
    let s = w.level.sector_at(start.0, start.1);
    let tag = w.level.sectors[s].tag;
    if tag == 0 {
        return;
    }
    let floor = w.level.sectors[s].floorheight;
    if w.lowest_floor_surrounding(s) >= floor - 24 * FRACUNIT && w.lowest_floor_surrounding(s) != floor {
        return;
    }
    let raisers: Vec<usize> = (0..w.level.lines.len()).filter(|&li| w.level.lines[li].tag == tag && FLOOR_RAISERS.contains(&w.level.lines[li].special)).collect();
    if raisers.is_empty() {
        return;
    }
    for sec in w.tagged_sectors(tag) {
        let f = w.level.sectors[sec].floorheight;
        let up = w.next_highest_floor(sec, f);
        if up > f + 24 * FRACUNIT && up - f <= 256 * FRACUNIT {
            w.level.sectors[sec].floorheight = up;
        }
    }
    for li in raisers {
        w.level.lines[li].special = 0;
    }
}

/// Pre-trigger every special that opens space: lowering floors, raising
/// ceilings and stairs, then let them finish.
pub fn open_more(w: &mut World) {
    use super::specials::{CeilingKind, FloorKind};
    for li in 0..w.level.lines.len() {
        let sp = w.level.lines[li].special;
        let done = match sp {
            19 | 45 | 83 | 102 => w.ev_do_floor(li, FloorKind::LowerFloor),
            23 | 38 | 60 | 82 => w.ev_do_floor(li, FloorKind::LowerFloorToLowest),
            36 | 70 | 71 | 98 => w.ev_do_floor(li, FloorKind::TurboLower),
            37 | 84 => w.ev_do_floor(li, FloorKind::LowerAndChange),
            40 => w.ev_do_ceiling(li, CeilingKind::RaiseToHighest),
            7 | 8 => w.ev_build_stairs(li, false),
            100 | 127 => w.ev_build_stairs(li, true),
            9 => w.ev_do_donut(li),
            _ => continue,
        };
        let _ = done;
        w.level.lines[li].special = 0;
    }
    for _ in 0..1200 {
        w.run_thinkers();
        w.leveltime += 1;
    }
    w.leveltime = 0;
    w.sounds.clear();
}

fn skill_bits(skill: i32) -> i32 {
    match skill {
        0 | 1 => 1,
        2 => 2,
        _ => 4,
    }
}

/// Spawn decorations, barrels and teleport destinations; return the player
/// start and candidate power pack spots (from the level's items).
pub fn spawn_map_things(w: &mut World, skill: i32) -> ((Fixed, Fixed, Angle), Vec<(Fixed, Fixed)>) {
    let mut start = (0, 0, 0u32);
    let mut found_start = false;
    let mut pack_spots = Vec::new();
    let things = w.level.things.clone();
    let bits = skill_bits(skill);
    for t in &things {
        let ang = ANG45.wrapping_mul((t.angle / 45) as u32);
        if t.kind == 1 {
            start = (t.x << FRACBITS, t.y << FRACBITS, ang);
            found_start = true;
            continue;
        }
        if (2..=4).contains(&t.kind) || t.kind == 11 {
            if !found_start && t.kind == 2 {
                start = (t.x << FRACBITS, t.y << FRACBITS, ang);
            }
            continue;
        }
        if t.options & 16 != 0 {
            continue;
        }
        let k = match w.info.by_doomednum(t.kind) {
            Some(k) => k,
            None => continue,
        };
        let mi = &w.info.mobjs[k];
        if mi.flags & MF_SPECIAL != 0 {
            pack_spots.push((t.x << FRACBITS, t.y << FRACBITS));
            continue;
        }
        if mi.flags & MF_COUNTKILL != 0 || mi.name == "SKULL" || mi.name == "BOSSBRAIN" || mi.name == "BOSSSPIT" || mi.name == "BOSSTARGET" {
            continue;
        }
        if t.options & bits == 0 && mi.name != "TELEPORTMAN" {
            continue;
        }
        let role = if mi.name == "BARREL" {
            Role::Barrel
        } else if mi.name == "TELEPORTMAN" {
            Role::Marker
        } else {
            Role::Decor
        };
        let z = if mi.flags & MF_SPAWNCEILING != 0 { ONCEILINGZ } else { ONFLOORZ };
        let id = w.spawn(t.x << FRACBITS, t.y << FRACBITS, z, k, role);
        w.mm(id).angle = ang;
        // randomize animation phase like the original
        if w.m(id).tics > 0 {
            let r = w.rng.p();
            let m = w.mm(id);
            m.tics = 1 + (r % m.tics.max(1));
        }
    }
    (start, pack_spots)
}

fn is_liquid_name(n: &str) -> bool {
    ["NUKAGE", "FWATER", "SWATER", "LAVA", "BLOOD", "SLIME"].iter().any(|p| n.starts_with(p))
}

impl Race {
    pub fn new(w: &mut World, skill: i32, flat_names: &[String]) -> Race {
        prepare_course(w);
        let (start, pack_cands) = spawn_map_things(w, skill);
        raise_start_pit(w, (start.0, start.1));
        w.max_step = 24 * FRACUNIT;
        let mut nav = Nav::build(w, (start.0, start.1), false);
        if nav.fallback_exit.is_some() {
            // second pass: lower floors, raise ceilings, build stairs
            open_more(w);
            nav = Nav::build(w, (start.0, start.1), false);
        }
        if nav.fallback_exit.is_some() {
            // third pass: hop ledges where the course needs them
            let n2 = Nav::build(w, (start.0, start.1), true);
            if n2.fallback_exit.is_none() || n2.start_dist > nav.start_dist {
                nav = n2;
            }
        }
        w.ledge_lines = nav.ledge_lines.clone();
        let liquid_flats = flat_names.iter().map(|n| is_liquid_name(n)).collect();
        let mut race = Race {
            karts: Vec::new(),
            nav,
            phase: Phase::Countdown,
            tic: 0,
            time: 0,
            start,
            grid: Vec::new(),
            finish_order: Vec::new(),
            order: (0..8).collect(),
            packs: Vec::new(),
            skill,
            over_timer: 0,
            player_finish_tic: None,
            ai_done_tic: None,
            first_finish_tic: None,
            messages: Vec::new(),
            liquid_flats,
            exit_marker: None,
            events: Vec::new(),
        };
        race.make_grid(w);
        race.spawn_karts(w);
        race.place_packs(w, pack_cands);
        if let Some((x, y)) = race.nav.fallback_exit {
            // Mark the finish of a level without a usable exit.
            let k = w.info.mobj("MISC12"); // soulsphere-like glowing marker
            let id = w.spawn(x, y, ONFLOORZ, k, Role::Effect);
            race.exit_marker = Some(id);
        }
        race.rank(w);
        race
    }

    fn make_grid(&mut self, w: &mut World) {
        let (sx, sy, sa) = self.start;
        let (c, s) = (fine_cosine(sa), fine_sine(sa));
        // left vector = (-s, c)
        let mut slots = Vec::new();
        for i in 0..8 {
            let row = (i / 2) as i32;
            let col = if i % 2 == 0 { 1 } else { -1 };
            let back = row * 52 * FRACUNIT;
            let side = col * 22 * FRACUNIT;
            let x = sx - fixed_mul(back, c) + fixed_mul(side, -s);
            let y = sy - fixed_mul(back, s) + fixed_mul(side, c);
            slots.push((x, y));
        }
        // validate against walls; replace bad slots by nearby course cells
        let probe_kind = w.info.mobj("PLAYER");
        let probe = w.spawn(sx, sy, ONFLOORZ, probe_kind, Role::Kart);
        w.mm(probe).radius = KART_RADIUS;
        w.mm(probe).height = KART_HEIGHT;
        w.mm(probe).flags = MF_NOBLOCKMAP | MF_DROPOFF;
        let mut cands: Vec<(Fixed, Fixed)> = Vec::new();
        let sc = self.nav.cell_of(sx, sy).unwrap_or(0);
        let (scx, scy) = (sc as i32 % self.nav.w, sc as i32 / self.nav.w);
        let mut cl: Vec<(f32, usize)> = Vec::new();
        for dy in -14..=14 {
            for dx in -14..=14 {
                let cx = scx + dx;
                let cy = scy + dy;
                if cx < 0 || cy < 0 || cx >= self.nav.w || cy >= self.nav.h {
                    continue;
                }
                let cc = (cy * self.nav.w + cx) as usize;
                // every grid slot must be (about) as far from the finish as the start
                if !self.nav.dist[cc].is_finite() || self.nav.clear[cc] < 2 || (self.nav.dist[cc] - self.nav.start_dist).abs() > GRID_DIST_SLACK + 64.0 {
                    continue;
                }
                let d = ((dx * dx + dy * dy) as f32).sqrt() + (self.nav.dist[cc] - self.nav.start_dist).abs() / 32.0;
                cl.push((d, cc));
            }
        }
        cl.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (_, cc) in cl {
            cands.push(self.nav.center(cc));
        }
        let mut chosen: Vec<(Fixed, Fixed)> = Vec::new();
        let sec_floor = |w: &World, x: Fixed, y: Fixed| w.level.sectors[w.level.sector_at(x, y)].floorheight;
        let start_floor = sec_floor(w, sx, sy);
        for (i, &(x, y)) in slots.iter().enumerate() {
            let fl = sec_floor(w, x, y);
            let ok_here = (fl - start_floor).abs() <= 24 * FRACUNIT
                && w.check_position(probe, x, y)
                && (self.nav.dist_at(x, y) - self.nav.start_dist).abs() <= GRID_DIST_SLACK
                && !w.segment_blocked(sx, sy, x, y, start_floor + 8 * FRACUNIT, start_floor + 32 * FRACUNIT)
                && chosen.iter().all(|&(a, b)| approx_dist(a - x, b - y) >= 34 * FRACUNIT);
            if ok_here || i == 0 {
                chosen.push((x, y));
                continue;
            }
            let mut placed = false;
            for &(cx, cy) in &cands {
                if chosen.iter().all(|&(a, b)| approx_dist(a - cx, b - cy) >= 36 * FRACUNIT) && w.check_position(probe, cx, cy) {
                    chosen.push((cx, cy));
                    placed = true;
                    break;
                }
            }
            if !placed {
                chosen.push((sx, sy));
            }
        }
        w.remove(probe);
        self.grid = chosen;
    }

    fn spawn_karts(&mut self, w: &mut World) {
        // The player starts in the middle of the grid (slot 4), monsters fill the rest.
        let order = [1usize, 2, 3, 4, 0, 5, 6, 7];
        let base = AI_SKILL_SPEED[self.skill.clamp(0, 4) as usize];
        for racer in 0..8 {
            let slot = order.iter().position(|&r| r == racer).unwrap();
            let (x, y) = self.grid[slot];
            let kind = w.info.mobj("PLAYER");
            let id = w.spawn(x, y, ONFLOORZ, kind, Role::Kart);
            {
                let m = w.mm(id);
                m.radius = KART_RADIUS;
                m.height = KART_HEIGHT;
                m.flags = MF_SOLID | MF_SHOOTABLE | MF_DROPOFF | MF_PICKUP;
                m.angle = self.start.2;
                m.kart = Some(racer);
                m.health = 100;
            }
            // re-link with proper flags
            w.unlink(id);
            w.link(id);
            let ok = w.check_position(id, x, y);
            if ok {
                let (fz, cz) = (w.tm.floorz, w.tm.ceilingz);
                let m = w.mm(id);
                m.floorz = fz;
                m.ceilingz = cz;
                m.z = fz;
            }
            let d = self.nav.dist_at(x, y);
            self.karts.push(Kart {
                mobj: id,
                racer,
                is_player: racer == 0,
                drift: 0,
                drift_charge: 0,
                boost: 0,
                spin: 0,
                spin_total: 1,
                immune: 0,
                item: Item::None,
                roulette: 0,
                plasma_left: 0,
                plasma_cd: 0,
                lap: 0,
                finished: None,
                place: slot,
                progress: self.nav.start_dist - d,
                best_progress: self.nav.start_dist - d,
                stuck_tics: 0,
                offcourse: 0,
                rescue: 0,
                rescue_streak: 0,
                rescue_best: -1.0,
                last_good: (x, y, self.start.2),
                wrong_way: 0,
                lap_start: 0,
                lap_times: Vec::new(),
                cmd: TicCmd::default(),
                prev_buttons: 0,
                attack_tics: 0,
                grid_slot: slot,
                top_mult: if racer == 0 { 100 } else { base - (racer as i32 % 3) },
                throttle_early: false,
                throttle_late: false,
                bump_cd: 0,
                land_sound_cd: 0,
                ai: AiState::default(),
                hits_taken: 0,
                hits_dealt: 0,
                airborne: false,
                last_dist: d,
                autopilot: racer != 0,
            });
        }
    }

    fn place_packs(&mut self, w: &mut World, cands: Vec<(Fixed, Fixed)>) {
        let mut spots: Vec<(Fixed, Fixed)> = Vec::new();
        let spacing = PACK_SPACING * FRACUNIT;
        let ok_spot = |nav: &Nav, spots: &Vec<(Fixed, Fixed)>, x: Fixed, y: Fixed| {
            nav.cell_of(x, y).map_or(false, |c| nav.dist[c].is_finite() && nav.clear[c] >= 1)
                && spots.iter().all(|&(a, b)| approx_dist(a - x, b - y) >= spacing)
        };
        for (x, y) in cands {
            if spots.len() >= MAX_PACKS {
                break;
            }
            if ok_spot(&self.nav, &spots, x, y) && approx_dist(x - self.start.0, y - self.start.1) > 128 * FRACUNIT {
                spots.push((x, y));
            }
        }
        // Make sure there are packs along the racing line: a row every ~700 units.
        let mut c = self.nav.start_cell;
        let mut last = self.nav.dist[c];
        let mut guard = 0;
        while let Some(nc) = self.nav.next_cell(c) {
            guard += 1;
            if guard > 100000 {
                break;
            }
            c = nc;
            let d = self.nav.dist[c];
            if last - d >= 700.0 && d > 200.0 {
                last = d;
                let (x, y) = self.nav.center(c);
                if spots.iter().all(|&(a, b)| approx_dist(a - x, b - y) >= 300 * FRACUNIT) {
                    spots.push((x, y));
                }
            }
        }
        for (x, y) in spots {
            let id = Self::spawn_pack(w, x, y);
            self.packs.push(PackSpot { x, y, mobj: Some(id), respawn: 0 });
        }
    }

    fn spawn_pack(w: &mut World, x: Fixed, y: Fixed) -> usize {
        let k = w.info.mobj("MISC21"); // cell charge pack: the "power pack"
        let id = w.spawn(x, y, ONFLOORZ, k, Role::Pack);
        let m = w.mm(id);
        m.flags = MF_SPECIAL | MF_NOGRAVITY;
        m.frame |= FF_FULLBRIGHT;
        m.radius = 20 * FRACUNIT;
        m.height = 24 * FRACUNIT;
        id
    }

    // ---------------------------------------------------------------- standings

    pub fn rank(&mut self, w: &World) {
        let _ = w;
        let mut idx: Vec<usize> = (0..self.karts.len()).collect();
        let fo = &self.finish_order;
        idx.sort_by(|&a, &b| {
            let fa = fo.iter().position(|&x| x == a);
            let fb = fo.iter().position(|&x| x == b);
            match (fa, fb) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => self.karts[b].progress.partial_cmp(&self.karts[a].progress).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(&b)),
            }
        });
        for (p, &k) in idx.iter().enumerate() {
            self.karts[k].place = p;
        }
        self.order = idx;
    }

    pub fn lap_length(&self) -> f32 {
        self.nav.start_dist.max(1.0)
    }

    // ---------------------------------------------------------------- per tic

    pub fn tick(&mut self, w: &mut World, cmds: &[TicCmd; 8]) {
        self.events.clear();
        for k in 0..self.karts.len() {
            self.karts[k].cmd = cmds[k];
        }
        // countdown
        if self.phase == Phase::Countdown {
            if self.tic % 35 == 0 && self.tic < COUNTDOWN_TICS {
                w.sounds.push(SoundEvent { sfx: "swtchn".into(), x: 0, y: 0, positional: false, mobj: None });
            }
            for k in 0..self.karts.len() {
                let t = self.karts[k].cmd.throttle > 0;
                if t && self.tic < COUNTDOWN_TICS - 17 {
                    self.karts[k].throttle_early = true;
                }
                if t && self.tic >= COUNTDOWN_TICS - 17 {
                    self.karts[k].throttle_late = true;
                }
            }
            if self.tic + 1 >= COUNTDOWN_TICS {
                self.phase = Phase::Racing;
                w.sounds.push(SoundEvent { sfx: "telept".into(), x: 0, y: 0, positional: false, mobj: None });
                for k in 0..self.karts.len() {
                    let kk = &mut self.karts[k];
                    if kk.throttle_late && !kk.throttle_early {
                        kk.boost = START_BOOST_TICS;
                        self.events.push(RaceEvent::Boost(k, START_BOOST_TICS));
                    }
                    kk.lap_start = 0;
                }
            }
        }
        // karts
        for k in 0..self.karts.len() {
            self.kart_tic(w, k);
        }
        self.kart_collisions(w);
        // other things
        self.thing_tics(w);
        // sector movers, lights, animations
        w.run_thinkers();
        w.update_specials();
        self.handle_damage(w);
        self.handle_crushed(w);
        // packs respawn
        for i in 0..self.packs.len() {
            if self.packs[i].mobj.is_none() && self.tic >= self.packs[i].respawn {
                let id = Self::spawn_pack(w, self.packs[i].x, self.packs[i].y);
                let ifog = w.info.mobj("IFOG");
                let (x, y) = (self.packs[i].x, self.packs[i].y);
                w.spawn(x, y, ONFLOORZ, ifog, Role::Effect);
                self.packs[i].mobj = Some(id);
            }
        }
        self.rank(w);
        // end of race
        if self.phase == Phase::Racing {
            self.time += 1;
            let player_done = self.karts[0].finished.is_some();
            let ai_done = self.karts[1..].iter().all(|k| k.finished.is_some());
            if player_done && self.player_finish_tic.is_none() {
                self.player_finish_tic = Some(self.tic);
            }
            if self.first_finish_tic.is_none() && self.karts.iter().any(|k| k.finished.is_some()) {
                self.first_finish_tic = Some(self.tic);
            }
            if ai_done && self.ai_done_tic.is_none() {
                self.ai_done_tic = Some(self.tic);
            }
            let end = self.player_finish_tic.map_or(false, |t| self.tic - t >= FINISH_GRACE_TICS)
                || self.ai_done_tic.map_or(false, |t| self.tic - t >= AI_ALL_DONE_TICS)
                || (player_done && ai_done)
                || self.first_finish_tic.map_or(false, |t| self.tic - t >= FIRST_DONE_LIMIT_TICS);
            if end {
                self.phase = Phase::Over;
                // unfinished karts are classified by progress
                let order = self.order.clone();
                for k in order {
                    if self.karts[k].finished.is_none() {
                        self.finish_order.push(k);
                    }
                }
                self.rank(w);
            }
        } else if self.phase == Phase::Over {
            self.over_timer += 1;
        }
        for m in self.messages.iter_mut() {
            m.2 -= 1;
        }
        self.messages.retain(|m| m.2 > 0);
        self.tic += 1;
        w.leveltime += 1;
    }

    fn message(&mut self, k: usize, s: String) {
        if self.karts[k].is_player {
            self.messages.retain(|m| m.0 != k);
            self.messages.push((k, s, 70));
        }
    }

    fn kart_tic(&mut self, w: &mut World, k: usize) {
        let id = self.karts[k].mobj;
        if !w.alive(id) {
            return;
        }
        {
            let kk = &mut self.karts[k];
            if kk.immune > 0 {
                kk.immune -= 1;
            }
            if kk.attack_tics > 0 {
                kk.attack_tics -= 1;
            }
            if kk.bump_cd > 0 {
                kk.bump_cd -= 1;
            }
            if kk.land_sound_cd > 0 {
                kk.land_sound_cd -= 1;
            }
        }
        // power pack roulette
        if self.karts[k].roulette > 0 {
            self.karts[k].roulette -= 1;
            if self.karts[k].roulette == 0 {
                let it = self.roll_item(w, k);
                self.karts[k].item = it;
                self.events.push(RaceEvent::Item(k, it));
                if self.karts[k].is_player {
                    w.sounds.push(SoundEvent { sfx: "wpnup".into(), x: 0, y: 0, positional: false, mobj: None });
                }
            }
        }
        // rescue in progress
        if self.karts[k].rescue > 0 {
            self.karts[k].rescue -= 1;
            let m = w.mm(id);
            m.momx = 0;
            m.momy = 0;
            if self.karts[k].rescue == 0 {
                let (mut x, mut y, mut a) = self.karts[k].last_good;
                // rescued again without real progress: put it further along
                {
                    let kk = &mut self.karts[k];
                    if kk.best_progress <= kk.rescue_best + 96.0 {
                        kk.rescue_streak = (kk.rescue_streak + 1).min(5);
                    } else {
                        kk.rescue_streak = 0;
                    }
                    kk.rescue_best = kk.best_progress;
                }
                let streak = self.karts[k].rescue_streak;
                if streak == 0 {
                    // a little further down the course, on open ground
                    if let Some((tx, ty, n)) = self.nav.look_ahead(x, y, 5) {
                        if n > 0 && self.nav.cell_of(tx, ty).map_or(false, |c| self.nav.clear[c] >= 2) && !w.segment_blocked(x, y, tx, ty, w.m(id).z + 8 * FRACUNIT, w.m(id).z + 30 * FRACUNIT) {
                            if let Some((ax, ay, _)) = self.nav.look_ahead(tx, ty, 5) {
                                a = point_to_angle(ax - tx, ay - ty);
                            }
                            x = tx;
                            y = ty;
                        }
                    }
                } else if let Some(mut c) = self.nav.cell_of(x, y) {
                    // skip RESCUE_SKIP_CELLS << streak cells along the racing line
                    let want = RESCUE_SKIP_CELLS << streak;
                    let mut best = None;
                    for i in 0..want * 2 {
                        match self.nav.next_cell(c) {
                            Some(nc) => c = nc,
                            None => break,
                        }
                        if i >= want && self.nav.clear[c] >= 2 && !self.nav.tight[c] {
                            best = Some(c);
                            break;
                        }
                        if i >= want / 2 && best.is_none() && !self.nav.tight[c] {
                            best = Some(c);
                        }
                    }
                    if let Some(c) = best {
                        let (tx, ty) = self.nav.center(c);
                        a = match self.nav.look_ahead(tx, ty, 5) {
                            Some((ax, ay, n)) if n > 0 => point_to_angle(ax - tx, ay - ty),
                            _ => a,
                        };
                        x = tx;
                        y = ty;
                    }
                }
                self.teleport_kart(w, k, x, y, a, false);
                self.karts[k].immune = IMMUNE_TICS * 2;
            }
            return;
        }
        if self.phase == Phase::Countdown {
            w.z_movement(id);
            return;
        }
        let cmd = self.karts[k].cmd;
        let pressed = cmd.buttons & !self.karts[k].prev_buttons;
        let released = !cmd.buttons & self.karts[k].prev_buttons;
        self.karts[k].prev_buttons = cmd.buttons;

        // ---------------- driving physics
        let (angle, momx, momy, z, floorz) = {
            let m = w.m(id);
            (m.angle, m.momx, m.momy, m.z, m.floorz)
        };
        let on_ground = z <= floorz;
        self.karts[k].airborne = !on_ground;
        let (c, s) = (fine_cosine(angle), fine_sine(angle));
        let mut vf = fixed_mul(momx, c) + fixed_mul(momy, s);
        let mut vl = -fixed_mul(momx, s) + fixed_mul(momy, c);
        let sec = w.sector_of(id);
        let sector = &w.level.sectors[sec];
        let liquid = on_ground
            && (self.liquid_flats.get(sector.floorpic).copied().unwrap_or(false) || matches!(sector.special, 4 | 5 | 7 | 16))
            && z <= sector.floorheight;
        let mut top = fixed_mul(TOP_SPEED, self.karts[k].top_mult * FRACUNIT / 100);
        if liquid {
            top = fixed_mul(top, LIQUID_TOP_FACTOR);
        }
        if self.karts[k].boost > 0 {
            // a boost lifts the kart's own top speed (and beats liquid)
            top = fixed_mul(fixed_mul(TOP_SPEED, self.karts[k].top_mult * FRACUNIT / 100), BOOST_TOP_FACTOR);
            self.karts[k].boost -= 1;
        }
        let spinning = self.karts[k].spin > 0;
        let mut turn: i32 = 0;
        if spinning {
            self.karts[k].spin -= 1;
            vf = fixed_mul(vf, FRACUNIT * 9 / 10);
            vl = fixed_mul(vl, FRACUNIT * 9 / 10);
            self.karts[k].drift = 0;
            self.karts[k].drift_charge = 0;
        } else if on_ground {
            let t = cmd.throttle as i32;
            if t > 0 {
                if vf < top {
                    let ratio = fixed_div(vf.max(0), top.max(1));
                    let a = FRACUNIT * 55 / 100 - fixed_mul(FRACUNIT * 40 / 100, ratio);
                    vf += fixed_mul(a, t * FRACUNIT / 100);
                    if self.karts[k].boost > 0 {
                        vf += FRACUNIT;
                    }
                    if vf > top {
                        vf = top;
                    }
                } else {
                    vf -= (vf - top) / 16;
                }
            } else if t < 0 {
                if vf > 0 {
                    vf -= fixed_mul(BRAKE, (-t) * FRACUNIT / 100);
                    if vf < 0 {
                        vf = 0;
                    }
                } else if vf > -REVERSE_SPEED {
                    vf -= fixed_mul(REVERSE_ACCEL, (-t) * FRACUNIT / 100);
                }
            } else {
                vf -= vf / 64;
                if vf.abs() < FRACUNIT / 32 {
                    vf = 0;
                } else {
                    vf -= vf.signum() * (FRACUNIT / 32);
                }
                if vf > top {
                    vf -= (vf - top) / 16;
                }
            }
            // steering
            let steer = cmd.steer as i32; // positive = left
            let speedfac = fixed_div(vf.abs().min(5 * FRACUNIT), 5 * FRACUNIT);
            let ratio = fixed_div(vf.abs().min(top.max(FRACUNIT)), TOP_SPEED);
            let maxturn = (ANG1 as i64 * (42 - (ratio as i64 * 14 / 65536)) / 10) as i32; // 4.2 deg -> 2.8 deg
            let kk = &mut self.karts[k];
            // drift start / end
            if cmd.buttons & super::BT_DRIFT != 0 {
                if kk.drift == 0 && steer.abs() > 40 && vf >= DRIFT_MIN_SPEED {
                    kk.drift = steer.signum();
                    kk.drift_charge = 0;
                    w.mm(id).momz = 3 * FRACUNIT; // little hop
                    self.events.push(RaceEvent::Drift(k, kk.drift));
                }
            } else if kk.drift != 0 {
                // release: mini-turbo
                let charge = kk.drift_charge;
                kk.drift = 0;
                kk.drift_charge = 0;
                let b = if charge >= DRIFT_CHARGE_ORANGE {
                    MINITURBO_ORANGE_TICS
                } else if charge >= DRIFT_CHARGE_BLUE {
                    MINITURBO_BLUE_TICS
                } else {
                    0
                };
                if b > 0 {
                    kk.boost = kk.boost.max(b);
                    self.events.push(RaceEvent::Boost(k, b));
                    w.sound_mobj("sgcock", id);
                }
            }
            let kk = &mut self.karts[k];
            if kk.drift != 0 && vf < 5 * FRACUNIT {
                kk.drift = 0;
                kk.drift_charge = 0;
            }
            if kk.drift != 0 {
                let d = kk.drift;
                let into = (steer * d).clamp(-127, 127);
                // 0.4 .. 3.2 degrees per tic into the drift direction
                let deg_tenths = 18 + into * 14 / 127;
                turn = d * (ANG1 as i64 * deg_tenths as i64 / 10) as i32;
                kk.drift_charge += 1 + if into > 60 { 1 } else { 0 };
            } else {
                turn = (maxturn as i64 * steer as i64 / 127) as i32;
                turn = (turn as i64 * speedfac as i64 / 65536) as i32;
                if vf < 0 {
                    turn = -turn;
                }
            }
            let grip = if kk.drift != 0 { DRIFT_GRIP } else { GRIP };
            vl -= fixed_mul(vl, grip);
        }
        // recompose in the current heading, then turn
        let nmx = fixed_mul(vf, c) - fixed_mul(vl, s);
        let nmy = fixed_mul(vf, s) + fixed_mul(vl, c);
        {
            let m = w.mm(id);
            m.momx = nmx;
            m.momy = nmy;
            m.angle = m.angle.wrapping_add(turn as u32);
        }
        if spinning {
            let m = w.mm(id);
            m.angle = m.angle.wrapping_add(ANG1 * 2);
        }
        // ---------------- move
        self.kart_move(w, k);
        if !w.alive(id) {
            return;
        }
        let was_air = w.m(id).z > w.m(id).floorz;
        let fall = w.m(id).momz;
        w.z_movement(id);
        if was_air && w.m(id).z <= w.m(id).floorz && fall < -8 * FRACUNIT && self.karts[k].land_sound_cd == 0 {
            w.sound_mobj("oof", id);
            self.karts[k].land_sound_cd = 20;
        }
        // packs touched this move
        let touched = std::mem::take(&mut w.tm.touched);
        for t in touched {
            self.touch(w, k, t);
        }
        // ---------------- items
        if !spinning && pressed & super::BT_FIRE != 0 && self.karts[k].roulette == 0 {
            self.use_item(w, k);
        }
        let _ = released;
        if self.karts[k].plasma_left > 0 {
            if self.karts[k].plasma_cd > 0 {
                self.karts[k].plasma_cd -= 1;
            } else {
                self.fire_plasma_bolt(w, k);
                self.karts[k].plasma_left -= 1;
                self.karts[k].plasma_cd = PLASMA_INTERVAL - 1;
            }
        }
        if pressed & super::BT_USE != 0 {
            self.use_lines(w, id);
        }
        // ---------------- course progress
        self.update_progress(w, k);
    }

    fn kart_move(&mut self, w: &mut World, k: usize) {
        let id = self.karts[k].mobj;
        let (momx, momy) = (w.m(id).momx, w.m(id).momy);
        let speed = approx_dist(momx, momy);
        if speed == 0 {
            // still need position check for touching packs
            let (x, y) = (w.m(id).x, w.m(id).y);
            w.check_position(id, x, y);
            return;
        }
        let steps = (speed / (12 * FRACUNIT) + 1).min(8);
        let mut used_lines: Vec<usize> = Vec::new();
        let mut touched_all = Vec::new();
        for _ in 0..steps {
            let (mx, my) = (w.m(id).momx, w.m(id).momy);
            let sx = mx / steps;
            let sy = my / steps;
            let (x, y) = (w.m(id).x, w.m(id).y);
            if w.try_move(id, x + sx, y + sy) {
                touched_all.extend(w.tm.touched.iter().copied());
                continue;
            }
            touched_all.extend(w.tm.touched.iter().copied());
            if !w.alive(id) {
                return;
            }
            // blocked
            if let Some(bt) = w.tm.blockthing {
                let (bx, by) = (w.m(bt).x, w.m(bt).y);
                // push back away from the thing
                let nx = (x - bx) as f64;
                let ny = (y - by) as f64;
                let l = (nx * nx + ny * ny).sqrt().max(1.0);
                let (ux, uy) = (nx / l, ny / l);
                let vn = mx as f64 * ux + my as f64 * uy;
                let m = w.mm(id);
                if vn < 0.0 {
                    m.momx = (mx as f64 - 1.5 * vn * ux) as Fixed;
                    m.momy = (my as f64 - 1.5 * vn * uy) as Fixed;
                    m.momx = fixed_mul(m.momx, FRACUNIT * 7 / 10);
                    m.momy = fixed_mul(m.momy, FRACUNIT * 7 / 10);
                }
                if (-vn) > 6.0 * 65536.0 && self.karts[k].bump_cd == 0 {
                    w.sound_mobj("oof", id);
                    self.karts[k].bump_cd = 15;
                    self.events.push(RaceEvent::WallHit(k));
                }
                break;
            }
            if let Some(bl) = w.tm.blockline {
                // auto-use special lines that block us (switches, doors)
                if w.level.lines[bl].special != 0 && !used_lines.contains(&bl) {
                    used_lines.push(bl);
                    let side = point_on_line_side(x, y, &w.level.lines[bl]);
                    let sp = w.level.lines[bl].special;
                    if super::nav::is_exit_special(sp) {
                        w.exits_hit.push((id, sp));
                    } else {
                        w.use_special_line(id, bl, side);
                    }
                }
                let l = &w.level.lines[bl];
                let (ldx, ldy) = (l.dx as f64, l.dy as f64);
                let len = (ldx * ldx + ldy * ldy).sqrt().max(1.0);
                let (ux, uy) = (ldx / len, ldy / len);
                let vpar = mx as f64 * ux + my as f64 * uy;
                let v = ((mx as f64).powi(2) + (my as f64).powi(2)).sqrt().max(1.0);
                let keep = vpar.abs() / v; // 1 = glancing, 0 = head-on
                let factor = 0.55 + 0.4 * keep;
                let (nmx, nmy) = ((vpar * ux * factor) as Fixed, (vpar * uy * factor) as Fixed);
                // nudge away from the wall
                let (nx, ny) = (-uy, ux);
                let side = point_on_line_side(x, y, l);
                let push = if side == 0 { -1.0 } else { 1.0 };
                let _ = (nx, ny, push);
                {
                    let m = w.mm(id);
                    m.momx = nmx;
                    m.momy = nmy;
                }
                if keep < 0.5 && v > 6.0 * 65536.0 && self.karts[k].bump_cd == 0 {
                    w.sound_mobj("oof", id);
                    self.karts[k].bump_cd = 15;
                    self.events.push(RaceEvent::WallHit(k));
                    if self.karts[k].drift != 0 {
                        self.karts[k].drift = 0;
                        self.karts[k].drift_charge = 0;
                    }
                }
                // try the slide for the rest of this step
                let (sx2, sy2) = (nmx / steps, nmy / steps);
                if !w.try_move(id, x + sx2, y + sy2) {
                    // stairstep
                    if !w.try_move(id, x + sx2, y) && !w.try_move(id, x, y + sy2) {
                        let m = w.mm(id);
                        m.momx = fixed_mul(m.momx, FRACUNIT / 2);
                        m.momy = fixed_mul(m.momy, FRACUNIT / 2);
                        break;
                    }
                }
                if !w.alive(id) {
                    return;
                }
                continue;
            }
            // blocked by height without a line: stop
            let m = w.mm(id);
            m.momx = 0;
            m.momy = 0;
            break;
        }
        w.tm.touched = touched_all;
    }

    fn use_lines(&mut self, w: &mut World, id: usize) {
        let (x, y, a) = (w.m(id).x, w.m(id).y, w.m(id).angle);
        let x2 = x + 64 * fine_cosine(a);
        let y2 = y + 64 * fine_sine(a);
        let mut hits: Vec<(f64, usize)> = Vec::new();
        for (li, l) in w.level.lines.iter().enumerate() {
            if let Some(t) = seg_intersect(x as f64, y as f64, x2 as f64, y2 as f64, l.v1.0 as f64, l.v1.1 as f64, l.v2.0 as f64, l.v2.1 as f64) {
                hits.push((t, li));
            }
        }
        hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (_, li) in hits {
            let l = &w.level.lines[li];
            if l.special != 0 {
                let side = point_on_line_side(x, y, l);
                let sp = l.special;
                if super::nav::is_exit_special(sp) {
                    w.exits_hit.push((id, sp));
                } else if !w.use_special_line(id, li, side) {
                    w.sound_mobj("noway", id);
                }
                return;
            }
            if l.backsector.is_none() {
                w.sound_mobj("noway", id);
                return;
            }
        }
    }

    fn touch(&mut self, w: &mut World, k: usize, t: usize) {
        if !w.alive(t) {
            return;
        }
        match w.m(t).role {
            Role::Pack => {
                if self.karts[k].item != Item::None || self.karts[k].roulette > 0 || self.karts[k].plasma_left > 0 {
                    return;
                }
                if let Some(p) = self.packs.iter_mut().find(|p| p.mobj == Some(t)) {
                    p.mobj = None;
                    p.respawn = self.tic + PACK_RESPAWN_TICS;
                }
                w.sound_mobj("itemup", t);
                w.remove(t);
                self.karts[k].roulette = ROULETTE_TICS;
                self.events.push(RaceEvent::Pack(k));
            }
            Role::Slick => {
                let owner = w.m(t).owner;
                if owner == Some(k) && w.m(t).age < SLICK_OWNER_GRACE {
                    return;
                }
                if self.karts[k].immune > 0 || self.karts[k].spin > 0 {
                    return;
                }
                let (z, kz) = (w.m(t).z, w.m(self.karts[k].mobj).z);
                if (kz - z).abs() > 16 * FRACUNIT {
                    return;
                }
                w.sound_mobj("slop", t);
                w.remove(t);
                self.spin_out(w, k, SLICK_SPIN, FRACUNIT / 2, owner, "SLIPPED ON GORE");
            }
            _ => {}
        }
    }

    fn roll_item(&mut self, w: &mut World, k: usize) -> Item {
        let place = self.karts[k].place;
        // weights: slick, plasma, rocket, turbo
        let table = item_odds(place);
        let r = w.rng.p() * 100 / 256;
        let mut acc = 0;
        for (i, &wgt) in table.iter().enumerate() {
            acc += wgt;
            if r < acc {
                return [Item::Slick, Item::Plasma, Item::Rocket, Item::Turbo][i];
            }
        }
        Item::Turbo
    }

    fn use_item(&mut self, w: &mut World, k: usize) {
        let it = self.karts[k].item;
        if it == Item::None {
            return;
        }
        self.karts[k].item = Item::None;
        self.karts[k].attack_tics = 12;
        self.events.push(RaceEvent::Fire(k, it));
        let id = self.karts[k].mobj;
        match it {
            Item::Rocket => self.fire_rocket(w, k),
            Item::Plasma => {
                self.karts[k].plasma_left = PLASMA_SHOTS;
                self.karts[k].plasma_cd = 0;
            }
            Item::Slick => {
                let (x, y, z, a) = (w.m(id).x, w.m(id).y, w.m(id).z, w.m(id).angle);
                let bx = x - 36 * fine_cosine(a);
                let by = y - 36 * fine_sine(a);
                // drop behind if there is room, else under the kart
                let zz = z + 8 * FRACUNIT;
                let (px, py) = if w.segment_blocked(x, y, bx, by, zz, zz + 8 * FRACUNIT) { (x, y) } else { (bx, by) };
                let kind = w.info.mobj("MISC84"); // pool of blood and guts
                let s = w.spawn(px, py, ONFLOORZ, kind, Role::Slick);
                let m = w.mm(s);
                m.flags = MF_SPECIAL;
                m.radius = 22 * FRACUNIT;
                m.height = 8 * FRACUNIT;
                m.owner = Some(k);
                m.timer = SLICK_LIFE;
                w.unlink(s);
                w.link(s);
                w.sound_mobj("slop", id);
            }
            Item::Turbo => {
                self.karts[k].boost = self.karts[k].boost.max(TURBO_TICS);
                self.events.push(RaceEvent::Boost(k, TURBO_TICS));
                w.sound_mobj("getpow", id);
            }
            Item::None => {}
        }
    }

    fn fire_rocket(&mut self, w: &mut World, k: usize) {
        let id = self.karts[k].mobj;
        let (x, y, z, a) = (w.m(id).x, w.m(id).y, w.m(id).z, w.m(id).angle);
        let place = self.karts[k].place;
        let target_kart = if place > 0 { Some(self.order[place - 1]) } else { None };
        let kind = w.info.mobj("ROCKET");
        let rx = x + 20 * fine_cosine(a);
        let ry = y + 20 * fine_sine(a);
        let r = w.spawn(rx, ry, z + 16 * FRACUNIT, kind, Role::Rocket);
        let vf = (fixed_mul(w.m(id).momx, fine_cosine(a)) + fixed_mul(w.m(id).momy, fine_sine(a))).max(0);
        let sp = ROCKET_SPEED + vf / 2;
        {
            let m = w.mm(r);
            m.angle = a;
            m.momx = fixed_mul(sp, fine_cosine(a));
            m.momy = fixed_mul(sp, fine_sine(a));
            m.owner = Some(k);
            m.timer = ROCKET_LIFE;
            m.tracer = target_kart.map(|t| self.karts[t].mobj);
            m.target = Some(id);
        }
        w.sound_mobj("rlaunc", r);
        // spawning inside a wall: explode at once
        if !w.check_position(r, rx, ry) {
            w.explode_missile(r);
        }
    }

    fn fire_plasma_bolt(&mut self, w: &mut World, k: usize) {
        let id = self.karts[k].mobj;
        let (x, y, z, a0) = (w.m(id).x, w.m(id).y, w.m(id).z, w.m(id).angle);
        let n = self.karts[k].plasma_left;
        let a = if n % 2 == 0 { a0.wrapping_add(ANG1 * 2) } else { a0.wrapping_sub(ANG1 * 2) };
        let kind = w.info.mobj("PLASMA");
        self.events.push(RaceEvent::PlasmaBolt(k));
        let px = x + 20 * fine_cosine(a);
        let py = y + 20 * fine_sine(a);
        let p = w.spawn(px, py, z + 16 * FRACUNIT, kind, Role::Plasma);
        let vf = (fixed_mul(w.m(id).momx, fine_cosine(a0)) + fixed_mul(w.m(id).momy, fine_sine(a0))).max(0);
        {
            let m = w.mm(p);
            m.angle = a;
            m.momx = fixed_mul(PLASMA_SPEED + vf, fine_cosine(a));
            m.momy = fixed_mul(PLASMA_SPEED + vf, fine_sine(a));
            m.owner = Some(k);
            m.target = Some(id);
            m.timer = PLASMA_LIFE;
        }
        self.karts[k].attack_tics = 6;
        w.sound_mobj("plasma", p);
        if !w.check_position(p, px, py) {
            w.explode_missile(p);
        }
    }

    pub fn spin_out(&mut self, w: &mut World, k: usize, tics: i32, keep: Fixed, by: Option<usize>, why: &'static str) {
        let id = self.karts[k].mobj;
        {
            let kk = &mut self.karts[k];
            kk.spin = tics;
            kk.spin_total = tics;
            // a spin-out cancels the rest of a plasma burst
            kk.plasma_left = 0;
            kk.immune = tics + IMMUNE_TICS;
            kk.drift = 0;
            kk.drift_charge = 0;
            kk.boost = 0;
            kk.hits_taken += 1;
        }
        let m = w.mm(id);
        m.momx = fixed_mul(m.momx, keep);
        m.momy = fixed_mul(m.momy, keep);
        let racer = self.karts[k].racer;
        let snd = if racer == 0 { "plpain".to_string() } else {
            let mi = w.info.mobj(RACERS[racer].mobj);
            let ps = w.info.mobjs[mi].painsound;
            w.info.sounds[ps].clone()
        };
        w.sound_mobj(&snd, id);
        if let Some(b) = by {
            if b != k {
                self.karts[b].hits_dealt += 1;
                self.message(b, format!("YOU HIT {}!", RACERS[self.karts[k].racer].name));
            }
        }
        self.message(k, why.to_string());
        self.events.push(RaceEvent::Hit(k, by, why));
        self.events.push(RaceEvent::Spin(k));
    }

    fn handle_damage(&mut self, w: &mut World) {
        let evs = std::mem::take(&mut w.damage_events);
        for e in evs {
            if !w.alive(e.victim) {
                continue;
            }
            let role = w.m(e.victim).role;
            match role {
                Role::Kart => {
                    let k = w.m(e.victim).kart.unwrap();
                    if self.karts[k].immune > 0 || self.karts[k].rescue > 0 {
                        continue;
                    }
                    if self.karts[k].finished.is_some() && !self.karts[k].is_player {
                        // finished karts are out of the fight
                    }
                    match e.kind {
                        DamageKind::Rocket => {
                            self.spin_out(w, k, ROCKET_SPIN, FRACUNIT / 4, e.source_kart, "HIT BY A ROCKET");
                            w.mm(e.victim).momz = 5 * FRACUNIT;
                        }
                        DamageKind::Plasma => self.spin_out(w, k, PLASMA_SPIN, FRACUNIT * 55 / 100, e.source_kart, "PLASMA BURN"),
                        DamageKind::Splash => {
                            if e.amount >= 10 {
                                self.spin_out(w, k, SPLASH_SPIN, FRACUNIT / 2, e.source_kart, "CAUGHT IN A BLAST");
                            }
                        }
                        DamageKind::Crush => {}
                    }
                }
                Role::Barrel => {
                    let m = w.mm(e.victim);
                    m.health -= e.amount;
                    if m.health <= 0 && m.flags & MF_SHOOTABLE != 0 {
                        m.flags &= !(MF_SHOOTABLE | MF_SOLID);
                        m.owner = e.source_kart;
                        m.role = Role::Effect;
                        let ds = w.info.mobjs[w.m(e.victim).kind].deathstate;
                        w.set_state(e.victim, ds);
                    }
                }
                _ => {}
            }
        }
    }

    fn handle_crushed(&mut self, w: &mut World) {
        let crushed = std::mem::take(&mut w.crushed_karts);
        for id in crushed {
            if !w.alive(id) {
                continue;
            }
            if let Some(k) = w.m(id).kart {
                if self.karts[k].rescue == 0 {
                    self.events.push(RaceEvent::Crushed(k));
                    self.start_rescue(w, k);
                }
            }
        }
    }

    fn start_rescue(&mut self, w: &mut World, k: usize) {
        self.karts[k].rescue = RESCUE_TICS;
        self.karts[k].plasma_left = 0;
        self.karts[k].drift = 0;
        self.karts[k].spin = 0;
        self.karts[k].stuck_tics = 0;
        self.karts[k].offcourse = 0;
        self.events.push(RaceEvent::Rescue(k));
        let id = self.karts[k].mobj;
        let tf = w.info.mobj("TFOG");
        let (x, y, z) = (w.m(id).x, w.m(id).y, w.m(id).z);
        w.spawn(x, y, z, tf, Role::Effect);
        w.sound_mobj("telept", id);
        self.message(k, "RESCUED".into());
    }

    pub fn teleport_kart(&mut self, w: &mut World, k: usize, x: Fixed, y: Fixed, a: Angle, keep_speed: bool) {
        let id = self.karts[k].mobj;
        let (ox, oy, oz) = (w.m(id).x, w.m(id).y, w.m(id).z);
        let speed = dist(w.m(id).momx, w.m(id).momy);
        w.mm(id).flags |= MF_TELEPORT;
        let mut ok = w.try_move(id, x, y);
        if !ok {
            // squeeze onto the spot anyway (karts don't block each other here)
            w.set_position(id, x, y);
            w.check_position(id, x, y);
            let (fz, cz) = (w.tm.floorz, w.tm.ceilingz);
            let m = w.mm(id);
            m.floorz = fz;
            m.ceilingz = cz;
            ok = true;
        }
        w.mm(id).flags &= !MF_TELEPORT;
        let _ = ok;
        let fz = w.m(id).floorz;
        {
            let m = w.mm(id);
            m.z = fz;
            m.angle = a;
            m.momz = 0;
            if keep_speed {
                m.momx = fixed_mul(speed, fine_cosine(a));
                m.momy = fixed_mul(speed, fine_sine(a));
            } else {
                m.momx = 0;
                m.momy = 0;
            }
        }
        let tf = w.info.mobj("TFOG");
        if approx_dist(ox - x, oy - y) > 64 * FRACUNIT {
            w.spawn(ox, oy, oz, tf, Role::Effect);
        }
        if keep_speed {
            // a driving warp (lap, teleporter line): no fog in front of the camera
            w.sound_mobj("telept", id);
        } else {
            let f2 = w.spawn(x + 20 * fine_cosine(a), y + 20 * fine_sine(a), fz, tf, Role::Effect);
            w.sound_mobj("telept", f2);
        }
    }

    fn update_progress(&mut self, w: &mut World, k: usize) {
        let id = self.karts[k].mobj;
        let (x, y, a) = (w.m(id).x, w.m(id).y, w.m(id).angle);
        let mut d = self.nav.dist_at(x, y);
        // reaching the exit (or an exit trigger used by this kart) completes a lap
        // (with a fallback course end the level's own exits don't count)
        let hit_exit = self.nav.fallback_exit.is_none() && w.exits_hit.iter().any(|&(m, _)| m == id);
        w.exits_hit.retain(|&(m, _)| m != id);
        let at_exit = (d.is_finite() && d < 12.0) || self.near_exit(w, x, y);
        // a lap only counts after driving at least half of it (no lap farming at the exit)
        let half_done = d.is_finite() && d <= self.nav.start_dist * 0.5;
        if (hit_exit || at_exit) && half_done && self.phase == Phase::Racing {
            self.complete_lap(w, k);
            let (x2, y2) = (w.m(id).x, w.m(id).y);
            d = self.nav.dist_at(x2, y2);
            self.karts[k].last_dist = d;
            self.karts[k].progress = self.karts[k].lap as f32 * self.lap_length() + (self.nav.start_dist - d);
            self.karts[k].best_progress = self.karts[k].progress;
            return;
        }
        let kk = &mut self.karts[k];
        if d.is_finite() {
            kk.offcourse = 0;
            let p = kk.lap as f32 * self.nav.start_dist.max(1.0) + (self.nav.start_dist - d);
            // wrong way: progress decreasing while moving
            let speed = approx_dist(w.m(id).momx, w.m(id).momy);
            if p < kk.progress - 0.5 && speed > 4 * FRACUNIT {
                kk.wrong_way += 1;
            } else if p > kk.progress + 0.5 {
                kk.wrong_way = 0;
            }
            kk.progress = p;
            if p > kk.best_progress + 32.0 {
                kk.best_progress = p;
                kk.stuck_tics = 0;
            } else if self.phase == Phase::Racing {
                kk.stuck_tics += 1;
            }
            kk.last_dist = d;
            // remember a good rescue spot
            if self.tic % 35 == 0 && kk.spin == 0 && kk.stuck_tics < 20 && w.m(id).z <= w.m(id).floorz {
                if let Some(c) = self.nav.cell_of(x, y) {
                    if self.nav.clear[c] >= 2 && self.nav.dist[c].is_finite() {
                        // face down the course
                        let ang = match self.nav.look_ahead(x, y, 6) {
                            Some((tx, ty, n)) if n > 0 => point_to_angle(tx - x, ty - y),
                            _ => a,
                        };
                        kk.last_good = (x, y, ang);
                    }
                }
            }
        } else {
            kk.offcourse += 1;
        }
        let fell_out = kk.offcourse > OFFCOURSE_TICS;
        let stuck = kk.stuck_tics > STUCK_TICS && !kk.is_player;
        let player_stuck = kk.is_player && kk.stuck_tics > STUCK_TICS * 3;
        if (fell_out || stuck || player_stuck) && kk.rescue == 0 && self.phase == Phase::Racing {
            self.start_rescue(w, k);
        }
    }

    fn near_exit(&self, w: &World, x: Fixed, y: Fixed) -> bool {
        let (px, py) = (x as f64 / 65536.0, y as f64 / 65536.0);
        for &li in &self.nav.exit_lines {
            let l = &w.level.lines[li];
            let walk = matches!(l.special, 52 | 124);
            let dd = super::nav::point_seg_dist(px, py, l.v1.0 as f64 / 65536.0, l.v1.1 as f64 / 65536.0, l.v2.0 as f64 / 65536.0, l.v2.1 as f64 / 65536.0);
            if walk {
                if dd < 8.0 {
                    return true;
                }
            } else if dd < 34.0 && point_on_line_side(x, y, l) == 0 && !self.nav.dist_at(x, y).is_infinite() {
                return true;
            }
        }
        if let Some((fx, fy)) = self.nav.fallback_exit {
            if approx_dist(fx - x, fy - y) < 48 * FRACUNIT {
                return true;
            }
        }
        false
    }

    fn complete_lap(&mut self, w: &mut World, k: usize) {
        let lap_time = self.time - self.karts[k].lap_start;
        {
            let kk = &mut self.karts[k];
            kk.lap_times.push(lap_time);
            kk.lap_start = self.time;
            kk.lap += 1;
        }
        let lap = self.karts[k].lap;
        self.events.push(RaceEvent::Lap(k, lap));
        if lap >= LAPS && self.karts[k].finished.is_none() {
            self.karts[k].finished = Some(self.time);
            self.finish_order.push(k);
            let place = self.finish_order.len();
            self.events.push(RaceEvent::Finish(k, place));
            if self.karts[k].is_player {
                self.karts[k].autopilot = true;
                w.sounds.push(SoundEvent { sfx: if place <= QUALIFY_PLACES { "getpow".into() } else { "noway".into() }, x: 0, y: 0, positional: false, mobj: None });
            }
        } else if self.karts[k].is_player && lap < LAPS {
            let msg = if lap == LAPS - 1 { "FINAL LAP!".to_string() } else { format!("LAP {}", lap + 1) };
            self.message(k, msg);
            w.sounds.push(SoundEvent { sfx: "swtchx".into(), x: 0, y: 0, positional: false, mobj: None });
        }
        // back to the start line, keeping speed
        let slot = self.karts[k].grid_slot;
        let (gx, gy) = self.grid[slot.min(self.grid.len() - 1)];
        let a = self.start.2;
        self.teleport_kart(w, k, gx, gy, a, true);
        let id = self.karts[k].mobj;
        let (x, y) = (w.m(id).x, w.m(id).y);
        self.karts[k].last_good = (x, y, a);
        self.karts[k].stuck_tics = 0;
    }

    fn kart_collisions(&mut self, w: &mut World) {
        let n = self.karts.len();
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (self.karts[i].mobj, self.karts[j].mobj);
                if self.karts[i].rescue > 0 || self.karts[j].rescue > 0 {
                    continue;
                }
                // karts that are stuck, or crawling, slip past each other instead of jamming doorways
                if self.karts[i].stuck_tics > 35 || self.karts[j].stuck_tics > 35 {
                    continue;
                }
                let (ma, mb) = (w.m(a).clone(), w.m(b).clone());
                let slow = 2 * FRACUNIT;
                if approx_dist(ma.momx, ma.momy) < slow && approx_dist(mb.momx, mb.momy) < slow {
                    continue;
                }
                if (ma.z - mb.z).abs() > KART_HEIGHT {
                    continue;
                }
                let dx = (mb.x - ma.x) as f64;
                let dy = (mb.y - ma.y) as f64;
                let d = (dx * dx + dy * dy).sqrt();
                let min = (ma.radius + mb.radius) as f64;
                if d >= min {
                    continue;
                }
                let (ux, uy) = if d < 1.0 { (1.0, 0.0) } else { (dx / d, dy / d) };
                let overlap = (min - d) / 2.0 + 0.5 * 65536.0;
                // separate
                let (ax, ay) = ((ma.x as f64 - ux * overlap) as Fixed, (ma.y as f64 - uy * overlap) as Fixed);
                let (bx, by) = ((mb.x as f64 + ux * overlap) as Fixed, (mb.y as f64 + uy * overlap) as Fixed);
                w.try_move(a, ax, ay);
                w.try_move(b, bx, by);
                // exchange normal velocities (restitution 0.6)
                let va = ma.momx as f64 * ux + ma.momy as f64 * uy;
                let vb = mb.momx as f64 * ux + mb.momy as f64 * uy;
                if va - vb > 0.0 {
                    let e = 0.6;
                    let na = (va + vb) / 2.0 - e * (va - vb) / 2.0;
                    let nb = (va + vb) / 2.0 + e * (va - vb) / 2.0;
                    {
                        let m = w.mm(a);
                        m.momx += ((na - va) * ux) as Fixed;
                        m.momy += ((na - va) * uy) as Fixed;
                    }
                    {
                        let m = w.mm(b);
                        m.momx += ((nb - vb) * ux) as Fixed;
                        m.momy += ((nb - vb) * uy) as Fixed;
                    }
                    if va - vb > 4.0 * 65536.0 && self.karts[i].bump_cd == 0 {
                        w.sound_mobj("punch", a);
                        self.karts[i].bump_cd = 12;
                        self.karts[j].bump_cd = 12;
                        self.events.push(RaceEvent::Bump(i, j));
                    }
                }
            }
        }
    }

    fn thing_tics(&mut self, w: &mut World) {
        let n = w.mobjs.len();
        for id in 0..n {
            if !w.alive(id) {
                continue;
            }
            let role = w.m(id).role;
            w.mm(id).age += 1;
            match role {
                Role::Kart => {}
                Role::Rocket => {
                    let t = {
                        let m = w.mm(id);
                        m.timer -= 1;
                        m.timer
                    };
                    if t <= 0 {
                        w.explode_missile(id);
                        continue;
                    }
                    // seek
                    if let Some(tr) = w.m(id).tracer {
                        if w.alive(tr) {
                            let (mut tx, mut ty, tz) = (w.m(tr).x, w.m(tr).y, w.m(tr).z + 16 * FRACUNIT);
                            let (x, y, z, a) = (w.m(id).x, w.m(id).y, w.m(id).z, w.m(id).angle);
                            // target around a corner: follow the racing line toward it
                            if w.segment_blocked(x, y, tx, ty, z - 4 * FRACUNIT, z + 12 * FRACUNIT) {
                                if let Some((nx, ny, n)) = self.nav.look_ahead(x, y, 5) {
                                    if n > 0 {
                                        tx = nx;
                                        ty = ny;
                                    }
                                }
                            }
                            let want = point_to_angle(tx - x, ty - y);
                            let diff = angle_diff(a, want);
                            let turn = diff.clamp(-(ROCKET_TURN as i32), ROCKET_TURN as i32);
                            let na = a.wrapping_add(turn as u32);
                            let sp = approx_dist(w.m(id).momx, w.m(id).momy).max(ROCKET_SPEED);
                            let m = w.mm(id);
                            m.angle = na;
                            m.momx = fixed_mul(sp, fine_cosine(na));
                            m.momy = fixed_mul(sp, fine_sine(na));
                            m.momz = (tz - z).clamp(-2 * FRACUNIT, 2 * FRACUNIT);
                        }
                    }
                    if self.tic % 2 == 0 {
                        // smoke trail
                        let (x, y, z) = (w.m(id).x, w.m(id).y, w.m(id).z);
                        let sk = w.info.mobj("PUFF");
                        let p = w.spawn(x - w.m(id).momx, y - w.m(id).momy, z, sk, Role::Effect);
                        let ps = w.info.state("PUFF3");
                        w.set_state(p, ps);
                    }
                    w.xy_movement(id);
                    if w.alive(id) && w.m(id).role == Role::Rocket {
                        w.z_movement(id);
                    }
                    if w.alive(id) {
                        w.tick_state(id);
                    }
                }
                Role::Plasma => {
                    let t = {
                        let m = w.mm(id);
                        m.timer -= 1;
                        m.timer
                    };
                    if t <= 0 {
                        w.explode_missile(id);
                        continue;
                    }
                    w.xy_movement(id);
                    if w.alive(id) && w.m(id).role == Role::Plasma {
                        w.z_movement(id);
                    }
                    if w.alive(id) {
                        w.tick_state(id);
                    }
                }
                Role::Slick => {
                    let t = {
                        let m = w.mm(id);
                        m.timer -= 1;
                        m.timer
                    };
                    if t <= 0 {
                        w.remove(id);
                        continue;
                    }
                    // stay on the (moving) floor
                    let sec = w.sector_of(id);
                    let fz = w.level.sectors[sec].floorheight;
                    w.mm(id).z = fz;
                }
                Role::Pack => {
                    let sec = w.sector_of(id);
                    let fz = w.level.sectors[sec].floorheight;
                    let phase = (self.tic * 3 + id as i32 * 37) as u32;
                    let bob = fine_sine(phase.wrapping_mul(ANG1 * 2)) * 4;
                    let m = w.mm(id);
                    m.z = fz + 10 * FRACUNIT + bob;
                }
                Role::Effect => {
                    if w.m(id).momx != 0 || w.m(id).momy != 0 {
                        w.xy_movement(id);
                    }
                    if w.alive(id) && w.m(id).momz != 0 {
                        w.z_movement(id);
                    }
                    if w.alive(id) {
                        w.tick_state(id);
                    }
                }
                Role::Decor | Role::Barrel => {
                    // keep on (moving) floors
                    let m = w.m(id);
                    if m.flags & MF_NOGRAVITY == 0 {
                        let sec = w.sector_of(id);
                        let fz = w.level.sectors[sec].floorheight;
                        if w.m(id).z != fz && w.m(id).flags & MF_SPAWNCEILING == 0 {
                            w.mm(id).z = fz;
                        }
                    }
                    w.tick_state(id);
                }
                Role::Marker => {}
            }
        }
    }

    pub fn qualified(&self) -> bool {
        self.karts[0].place < QUALIFY_PLACES
    }
}
