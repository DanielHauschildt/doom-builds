//! Specials (chapter 08): neighbor heights, moving planes, line and sector
//! specials, animations, scrolling walls and the level timer.
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::mobj::*;
use super::tables::*;
use super::Game;

#[derive(Clone, Debug, Default)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

/// Results of moving a plane (§5.1).
pub const RES_OK: i32 = 0;
pub const RES_CRUSHED: i32 = 1;
pub const RES_PASTDEST: i32 = 2;

const MAX_ADJOINING_SECTORS: usize = 20;
const MAXLINEANIMS: usize = 64;

impl Game {
    // ---- neighbors (§0.2) ----

    /// getNextSector: the sector across a two-sided line, None otherwise.
    pub fn get_next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.lvl.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }

    fn sec_lines(&self, sec: usize) -> Vec<usize> {
        let s = &self.lvl.sectors[sec];
        self.lvl.sector_lines[s.lines_start..s.lines_start + s.linecount].to_vec()
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.lvl.sectors[sec].floorheight;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lvl.sectors[o].floorheight < floor {
                    floor = self.lvl.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lvl.sectors[o].floorheight > floor {
                    floor = self.lvl.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    /// The next higher floor with the overflow of the original height list.
    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut height = currentheight;
        let mut list: Vec<Fixed> = Vec::new();
        for l in self.sec_lines(sec) {
            let o = match self.get_next_sector(l, sec) {
                Some(o) => o,
                None => continue,
            };
            let f = self.lvl.sectors[o].floorheight;
            if f > height {
                let h = list.len();
                if h == MAX_ADJOINING_SECTORS + 1 {
                    height = f;
                } else if h == MAX_ADJOINING_SECTORS + 2 {
                    crate::fatal(&format!(
                        "Sector with more than 22 adjoining sectors. Vanilla will crash here"
                    ));
                }
                list.push(f);
            }
        }
        if list.is_empty() {
            if self.version == GameVersion::V12 {
                return 0;
            }
            return currentheight;
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = MAXINT;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lvl.sectors[o].ceilingheight < height {
                    height = self.lvl.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lvl.sectors[o].ceilingheight > height {
                    height = self.lvl.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lvl.sectors[o].lightlevel < min {
                    min = self.lvl.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    /// The next sector after `start` whose tag is `tag`, or -1.
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.lvl.numsectors {
            if self.lvl.sectors[i].tag == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    /// The sector has an attached mover (§0.3).
    #[inline]
    pub fn sector_busy(&self, sec: usize) -> bool {
        self.lvl.sectors[sec].specialdata.is_some()
    }

    // ---- moving a plane (§5.1) ----

    /// `which` 0 floor, 1 ceiling; direction -1 down, 1 up.
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, which: i32, direction: i32) -> i32 {
        let crunch = crush != 0;
        if which == 0 {
            let last = self.lvl.sectors[sec].floorheight;
            match direction {
                -1 => {
                    if last.wrapping_sub(speed) < dest {
                        self.lvl.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].floorheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return RES_PASTDEST;
                    }
                    self.lvl.sectors[sec].floorheight = last.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        self.lvl.sectors[sec].floorheight = last;
                        self.change_sector(sec, crunch);
                        return RES_CRUSHED;
                    }
                }
                1 => {
                    if last.wrapping_add(speed) > dest {
                        self.lvl.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].floorheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return RES_PASTDEST;
                    }
                    self.lvl.sectors[sec].floorheight = last.wrapping_add(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return RES_CRUSHED;
                        }
                        self.lvl.sectors[sec].floorheight = last;
                        self.change_sector(sec, crunch);
                        return RES_CRUSHED;
                    }
                }
                _ => {}
            }
        } else {
            let last = self.lvl.sectors[sec].ceilingheight;
            match direction {
                -1 => {
                    if last.wrapping_sub(speed) < dest {
                        self.lvl.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return RES_PASTDEST;
                    }
                    self.lvl.sectors[sec].ceilingheight = last.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return RES_CRUSHED;
                        }
                        self.lvl.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crunch);
                        return RES_CRUSHED;
                    }
                }
                1 => {
                    if last.wrapping_add(speed) > dest {
                        self.lvl.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return RES_PASTDEST;
                    }
                    self.lvl.sectors[sec].ceilingheight = last.wrapping_add(speed);
                    self.change_sector(sec, crunch);
                }
                _ => {}
            }
        }
        RES_OK
    }

    /// Run a mover or light thinker.
    pub fn run_special_thinker(&mut self, ti: usize) {
        match self.thinkers[ti].clone() {
            Thinker::Ceiling(c) => self.t_move_ceiling(ti, c),
            Thinker::Door(d) => self.t_vertical_door(ti, d),
            Thinker::Floor(f) => self.t_move_floor(ti, f),
            Thinker::Plat(p) => self.t_plat_raise(ti, p),
            Thinker::Flash(l) => self.t_light_flash(ti, l),
            Thinker::Strobe(l) => self.t_strobe_flash(ti, l),
            Thinker::Glow(l) => self.t_glow(ti, l),
            Thinker::Fire(l) => self.t_fire_flicker(ti, l),
            Thinker::Removed | Thinker::Mobj(_) => {}
        }
    }

    /// Writes a mover back unless it was removed during its turn.
    pub(crate) fn put_thinker(&mut self, ti: usize, t: Thinker) {
        if !matches!(self.thinkers[ti], Thinker::Removed) {
            self.thinkers[ti] = t;
        }
    }

    /// A mover ends: the sector loses its attached mover and the thinker is gone.
    pub(crate) fn end_mover(&mut self, ti: usize, sec: usize) {
        self.lvl.sectors[sec].specialdata = None;
        self.remove_thinker(ti);
    }

    // ---- crossing (§1.1) ----

    pub fn cross_special_line(&mut self, linenum: usize, side: i32, thing: MobjId) {
        let special = self.lvl.lines[linenum].special;
        let is_player = self.mobjs[thing].player.is_some();
        if self.version == GameVersion::V12 {
            if special > 98 && special != 104 {
                return;
            }
        } else if !is_player {
            match self.mobjs[thing].ty {
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT => return,
                _ => {}
            }
        }
        if !is_player {
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let tag = self.lvl.lines[linenum].tag;
        let l = Some(linenum);
        let mut once = true;
        match special {
            // once
            2 => { self.ev_do_door(l, tag, door::OPEN); }
            3 => { self.ev_do_door(l, tag, door::CLOSE); }
            4 => { self.ev_do_door(l, tag, door::NORMAL); }
            5 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR); }
            6 => { self.ev_do_ceiling(linenum, ceiling::FAST_CRUSH_AND_RAISE); }
            8 => { self.ev_build_stairs(linenum, false); }
            10 => { self.ev_do_plat(linenum, plat::DOWN_WAIT_UP_STAY, 0); }
            12 => self.ev_light_turn_on(linenum, 0),
            13 => self.ev_light_turn_on(linenum, 255),
            16 => { self.ev_do_door(l, tag, door::CLOSE30_THEN_OPEN); }
            17 => self.ev_start_light_strobing(linenum),
            19 => { self.ev_do_floor(l, tag, floor::LOWER_FLOOR); }
            22 => { self.ev_do_plat(linenum, plat::RAISE_TO_NEAREST_AND_CHANGE, 0); }
            25 => { self.ev_do_ceiling(linenum, ceiling::CRUSH_AND_RAISE); }
            30 => { self.ev_do_floor(l, tag, floor::RAISE_TO_TEXTURE); }
            35 => self.ev_light_turn_on(linenum, 35),
            36 => { self.ev_do_floor(l, tag, floor::TURBO_LOWER); }
            37 => { self.ev_do_floor(l, tag, floor::LOWER_AND_CHANGE); }
            38 => { self.ev_do_floor(l, tag, floor::LOWER_FLOOR_TO_LOWEST); }
            39 => { self.ev_teleport(linenum, side, thing); }
            40 => {
                self.ev_do_ceiling(linenum, ceiling::RAISE_TO_HIGHEST);
                self.ev_do_floor(l, tag, floor::LOWER_FLOOR_TO_LOWEST);
            }
            44 => { self.ev_do_ceiling(linenum, ceiling::LOWER_AND_CRUSH); }
            52 => {
                self.exit_level();
                once = false;
            }
            53 => { self.ev_do_plat(linenum, plat::PERPETUAL_RAISE, 0); }
            54 => self.ev_stop_plat(linenum),
            56 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_CRUSH); }
            57 => { self.ev_ceiling_crush_stop(linenum); }
            58 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_24); }
            59 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_24_AND_CHANGE); }
            104 => self.ev_turn_tag_lights_off(linenum),
            108 => { self.ev_do_door(l, tag, door::BLAZE_RAISE); }
            109 => { self.ev_do_door(l, tag, door::BLAZE_OPEN); }
            100 => { self.ev_build_stairs(linenum, true); }
            110 => { self.ev_do_door(l, tag, door::BLAZE_CLOSE); }
            119 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TO_NEAREST); }
            121 => { self.ev_do_plat(linenum, plat::BLAZE_DWUS, 0); }
            124 => {
                self.secret_exit_level();
                once = false;
            }
            125 => {
                once = false;
                if !is_player {
                    self.ev_teleport(linenum, side, thing);
                    self.lvl.lines[linenum].special = 0;
                }
            }
            130 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TURBO); }
            141 => { self.ev_do_ceiling(linenum, ceiling::SILENT_CRUSH_AND_RAISE); }
            _ => {
                once = false;
                match special {
                    // again
                    72 => { self.ev_do_ceiling(linenum, ceiling::LOWER_AND_CRUSH); }
                    73 => { self.ev_do_ceiling(linenum, ceiling::CRUSH_AND_RAISE); }
                    74 => { self.ev_ceiling_crush_stop(linenum); }
                    75 => { self.ev_do_door(l, tag, door::CLOSE); }
                    76 => { self.ev_do_door(l, tag, door::CLOSE30_THEN_OPEN); }
                    77 => { self.ev_do_ceiling(linenum, ceiling::FAST_CRUSH_AND_RAISE); }
                    79 => self.ev_light_turn_on(linenum, 35),
                    80 => self.ev_light_turn_on(linenum, 0),
                    81 => self.ev_light_turn_on(linenum, 255),
                    82 => { self.ev_do_floor(l, tag, floor::LOWER_FLOOR_TO_LOWEST); }
                    83 => { self.ev_do_floor(l, tag, floor::LOWER_FLOOR); }
                    84 => { self.ev_do_floor(l, tag, floor::LOWER_AND_CHANGE); }
                    86 => { self.ev_do_door(l, tag, door::OPEN); }
                    87 => { self.ev_do_plat(linenum, plat::PERPETUAL_RAISE, 0); }
                    88 => { self.ev_do_plat(linenum, plat::DOWN_WAIT_UP_STAY, 0); }
                    89 => self.ev_stop_plat(linenum),
                    90 => { self.ev_do_door(l, tag, door::NORMAL); }
                    91 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR); }
                    92 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_24); }
                    93 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_24_AND_CHANGE); }
                    94 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_CRUSH); }
                    95 => { self.ev_do_plat(linenum, plat::RAISE_TO_NEAREST_AND_CHANGE, 0); }
                    96 => { self.ev_do_floor(l, tag, floor::RAISE_TO_TEXTURE); }
                    97 => { self.ev_teleport(linenum, side, thing); }
                    98 => { self.ev_do_floor(l, tag, floor::TURBO_LOWER); }
                    105 => { self.ev_do_door(l, tag, door::BLAZE_RAISE); }
                    106 => { self.ev_do_door(l, tag, door::BLAZE_OPEN); }
                    107 => { self.ev_do_door(l, tag, door::BLAZE_CLOSE); }
                    120 => { self.ev_do_plat(linenum, plat::BLAZE_DWUS, 0); }
                    126 => {
                        if !is_player {
                            self.ev_teleport(linenum, side, thing);
                        }
                    }
                    128 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TO_NEAREST); }
                    129 => { self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TURBO); }
                    _ => {}
                }
            }
        }
        if once {
            self.lvl.lines[linenum].special = 0;
        }
    }

    // ---- shooting (§1.3) ----

    pub fn shoot_special_line(&mut self, thing: MobjId, linenum: usize) {
        let special = self.lvl.lines[linenum].special;
        if self.mobjs[thing].player.is_none() && special != 46 {
            return;
        }
        let tag = self.lvl.lines[linenum].tag;
        match special {
            24 => {
                self.ev_do_floor(Some(linenum), tag, floor::RAISE_FLOOR);
                self.change_switch_texture(linenum, false);
            }
            46 => {
                self.ev_do_door(Some(linenum), tag, door::OPEN);
                self.change_switch_texture(linenum, true);
            }
            47 => {
                self.ev_do_plat(linenum, plat::RAISE_TO_NEAREST_AND_CHANGE, 0);
                self.change_switch_texture(linenum, false);
            }
            _ => {}
        }
    }

    // ---- using (§1.2) ----

    pub fn use_special_line(&mut self, thing: MobjId, linenum: usize, side: i32) -> bool {
        let special = self.lvl.lines[linenum].special;
        if side != 0 {
            return special == 124;
        }
        if self.mobjs[thing].player.is_none() {
            if self.lvl.lines[linenum].flags & ML_SECRET != 0 {
                return false;
            }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
            }
        }
        let tag = self.lvl.lines[linenum].tag;
        let l = Some(linenum);
        // switch helper: change texture if started
        macro_rules! sw {
            ($started:expr, $again:expr) => {
                if $started {
                    self.change_switch_texture(linenum, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(linenum, thing),
            // switches, once
            7 => sw!(self.ev_build_stairs(linenum, false), false),
            9 => sw!(self.ev_do_donut(linenum), false),
            11 => {
                self.change_switch_texture(linenum, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(linenum, plat::RAISE_AND_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(linenum, plat::RAISE_AND_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TO_NEAREST), false),
            20 => sw!(self.ev_do_plat(linenum, plat::RAISE_TO_NEAREST_AND_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(linenum, plat::DOWN_WAIT_UP_STAY, 0), false),
            23 => sw!(self.ev_do_floor(l, tag, floor::LOWER_FLOOR_TO_LOWEST), false),
            29 => sw!(self.ev_do_door(l, tag, door::NORMAL), false),
            41 => sw!(self.ev_do_ceiling(linenum, ceiling::LOWER_TO_FLOOR), false),
            71 => sw!(self.ev_do_floor(l, tag, floor::TURBO_LOWER), false),
            49 => sw!(self.ev_do_ceiling(linenum, ceiling::CRUSH_AND_RAISE), false),
            50 => sw!(self.ev_do_door(l, tag, door::CLOSE), false),
            51 => {
                self.change_switch_texture(linenum, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR_CRUSH), false),
            101 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR), false),
            102 => sw!(self.ev_do_floor(l, tag, floor::LOWER_FLOOR), false),
            103 => sw!(self.ev_do_door(l, tag, door::OPEN), false),
            111 => sw!(self.ev_do_door(l, tag, door::BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(l, tag, door::BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(l, tag, door::BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(linenum, plat::BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(linenum, true), false),
            131 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(linenum, door::BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR_512), false),
            // buttons, again
            42 => sw!(self.ev_do_door(l, tag, door::CLOSE), true),
            43 => sw!(self.ev_do_ceiling(linenum, ceiling::LOWER_TO_FLOOR), true),
            45 => sw!(self.ev_do_floor(l, tag, floor::LOWER_FLOOR), true),
            60 => sw!(self.ev_do_floor(l, tag, floor::LOWER_FLOOR_TO_LOWEST), true),
            61 => sw!(self.ev_do_door(l, tag, door::OPEN), true),
            62 => sw!(self.ev_do_plat(linenum, plat::DOWN_WAIT_UP_STAY, 1), true),
            63 => sw!(self.ev_do_door(l, tag, door::NORMAL), true),
            64 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR), true),
            66 => sw!(self.ev_do_plat(linenum, plat::RAISE_AND_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(linenum, plat::RAISE_AND_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR_CRUSH), true),
            68 => sw!(self.ev_do_plat(linenum, plat::RAISE_TO_NEAREST_AND_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TO_NEAREST), true),
            70 => sw!(self.ev_do_floor(l, tag, floor::TURBO_LOWER), true),
            114 => sw!(self.ev_do_door(l, tag, door::BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(l, tag, door::BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(l, tag, door::BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(linenum, plat::BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(l, tag, floor::RAISE_FLOOR_TURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(linenum, door::BLAZE_OPEN, thing), true),
            138 => {
                self.ev_light_turn_on(linenum, 255);
                self.change_switch_texture(linenum, true);
            }
            139 => {
                self.ev_light_turn_on(linenum, 35);
                self.change_switch_texture(linenum, true);
            }
            _ => {}
        }
        true
    }

    // ---- standing in a special sector (§3.2) ----

    pub fn player_in_special_sector(&mut self, player: usize) {
        let mo = match self.players[player].mo {
            Some(m) => m,
            None => return,
        };
        let sec = self.lvl.subsectors[self.mobjs[mo].subsector].sector;
        if self.mobjs[mo].z != self.lvl.sectors[sec].floorheight {
            return;
        }
        let special = self.lvl.sectors[sec].special;
        let tick32 = self.leveltime & 0x1f == 0;
        match special {
            0 => {}
            5 | 7 => {
                if self.players[player].powers[PW_IRONFEET] == 0 && tick32 {
                    self.damage_mobj(mo, None, None, if special == 5 { 10 } else { 5 });
                }
            }
            4 | 16 => {
                if self.players[player].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if tick32 {
                        self.damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                self.players[player].secretcount += 1;
                self.lvl.sectors[sec].special = 0;
            }
            11 => {
                self.players[player].cheats &= !CF_GODMODE;
                if tick32 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[player].health <= 10 {
                    self.exit_level();
                }
            }
            _ => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }

    // ---- end of the tic (§1 step 3, §11) ----

    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        self.ensure_translations();
        for a in 0..self.anims.len() {
            let an = self.anims[a].clone();
            for i in an.basepic..an.basepic + an.numpics {
                let pic = an.basepic + ((self.leveltime / an.speed + i) % an.numpics);
                if an.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.scrollers.len() {
            let l = self.scrollers[k];
            if self.lvl.lines[l].special == 48 {
                let s = self.lvl.lines[l].sidenum[0];
                if s >= 0 {
                    let side = &mut self.lvl.sides[s as usize];
                    side.textureoffset = side.textureoffset.wrapping_add(FRACUNIT);
                }
            }
        }
        self.update_buttons();
    }

    /// Identity translation tables, if not made yet.
    pub fn ensure_translations(&mut self) {
        let nt = self.tex.textures.len() + 1;
        if self.texturetranslation.len() < nt {
            self.texturetranslation = (0..nt as i32).collect();
        }
        let nf = self.tex.numflats + 1;
        if self.flattranslation.len() < nf {
            self.flattranslation = (0..nf as i32).collect();
        }
    }

    // ---- start of the program ----

    pub fn init_picanims(&mut self) {
        self.anims.clear();
        for &(istexture, start, end, speed) in ANIMDEFS.iter() {
            let (picnum, basepic) = if istexture {
                if self.tex.check_texture(start).is_none() {
                    continue;
                }
                (self.tex.texture_num(end), self.tex.texture_num(start))
            } else {
                if self.wad.check_num(start).is_none() {
                    continue;
                }
                (self.tex.flat_num(&self.wad, end), self.tex.flat_num(&self.wad, start))
            };
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end));
            }
            self.anims.push(Anim { istexture, picnum, basepic, numpics, speed });
        }
        self.ensure_translations();
    }

    // ---- start of a level (§12) ----

    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        }
        for s in 0..self.lvl.numsectors {
            match self.lvl.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, FASTDARK, false),
                3 => self.spawn_strobe_flash(s, SLOWDARK, false),
                4 => {
                    self.spawn_strobe_flash(s, FASTDARK, false);
                    self.lvl.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, SLOWDARK, true),
                13 => self.spawn_strobe_flash(s, FASTDARK, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => {
                    if self.version != GameVersion::V12 {
                        self.spawn_fire_flicker(s);
                    }
                }
                _ => {}
            }
        }
        self.scrollers.clear();
        let limit = if self.version == GameVersion::V12 { 66 } else { MAXLINEANIMS };
        for i in 0..self.lvl.lines.len() {
            if self.lvl.lines[i].special == 48 {
                if self.scrollers.len() >= limit {
                    crate::fatal(&format!("Too many scrolling wall linedefs! (Vanilla limit is {})", limit));
                }
                self.scrollers.push(i);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [SwitchButton::default(); 16];
    }
}

pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;
