//! Sectors, movers and line specials (chapter 08).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FloorType {
    LowerFloor = 0,
    LowerFloorToLowest = 1,
    TurboLower = 2,
    RaiseFloor = 3,
    RaiseFloorToNearest = 4,
    RaiseToTexture = 5,
    LowerAndChange = 6,
    RaiseFloor24 = 7,
    RaiseFloor24AndChange = 8,
    RaiseFloorCrush = 9,
    RaiseFloorTurbo = 10,
    DonutRaise = 11,
    RaiseFloor512 = 12,
}

pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30_THEN_OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE_IN_5_MINS: i32 = 4;
pub const DOOR_BLAZE_RAISE: i32 = 5;
pub const DOOR_BLAZE_OPEN: i32 = 6;
pub const DOOR_BLAZE_CLOSE: i32 = 7;

pub const CEIL_LOWER_TO_FLOOR: i32 = 0;
pub const CEIL_RAISE_TO_HIGHEST: i32 = 1;
pub const CEIL_LOWER_AND_CRUSH: i32 = 2;
pub const CEIL_CRUSH_AND_RAISE: i32 = 3;
pub const CEIL_FAST_CRUSH_AND_RAISE: i32 = 4;
pub const CEIL_SILENT_CRUSH_AND_RAISE: i32 = 5;

pub const PLAT_PERPETUAL_RAISE: i32 = 0;
pub const PLAT_DOWN_WAIT_UP_STAY: i32 = 1;
pub const PLAT_RAISE_AND_CHANGE: i32 = 2;
pub const PLAT_RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
pub const PLAT_BLAZE_DWUS: i32 = 4;

const VDOORSPEED: Fixed = FRACUNIT * 2;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;

#[derive(PartialEq, Clone, Copy)]
pub enum MoveResult { Ok, Crushed, PastDest }

fn light16(v: i32) -> i32 { v as i16 as i32 }

impl Game {
    // ------------------------------------------------------------ helpers
    fn sector_line(&self, sec: usize, i: usize) -> usize { self.linebuffer[self.sectors[sec].lines_start + i] }

    /// getNextSector
    pub fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 { return None; }
        if l.frontsector == sec { return l.backsector; }
        Some(l.frontsector)
    }

    fn neighbors(&self, sec: usize) -> Vec<usize> {
        let mut v = Vec::new();
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.next_sector(self.sector_line(sec, i), sec) { v.push(o); }
        }
        v
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.sectors[sec].floorheight;
        for o in self.neighbors(sec) { if self.sectors[o].floorheight < floor { floor = self.sectors[o].floorheight; } }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for o in self.neighbors(sec) { if self.sectors[o].floorheight > floor { floor = self.sectors[o].floorheight; } }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut limit = current;
        let mut list: Vec<Fixed> = Vec::new();
        for o in self.neighbors(sec) {
            let f = self.sectors[o].floorheight;
            if f > limit {
                list.push(f);
                if list.len() == 22 { limit = f; }
                if list.len() >= 23 { fatal("Sector with more than 22 adjoining sectors"); }
            }
        }
        if list.is_empty() {
            return if self.version == GameVersion::V1_2 { 0 } else { current };
        }
        *list.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = i32::MAX;
        for o in self.neighbors(sec) { if self.sectors[o].ceilingheight < h { h = self.sectors[o].ceilingheight; } }
        h
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for o in self.neighbors(sec) { if self.sectors[o].ceilingheight > h { h = self.sectors[o].ceilingheight; } }
        h
    }
    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for o in self.neighbors(sec) { if self.sectors[o].lightlevel < min { min = self.sectors[o].lightlevel; } }
        min
    }
    pub fn find_sector_from_tag(&self, tag: i32, start: isize) -> isize {
        let mut i = (start + 1) as usize;
        while i < self.sectors.len() {
            if self.sectors[i].tag == tag { return i as isize; }
            i += 1;
        }
        -1
    }

    // ------------------------------------------------------------ plane movement
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        if floor_or_ceiling == 0 {
            let last = self.sectors[sec].floorheight;
            if direction == -1 {
                if last.wrapping_sub(speed) < dest {
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].floorheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                }
                self.sectors[sec].floorheight = last.wrapping_sub(speed);
                if self.change_sector(sec, crunch) {
                    self.sectors[sec].floorheight = last;
                    self.change_sector(sec, crunch);
                    return MoveResult::Crushed;
                }
            } else if direction == 1 {
                if last.wrapping_add(speed) > dest {
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].floorheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                }
                self.sectors[sec].floorheight = last.wrapping_add(speed);
                if self.change_sector(sec, crunch) {
                    if crush == 1 { return MoveResult::Crushed; }
                    self.sectors[sec].floorheight = last;
                    self.change_sector(sec, crunch);
                    return MoveResult::Crushed;
                }
            }
        } else {
            let last = self.sectors[sec].ceilingheight;
            if direction == -1 {
                if last.wrapping_sub(speed) < dest {
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                }
                self.sectors[sec].ceilingheight = last.wrapping_sub(speed);
                if self.change_sector(sec, crunch) {
                    if crush == 1 { return MoveResult::Crushed; }
                    self.sectors[sec].ceilingheight = last;
                    self.change_sector(sec, crunch);
                    return MoveResult::Crushed;
                }
            } else if direction == 1 {
                if last.wrapping_add(speed) > dest {
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                }
                self.sectors[sec].ceilingheight = last.wrapping_add(speed);
                self.change_sector(sec, crunch);
            }
        }
        MoveResult::Ok
    }

    fn sec_sound(&mut self, sec: usize, sfx: i32) { self.start_sound(SoundOrigin::Sector(sec), sfx); }

    fn end_mover(&mut self, idx: usize, sec: usize) {
        self.sectors[sec].specialdata = None;
        self.remove_mover(idx);
    }

    // ------------------------------------------------------------ thinkers
    pub fn run_mover(&mut self, idx: usize) {
        let m = self.movers[idx].clone();
        match m {
            Mover::Door(d) => self.t_vertical_door(idx, d),
            Mover::Floor(f) => self.t_move_floor(idx, f),
            Mover::Ceiling(c) => self.t_move_ceiling(idx, c),
            Mover::Plat(p) => self.t_plat_raise(idx, p),
            Mover::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.sectors[f.sector].lightlevel == f.maxlight {
                        self.sectors[f.sector].lightlevel = f.minlight;
                        f.count = (self.p_random() & f.mintime) + 1;
                    } else {
                        self.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = (self.p_random() & f.maxtime) + 1;
                    }
                }
                self.movers[idx] = Mover::Flash(f);
            }
            Mover::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.sectors[f.sector].lightlevel == f.minlight {
                        self.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = f.brighttime;
                    } else {
                        self.sectors[f.sector].lightlevel = f.minlight;
                        f.count = f.darktime;
                    }
                }
                self.movers[idx] = Mover::Strobe(f);
            }
            Mover::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let s = &mut self.sectors[f.sector];
                    if s.lightlevel - amount < f.minlight { s.lightlevel = f.minlight; } else { s.lightlevel = light16(f.maxlight - amount); }
                    f.count = 4;
                }
                self.movers[idx] = Mover::Fire(f);
            }
            Mover::Glow(mut g) => {
                let s = &mut self.sectors[g.sector];
                if g.direction == -1 {
                    s.lightlevel = light16(s.lightlevel - 8);
                    if s.lightlevel <= g.minlight { s.lightlevel += 8; g.direction = 1; }
                } else if g.direction == 1 {
                    s.lightlevel = light16(s.lightlevel + 8);
                    if s.lightlevel >= g.maxlight { s.lightlevel -= 8; g.direction = -1; }
                }
                self.movers[idx] = Mover::Glow(g);
            }
        }
    }

    fn t_vertical_door(&mut self, idx: usize, mut d: Door) {
        let sec = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DOOR_BLAZE_RAISE => { d.direction = -1; self.sec_sound(sec, SFX_BDCLS); }
                        DOOR_NORMAL => { d.direction = -1; self.sec_sound(sec, SFX_DORCLS); }
                        DOOR_CLOSE30_THEN_OPEN => { d.direction = 1; self.sec_sound(sec, SFX_DOROPN); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DOOR_RAISE_IN_5_MINS {
                    d.direction = 1;
                    d.type_ = DOOR_NORMAL;
                    self.sec_sound(sec, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE => {
                            self.end_mover(idx, sec);
                            self.sec_sound(sec, SFX_BDCLS);
                            return;
                        }
                        DOOR_NORMAL | DOOR_CLOSE => { self.end_mover(idx, sec); return; }
                        DOOR_CLOSE30_THEN_OPEN => { d.direction = 0; d.topcountdown = 35 * 30; }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                        _ => { d.direction = 1; self.sec_sound(sec, SFX_DOROPN); }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => { d.direction = 0; d.topcountdown = d.topwait; }
                        DOOR_CLOSE30_THEN_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => { self.end_mover(idx, sec); return; }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if self.mover_alive(idx) { self.movers[idx] = Mover::Door(d); }
    }

    fn t_move_floor(&mut self, idx: usize, f: Floor) {
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 { self.sec_sound(sec, SFX_STNMOV); }
        if res == MoveResult::PastDest {
            self.sectors[sec].specialdata = None;
            if (f.direction == 1 && f.type_ == FloorType::DonutRaise as i32) || (f.direction == -1 && f.type_ == FloorType::LowerAndChange as i32) {
                self.sectors[sec].special = f.newspecial;
                self.sectors[sec].floorpic = f.texture;
            }
            self.remove_mover(idx);
            if self.version != GameVersion::V1_2 { self.sec_sound(sec, SFX_PSTOP); }
        }
    }

    fn t_move_ceiling(&mut self, idx: usize, mut c: Ceiling) {
        let sec = c.sector;
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE { self.sec_sound(sec, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_RAISE_TO_HIGHEST => { self.remove_active_ceiling(idx); return; }
                        CEIL_SILENT_CRUSH_AND_RAISE => { self.sec_sound(sec, SFX_PSTOP); c.direction = -1; }
                        CEIL_FAST_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE { self.sec_sound(sec, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE => { self.sec_sound(sec, SFX_PSTOP); c.speed = CEILSPEED; c.direction = 1; }
                        CEIL_CRUSH_AND_RAISE => { c.speed = CEILSPEED; c.direction = 1; }
                        CEIL_FAST_CRUSH_AND_RAISE => c.direction = 1,
                        CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => { self.remove_active_ceiling(idx); return; }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if self.mover_alive(idx) { self.movers[idx] = Mover::Ceiling(c); }
    }

    fn t_plat_raise(&mut self, idx: usize, mut p: Plat) {
        let sec = p.sector;
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, 0, 1);
                if (p.type_ == PLAT_RAISE_AND_CHANGE || p.type_ == PLAT_RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.sec_sound(sec, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.sec_sound(sec, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(sec, SFX_PSTOP);
                    let ends = match p.type_ {
                        PLAT_BLAZE_DWUS | PLAT_DOWN_WAIT_UP_STAY | PLAT_RAISE_AND_CHANGE => true,
                        // 16.5.14: only the lift of 20, 22, 47, 68, 95 never ends in 1.2
                        PLAT_RAISE_TO_NEAREST_AND_CHANGE => self.version != GameVersion::V1_2,
                        _ => false,
                    };
                    if ends {
                        self.movers[idx] = Mover::Plat(p);
                        self.remove_active_plat(idx);
                        return;
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, 0, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(sec, SFX_PSTOP);
                }
            }
            PLAT_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.sectors[sec].floorheight == p.low { PLAT_UP } else { PLAT_DOWN };
                    self.sec_sound(sec, SFX_PSTART);
                }
            }
            _ => {}
        }
        if self.mover_alive(idx) { self.movers[idx] = Mover::Plat(p); }
    }

    // ------------------------------------------------------------ doors
    pub fn ev_do_door(&mut self, _line: Option<usize>, tag: i32, type_: i32) -> bool {
        let mut secnum = -1isize;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut d = Door { type_, sector: sec, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            let ceil = self.sectors[sec].ceilingheight;
            match type_ {
                DOOR_BLAZE_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.sec_sound(sec, SFX_BDCLS);
                }
                DOOR_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.sec_sound(sec, SFX_DORCLS);
                }
                DOOR_CLOSE30_THEN_OPEN => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.sec_sound(sec, SFX_DORCLS);
                }
                DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ceil { self.sec_sound(sec, SFX_BDOPN); }
                }
                DOOR_NORMAL | DOOR_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ceil { self.sec_sound(sec, SFX_DOROPN); }
                }
                _ => {}
            }
            let idx = self.add_mover(Mover::Door(d));
            self.sectors[sec].specialdata = Some(idx);
        }
        rtn
    }

    fn has_key(&self, pn: usize, color: usize) -> bool {
        // color: 0 blue, 1 yellow, 2 red
        let p = &self.players[pn];
        p.cards[color] || p.cards[color + 3]
    }

    fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: usize) -> bool {
        let pn = match self.mobjs[thing].player { Some(p) => p, None => return false };
        let special = self.lines[line].special;
        let (color, msg) = match special {
            99 | 133 => (0, T_NEED_BLUE_KEY_FOR_SWITCH),
            134 | 135 => (2, T_NEED_RED_KEY_FOR_SWITCH),
            136 | 137 => (1, T_NEED_YELLOW_KEY_FOR_SWITCH),
            _ => (9, 0usize),
        };
        if color != 9 && !self.has_key(pn, color) {
            self.players[pn].message = Some(self.txt(msg));
            self.start_sound(SoundOrigin::None, SFX_OOF);
            return false;
        }
        let tag = self.lines[line].tag;
        self.ev_do_door(Some(line), tag, type_)
    }

    fn ev_vertical_door(&mut self, line: usize, thing: usize) {
        let special = self.lines[line].special;
        let player = self.mobjs[thing].player;
        let key = match special { 26 | 32 => Some((0, T_NEED_BLUE_KEY_FOR_DOOR)), 27 | 34 => Some((1, T_NEED_YELLOW_KEY_FOR_DOOR)), 28 | 33 => Some((2, T_NEED_RED_KEY_FOR_DOOR)), _ => None };
        if let Some((color, msg)) = key {
            let pn = match player { Some(p) => p, None => return };
            if !self.has_key(pn, color) {
                self.players[pn].message = Some(self.txt(msg));
                self.start_sound(SoundOrigin::None, SFX_OOF);
                return;
            }
        }
        if self.lines[line].sidenum[1] == -1 {
            fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.sides[self.lines[line].sidenum[1] as usize].sector;
        if let Some(md) = self.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // write to the "direction" slot of whatever mover is attached
                let is_player = player.is_some();
                let change = |v: &mut i32| {
                    if *v == -1 { *v = 1; } else if is_player { *v = -1; }
                };
                match &mut self.movers[md] {
                    Mover::Door(d) => change(&mut d.direction),
                    Mover::Plat(p) => change(&mut p.wait),
                    Mover::Ceiling(c) => change(&mut c.speed),
                    Mover::Floor(f) => change(&mut f.newspecial),
                    _ => {}
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sec_sound(sec, SFX_BDOPN),
            _ => self.sec_sound(sec, SFX_DOROPN),
        }
        let mut d = Door { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DOOR_NORMAL,
            31 | 32 | 33 | 34 => { d.type_ = DOOR_OPEN; self.lines[line].special = 0; }
            117 => { d.type_ = DOOR_BLAZE_RAISE; d.speed = VDOORSPEED * 4; }
            118 => { d.type_ = DOOR_BLAZE_OPEN; d.speed = VDOORSPEED * 4; self.lines[line].special = 0; }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let idx = self.add_mover(Mover::Door(d));
        self.sectors[sec].specialdata = Some(idx);
    }

    fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { sector: sec, direction: 0, type_: DOOR_NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
        let idx = self.add_mover(Mover::Door(d));
        self.sectors[sec].specialdata = Some(idx);
        self.sectors[sec].special = 0;
    }

    fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let mut d = Door { sector: sec, direction: 2, type_: DOOR_RAISE_IN_5_MINS, speed: VDOORSPEED, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35, ..Default::default() };
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let idx = self.add_mover(Mover::Door(d));
        self.sectors[sec].specialdata = Some(idx);
        self.sectors[sec].special = 0;
    }

    // ------------------------------------------------------------ floors
    pub fn ev_do_floor(&mut self, line: Option<usize>, tag: i32, ft: FloorType) -> bool {
        let mut secnum = -1isize;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut f = Floor { type_: ft as i32, sector: sec, ..Default::default() };
            let idx = self.add_mover(Mover::Floor(f.clone()));
            self.sectors[sec].specialdata = Some(idx);
            let fh = self.sectors[sec].floorheight;
            match ft {
                FloorType::LowerFloor => { f.direction = -1; f.speed = FLOORSPEED; f.floordestheight = self.find_highest_floor_surrounding(sec); }
                FloorType::LowerFloorToLowest => { f.direction = -1; f.speed = FLOORSPEED; f.floordestheight = self.find_lowest_floor_surrounding(sec); }
                FloorType::TurboLower => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if self.version == GameVersion::V1_2 || f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if ft == FloorType::RaiseFloorCrush { f.crush = 1; }
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > self.sectors[sec].ceilingheight { f.floordestheight = self.sectors[sec].ceilingheight; }
                    if ft == FloorType::RaiseFloorCrush { f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT); }
                }
                FloorType::RaiseFloorTurbo => { f.direction = 1; f.speed = FLOORSPEED * 4; f.floordestheight = self.find_next_highest_floor(sec, fh); }
                FloorType::RaiseFloorToNearest => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = self.find_next_highest_floor(sec, fh); }
                FloorType::RaiseFloor24 => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(24 * FRACUNIT); }
                FloorType::RaiseFloor512 => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(512 * FRACUNIT); }
                FloorType::RaiseFloor24AndChange => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.lines[l].frontsector;
                        self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                        self.sectors[sec].special = self.sectors[fs].special;
                    }
                }
                FloorType::RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    for i in 0..self.sectors[sec].linecount {
                        let l = self.sector_line(sec, i);
                        if self.lines[l].flags & ML_TWOSIDED == 0 { continue; }
                        for s in 0..2 {
                            let sn = self.lines[l].sidenum[s];
                            if sn < 0 { continue; }
                            let bt = self.sides[sn as usize].bottomtexture;
                            if bt >= 0 {
                                let h = (self.textures[bt as usize].height as i32) << FRACBITS;
                                if h < minsize { minsize = h; }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = self.sectors[sec].floorpic;
                    if self.version == GameVersion::V1_2 {
                        for i in 0..self.sectors[sec].linecount {
                            let l = self.sector_line(sec, i);
                            if self.lines[l].flags & ML_TWOSIDED == 0 { continue; }
                            let other = if self.sides[self.lines[l].sidenum[0] as usize].sector == sec {
                                self.sides[self.lines[l].sidenum[1] as usize].sector
                            } else {
                                self.sides[self.lines[l].sidenum[0] as usize].sector
                            };
                            f.texture = self.sectors[other].floorpic;
                            f.newspecial = self.sectors[other].special;
                            break;
                        }
                    } else {
                        let mut count = self.sectors[sec].linecount;
                        let base = self.sectors[sec].lines_start;
                        let mut i = 0;
                        while i < count && base + i < self.linebuffer.len() {
                            let l = self.linebuffer[base + i];
                            i += 1;
                            if self.lines[l].flags & ML_TWOSIDED == 0 { continue; }
                            let s0 = self.lines[l].sidenum[0];
                            let s1 = self.lines[l].sidenum[1];
                            let other = if s0 >= 0 && self.sides[s0 as usize].sector == sec {
                                if s1 < 0 { continue; }
                                self.sides[s1 as usize].sector
                            } else {
                                if s0 < 0 { continue; }
                                self.sides[s0 as usize].sector
                            };
                            if self.sectors[other].floorheight == f.floordestheight {
                                f.texture = self.sectors[other].floorpic;
                                f.newspecial = self.sectors[other].special;
                                break;
                            }
                            count = self.sectors[other].linecount;
                        }
                    }
                }
                FloorType::DonutRaise => {}
            }
            self.movers[idx] = Mover::Floor(f);
        }
        rtn
    }

    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1isize;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let mut sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut height = self.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { type_: 0, crush: 10, sector: sec, direction: 1, speed, floordestheight: height, ..Default::default() };
            let idx = self.add_mover(Mover::Floor(f));
            self.sectors[sec].specialdata = Some(idx);
            let texture = self.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.sectors[sec].linecount {
                    let l = self.sector_line(sec, i);
                    if self.lines[l].flags & ML_TWOSIDED == 0 { continue; }
                    if self.lines[l].frontsector != sec { continue; }
                    let tsec = match self.lines[l].backsector { Some(b) => b, None => continue };
                    if self.sectors[tsec].floorpic != texture { continue; }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec].specialdata.is_some() { continue; }
                    sec = tsec;
                    secnum = tsec as isize;
                    let f = Floor { type_: 0, crush: 10, sector: sec, direction: 1, speed, floordestheight: height, ..Default::default() };
                    let idx = self.add_mover(Mover::Floor(f));
                    self.sectors[sec].specialdata = Some(idx);
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut secnum = -1isize;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s1 = secnum as usize;
            if self.sectors[s1].specialdata.is_some() { continue; }
            rtn = true;
            if self.sectors[s1].linecount == 0 { break; }
            let s2 = match self.next_sector(self.sector_line(s1, 0), s1) { Some(s) => s, None => break };
            for i in 0..self.sectors[s2].linecount {
                let l = self.sector_line(s2, i);
                let s3 = self.lines[l].backsector;
                if s3 == Some(s1) { continue; }
                let (dest, pic) = match s3 { Some(s) => (self.sectors[s].floorheight, self.sectors[s].floorpic), None => (0, 22) };
                let ring = Floor { type_: FloorType::DonutRaise as i32, sector: s2, direction: 1, speed: FLOORSPEED / 2, texture: pic, newspecial: 0, floordestheight: dest, ..Default::default() };
                let idx = self.add_mover(Mover::Floor(ring));
                self.sectors[s2].specialdata = Some(idx);
                let hole = Floor { type_: FloorType::LowerFloor as i32, sector: s1, direction: -1, speed: FLOORSPEED / 2, floordestheight: dest, ..Default::default() };
                let idx = self.add_mover(Mover::Floor(hole));
                self.sectors[s1].specialdata = Some(idx);
                break;
            }
        }
        rtn
    }

    // ------------------------------------------------------------ ceilings
    fn remove_active_ceiling(&mut self, idx: usize) {
        for i in 0..30 {
            if self.activeceilings[i] == Some(idx) {
                if let Mover::Ceiling(c) = &self.movers[idx] { let s = c.sector; self.sectors[s].specialdata = None; }
                self.remove_mover(idx);
                self.activeceilings[i] = None;
                break;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(m) = self.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut self.movers[m] {
                    if c.tag == tag && c.direction == 0 { c.direction = c.olddirection; }
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..30 {
            if let Some(m) = self.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut self.movers[m] {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    pub fn ev_do_ceiling(&mut self, tag: i32, type_: i32) -> bool {
        if matches!(type_, CEIL_FAST_CRUSH_AND_RAISE | CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE) {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut secnum = -1isize;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let s = &self.sectors[sec];
            let (fh, ch) = (s.floorheight, s.ceilingheight);
            let mut c = Ceiling { type_, sector: sec, tag: s.tag, ..Default::default() };
            match type_ {
                CEIL_FAST_CRUSH_AND_RAISE => {
                    c.crush = 1; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; c.speed = CEILSPEED * 2;
                }
                CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                    if type_ == CEIL_SILENT_CRUSH_AND_RAISE || type_ == CEIL_CRUSH_AND_RAISE { c.crush = 1; c.topheight = ch; }
                    c.bottomheight = fh;
                    if type_ != CEIL_LOWER_TO_FLOOR { c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT); }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                CEIL_RAISE_TO_HIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            let idx = self.add_mover(Mover::Ceiling(c));
            self.sectors[sec].specialdata = Some(idx);
            for i in 0..30 {
                if self.activeceilings[i].is_none() { self.activeceilings[i] = Some(idx); break; }
            }
        }
        rtn
    }

    // ------------------------------------------------------------ plats
    fn remove_active_plat(&mut self, idx: usize) {
        for i in 0..30 {
            if self.activeplats[i] == Some(idx) {
                if let Mover::Plat(p) = &self.movers[idx] { let s = p.sector; self.sectors[s].specialdata = None; }
                self.remove_mover(idx);
                self.activeplats[i] = None;
                return;
            }
        }
        fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(m) = self.activeplats[i] {
                if let Mover::Plat(p) = &mut self.movers[m] {
                    if p.tag == tag && p.status == PLAT_IN_STASIS {
                        p.status = p.oldstatus;
                        self.mover_stasis[m] = false;
                    }
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(m) = self.activeplats[i] {
                if let Mover::Plat(p) = &mut self.movers[m] {
                    if p.status != PLAT_IN_STASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PLAT_IN_STASIS;
                        self.mover_stasis[m] = true;
                    }
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.lines[line].tag;
        if type_ == PLAT_PERPETUAL_RAISE { self.activate_in_stasis_plat(tag); }
        let mut secnum = -1isize;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut p = Plat { type_, sector: sec, tag, ..Default::default() };
            let idx = self.add_mover(Mover::Plat(p.clone()));
            self.sectors[sec].specialdata = Some(idx);
            let fh = self.sectors[sec].floorheight;
            let front = self.sides[self.lines[line].sidenum[0] as usize].sector;
            match type_ {
                PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = self.sectors[front].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.sectors[sec].special = 0;
                    self.sec_sound(sec, SFX_STNMOV);
                }
                PLAT_RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = self.sectors[front].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.sec_sound(sec, SFX_STNMOV);
                }
                PLAT_DOWN_WAIT_UP_STAY | PLAT_BLAZE_DWUS => {
                    p.speed = if type_ == PLAT_BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PLAT_DOWN;
                    self.sec_sound(sec, SFX_PSTART);
                }
                PLAT_PERPETUAL_RAISE => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < fh { p.high = fh; }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                    self.sec_sound(sec, SFX_PSTART);
                }
                _ => {}
            }
            self.movers[idx] = Mover::Plat(p);
            let mut placed = false;
            for i in 0..30 {
                if self.activeplats[i].is_none() { self.activeplats[i] = Some(idx); placed = true; break; }
            }
            if !placed { fatal("P_AddActivePlat: no more plats!"); }
        }
        rtn
    }

    // ------------------------------------------------------------ lights
    fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag != tag { continue; }
            if bright == 0 {
                for o in self.neighbors(i) {
                    if self.sectors[o].lightlevel > bright { bright = self.sectors[o].lightlevel; }
                }
            }
            self.sectors[i].lightlevel = bright;
        }
    }

    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag != tag { continue; }
            let mut min = self.sectors[i].lightlevel;
            for o in self.neighbors(i) {
                if self.sectors[o].lightlevel < min { min = self.sectors[o].lightlevel; }
            }
            self.sectors[i].lightlevel = min;
        }
    }

    fn spawn_strobe_flash(&mut self, sec: usize, dark: i32, in_sync: bool) {
        let maxlight = self.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight { minlight = 0; }
        self.sectors[sec].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime: dark, brighttime: 5 }));
    }

    fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1isize;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            self.spawn_strobe_flash(sec, 35, false);
        }
    }

    // ------------------------------------------------------------ teleport
    fn ev_teleport(&mut self, line: usize, side: i32, thing: usize) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let tag = self.lines[line].tag;
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag != tag { continue; }
            for t in 0..self.thinkers.len() {
                let m = match self.thinkers[t] { Thinker::Mobj(m) => m, _ => continue };
                if self.mobjs[m].type_ != MT_TELEPORT_DESTINATION { continue; }
                if self.sector_of(m) != i { continue; }
                let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
                let (mx, my, mang) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
                if !self.teleport_move(thing, mx, my) { return false; }
                if self.version != GameVersion::Final {
                    self.mobjs[thing].z = self.mobjs[thing].floorz;
                }
                if let Some(pn) = self.mobjs[thing].player {
                    self.players[pn].viewz = self.mobjs[thing].z.wrapping_add(self.players[pn].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
                let an = (mang >> ANGLETOFINESHIFT) as usize;
                let tz = self.mobjs[thing].z;
                let fog = self.spawn_mobj(mx.wrapping_add(20 * finecosine(an)), my.wrapping_add(20 * finesine(an)), tz, MT_TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
                let tm = &mut self.mobjs[thing];
                if tm.player.is_some() { tm.reactiontime = 18; }
                tm.angle = mang;
                tm.momx = 0;
                tm.momy = 0;
                tm.momz = 0;
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------ line triggers
    pub fn cross_special_line(&mut self, line: usize, side: i32, thing: usize) {
        let special = self.lines[line].special;
        let tag = self.lines[line].tag;
        if self.version == GameVersion::V1_2 && special > 98 && special != 104 { return; }
        if self.mobjs[thing].player.is_none() {
            if self.version != GameVersion::V1_2 {
                let t = self.mobjs[thing].type_;
                if t == MT_ROCKET || t == MT_PLASMA_SHOT || t == MT_BFG_SHOT || t == MT_IMP_SHOT || t == MT_CACODEMON_SHOT || t == MT_BARON_SHOT {
                    return;
                }
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) { return; }
        }
        let once = |g: &mut Game| g.lines[line].special = 0;
        use FloorType as F;
        match special {
            2 => { self.ev_do_door(Some(line), tag, DOOR_OPEN); once(self); }
            3 => { self.ev_do_door(Some(line), tag, DOOR_CLOSE); once(self); }
            4 => { self.ev_do_door(Some(line), tag, DOOR_NORMAL); once(self); }
            5 => { self.ev_do_floor(Some(line), tag, F::RaiseFloor); once(self); }
            6 => { self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE); once(self); }
            8 => { self.ev_build_stairs(tag, false); once(self); }
            10 => { self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door(Some(line), tag, DOOR_CLOSE30_THEN_OPEN); once(self); }
            17 => { self.ev_start_light_strobing(tag); once(self); }
            19 => { self.ev_do_floor(Some(line), tag, F::LowerFloor); once(self); }
            22 => { self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); once(self); }
            25 => { self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE); once(self); }
            30 => { self.ev_do_floor(Some(line), tag, F::RaiseToTexture); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(Some(line), tag, F::TurboLower); once(self); }
            37 => { self.ev_do_floor(Some(line), tag, F::LowerAndChange); once(self); }
            38 => { self.ev_do_floor(Some(line), tag, F::LowerFloorToLowest); once(self); }
            39 => { self.ev_teleport(line, side, thing); once(self); }
            40 => { self.ev_do_ceiling(tag, CEIL_RAISE_TO_HIGHEST); self.ev_do_floor(Some(line), tag, F::LowerFloorToLowest); once(self); }
            44 => { self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(line, PLAT_PERPETUAL_RAISE, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(Some(line), tag, F::RaiseFloorCrush); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(Some(line), tag, F::RaiseFloor24); once(self); }
            59 => { self.ev_do_floor(Some(line), tag, F::RaiseFloor24AndChange); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door(Some(line), tag, DOOR_BLAZE_RAISE); once(self); }
            109 => { self.ev_do_door(Some(line), tag, DOOR_BLAZE_OPEN); once(self); }
            100 => { self.ev_build_stairs(tag, true); once(self); }
            110 => { self.ev_do_door(Some(line), tag, DOOR_BLAZE_CLOSE); once(self); }
            119 => { self.ev_do_floor(Some(line), tag, F::RaiseFloorToNearest); once(self); }
            121 => { self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => { if self.mobjs[thing].player.is_none() { self.ev_teleport(line, side, thing); once(self); } }
            130 => { self.ev_do_floor(Some(line), tag, F::RaiseFloorTurbo); once(self); }
            141 => { self.ev_do_ceiling(tag, CEIL_SILENT_CRUSH_AND_RAISE); once(self); }
            72 => { self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH); }
            73 => { self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door(Some(line), tag, DOOR_CLOSE); }
            76 => { self.ev_do_door(Some(line), tag, DOOR_CLOSE30_THEN_OPEN); }
            77 => { self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE); }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => { self.ev_do_floor(Some(line), tag, F::LowerFloorToLowest); }
            83 => { self.ev_do_floor(Some(line), tag, F::LowerFloor); }
            84 => { self.ev_do_floor(Some(line), tag, F::LowerAndChange); }
            86 => { self.ev_do_door(Some(line), tag, DOOR_OPEN); }
            87 => { self.ev_do_plat(line, PLAT_PERPETUAL_RAISE, 0); }
            88 => { self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 0); }
            89 => self.ev_stop_plat(tag),
            90 => { self.ev_do_door(Some(line), tag, DOOR_NORMAL); }
            91 => { self.ev_do_floor(Some(line), tag, F::RaiseFloor); }
            92 => { self.ev_do_floor(Some(line), tag, F::RaiseFloor24); }
            93 => { self.ev_do_floor(Some(line), tag, F::RaiseFloor24AndChange); }
            94 => { self.ev_do_floor(Some(line), tag, F::RaiseFloorCrush); }
            95 => { self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); }
            96 => { self.ev_do_floor(Some(line), tag, F::RaiseToTexture); }
            97 => { self.ev_teleport(line, side, thing); }
            98 => { self.ev_do_floor(Some(line), tag, F::TurboLower); }
            105 => { self.ev_do_door(Some(line), tag, DOOR_BLAZE_RAISE); }
            106 => { self.ev_do_door(Some(line), tag, DOOR_BLAZE_OPEN); }
            107 => { self.ev_do_door(Some(line), tag, DOOR_BLAZE_CLOSE); }
            120 => { self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0); }
            126 => { if self.mobjs[thing].player.is_none() { self.ev_teleport(line, side, thing); } }
            128 => { self.ev_do_floor(Some(line), tag, F::RaiseFloorToNearest); }
            129 => { self.ev_do_floor(Some(line), tag, F::RaiseFloorTurbo); }
            _ => {}
        }
    }

    pub fn shoot_special_line(&mut self, thing: usize, line: usize) {
        let special = self.lines[line].special;
        if self.mobjs[thing].player.is_none() && special != 46 { return; }
        let tag = self.lines[line].tag;
        match special {
            24 => { self.ev_do_floor(Some(line), tag, FloorType::RaiseFloor); self.change_switch_texture(line, false); }
            46 => { self.ev_do_door(Some(line), tag, DOOR_OPEN); self.change_switch_texture(line, true); }
            47 => { self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); self.change_switch_texture(line, false); }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: usize, line: usize, side: i32) -> bool {
        let special = self.lines[line].special;
        if side != 0 {
            return special == 124;
        }
        if self.mobjs[thing].player.is_none() {
            if self.lines[line].flags & ML_SECRET != 0 { return false; }
            if !matches!(special, 1 | 32 | 33 | 34) { return false; }
        }
        let tag = self.lines[line].tag;
        use FloorType as F;
        macro_rules! sw {
            ($e:expr, $again:expr) => { if $e { self.change_switch_texture(line, $again); } };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => { self.change_switch_texture(line, false); self.exit_level(); }
            14 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorToNearest), false),
            20 => sw!(self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 0), false),
            23 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloorToLowest), false),
            29 => sw!(self.ev_do_door(Some(line), tag, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR), false),
            71 => sw!(self.ev_do_floor(Some(line), tag, F::TurboLower), false),
            49 => sw!(self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE), false),
            50 => sw!(self.ev_do_door(Some(line), tag, DOOR_CLOSE), false),
            51 => { self.change_switch_texture(line, false); self.secret_exit_level(); }
            55 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorCrush), false),
            101 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloor), false),
            102 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloor), false),
            103 => sw!(self.ev_do_door(Some(line), tag, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(Some(line), tag, DOOR_BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(Some(line), tag, DOOR_BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(Some(line), tag, DOOR_BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorTurbo), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloor512), false),
            42 => sw!(self.ev_do_door(Some(line), tag, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR), true),
            45 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloor), true),
            60 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloorToLowest), true),
            61 => sw!(self.ev_do_door(Some(line), tag, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 1), true),
            63 => sw!(self.ev_do_door(Some(line), tag, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloor), true),
            66 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorCrush), true),
            68 => sw!(self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorToNearest), true),
            70 => sw!(self.ev_do_floor(Some(line), tag, F::TurboLower), true),
            114 => sw!(self.ev_do_door(Some(line), tag, DOOR_BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(Some(line), tag, DOOR_BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(Some(line), tag, DOOR_BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorTurbo), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), true),
            138 => { self.ev_light_turn_on(tag, 255); self.change_switch_texture(line, true); }
            139 => { self.ev_light_turn_on(tag, 35); self.change_switch_texture(line, true); }
            _ => {}
        }
        true
    }

    // ------------------------------------------------------------ switches
    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again { self.lines[line].special = 0; }
        let sd = self.lines[line].sidenum[0] as usize;
        let (top, mid, bot) = (self.sides[sd].toptexture, self.sides[sd].midtexture, self.sides[sd].bottomtexture);
        let origin = match self.buttonlist[0].soundorg { Some(s) => SoundOrigin::Sector(s), None => SoundOrigin::None };
        for i in 0..self.switchlist.len() {
            let tex = self.switchlist[i];
            let where_ = if tex == top { 0 } else if tex == mid { 1 } else if tex == bot { 2 } else { continue };
            self.start_sound(origin, SFX_SWTCHN);
            let other = self.switchlist[i ^ 1];
            match where_ { 0 => self.sides[sd].toptexture = other, 1 => self.sides[sd].midtexture = other, _ => self.sides[sd].bottomtexture = other }
            if use_again { self.start_button(line, where_, tex, 35); }
            return;
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line { return; }
        }
        let fs = self.lines[line].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = Button { line, where_, btexture: texture, btimer: time, soundorg: Some(fs), used: true };
                return;
            }
        }
        fatal("P_StartButton: no button slots left!");
    }

    /// Position of the sound of a returning switch (08 §10).
    pub fn button_sound_pos(&self, i: usize) -> (Fixed, Fixed) {
        if i + 1 < self.buttonlist.len() { (self.buttonlist[i + 1].btimer, 0) } else { (0, 0) }
    }

    // ------------------------------------------------------------ per tic
    pub fn update_specials(&mut self) {
        if self.levelTimer {
            self.levelTimeCount -= 1;
            if self.levelTimeCount == 0 { self.exit_level(); }
        }
        self.update_anims();
        for k in 0..self.linespeciallist.len() {
            let l = self.linespeciallist[k];
            if self.lines[l].special == 48 {
                let sd = self.lines[l].sidenum[0] as usize;
                self.sides[sd].textureoffset = self.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..self.buttonlist.len() {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sd = self.lines[b.line].sidenum[0] as usize;
                    match b.where_ { 0 => self.sides[sd].toptexture = b.btexture, 1 => self.sides[sd].midtexture = b.btexture, _ => self.sides[sd].bottomtexture = b.btexture }
                    self.start_sound(SoundOrigin::Button(i), SFX_SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    pub fn spawn_specials(&mut self) {
        self.levelTimer = false;
        if self.opts.timelimit > 0 && self.opts.deathmatch != 0 {
            self.levelTimer = true;
            self.levelTimeCount = self.opts.timelimit * 60 * 35;
        }
        for s in 0..self.sectors.len() {
            match self.sectors[s].special {
                1 => {
                    self.sectors[s].special = 0;
                    let maxlight = self.sectors[s].lightlevel;
                    let minlight = self.find_min_surrounding_light(s, maxlight);
                    let count = (self.p_random() & 64) + 1;
                    self.add_mover(Mover::Flash(LightFlash { sector: s, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
                }
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => { self.spawn_strobe_flash(s, 15, false); self.sectors[s].special = 4; }
                8 => {
                    let maxlight = self.sectors[s].lightlevel;
                    let minlight = self.find_min_surrounding_light(s, maxlight);
                    self.add_mover(Mover::Glow(Glow { sector: s, minlight, maxlight, direction: -1 }));
                    self.sectors[s].special = 0;
                }
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => {
                    if self.version != GameVersion::V1_2 {
                        self.sectors[s].special = 0;
                        let maxlight = self.sectors[s].lightlevel;
                        let minlight = self.find_min_surrounding_light(s, maxlight) + 16;
                        self.add_mover(Mover::Fire(Fire { sector: s, count: 4, maxlight, minlight }));
                    }
                }
                _ => {}
            }
        }
        self.linespeciallist.clear();
        let limit = if self.version == GameVersion::V1_2 { 66 } else { 64 };
        for l in 0..self.lines.len() {
            if self.lines[l].special == 48 {
                if self.linespeciallist.len() >= limit { fatal("Too many scrolling wall linedefs!"); }
                self.linespeciallist.push(l);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }
}
