//! Chapter 08 — OWNER: agent A. Sectors and specials.
//! Submodules: plane movement and doors, floors (and stairs, donut), ceilings, lifts, lights, switches, teleports.
use super::*;
use crate::defs::*;
use crate::level::*;
use crate::wad::fatal;

pub mod ceilings;
pub mod doors;
pub mod floors;
pub mod lights;
pub mod plats;
pub mod switches;
pub mod telept;

pub use ceilings::*;
pub use doors::*;
pub use floors::*;
pub use lights::*;
pub use plats::*;
pub use switches::*;

pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;

/// An animated texture or flat cycle (ch08 §11.1).
#[derive(Clone, Debug, Default)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

/// Wall part of a switch: 0 top, 1 middle, 2 bottom.
#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    /// sector whose middle the sound comes from (None for a free place)
    pub soundorg: Option<usize>,
}

/// State of chapter 08 kept for a level or the game: switch list, animations, buttons, active ceilings/lifts, level timer.
#[derive(Clone, Debug, Default)]
pub struct SpecState {
    /// animated textures: texture number -> texture number to draw (read by the renderer)
    pub texturetranslation: Vec<i32>,
    /// animated flats: flat number -> flat number to draw (read by the renderer)
    pub flattranslation: Vec<i32>,
    /// switch textures in pairs (off, on), in the order of the file
    pub switchlist: Vec<i32>,
    pub anims: Vec<Anim>,
    /// texture heights (fixed point), for "raise by shortest texture"
    pub textureheight: Vec<Fixed>,
    /// listed ceilings (thinker indices)
    pub activeceilings: [Option<usize>; MAXCEILINGS],
    /// listed lifts (thinker indices)
    pub activeplats: [Option<usize>; MAXPLATS],
    /// switches that return
    pub buttonlist: [Button; MAXBUTTONS],
    /// lines with special 48
    pub linespeciallist: Vec<usize>,
    pub level_timer: bool,
    pub level_time_count: i32,
    /// squeeze check (ch05 §12): the movement crushes / something doesn't fit
    pub crushchange: bool,
    pub nofit: bool,
}

// ---------------------------------------------------------------- helpers (§0.2)

/// Next tagged sector after `start` (-1 to begin), or -1.
pub fn find_sector_from_line_tag(w: &World, line: usize, start: i32) -> i32 {
    let tag = w.level.lines[line].tag;
    let mut i = (start + 1).max(0) as usize;
    while i < w.level.sectors.len() {
        if w.level.sectors[i].tag == tag {
            return i as i32;
        }
        i += 1;
    }
    -1
}

/// Tagged sectors of a line, in map order (for rules that don't skip by the found sector).
pub fn tagged_sectors(w: &World, line: usize) -> Vec<usize> {
    let tag = w.level.lines[line].tag;
    (0..w.level.sectors.len()).filter(|&i| w.level.sectors[i].tag == tag).collect()
}

/// The neighbor of `sec` across line `li` (§0.1).
pub fn get_next_sector(w: &World, li: usize, sec: usize) -> Option<usize> {
    let l = &w.level.lines[li];
    if l.flags & ML_TWOSIDED == 0 {
        return None;
    }
    if l.frontsector == sec {
        return l.backsector;
    }
    Some(l.frontsector)
}

fn neighbors(w: &World, sec: usize) -> Vec<usize> {
    w.level.sector_lines(sec).iter().filter_map(|&li| get_next_sector(w, li, sec)).collect()
}

pub fn find_lowest_floor_surrounding(w: &World, sec: usize) -> Fixed {
    let mut floor = w.level.sectors[sec].floorheight;
    for o in neighbors(w, sec) {
        if w.level.sectors[o].floorheight < floor {
            floor = w.level.sectors[o].floorheight;
        }
    }
    floor
}

pub fn find_highest_floor_surrounding(w: &World, sec: usize) -> Fixed {
    let mut floor = -500 * FRACUNIT;
    for o in neighbors(w, sec) {
        if w.level.sectors[o].floorheight > floor {
            floor = w.level.sectors[o].floorheight;
        }
    }
    floor
}

/// Next higher floor (§0.2, decision #9).
pub fn find_next_highest_floor(w: &World, sec: usize, currentheight: Fixed) -> Fixed {
    let mut height = currentheight;
    let mut list: Vec<Fixed> = Vec::new();
    for o in neighbors(w, sec) {
        let f = w.level.sectors[o].floorheight;
        if f > height {
            if list.len() == 21 {
                height = f;
            } else if list.len() == 22 {
                fatal("Sector with more than 22 adjoining sectors. Vanilla will crash here");
            }
            list.push(f);
        }
    }
    if list.is_empty() {
        return if w.opts.version == GameVersion::V1_2 { 0 } else { currentheight };
    }
    *list.iter().min().unwrap()
}

pub fn find_lowest_ceiling_surrounding(w: &World, sec: usize) -> Fixed {
    let mut height = i32::MAX;
    for o in neighbors(w, sec) {
        if w.level.sectors[o].ceilingheight < height {
            height = w.level.sectors[o].ceilingheight;
        }
    }
    height
}

pub fn find_highest_ceiling_surrounding(w: &World, sec: usize) -> Fixed {
    let mut height = 0;
    for o in neighbors(w, sec) {
        if w.level.sectors[o].ceilingheight > height {
            height = w.level.sectors[o].ceilingheight;
        }
    }
    height
}

pub fn find_min_surrounding_light(w: &World, sec: usize, max: i32) -> i32 {
    let mut min = max;
    for o in neighbors(w, sec) {
        if w.level.sectors[o].lightlevel < min {
            min = w.level.sectors[o].lightlevel;
        }
    }
    min
}

// ---------------------------------------------------------------- moving a plane (§5.1)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

/// Move a floor (`ceiling` false) or ceiling of a sector one step (§5.1).
pub fn move_plane(w: &mut World, sector: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
    let crunch = crush != 0;
    let get = |w: &World| {
        if ceiling { w.level.sectors[sector].ceilingheight } else { w.level.sectors[sector].floorheight }
    };
    let set = |w: &mut World, h: Fixed| {
        if ceiling {
            w.level.sectors[sector].ceilingheight = h;
        } else {
            w.level.sectors[sector].floorheight = h;
        }
    };
    let lastpos = get(w);
    match direction {
        -1 => {
            if lastpos.wrapping_sub(speed) < dest {
                set(w, dest);
                if map::change_sector(w, sector, crunch) {
                    set(w, lastpos);
                    map::change_sector(w, sector, crunch);
                }
                return MoveResult::PastDest;
            }
            set(w, lastpos.wrapping_sub(speed));
            if map::change_sector(w, sector, crunch) {
                // floor down: always back; ceiling down: stays if crushing is exactly 1
                if ceiling && crush == 1 {
                    return MoveResult::Crushed;
                }
                set(w, lastpos);
                map::change_sector(w, sector, crunch);
                return MoveResult::Crushed;
            }
        }
        1 => {
            if lastpos.wrapping_add(speed) > dest {
                set(w, dest);
                if map::change_sector(w, sector, crunch) {
                    set(w, lastpos);
                    map::change_sector(w, sector, crunch);
                }
                return MoveResult::PastDest;
            }
            set(w, lastpos.wrapping_add(speed));
            if map::change_sector(w, sector, crunch) && !ceiling {
                if crush == 1 {
                    return MoveResult::Crushed;
                }
                set(w, lastpos);
                map::change_sector(w, sector, crunch);
                return MoveResult::Crushed;
            }
        }
        _ => {}
    }
    MoveResult::Ok
}

// ---------------------------------------------------------------- level start, tic

/// Prepare switch and animation lists once at program start (needs texture/flat numbers).
pub fn init_spec_lists(w: &mut World, assets: &crate::assets::Assets) {
    let numtextures = assets.textures.len();
    w.specs.texturetranslation = (0..=numtextures as i32).collect();
    w.specs.flattranslation = (0..=assets.numflats as i32).collect();
    w.specs.textureheight = assets.textures.iter().map(|t| t.height.wrapping_shl(FRACBITS as u32)).collect();
    // switches (§10, decision #10)
    let episode = match w.opts.mode {
        GameMode::Shareware => 1,
        GameMode::Registered | GameMode::Retail => 2,
        GameMode::Commercial => 3,
    };
    w.specs.switchlist.clear();
    for s in &w.info.switches {
        if s.game <= episode {
            w.specs.switchlist.push(assets.texture_num_for_name(s.off.as_bytes()));
            w.specs.switchlist.push(assets.texture_num_for_name(s.on.as_bytes()));
        }
    }
    // animations (§11.1)
    w.specs.anims.clear();
    for a in &w.info.anims {
        let (picnum, basepic);
        if a.is_texture {
            if assets.check_texture(a.first.as_bytes()).is_none() {
                continue;
            }
            picnum = assets.texture_num_for_name(a.last.as_bytes());
            basepic = assets.texture_num_for_name(a.first.as_bytes());
        } else {
            let k = crate::wad::name_key(a.first.as_bytes());
            if !assets.lump_names.iter().any(|n| *n == k) {
                continue;
            }
            picnum = assets.flat_num_for_name(a.last.as_bytes());
            basepic = assets.flat_num_for_name(a.first.as_bytes());
        }
        let numpics = picnum - basepic + 1;
        if numpics < 2 {
            fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", a.first, a.last));
        }
        w.specs.anims.push(Anim { istexture: a.is_texture, picnum, basepic, numpics, speed: a.speed });
    }
}

/// Start sector and line specials of a new level (ch03 §3 step 10, ch08 §12).
pub fn spawn_specials(w: &mut World) {
    // 1. level timer
    w.specs.level_timer = false;
    if w.opts.deathmatch != 0 && w.opts.timelimit > 0 {
        w.specs.level_timer = true;
        w.specs.level_time_count = w.opts.timelimit.wrapping_mul(60 * 35);
    }
    // 2. sectors
    for s in 0..w.level.sectors.len() {
        match w.level.sectors[s].special {
            0 => {}
            1 => spawn_light_flash(w, s),
            2 => spawn_strobe_flash(w, s, FASTDARK, false),
            3 => spawn_strobe_flash(w, s, SLOWDARK, false),
            4 => {
                spawn_strobe_flash(w, s, FASTDARK, false);
                w.level.sectors[s].special = 4;
            }
            8 => spawn_glowing_light(w, s),
            9 => w.totalsecret += 1,
            10 => spawn_door_close_in_30(w, s),
            12 => spawn_strobe_flash(w, s, SLOWDARK, true),
            13 => spawn_strobe_flash(w, s, FASTDARK, true),
            14 => spawn_door_raise_in_5_mins(w, s),
            17 => {
                if w.opts.version != GameVersion::V1_2 {
                    spawn_fire_flicker(w, s);
                }
            }
            _ => {}
        }
    }
    // 3. scrolling walls
    w.specs.linespeciallist.clear();
    let limit = if w.opts.version == GameVersion::V1_2 { 66 } else { 64 };
    for i in 0..w.level.lines.len() {
        if w.level.lines[i].special == 48 {
            if w.specs.linespeciallist.len() >= limit {
                fatal("Too many scrolling wall linedefs");
            }
            w.specs.linespeciallist.push(i);
        }
    }
    // 4. lists
    w.specs.activeceilings = [None; MAXCEILINGS];
    w.specs.activeplats = [None; MAXPLATS];
    w.specs.buttonlist = [Button::default(); MAXBUTTONS];
}

/// The turn of the mover at `thinkers[idx]`.
pub fn run_mover(w: &mut World, idx: usize) {
    match w.thinkers[idx].clone() {
        Thinker::Door(d) => doors::t_vertical_door(w, idx, d),
        Thinker::Floor(f) => floors::t_move_floor(w, idx, f),
        Thinker::Ceiling(c) => {
            if !c.paused {
                ceilings::t_move_ceiling(w, idx, c)
            }
        }
        Thinker::Plat(p) => {
            if !p.paused {
                plats::t_plat_raise(w, idx, p)
            }
        }
        Thinker::Flash(f) => lights::t_light_flash(w, idx, f),
        Thinker::Strobe(s) => lights::t_strobe_flash(w, idx, s),
        Thinker::Glow(g) => lights::t_glow(w, idx, g),
        Thinker::Fire(f) => lights::t_fire_flicker(w, idx, f),
        Thinker::Mobj(_) | Thinker::Removed => {}
    }
}

/// Write a mover back after its turn, unless it ended.
pub(crate) fn store(w: &mut World, idx: usize, t: Thinker) {
    if !matches!(w.thinkers[idx], Thinker::Removed) {
        w.thinkers[idx] = t;
    }
}

/// A door, floor, ceiling or lift ends: the sector loses its attached mover and the mover is gone.
pub(crate) fn end_mover(w: &mut World, idx: usize, sector: usize) {
    w.level.sectors[sector].specialdata = None;
    w.remove_thinker(idx);
}

/// Level timer, animated textures/flats, scrolling walls, switches that return (ch04 §1.1 step 3).
pub fn update_specials(w: &mut World) {
    // level timer
    if w.specs.level_timer {
        w.specs.level_time_count = w.specs.level_time_count.wrapping_sub(1);
        if w.specs.level_time_count == 0 {
            w.exit_request = Some(false);
        }
    }
    // animations
    let lt = w.leveltime;
    for k in 0..w.specs.anims.len() {
        let a = w.specs.anims[k].clone();
        for i in a.basepic..a.basepic + a.numpics {
            let pic = a.basepic + (lt / a.speed + i) % a.numpics;
            let tab = if a.istexture { &mut w.specs.texturetranslation } else { &mut w.specs.flattranslation };
            if i >= 0 && (i as usize) < tab.len() {
                tab[i as usize] = pic;
            }
        }
    }
    // scrolling walls
    for k in 0..w.specs.linespeciallist.len() {
        let li = w.specs.linespeciallist[k];
        if w.level.lines[li].special == 48 {
            let s = w.level.lines[li].sidenum[0] as usize;
            w.level.sides[s].textureoffset = w.level.sides[s].textureoffset.wrapping_add(FRACUNIT);
        }
    }
    // switches that return
    switches::update_buttons(w);
}

// ---------------------------------------------------------------- lines

fn is_player(w: &World, thing: MobjId) -> bool {
    w.mobjs[thing].player.is_some()
}

/// Crossing a special line (ch08 §1.1). `side` as in the original (0 front, 1 back).
pub fn cross_special_line(w: &mut World, line: usize, side: i32, thing: MobjId) {
    let special = w.level.lines[line].special;
    let player = is_player(w, thing);
    if w.opts.version == GameVersion::V1_2 {
        if special > 98 && special != 104 {
            return;
        }
    } else if !player {
        match w.mobjs[thing].typ {
            MT_ROCKET | MT_PLASMA_SHOT | MT_BFG_SHOT | MT_IMP_SHOT | MT_CACODEMON_SHOT | MT_BARON_SHOT => return,
            _ => {}
        }
    }
    if !player && !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
        return;
    }
    let once = |w: &mut World| w.level.lines[line].special = 0;
    match special {
        // once
        2 => { ev_do_door(w, line, DOOR_OPEN); once(w) }
        3 => { ev_do_door(w, line, DOOR_CLOSE); once(w) }
        4 => { ev_do_door(w, line, DOOR_NORMAL); once(w) }
        5 => { ev_do_floor(w, line, FLOOR_RAISE); once(w) }
        6 => { ev_do_ceiling(w, line, CEIL_FAST_CRUSH_AND_RAISE); once(w) }
        8 => { ev_build_stairs(w, line, false); once(w) }
        10 => { ev_do_plat(w, line, PLAT_DOWN_WAIT_UP_STAY, 0); once(w) }
        12 => { ev_light_turn_on(w, line, 0); once(w) }
        13 => { ev_light_turn_on(w, line, 255); once(w) }
        16 => { ev_do_door(w, line, DOOR_CLOSE30_THEN_OPEN); once(w) }
        17 => { ev_start_light_strobing(w, line); once(w) }
        19 => { ev_do_floor(w, line, FLOOR_LOWER); once(w) }
        22 => { ev_do_plat(w, line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); once(w) }
        25 => { ev_do_ceiling(w, line, CEIL_CRUSH_AND_RAISE); once(w) }
        30 => { ev_do_floor(w, line, FLOOR_RAISE_TO_TEXTURE); once(w) }
        35 => { ev_light_turn_on(w, line, 35); once(w) }
        36 => { ev_do_floor(w, line, FLOOR_TURBO_LOWER); once(w) }
        37 => { ev_do_floor(w, line, FLOOR_LOWER_AND_CHANGE); once(w) }
        38 => { ev_do_floor(w, line, FLOOR_LOWER_TO_LOWEST); once(w) }
        39 => { telept::ev_teleport(w, line, side, thing); once(w) }
        40 => {
            ev_do_ceiling(w, line, CEIL_RAISE_TO_HIGHEST);
            ev_do_floor(w, line, FLOOR_LOWER_TO_LOWEST);
            once(w)
        }
        44 => { ev_do_ceiling(w, line, CEIL_LOWER_AND_CRUSH); once(w) }
        52 => w.exit_request = Some(false),
        53 => { ev_do_plat(w, line, PLAT_PERPETUAL_RAISE, 0); once(w) }
        54 => { ev_stop_plat(w, line); once(w) }
        56 => { ev_do_floor(w, line, FLOOR_RAISE_CRUSH); once(w) }
        57 => { ev_ceiling_crush_stop(w, line); once(w) }
        58 => { ev_do_floor(w, line, FLOOR_RAISE_24); once(w) }
        59 => { ev_do_floor(w, line, FLOOR_RAISE_24_AND_CHANGE); once(w) }
        104 => { ev_turn_tag_lights_off(w, line); once(w) }
        108 => { ev_do_door(w, line, DOOR_BLAZE_RAISE); once(w) }
        109 => { ev_do_door(w, line, DOOR_BLAZE_OPEN); once(w) }
        100 => { ev_build_stairs(w, line, true); once(w) }
        110 => { ev_do_door(w, line, DOOR_BLAZE_CLOSE); once(w) }
        119 => { ev_do_floor(w, line, FLOOR_RAISE_TO_NEAREST); once(w) }
        121 => { ev_do_plat(w, line, PLAT_BLAZE_DWUS, 0); once(w) }
        124 => w.exit_request = Some(true),
        125 => {
            if !player {
                telept::ev_teleport(w, line, side, thing);
                once(w)
            }
        }
        130 => { ev_do_floor(w, line, FLOOR_RAISE_TURBO); once(w) }
        141 => { ev_do_ceiling(w, line, CEIL_SILENT_CRUSH_AND_RAISE); once(w) }
        // again
        72 => { ev_do_ceiling(w, line, CEIL_LOWER_AND_CRUSH); }
        73 => { ev_do_ceiling(w, line, CEIL_CRUSH_AND_RAISE); }
        74 => { ev_ceiling_crush_stop(w, line); }
        75 => { ev_do_door(w, line, DOOR_CLOSE); }
        76 => { ev_do_door(w, line, DOOR_CLOSE30_THEN_OPEN); }
        77 => { ev_do_ceiling(w, line, CEIL_FAST_CRUSH_AND_RAISE); }
        79 => ev_light_turn_on(w, line, 35),
        80 => ev_light_turn_on(w, line, 0),
        81 => ev_light_turn_on(w, line, 255),
        82 => { ev_do_floor(w, line, FLOOR_LOWER_TO_LOWEST); }
        83 => { ev_do_floor(w, line, FLOOR_LOWER); }
        84 => { ev_do_floor(w, line, FLOOR_LOWER_AND_CHANGE); }
        86 => { ev_do_door(w, line, DOOR_OPEN); }
        87 => { ev_do_plat(w, line, PLAT_PERPETUAL_RAISE, 0); }
        88 => { ev_do_plat(w, line, PLAT_DOWN_WAIT_UP_STAY, 0); }
        89 => ev_stop_plat(w, line),
        90 => { ev_do_door(w, line, DOOR_NORMAL); }
        91 => { ev_do_floor(w, line, FLOOR_RAISE); }
        92 => { ev_do_floor(w, line, FLOOR_RAISE_24); }
        93 => { ev_do_floor(w, line, FLOOR_RAISE_24_AND_CHANGE); }
        94 => { ev_do_floor(w, line, FLOOR_RAISE_CRUSH); }
        95 => { ev_do_plat(w, line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); }
        96 => { ev_do_floor(w, line, FLOOR_RAISE_TO_TEXTURE); }
        97 => { telept::ev_teleport(w, line, side, thing); }
        98 => { ev_do_floor(w, line, FLOOR_TURBO_LOWER); }
        105 => { ev_do_door(w, line, DOOR_BLAZE_RAISE); }
        106 => { ev_do_door(w, line, DOOR_BLAZE_OPEN); }
        107 => { ev_do_door(w, line, DOOR_BLAZE_CLOSE); }
        120 => { ev_do_plat(w, line, PLAT_BLAZE_DWUS, 0); }
        126 => {
            if !player {
                telept::ev_teleport(w, line, side, thing);
            }
        }
        128 => { ev_do_floor(w, line, FLOOR_RAISE_TO_NEAREST); }
        129 => { ev_do_floor(w, line, FLOOR_RAISE_TURBO); }
        _ => {}
    }
}

/// Using a special line (ch08 §1.2). Returns whether it was used.
pub fn use_special_line(w: &mut World, thing: MobjId, line: usize, side: i32) -> bool {
    let special = w.level.lines[line].special;
    if side != 0 && special != 124 {
        return false;
    }
    if !is_player(w, thing) {
        if w.level.lines[line].flags & ML_SECRET != 0 {
            return false;
        }
        if !matches!(special, 1 | 32 | 33 | 34) {
            return false;
        }
    }
    macro_rules! sw {
        ($cond:expr, $again:expr) => {
            if $cond {
                change_switch_texture(w, line, $again);
            }
        };
    }
    match special {
        1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => ev_vertical_door(w, line, thing),
        // switches
        7 => sw!(ev_build_stairs(w, line, false), false),
        9 => sw!(ev_do_donut(w, line), false),
        11 => {
            change_switch_texture(w, line, false);
            w.exit_request = Some(false);
        }
        14 => sw!(ev_do_plat(w, line, PLAT_RAISE_AND_CHANGE, 32), false),
        15 => sw!(ev_do_plat(w, line, PLAT_RAISE_AND_CHANGE, 24), false),
        18 => sw!(ev_do_floor(w, line, FLOOR_RAISE_TO_NEAREST), false),
        20 => sw!(ev_do_plat(w, line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), false),
        21 => sw!(ev_do_plat(w, line, PLAT_DOWN_WAIT_UP_STAY, 0), false),
        23 => sw!(ev_do_floor(w, line, FLOOR_LOWER_TO_LOWEST), false),
        29 => sw!(ev_do_door(w, line, DOOR_NORMAL), false),
        41 => sw!(ev_do_ceiling(w, line, CEIL_LOWER_TO_FLOOR), false),
        71 => sw!(ev_do_floor(w, line, FLOOR_TURBO_LOWER), false),
        49 => sw!(ev_do_ceiling(w, line, CEIL_CRUSH_AND_RAISE), false),
        50 => sw!(ev_do_door(w, line, DOOR_CLOSE), false),
        51 => {
            change_switch_texture(w, line, false);
            w.exit_request = Some(true);
        }
        55 => sw!(ev_do_floor(w, line, FLOOR_RAISE_CRUSH), false),
        101 => sw!(ev_do_floor(w, line, FLOOR_RAISE), false),
        102 => sw!(ev_do_floor(w, line, FLOOR_LOWER), false),
        103 => sw!(ev_do_door(w, line, DOOR_OPEN), false),
        111 => sw!(ev_do_door(w, line, DOOR_BLAZE_RAISE), false),
        112 => sw!(ev_do_door(w, line, DOOR_BLAZE_OPEN), false),
        113 => sw!(ev_do_door(w, line, DOOR_BLAZE_CLOSE), false),
        122 => sw!(ev_do_plat(w, line, PLAT_BLAZE_DWUS, 0), false),
        127 => sw!(ev_build_stairs(w, line, true), false),
        131 => sw!(ev_do_floor(w, line, FLOOR_RAISE_TURBO), false),
        133 | 135 | 137 => sw!(ev_do_locked_door(w, line, DOOR_BLAZE_OPEN, thing), false),
        140 => sw!(ev_do_floor(w, line, FLOOR_RAISE_512), false),
        // buttons
        42 => sw!(ev_do_door(w, line, DOOR_CLOSE), true),
        43 => sw!(ev_do_ceiling(w, line, CEIL_LOWER_TO_FLOOR), true),
        45 => sw!(ev_do_floor(w, line, FLOOR_LOWER), true),
        60 => sw!(ev_do_floor(w, line, FLOOR_LOWER_TO_LOWEST), true),
        61 => sw!(ev_do_door(w, line, DOOR_OPEN), true),
        62 => sw!(ev_do_plat(w, line, PLAT_DOWN_WAIT_UP_STAY, 1), true),
        63 => sw!(ev_do_door(w, line, DOOR_NORMAL), true),
        64 => sw!(ev_do_floor(w, line, FLOOR_RAISE), true),
        66 => sw!(ev_do_plat(w, line, PLAT_RAISE_AND_CHANGE, 24), true),
        67 => sw!(ev_do_plat(w, line, PLAT_RAISE_AND_CHANGE, 32), true),
        65 => sw!(ev_do_floor(w, line, FLOOR_RAISE_CRUSH), true),
        68 => sw!(ev_do_plat(w, line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), true),
        69 => sw!(ev_do_floor(w, line, FLOOR_RAISE_TO_NEAREST), true),
        70 => sw!(ev_do_floor(w, line, FLOOR_TURBO_LOWER), true),
        99 | 134 | 136 => sw!(ev_do_locked_door(w, line, DOOR_BLAZE_OPEN, thing), true),
        114 => sw!(ev_do_door(w, line, DOOR_BLAZE_RAISE), true),
        115 => sw!(ev_do_door(w, line, DOOR_BLAZE_OPEN), true),
        116 => sw!(ev_do_door(w, line, DOOR_BLAZE_CLOSE), true),
        123 => sw!(ev_do_plat(w, line, PLAT_BLAZE_DWUS, 0), true),
        132 => sw!(ev_do_floor(w, line, FLOOR_RAISE_TURBO), true),
        138 => {
            ev_light_turn_on(w, line, 255);
            change_switch_texture(w, line, true);
        }
        139 => {
            ev_light_turn_on(w, line, 35);
            change_switch_texture(w, line, true);
        }
        _ => {}
    }
    true
}

/// Shooting a special line (ch08 §1.3).
pub fn shoot_special_line(w: &mut World, thing: MobjId, line: usize) {
    let special = w.level.lines[line].special;
    if !is_player(w, thing) && special != 46 {
        return;
    }
    match special {
        24 => {
            ev_do_floor(w, line, FLOOR_RAISE);
            change_switch_texture(w, line, false);
        }
        46 => {
            ev_do_door(w, line, DOOR_OPEN);
            change_switch_texture(w, line, true);
        }
        47 => {
            ev_do_plat(w, line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
            change_switch_texture(w, line, false);
        }
        _ => {}
    }
}

/// Standing in a special sector (ch08 §3.2), for the player's body.
pub fn player_in_special_sector(w: &mut World, player: usize) {
    let Some(mo) = w.players[player].mo else { return };
    let sec = maputl::mobj_sector(w, mo);
    let special = w.level.sectors[sec].special;
    if special == 0 {
        return;
    }
    if w.mobjs[mo].z != w.level.sectors[sec].floorheight {
        return;
    }
    let tic32 = w.leveltime & 0x1f == 0;
    match special {
        5 | 7 => {
            if w.players[player].powers[PW_IRONFEET] == 0 && tic32 {
                inter::damage_mobj(w, mo, None, None, if special == 5 { 10 } else { 5 });
            }
        }
        4 | 16 => {
            if w.players[player].powers[PW_IRONFEET] == 0 || w.p_random() < 5 {
                if tic32 {
                    inter::damage_mobj(w, mo, None, None, 20);
                }
            }
        }
        9 => {
            w.players[player].secretcount += 1;
            w.level.sectors[sec].special = 0;
        }
        11 => {
            w.players[player].cheats &= !CF_GODMODE;
            if tic32 {
                inter::damage_mobj(w, mo, None, None, 20);
            }
            if w.players[player].health <= 10 {
                w.exit_request = Some(false);
            }
        }
        _ => fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
    }
}

#[cfg(test)]
mod tests;

/// What the death of a last boss or of the last Commander Keen does (ch06 §7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossSpecial {
    FloorLowerToLowest,
    FloorRaiseToTexture,
    DoorBlazeOpen,
    DoorOpen,
}

/// Start the movers of a last boss on the sectors with `tag`, as the line rules would for a line with that tag.
pub fn boss_special(w: &mut World, tag: i32, kind: BossSpecial) {
    let mut junk = w.level.lines[0].clone();
    junk.tag = tag;
    w.level.lines.push(junk);
    let li = w.level.lines.len() - 1;
    match kind {
        BossSpecial::FloorLowerToLowest => {
            floors::ev_do_floor(w, li, floors::FLOOR_LOWER_TO_LOWEST);
        }
        BossSpecial::FloorRaiseToTexture => {
            floors::ev_do_floor(w, li, floors::FLOOR_RAISE_TO_TEXTURE);
        }
        BossSpecial::DoorBlazeOpen => {
            doors::ev_do_door(w, li, doors::DOOR_BLAZE_OPEN);
        }
        BossSpecial::DoorOpen => {
            doors::ev_do_door(w, li, doors::DOOR_OPEN);
        }
    }
    w.level.lines.pop();
}

pub use ceilings::add_active_ceiling;
pub use plats::add_active_plat;

/// Empty the lists of active ceilings and lifts (loading a saved game).
pub fn clear_active_lists(w: &mut World) {
    w.specs.activeceilings = [None; MAXCEILINGS];
    w.specs.activeplats = [None; MAXPLATS];
}
