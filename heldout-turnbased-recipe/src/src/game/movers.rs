//! Doors, floors, stairs, donuts, ceilings, lifts and lights (chapter 08 §4-8).

use super::fixed::*;
use super::level::*;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorType {
    Normal = 0,
    Close30ThenOpen = 1,
    Close = 2,
    Open = 3,
    RaiseIn5Mins = 4,
    BlazeRaise = 5,
    BlazeOpen = 6,
    BlazeClose = 7,
}

impl DoorType {
    pub fn from_i32(v: i32) -> DoorType {
        match v {
            1 => DoorType::Close30ThenOpen,
            2 => DoorType::Close,
            3 => DoorType::Open,
            4 => DoorType::RaiseIn5Mins,
            5 => DoorType::BlazeRaise,
            6 => DoorType::BlazeOpen,
            7 => DoorType::BlazeClose,
            _ => DoorType::Normal,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_IN_STASIS: i32 = 3;

pub const VDOORSPEED: i32 = 2 * FRACUNIT;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: i32 = FRACUNIT;
pub const CEILSPEED: i32 = FRACUNIT;
pub const PLATSPEED: i32 = FRACUNIT;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ceiling {
    pub type_: i32,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
    pub active: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub type_: DoorType,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub type_: FloorType,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Plat {
    pub sector: usize,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
    pub type_: i32,
    pub active: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum Mover {
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Flicker(FireFlicker),
}

fn wrap16(v: i32) -> i32 {
    v as i16 as i32
}

impl Game {
    // ---------------- helpers (chapter 08 §0.2) ----------------

    pub fn get_next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }

    fn neighbors(&self, sec: usize) -> Vec<usize> {
        let n = self.level.sectors[sec].linecount;
        (0..n).filter_map(|i| self.get_next_sector(self.level.sector_line(sec, i), sec)).collect()
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.level.sectors[sec].floorheight;
        for o in self.neighbors(sec) {
            if self.level.sectors[o].floorheight < floor {
                floor = self.level.sectors[o].floorheight;
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for o in self.neighbors(sec) {
            if self.level.sectors[o].floorheight > floor {
                floor = self.level.sectors[o].floorheight;
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut height = currentheight;
        let mut list: Vec<Fixed> = Vec::new();
        for o in self.neighbors(sec) {
            let fh = self.level.sectors[o].floorheight;
            if fh > height {
                let h = list.len();
                if h == 21 {
                    height = fh;
                } else if h == 22 {
                    fatal("Sector with more than 22 adjoining sectors");
                }
                list.push(fh);
            }
        }
        if list.is_empty() {
            return if self.gameversion == GameVersion::V1_2 { 0 } else { currentheight };
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for o in self.neighbors(sec) {
            if self.level.sectors[o].ceilingheight < height {
                height = self.level.sectors[o].ceilingheight;
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for o in self.neighbors(sec) {
            if self.level.sectors[o].ceilingheight > height {
                height = self.level.sectors[o].ceilingheight;
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for o in self.neighbors(sec) {
            if self.level.sectors[o].lightlevel < min {
                min = self.level.sectors[o].lightlevel;
            }
        }
        min
    }

    /// Next sector with the tag after `start`.
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.level.numsectors {
            if self.level.sectors[i].tag == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    // ---------------- moving a plane (chapter 08 §5.1) ----------------

    pub fn move_plane(&mut self, sector: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        if !ceiling {
            let cur = self.level.sectors[sector].floorheight;
            if direction == -1 {
                if cur.wrapping_sub(speed) < dest {
                    self.level.sectors[sector].floorheight = dest;
                    if self.change_sector(sector, crunch) {
                        self.level.sectors[sector].floorheight = cur;
                        self.change_sector(sector, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sector].floorheight = cur.wrapping_sub(speed);
                    if self.change_sector(sector, crunch) {
                        self.level.sectors[sector].floorheight = cur;
                        self.change_sector(sector, crunch);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if cur.wrapping_add(speed) > dest {
                    self.level.sectors[sector].floorheight = dest;
                    if self.change_sector(sector, crunch) {
                        self.level.sectors[sector].floorheight = cur;
                        self.change_sector(sector, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sector].floorheight = cur.wrapping_add(speed);
                    if self.change_sector(sector, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.level.sectors[sector].floorheight = cur;
                        self.change_sector(sector, crunch);
                        return MoveResult::Crushed;
                    }
                }
            }
        } else {
            let cur = self.level.sectors[sector].ceilingheight;
            if direction == -1 {
                if cur.wrapping_sub(speed) < dest {
                    self.level.sectors[sector].ceilingheight = dest;
                    if self.change_sector(sector, crunch) {
                        self.level.sectors[sector].ceilingheight = cur;
                        self.change_sector(sector, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sector].ceilingheight = cur.wrapping_sub(speed);
                    if self.change_sector(sector, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.level.sectors[sector].ceilingheight = cur;
                        self.change_sector(sector, crunch);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if cur.wrapping_add(speed) > dest {
                    self.level.sectors[sector].ceilingheight = dest;
                    if self.change_sector(sector, crunch) {
                        self.level.sectors[sector].ceilingheight = cur;
                        self.change_sector(sector, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sector].ceilingheight = cur.wrapping_add(speed);
                    self.change_sector(sector, crunch);
                }
            }
        }
        MoveResult::Ok
    }

    fn sector_sound(&mut self, sector: usize, sfx: i32) {
        self.start_sound(SoundOrigin::Sector(sector), sfx);
    }

    fn end_mover(&mut self, id: usize, sector: usize) {
        self.level.sectors[sector].specialdata = None;
        self.remove_mover(id);
    }

    // ---------------- movers' turns ----------------

    pub fn run_mover(&mut self, id: usize) {
        let m = match self.movers[id] {
            Some(m) => m,
            None => return,
        };
        match m {
            Mover::Door(d) => self.t_vertical_door(id, d),
            Mover::Floor(f) => self.t_move_floor(id, f),
            Mover::Ceiling(c) => {
                if c.active {
                    self.t_move_ceiling(id, c)
                }
            }
            Mover::Plat(p) => {
                if p.active {
                    self.t_plat_raise(id, p)
                }
            }
            Mover::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.level.sectors[f.sector].lightlevel == f.maxlight {
                        self.level.sectors[f.sector].lightlevel = f.minlight;
                        f.count = (self.rng.p_random() & f.mintime) + 1;
                    } else {
                        self.level.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = (self.rng.p_random() & f.maxtime) + 1;
                    }
                }
                self.movers[id] = Some(Mover::Flash(f));
            }
            Mover::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.level.sectors[f.sector].lightlevel == f.minlight {
                        self.level.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = f.brighttime;
                    } else {
                        self.level.sectors[f.sector].lightlevel = f.minlight;
                        f.count = f.darktime;
                    }
                }
                self.movers[id] = Some(Mover::Strobe(f));
            }
            Mover::Glow(mut g) => {
                let s = &mut self.level.sectors[g.sector];
                if g.direction == -1 {
                    s.lightlevel = wrap16(s.lightlevel - 8);
                    if s.lightlevel <= g.minlight {
                        s.lightlevel = wrap16(s.lightlevel + 8);
                        g.direction = 1;
                    }
                } else if g.direction == 1 {
                    s.lightlevel = wrap16(s.lightlevel + 8);
                    if s.lightlevel >= g.maxlight {
                        s.lightlevel = wrap16(s.lightlevel - 8);
                        g.direction = -1;
                    }
                }
                self.movers[id] = Some(Mover::Glow(g));
            }
            Mover::Flicker(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.rng.p_random() & 3) * 16;
                    let s = &mut self.level.sectors[f.sector];
                    if s.lightlevel - amount < f.minlight {
                        s.lightlevel = f.minlight;
                    } else {
                        s.lightlevel = wrap16(f.maxlight - amount);
                    }
                    f.count = 4;
                }
                self.movers[id] = Some(Mover::Flicker(f));
            }
        }
    }

    fn put_door(&mut self, id: usize, d: Door) {
        if self.movers[id].is_some() {
            self.movers[id] = Some(Mover::Door(d));
        }
    }

    fn t_vertical_door(&mut self, id: usize, mut d: Door) {
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DoorType::BlazeRaise => {
                            d.direction = -1;
                            self.sector_sound(d.sector, sfx::BDCLS);
                        }
                        DoorType::Normal => {
                            d.direction = -1;
                            self.sector_sound(d.sector, sfx::DORCLS);
                        }
                        DoorType::Close30ThenOpen => {
                            d.direction = 1;
                            self.sector_sound(d.sector, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
                self.put_door(id, d);
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DoorType::RaiseIn5Mins {
                    d.direction = 1;
                    d.type_ = DoorType::Normal;
                    self.sector_sound(d.sector, sfx::DOROPN);
                }
                self.put_door(id, d);
            }
            -1 => {
                let fh = self.level.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, fh, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DoorType::BlazeRaise | DoorType::BlazeClose => {
                            self.end_mover(id, d.sector);
                            self.sector_sound(d.sector, sfx::BDCLS);
                            return;
                        }
                        DoorType::Normal | DoorType::Close => {
                            self.end_mover(id, d.sector);
                            return;
                        }
                        DoorType::Close30ThenOpen => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DoorType::BlazeClose | DoorType::Close => {}
                        _ => {
                            d.direction = 1;
                            self.sector_sound(d.sector, sfx::DOROPN);
                        }
                    }
                }
                self.put_door(id, d);
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DoorType::BlazeRaise | DoorType::Normal => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DoorType::Close30ThenOpen | DoorType::BlazeOpen | DoorType::Open => {
                            self.end_mover(id, d.sector);
                            return;
                        }
                        _ => {}
                    }
                }
                self.put_door(id, d);
            }
            _ => {}
        }
    }

    fn t_move_floor(&mut self, id: usize, mut f: Floor) {
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sector_sound(f.sector, sfx::STNMOV);
        }
        // the floor may have been changed by a direct door's use in between; reread
        if let Some(Mover::Floor(cur)) = self.movers[id] {
            f.newspecial = cur.newspecial;
        }
        if res == MoveResult::PastDest {
            self.level.sectors[f.sector].specialdata = None;
            if f.direction == 1 {
                if f.type_ == FloorType::DonutRaise {
                    self.level.sectors[f.sector].special = f.newspecial;
                    self.level.sectors[f.sector].floorpic = f.texture;
                }
            } else if f.direction == -1 && f.type_ == FloorType::LowerAndChange {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            }
            self.remove_mover(id);
            if self.gameversion != GameVersion::V1_2 {
                self.sector_sound(f.sector, sfx::PSTOP);
            }
        }
    }

    fn t_move_ceiling(&mut self, id: usize, mut c: Ceiling) {
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sector_sound(c.sector, sfx::STNMOV);
                }
                if let Some(Mover::Ceiling(cur)) = self.movers[id] {
                    c.speed = cur.speed;
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_RAISE_TO_HIGHEST => {
                            self.remove_active_ceiling(id);
                            return;
                        }
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sector_sound(c.sector, sfx::PSTOP);
                            c.direction = -1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sector_sound(c.sector, sfx::STNMOV);
                }
                if let Some(Mover::Ceiling(cur)) = self.movers[id] {
                    c.speed = cur.speed;
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sector_sound(c.sector, sfx::PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CEIL_CRUSH_AND_RAISE => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE => c.direction = 1,
                        CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                            self.remove_active_ceiling(id);
                            return;
                        }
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
        if self.movers[id].is_some() {
            self.movers[id] = Some(Mover::Ceiling(c));
        }
    }

    fn t_plat_raise(&mut self, id: usize, mut p: Plat) {
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if (p.type_ == PLAT_RAISE_AND_CHANGE || p.type_ == PLAT_RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.sector_sound(p.sector, sfx::STNMOV);
                }
                if let Some(Mover::Plat(cur)) = self.movers[id] {
                    p.wait = cur.wait;
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.sector_sound(p.sector, sfx::PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sector_sound(p.sector, sfx::PSTOP);
                    let ends = match p.type_ {
                        PLAT_BLAZE_DWUS | PLAT_DOWN_WAIT_UP_STAY | PLAT_RAISE_AND_CHANGE => true,
                        PLAT_RAISE_TO_NEAREST_AND_CHANGE => self.gameversion > GameVersion::V1_2,
                        _ => false,
                    };
                    match ends {
                        true => {
                            self.movers[id] = Some(Mover::Plat(p));
                            self.remove_active_plat(id);
                            return;
                        }
                        _ => {}
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, false, -1);
                if let Some(Mover::Plat(cur)) = self.movers[id] {
                    p.wait = cur.wait;
                }
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sector_sound(p.sector, sfx::PSTOP);
                }
            }
            PLAT_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    if self.level.sectors[p.sector].floorheight == p.low {
                        p.status = PLAT_UP;
                    } else {
                        p.status = PLAT_DOWN;
                    }
                    self.sector_sound(p.sector, sfx::PSTART);
                }
            }
            _ => {}
        }
        if self.movers[id].is_some() {
            self.movers[id] = Some(Mover::Plat(p));
        }
    }

    // ---------------- doors (§5) ----------------

    fn new_door(&mut self, sec: usize, d: Door) -> usize {
        let id = self.alloc_mover(Mover::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        id
    }

    pub fn ev_do_door(&mut self, tag: i32, _line: Option<usize>, type_: DoorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { type_, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ceil = self.level.sectors[sec].ceilingheight;
            match type_ {
                DoorType::BlazeClose => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.new_door(sec, d);
                    self.sector_sound(sec, sfx::BDCLS);
                    continue;
                }
                DoorType::Close => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.new_door(sec, d);
                    self.sector_sound(sec, sfx::DORCLS);
                    continue;
                }
                DoorType::Close30ThenOpen => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.new_door(sec, d);
                    self.sector_sound(sec, sfx::DORCLS);
                    continue;
                }
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    self.new_door(sec, d);
                    if d.topheight != ceil {
                        self.sector_sound(sec, sfx::BDOPN);
                    }
                    continue;
                }
                DoorType::Normal | DoorType::Open => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.new_door(sec, d);
                    if d.topheight != ceil {
                        self.sector_sound(sec, sfx::DOROPN);
                    }
                    continue;
                }
                _ => {
                    self.new_door(sec, d);
                }
            }
        }
        rtn
    }

    fn key_check(&mut self, thing: MobjId, cards: (usize, usize), msgkey: &str) -> bool {
        let p = match self.mobjs[thing].player {
            Some(p) => p,
            None => return false,
        };
        if !self.players[p].cards[cards.0] && !self.players[p].cards[cards.1] {
            let t = self.text(msgkey);
            self.player_message(p, &t);
            self.start_sound(SoundOrigin::None, sfx::OOF);
            return false;
        }
        true
    }

    pub fn ev_do_locked_door(&mut self, line: usize, type_: DoorType, thing: MobjId) -> bool {
        if self.mobjs[thing].player.is_none() {
            return false;
        }
        let ok = match self.level.lines[line].special {
            99 | 133 => self.key_check(thing, (0, 3), "need blue key for switch"),
            134 | 135 => self.key_check(thing, (2, 5), "need red key for switch"),
            136 | 137 => self.key_check(thing, (1, 4), "need yellow key for switch"),
            _ => true,
        };
        if !ok {
            return false;
        }
        let tag = self.level.lines[line].tag;
        self.ev_do_door(tag, Some(line), type_)
    }

    /// Direct doors (chapter 08 §5.4).
    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.level.lines[line].special;
        let ok = match special {
            26 | 32 => {
                if self.mobjs[thing].player.is_none() {
                    return;
                }
                self.key_check(thing, (0, 3), "need blue key for door")
            }
            27 | 34 => {
                if self.mobjs[thing].player.is_none() {
                    return;
                }
                self.key_check(thing, (1, 4), "need yellow key for door")
            }
            28 | 33 => {
                if self.mobjs[thing].player.is_none() {
                    return;
                }
                self.key_check(thing, (2, 5), "need red key for door")
            }
            _ => true,
        };
        if !ok {
            return;
        }
        let s1 = self.level.lines[line].sidenum[1];
        if s1 == -1 {
            fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.level.sides[s1 as u16 as usize].sector;
        let isplayer = self.mobjs[thing].player.is_some();
        if let Some(sd) = self.level.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                if let Some(m) = self.movers[sd].as_mut() {
                    let dir: &mut i32 = match m {
                        Mover::Door(d) => &mut d.direction,
                        Mover::Plat(p) => &mut p.wait,
                        Mover::Ceiling(c) => &mut c.speed,
                        Mover::Floor(f) => &mut f.newspecial,
                        Mover::Flash(f) => &mut f.count,
                        Mover::Strobe(f) => &mut f.count,
                        Mover::Glow(g) => &mut g.direction,
                        Mover::Flicker(f) => &mut f.count,
                    };
                    if *dir == -1 {
                        *dir = 1;
                    } else if isplayer {
                        *dir = -1;
                    }
                }
                return;
            }
        }
        if special == 117 || special == 118 {
            self.sector_sound(sec, sfx::BDOPN);
        } else {
            self.sector_sound(sec, sfx::DOROPN);
        }
        let mut d = Door { type_: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DoorType::Normal,
            31 | 32 | 33 | 34 => {
                d.type_ = DoorType::Open;
                self.level.lines[line].special = 0;
            }
            117 => {
                d.type_ = DoorType::BlazeRaise;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = DoorType::BlazeOpen;
                self.level.lines[line].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        self.new_door(sec, d);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { type_: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        self.level.sectors[sec].special = 0;
        self.new_door(sec, d);
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door { type_: DoorType::RaiseIn5Mins, sector: sec, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        self.level.sectors[sec].special = 0;
        self.new_door(sec, d);
    }

    // ---------------- floors (§6) ----------------

    fn new_floor(&mut self, sec: usize, f: Floor) -> usize {
        let id = self.alloc_mover(Mover::Floor(f));
        self.level.sectors[sec].specialdata = Some(id);
        id
    }

    fn texture_height(&self, t: i32) -> Fixed {
        match self.tex.textures.get(t.max(0) as usize) {
            Some(tx) => tx.height << FRACBITS,
            None => 0,
        }
    }

    pub fn ev_do_floor(&mut self, tag: i32, line: Option<usize>, type_: FloorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.level.sectors[sec].clone();
            let mut f = Floor { type_, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match type_ {
                FloorType::LowerFloor => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                }
                FloorType::LowerFloorToLowest => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                }
                FloorType::TurboLower => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if self.gameversion == GameVersion::V1_2 || f.floordestheight != s.floorheight {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if type_ == FloorType::RaiseFloorCrush {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > s.ceilingheight {
                        f.floordestheight = s.ceilingheight;
                    }
                    if type_ == FloorType::RaiseFloorCrush {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                FloorType::RaiseFloorTurbo => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
                }
                FloorType::RaiseFloorToNearest => {
                    f.direction = 1;
                    f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
                }
                FloorType::RaiseFloor24 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                }
                FloorType::RaiseFloor512 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(512 * FRACUNIT);
                }
                FloorType::RaiseFloor24AndChange => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.level.lines[l].frontsector;
                        self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                        self.level.sectors[sec].special = self.level.sectors[fs].special;
                    }
                }
                FloorType::RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    for i in 0..s.linecount {
                        let li = self.level.sector_line(sec, i);
                        let l = &self.level.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                if let Some(sd) = self.level.side_of_line(li, side) {
                                    let h = self.texture_height(self.level.sides[sd].bottomtexture);
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = s.floorheight.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = s.floorpic;
                    let mut count = s.linecount;
                    let mut i = 0;
                    while i < count {
                        let li = match self.level.sector_line_any(sec, i) {
                            Some(l) => l,
                            None => break,
                        };
                        let l = &self.level.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            let s0 = self.level.side_of_line(li, 0).map(|sd| self.level.sides[sd].sector);
                            let other = if s0 == Some(sec) {
                                self.level.side_of_line(li, 1).map(|sd| self.level.sides[sd].sector)
                            } else {
                                s0
                            };
                            if let Some(o) = other {
                                if self.gameversion == GameVersion::V1_2 || self.level.sectors[o].floorheight == f.floordestheight {
                                    f.texture = self.level.sectors[o].floorpic;
                                    f.newspecial = self.level.sectors[o].special;
                                    break;
                                }
                                count = self.level.sectors[o].linecount;
                            }
                        }
                        i += 1;
                    }
                }
                FloorType::DonutRaise => {}
            }
            self.new_floor(sec, f);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { type_: FloorType::LowerFloor, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            self.new_floor(sec, f);
            let texture = self.level.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                let n = self.level.sectors[sec].linecount;
                for i in 0..n {
                    let li = self.level.sector_line(sec, i);
                    let l = &self.level.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != secnum as usize {
                        continue;
                    }
                    let tsec = match l.backsector {
                        Some(b) => b,
                        None => continue,
                    };
                    if self.level.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.level.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = Floor { type_: FloorType::LowerFloor, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    self.new_floor(sec, f);
                    ok = true;
                    break;
                }
                if !ok {
                    break;
                }
            }
        }
        rtn
    }

    pub fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            if self.level.sectors[s1].linecount == 0 {
                break;
            }
            let l0 = self.level.sector_line(s1, 0);
            let s2 = match self.get_next_sector(l0, s1) {
                Some(s) => s,
                None => break,
            };
            let n = self.level.sectors[s2].linecount;
            for i in 0..n {
                let li = self.level.sector_line(s2, i);
                let s3 = self.level.lines[li].backsector;
                if s3 == Some(s1) {
                    continue;
                }
                let (h, pic) = match s3 {
                    Some(s) => (self.level.sectors[s].floorheight, self.level.sectors[s].floorpic),
                    None => (0, 22),
                };
                let f = Floor { type_: FloorType::DonutRaise, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: h, speed: FLOORSPEED / 2 };
                self.new_floor(s2, f);
                let f = Floor { type_: FloorType::LowerFloor, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: h, speed: FLOORSPEED / 2 };
                self.new_floor(s1, f);
                break;
            }
        }
        rtn
    }

    // ---------------- ceilings (§7) ----------------

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..MAXCEILINGS {
            if let Some(id) = self.activeceilings[i] {
                if let Some(Mover::Ceiling(c)) = self.movers[id].as_mut() {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                        c.active = true;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..MAXCEILINGS {
            if let Some(id) = self.activeceilings[i] {
                if let Some(Mover::Ceiling(c)) = self.movers[id].as_mut() {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.active = false;
                        c.direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    pub fn add_active_ceiling(&mut self, id: usize) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i].is_none() {
                self.activeceilings[i] = Some(id);
                return;
            }
        }
    }

    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] == Some(id) {
                if let Some(Mover::Ceiling(c)) = self.movers[id] {
                    self.level.sectors[c.sector].specialdata = None;
                }
                self.remove_mover(id);
                self.activeceilings[i] = None;
                return;
            }
        }
    }

    pub fn ev_do_ceiling(&mut self, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        if matches!(type_, CEIL_FAST_CRUSH_AND_RAISE | CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE) {
            self.activate_in_stasis_ceiling(tag);
        }
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.level.sectors[sec].clone();
            let mut c = Ceiling { type_, sector: sec, active: true, ..Default::default() };
            match type_ {
                CEIL_FAST_CRUSH_AND_RAISE => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                    if type_ == CEIL_SILENT_CRUSH_AND_RAISE || type_ == CEIL_CRUSH_AND_RAISE {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if type_ != CEIL_LOWER_TO_FLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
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
            c.tag = s.tag;
            let id = self.alloc_mover(Mover::Ceiling(c));
            self.level.sectors[sec].specialdata = Some(id);
            self.add_active_ceiling(id);
        }
        rtn
    }

    // ---------------- lifts (§8) ----------------

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..MAXPLATS {
            if let Some(id) = self.activeplats[i] {
                if let Some(Mover::Plat(p)) = self.movers[id].as_mut() {
                    if p.tag == tag && p.status == PLAT_IN_STASIS {
                        p.status = p.oldstatus;
                        p.active = true;
                    }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..MAXPLATS {
            if let Some(id) = self.activeplats[i] {
                if let Some(Mover::Plat(p)) = self.movers[id].as_mut() {
                    if p.status != PLAT_IN_STASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PLAT_IN_STASIS;
                        p.active = false;
                    }
                }
            }
        }
    }

    pub fn add_active_plat(&mut self, id: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i].is_none() {
                self.activeplats[i] = Some(id);
                return;
            }
        }
        fatal("P_AddActivePlat: no more plats!");
    }

    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i] == Some(id) {
                if let Some(Mover::Plat(p)) = self.movers[id] {
                    self.level.sectors[p.sector].specialdata = None;
                }
                self.remove_mover(id);
                self.activeplats[i] = None;
                return;
            }
        }
        fatal("P_RemoveActivePlat: can't find plat!");
    }

    pub fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.level.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        if type_ == PLAT_PERPETUAL_RAISE {
            self.activate_in_stasis_plat(tag);
        }
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut p = Plat { type_, sector: sec, crush: 0, tag, active: true, ..Default::default() };
            let fh = self.level.sectors[sec].floorheight;
            let front_floorpic = {
                let sd = self.level.lines[line].sidenum[0] as u16 as usize;
                let fs = self.level.sides[sd].sector;
                self.level.sectors[fs].floorpic
            };
            let mut snd = sfx::PSTART;
            match type_ {
                PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[sec].floorpic = front_floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.level.sectors[sec].special = 0;
                    snd = sfx::STNMOV;
                }
                PLAT_RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[sec].floorpic = front_floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    snd = sfx::STNMOV;
                }
                PLAT_DOWN_WAIT_UP_STAY => {
                    p.speed = PLATSPEED * 4;
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * 3;
                    p.status = PLAT_DOWN;
                }
                PLAT_BLAZE_DWUS => {
                    p.speed = PLATSPEED * 8;
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * 3;
                    p.status = PLAT_DOWN;
                }
                PLAT_PERPETUAL_RAISE => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < fh {
                        p.high = fh;
                    }
                    p.wait = 35 * 3;
                    p.status = self.rng.p_random() & 1;
                }
                _ => {}
            }
            let id = self.alloc_mover(Mover::Plat(p));
            self.level.sectors[sec].specialdata = Some(id);
            self.sector_sound(sec, snd);
            self.add_active_plat(id);
        }
        rtn
    }

    // ---------------- lights (§4) ----------------

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let ll = self.level.sectors[sec].lightlevel;
        let f = FireFlicker { sector: sec, count: 4, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll) + 16 };
        self.alloc_mover(Mover::Flicker(f));
    }

    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let ll = self.level.sectors[sec].lightlevel;
        let mut f = LightFlash { sector: sec, count: 0, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll), maxtime: 64, mintime: 7 };
        f.count = (self.rng.p_random() & f.maxtime) + 1;
        self.alloc_mover(Mover::Flash(f));
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let ll = self.level.sectors[sec].lightlevel;
        let mut f = Strobe { sector: sec, count: 0, minlight: self.find_min_surrounding_light(sec, ll), maxlight: ll, darktime: fast_or_slow, brighttime: 5 };
        if f.minlight == f.maxlight {
            f.minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        f.count = if !in_sync { (self.rng.p_random() & 7) + 1 } else { 1 };
        self.alloc_mover(Mover::Strobe(f));
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let ll = self.level.sectors[sec].lightlevel;
        let g = Glow { sector: sec, minlight: self.find_min_surrounding_light(sec, ll), maxlight: ll, direction: -1 };
        self.level.sectors[sec].special = 0;
        self.alloc_mover(Mover::Glow(g));
    }

    pub fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(sec, 35, false);
        }
    }

    pub fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for j in 0..self.level.numsectors {
            if self.level.sectors[j].tag == tag {
                let mut min = self.level.sectors[j].lightlevel;
                for o in self.neighbors(j) {
                    if self.level.sectors[o].lightlevel < min {
                        min = self.level.sectors[o].lightlevel;
                    }
                }
                self.level.sectors[j].lightlevel = min;
            }
        }
    }

    pub fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag == tag {
                if bright == 0 {
                    for o in self.neighbors(i) {
                        if self.level.sectors[o].lightlevel > bright {
                            bright = self.level.sectors[o].lightlevel;
                        }
                    }
                }
                self.level.sectors[i].lightlevel = bright;
            }
        }
    }
}
