//! Chapter 08 §4 to §8: lights, doors, floors, ceilings, lifts.
use super::level::*;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

#[derive(Clone, Debug)]
pub struct Door {
    pub type_: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Debug)]
pub struct Floor {
    pub type_: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

#[derive(Clone, Debug)]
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
    pub listed: bool,
}

#[derive(Clone, Debug)]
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
}

#[derive(Clone, Debug)]
pub struct Light {
    pub kind: i32, // 0 broken, 1 strobe, 2 fire, 3 glow
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
    pub darktime: i32,
    pub brighttime: i32,
    pub direction: i32,
}

#[derive(Clone, Debug)]
pub enum MoverKind {
    Door(Door),
    Floor(Floor),
    Ceiling(Ceiling),
    Plat(Plat),
    Light(Light),
}

pub struct Mover {
    pub kind: MoverKind,
    pub active: bool,
}

// door types
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISEIN5MINS: i32 = 4;
pub const DOOR_BLAZERAISE: i32 = 5;
pub const DOOR_BLAZEOPEN: i32 = 6;
pub const DOOR_BLAZECLOSE: i32 = 7;

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;
pub const PLATSPEED: Fixed = FRACUNIT;

// floor types
pub const LOWER_FLOOR: i32 = 0;
pub const LOWER_FLOOR_TO_LOWEST: i32 = 1;
pub const TURBO_LOWER: i32 = 2;
pub const RAISE_FLOOR: i32 = 3;
pub const RAISE_FLOOR_TO_NEAREST: i32 = 4;
pub const RAISE_TO_TEXTURE: i32 = 5;
pub const LOWER_AND_CHANGE: i32 = 6;
pub const RAISE_FLOOR_24: i32 = 7;
pub const RAISE_FLOOR_24_AND_CHANGE: i32 = 8;
pub const RAISE_FLOOR_CRUSH: i32 = 9;
pub const RAISE_FLOOR_TURBO: i32 = 10;
pub const DONUT_RAISE: i32 = 11;
pub const RAISE_FLOOR_512: i32 = 12;

// ceiling types
pub const LOWER_TO_FLOOR: i32 = 0;
pub const RAISE_TO_HIGHEST: i32 = 1;
pub const LOWER_AND_CRUSH: i32 = 2;
pub const CRUSH_AND_RAISE: i32 = 3;
pub const FAST_CRUSH_AND_RAISE: i32 = 4;
pub const SILENT_CRUSH_AND_RAISE: i32 = 5;

// plat types
pub const PERPETUAL_RAISE: i32 = 0;
pub const DOWN_WAIT_UP_STAY: i32 = 1;
pub const RAISE_AND_CHANGE: i32 = 2;
pub const RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
pub const BLAZE_DWUS: i32 = 4;

impl Game {
    pub fn add_mover(&mut self, kind: MoverKind) -> u32 {
        let id = self.movers.len() as u32;
        self.movers.push(Mover { kind, active: true });
        self.thinkers.push(Thinker { kind: ThinkerKind::Mover(id), removed: false });
        id
    }

    fn end_mover(&mut self, id: u32, sector: usize) {
        self.movers[id as usize].active = false;
        self.level.sectors[sector].specialdata = None;
    }

    // ---- neighbors (§0.2) ----
    pub fn get_next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.level.sectors[sec].floorheight;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.level.sectors[o].floorheight < floor {
                    floor = self.level.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.level.sectors[o].floorheight > floor {
                    floor = self.level.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut heights: Vec<Fixed> = Vec::new();
        let mut height = currentheight;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.level.sectors[o].floorheight > height {
                    heights.push(self.level.sectors[o].floorheight);
                    if heights.len() == 22 {
                        height = self.level.sectors[o].floorheight;
                    }
                    if heights.len() >= 23 {
                        crate::fatal("Sector with more than 22 adjoining sectors");
                    }
                }
            }
        }
        if heights.is_empty() {
            return currentheight;
        }
        *heights.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.level.sectors[o].ceilingheight < height {
                    height = self.level.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.level.sectors[o].ceilingheight > height {
                    height = self.level.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.level.sectors[o].lightlevel < min {
                    min = self.level.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = start + 1;
        while (i as usize) < self.level.numsectors {
            if self.level.sectors[i as usize].tag == tag {
                return i;
            }
            i += 1;
        }
        -1
    }

    // ---- §5.1 ----
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        if !ceiling {
            let fh = self.level.sectors[sec].floorheight;
            if direction == -1 {
                if fh.wrapping_sub(speed) < dest {
                    self.level.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.level.sectors[sec].floorheight = fh;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sec].floorheight = fh.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        self.level.sectors[sec].floorheight = fh;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if fh.wrapping_add(speed) > dest {
                    self.level.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.level.sectors[sec].floorheight = fh;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sec].floorheight = fh.wrapping_add(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.level.sectors[sec].floorheight = fh;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
            }
        } else {
            let ch = self.level.sectors[sec].ceilingheight;
            if direction == -1 {
                if ch.wrapping_sub(speed) < dest {
                    self.level.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.level.sectors[sec].ceilingheight = ch;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sec].ceilingheight = ch.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.level.sectors[sec].ceilingheight = ch;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if ch.wrapping_add(speed) > dest {
                    self.level.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.level.sectors[sec].ceilingheight = ch;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.level.sectors[sec].ceilingheight = ch.wrapping_add(speed);
                    self.change_sector(sec, crunch);
                }
            }
        }
        MoveResult::Ok
    }

    pub fn run_mover(&mut self, id: u32) {
        if !self.movers[id as usize].active {
            return;
        }
        let kind = self.movers[id as usize].kind.clone();
        match kind {
            MoverKind::Door(d) => self.t_vertical_door(id, d),
            MoverKind::Floor(f) => self.t_move_floor(id, f),
            MoverKind::Ceiling(c) => self.t_move_ceiling(id, c),
            MoverKind::Plat(p) => self.t_plat_raise(id, p),
            MoverKind::Light(l) => self.t_light(id, l),
        }
    }

    fn set_kind(&mut self, id: u32, k: MoverKind) {
        if self.movers[id as usize].active {
            self.movers[id as usize].kind = k;
        }
    }

    // ---- doors ----
    fn t_vertical_door(&mut self, id: u32, mut d: Door) {
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DOOR_BLAZERAISE => {
                            d.direction = -1;
                            self.start_sector_sound(d.sector, sfx::BDCLS);
                        }
                        DOOR_NORMAL => {
                            d.direction = -1;
                            self.start_sector_sound(d.sector, sfx::DORCLS);
                        }
                        DOOR_CLOSE30OPEN => {
                            d.direction = 1;
                            self.start_sector_sound(d.sector, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DOOR_RAISEIN5MINS {
                    d.direction = 1;
                    d.type_ = DOOR_NORMAL;
                    self.start_sector_sound(d.sector, sfx::DOROPN);
                }
            }
            -1 => {
                let dest = self.level.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, dest, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZERAISE | DOOR_BLAZECLOSE => {
                            self.end_mover(id, d.sector);
                            self.start_sector_sound(d.sector, sfx::BDCLS);
                            return;
                        }
                        DOOR_NORMAL | DOOR_CLOSE => {
                            self.end_mover(id, d.sector);
                            return;
                        }
                        DOOR_CLOSE30OPEN => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DOOR_BLAZECLOSE | DOOR_CLOSE => {}
                        _ => {
                            d.direction = 1;
                            self.start_sector_sound(d.sector, sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZERAISE | DOOR_NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DOOR_CLOSE30OPEN | DOOR_BLAZEOPEN | DOOR_OPEN => {
                            self.end_mover(id, d.sector);
                            return;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.set_kind(id, MoverKind::Door(d));
    }

    pub fn ev_do_door(&mut self, li: usize, type_: i32) -> bool {
        let tag = self.level.lines[li].tag;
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
                DOOR_BLAZECLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.start_sector_sound(sec, sfx::BDCLS);
                }
                DOOR_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.start_sector_sound(sec, sfx::DORCLS);
                }
                DOOR_CLOSE30OPEN => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.start_sector_sound(sec, sfx::DORCLS);
                }
                DOOR_BLAZERAISE | DOOR_BLAZEOPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ceil {
                        self.start_sector_sound(sec, sfx::BDOPN);
                    }
                }
                DOOR_NORMAL | DOOR_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ceil {
                        self.start_sector_sound(sec, sfx::DOROPN);
                    }
                }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Door(d));
            self.level.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    pub fn ev_do_locked_door(&mut self, li: usize, type_: i32, thing: MobjId) -> bool {
        let p = match self.mobjs[thing as usize].player {
            Some(p) => p,
            None => return false,
        };
        let special = self.level.lines[li].special;
        let (c1, c2, key) = match special {
            99 | 133 => (0, 5, "need blue key for switch"),
            134 | 135 => (2, 3, "need red key for switch"),
            136 | 137 => (1, 4, "need yellow key for switch"),
            _ => return self.ev_do_door(li, type_),
        };
        if !self.players[p].cards[c1] && !self.players[p].cards[c2] {
            let msg = self.text(key);
            self.players[p].message = Some(msg);
            self.start_sound(None, sfx::OOF);
            return false;
        }
        self.ev_do_door(li, type_)
    }

    /// §5.4 direct doors
    pub fn ev_vertical_door(&mut self, li: usize, thing: MobjId) {
        let special = self.level.lines[li].special;
        let player = self.mobjs[thing as usize].player;
        let keyinfo = match special {
            26 | 32 => Some((0, 5, "need blue key for door")),
            27 | 34 => Some((1, 4, "need yellow key for door")),
            28 | 33 => Some((2, 3, "need red key for door")),
            _ => None,
        };
        if let Some((c1, c2, key)) = keyinfo {
            let p = match player {
                Some(p) => p,
                None => return,
            };
            if !self.players[p].cards[c1] && !self.players[p].cards[c2] {
                let msg = self.text(key);
                self.players[p].message = Some(msg);
                self.start_sound(None, sfx::OOF);
                return;
            }
        }
        let s1 = self.level.lines[li].sidenum[1];
        if s1 == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.level.sides[s1 as u16 as usize].sector;
        if let Some(sd) = self.level.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let mut kind = self.movers[sd as usize].kind.clone();
                match &mut kind {
                    MoverKind::Door(d) => {
                        if d.direction == -1 {
                            d.direction = 1;
                        } else {
                            if player.is_none() {
                                return;
                            }
                            d.direction = -1;
                        }
                    }
                    MoverKind::Plat(p) => {
                        if p.wait == -1 {
                            p.wait = 1;
                        } else if player.is_some() {
                            p.wait = -1;
                        }
                    }
                    MoverKind::Ceiling(c) => {
                        if c.speed == -1 {
                            c.speed = 1;
                        } else if player.is_some() {
                            c.speed = -1;
                        }
                    }
                    MoverKind::Floor(f) => {
                        if f.newspecial == -1 {
                            f.newspecial = 1;
                        } else if player.is_some() {
                            f.newspecial = -1;
                        }
                    }
                    _ => {}
                }
                self.movers[sd as usize].kind = kind;
                return;
            }
        }
        match special {
            117 | 118 => self.start_sector_sound(sec, sfx::BDOPN),
            _ => self.start_sector_sound(sec, sfx::DOROPN),
        }
        let mut d = Door { type_: DOOR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DOOR_NORMAL,
            31 | 32 | 33 | 34 => {
                d.type_ = DOOR_OPEN;
                self.level.lines[li].special = 0;
            }
            117 => {
                d.type_ = DOOR_BLAZERAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = DOOR_BLAZEOPEN;
                self.level.lines[li].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_mover(MoverKind::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { type_: DOOR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        let id = self.add_mover(MoverKind::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door { type_: DOOR_RAISEIN5MINS, sector: sec, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let id = self.add_mover(MoverKind::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }

    // ---- floors ----
    fn t_move_floor(&mut self, id: u32, f: Floor) {
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.start_sector_sound(f.sector, sfx::STNMOV);
        }
        if res == MoveResult::PastDest {
            self.level.sectors[f.sector].specialdata = None;
            if f.direction == 1 && f.type_ == DONUT_RAISE {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            } else if f.direction == -1 && f.type_ == LOWER_AND_CHANGE {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            }
            self.movers[id as usize].active = false;
            self.start_sector_sound(f.sector, sfx::PSTOP);
        }
    }

    pub fn ev_do_floor(&mut self, li: usize, type_: i32) -> bool {
        let tag = self.level.lines[li].tag;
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
                LOWER_FLOOR => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                }
                LOWER_FLOOR_TO_LOWEST => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                }
                TURBO_LOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if f.floordestheight != s.floorheight {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                RAISE_FLOOR_CRUSH | RAISE_FLOOR => {
                    if type_ == RAISE_FLOOR_CRUSH {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > s.ceilingheight {
                        f.floordestheight = s.ceilingheight;
                    }
                    if type_ == RAISE_FLOOR_CRUSH {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                RAISE_FLOOR_TURBO => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
                }
                RAISE_FLOOR_TO_NEAREST => {
                    f.direction = 1;
                    f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
                }
                RAISE_FLOOR_24 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                }
                RAISE_FLOOR_512 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(512 * FRACUNIT);
                }
                RAISE_FLOOR_24_AND_CHANGE => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                    let fs = self.level.lines[li].frontsector;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    self.level.sectors[sec].special = self.level.sectors[fs].special;
                }
                RAISE_TO_TEXTURE => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    for &l in self.level.sector_lines(sec).to_vec().iter() {
                        let ln = &self.level.lines[l];
                        if ln.flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                let sn = ln.sidenum[side];
                                let bt = if sn >= 0 { self.level.sides[sn as u16 as usize].bottomtexture } else { 0 };
                                let h = self.assets.texture_height(bt) << FRACBITS;
                                if bt >= 0 && h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                    f.floordestheight = s.floorheight.wrapping_add(minsize);
                }
                LOWER_AND_CHANGE => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = s.floorpic;
                    // search with the line count of the sector looked at last (original mistake)
                    let mut count = s.line_count;
                    let mut i = 0usize;
                    let start = s.line_start;
                    while i < count {
                        let gi = start + i;
                        if gi >= self.level.linebuffer.len() {
                            break;
                        }
                        let l = self.level.linebuffer[gi];
                        let ln = &self.level.lines[l];
                        if ln.flags & ML_TWOSIDED != 0 {
                            let other_side = if ln.sidenum[0] >= 0 && self.level.sides[ln.sidenum[0] as u16 as usize].sector == sec { 1 } else { 0 };
                            let sn = ln.sidenum[other_side];
                            if sn >= 0 {
                                let o = self.level.sides[sn as u16 as usize].sector;
                                count = self.level.sectors[o].line_count;
                                if self.level.sectors[o].floorheight == f.floordestheight {
                                    f.texture = self.level.sectors[o].floorpic;
                                    f.newspecial = self.level.sectors[o].special;
                                    break;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Floor(f));
            self.level.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, li: usize, fast: bool) -> bool {
        let tag = self.level.lines[li].tag;
        let (speed, stairsize) = if fast { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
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
            let f = Floor { type_: LOWER_FLOOR, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let id = self.add_mover(MoverKind::Floor(f));
            self.level.sectors[sec].specialdata = Some(id);
            let texture = self.level.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                let lines = self.level.sector_lines(sec).to_vec();
                for l in lines {
                    let ln = &self.level.lines[l];
                    if ln.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    let tsec = ln.frontsector;
                    if tsec != sec {
                        continue;
                    }
                    let nsec = match ln.backsector {
                        Some(b) => b,
                        None => continue,
                    };
                    if self.level.sectors[nsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.level.sectors[nsec].specialdata.is_some() {
                        continue;
                    }
                    sec = nsec;
                    secnum = nsec as i32;
                    let f = Floor { type_: LOWER_FLOOR, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let id = self.add_mover(MoverKind::Floor(f));
                    self.level.sectors[sec].specialdata = Some(id);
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

    pub fn ev_do_donut(&mut self, li: usize) -> bool {
        let tag = self.level.lines[li].tag;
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
            let first = match self.level.sector_lines(s1).first() {
                Some(&l) => l,
                None => continue,
            };
            let s2 = match self.get_next_sector(first, s1) {
                Some(s) => s,
                None => break,
            };
            let lines = self.level.sector_lines(s2).to_vec();
            for l in lines {
                let ln = &self.level.lines[l];
                let back = ln.backsector;
                if back == Some(s1) {
                    continue;
                }
                let (dest, tex) = match back {
                    None => (0, 22),
                    Some(s3) => (self.level.sectors[s3].floorheight, self.level.sectors[s3].floorpic),
                };
                let f = Floor { type_: DONUT_RAISE, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: tex, floordestheight: dest, speed: FLOORSPEED / 2 };
                let id = self.add_mover(MoverKind::Floor(f));
                self.level.sectors[s2].specialdata = Some(id);
                let f = Floor { type_: LOWER_FLOOR, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: dest, speed: FLOORSPEED / 2 };
                let id = self.add_mover(MoverKind::Floor(f));
                self.level.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---- ceilings ----
    fn t_move_ceiling(&mut self, id: u32, mut c: Ceiling) {
        match c.direction {
            0 => {}
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, true, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != SILENT_CRUSH_AND_RAISE {
                    self.start_sector_sound(c.sector, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        RAISE_TO_HIGHEST => {
                            self.remove_active_ceiling(id, &c);
                            return;
                        }
                        SILENT_CRUSH_AND_RAISE => {
                            self.start_sector_sound(c.sector, sfx::PSTOP);
                            c.direction = -1;
                        }
                        FAST_CRUSH_AND_RAISE | CRUSH_AND_RAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, true, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != SILENT_CRUSH_AND_RAISE {
                    self.start_sector_sound(c.sector, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        SILENT_CRUSH_AND_RAISE => {
                            self.start_sector_sound(c.sector, sfx::PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CRUSH_AND_RAISE => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        FAST_CRUSH_AND_RAISE => c.direction = 1,
                        LOWER_AND_CRUSH | LOWER_TO_FLOOR => {
                            self.remove_active_ceiling(id, &c);
                            return;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.type_ {
                        SILENT_CRUSH_AND_RAISE | CRUSH_AND_RAISE | LOWER_AND_CRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.set_kind(id, MoverKind::Ceiling(c));
    }

    fn remove_active_ceiling(&mut self, id: u32, c: &Ceiling) {
        if let Some(slot) = self.activeceilings.iter().position(|&x| x == Some(id)) {
            self.level.sectors[c.sector].specialdata = None;
            self.movers[id as usize].active = false;
            self.activeceilings[slot] = None;
        }
        // not listed: it stays and arrives again every tic
    }

    pub fn ev_do_ceiling(&mut self, li: usize, type_: i32) -> bool {
        let tag = self.level.lines[li].tag;
        if matches!(type_, FAST_CRUSH_AND_RAISE | SILENT_CRUSH_AND_RAISE | CRUSH_AND_RAISE) {
            self.activate_in_stasis_ceiling(tag);
        }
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
            let mut c = Ceiling { type_, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: s.tag, olddirection: 0, listed: false };
            match type_ {
                FAST_CRUSH_AND_RAISE => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                SILENT_CRUSH_AND_RAISE | CRUSH_AND_RAISE | LOWER_AND_CRUSH | LOWER_TO_FLOOR => {
                    if type_ != LOWER_AND_CRUSH && type_ != LOWER_TO_FLOOR {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if type_ != LOWER_TO_FLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                }
                RAISE_TO_HIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Ceiling(c));
            self.level.sectors[sec].specialdata = Some(id);
            if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) {
                self.activeceilings[slot] = Some(id);
            }
        }
        rtn
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..self.activeceilings.len() {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = &mut self.movers[id as usize].kind {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, li: usize) -> bool {
        let tag = self.level.lines[li].tag;
        let mut rtn = false;
        for i in 0..self.activeceilings.len() {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = &mut self.movers[id as usize].kind {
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

    // ---- lifts ----
    fn t_plat_raise(&mut self, id: u32, mut p: Plat) {
        match p.status {
            0 => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if (p.type_ == RAISE_AND_CHANGE || p.type_ == RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.start_sector_sound(p.sector, sfx::STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.start_sector_sound(p.sector, sfx::PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.start_sector_sound(p.sector, sfx::PSTOP);
                    match p.type_ {
                        BLAZE_DWUS | DOWN_WAIT_UP_STAY | RAISE_AND_CHANGE | RAISE_TO_NEAREST_AND_CHANGE => {
                            self.remove_active_plat(id, &p);
                            return;
                        }
                        _ => {}
                    }
                }
            }
            1 => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, false, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.start_sector_sound(p.sector, sfx::PSTOP);
                }
            }
            2 => {
                p.count -= 1;
                if p.count == 0 {
                    if self.level.sectors[p.sector].floorheight == p.low {
                        p.status = 0;
                    } else {
                        p.status = 1;
                    }
                    self.start_sector_sound(p.sector, sfx::PSTART);
                }
            }
            _ => {}
        }
        self.set_kind(id, MoverKind::Plat(p));
    }

    fn remove_active_plat(&mut self, id: u32, p: &Plat) {
        if let Some(slot) = self.activeplats.iter().position(|&x| x == Some(id)) {
            self.level.sectors[p.sector].specialdata = None;
            self.movers[id as usize].active = false;
            self.activeplats[slot] = None;
        } else {
            crate::fatal("P_RemoveActivePlat: can't find plat!");
        }
    }

    pub fn ev_do_plat(&mut self, li: usize, type_: i32, amount: i32) -> bool {
        let tag = self.level.lines[li].tag;
        if type_ == PERPETUAL_RAISE {
            self.activate_in_stasis_plat(tag);
        }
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
            let mut p = Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, type_ };
            match type_ {
                RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.lines[li].frontsector;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(sec, s.floorheight);
                    p.wait = 0;
                    p.status = 0;
                    self.level.sectors[sec].special = 0;
                    self.start_sector_sound(sec, sfx::STNMOV);
                }
                RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.lines[li].frontsector;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    p.high = s.floorheight.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = 0;
                    self.start_sector_sound(sec, sfx::STNMOV);
                }
                DOWN_WAIT_UP_STAY | BLAZE_DWUS => {
                    p.speed = if type_ == BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > s.floorheight {
                        p.low = s.floorheight;
                    }
                    p.high = s.floorheight;
                    p.wait = 35 * PLATWAIT;
                    p.status = 1;
                    self.start_sector_sound(sec, sfx::PSTART);
                }
                PERPETUAL_RAISE => {
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > s.floorheight {
                        p.low = s.floorheight;
                    }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < s.floorheight {
                        p.high = s.floorheight;
                    }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.rng.p_random() & 1;
                    self.start_sector_sound(sec, sfx::PSTART);
                }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Plat(p));
            self.level.sectors[sec].specialdata = Some(id);
            match self.activeplats.iter().position(|x| x.is_none()) {
                Some(slot) => self.activeplats[slot] = Some(id),
                None => crate::fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..self.activeplats.len() {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = &mut self.movers[id as usize].kind {
                    if p.tag == tag && p.status == 3 {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
        for i in 0..self.activeplats.len() {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = &mut self.movers[id as usize].kind {
                    if p.status != 3 && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = 3;
                    }
                }
            }
        }
    }

    // ---- lights ----
    fn t_light(&mut self, id: u32, mut l: Light) {
        let sec = l.sector;
        match l.kind {
            0 => {
                l.count -= 1;
                if l.count != 0 {
                    self.set_kind(id, MoverKind::Light(l));
                    return;
                }
                if self.level.sectors[sec].lightlevel == l.maxlight {
                    self.level.sectors[sec].lightlevel = l.minlight;
                    l.count = (self.rng.p_random() & l.mintime) + 1;
                } else {
                    self.level.sectors[sec].lightlevel = l.maxlight;
                    l.count = (self.rng.p_random() & l.maxtime) + 1;
                }
            }
            1 => {
                l.count -= 1;
                if l.count != 0 {
                    self.set_kind(id, MoverKind::Light(l));
                    return;
                }
                if self.level.sectors[sec].lightlevel == l.minlight {
                    self.level.sectors[sec].lightlevel = l.maxlight;
                    l.count = l.brighttime;
                } else {
                    self.level.sectors[sec].lightlevel = l.minlight;
                    l.count = l.darktime;
                }
            }
            2 => {
                l.count -= 1;
                if l.count != 0 {
                    self.set_kind(id, MoverKind::Light(l));
                    return;
                }
                let amount = (self.rng.p_random() & 3) * 16;
                if self.level.sectors[sec].lightlevel - amount < l.minlight {
                    self.level.sectors[sec].lightlevel = l.minlight;
                } else {
                    self.level.sectors[sec].lightlevel = l.maxlight - amount;
                }
                l.count = 4;
            }
            _ => {
                let s = &mut self.level.sectors[sec];
                if l.direction == -1 {
                    s.lightlevel -= 8;
                    if s.lightlevel <= l.minlight {
                        s.lightlevel += 8;
                        l.direction = 1;
                    }
                } else {
                    s.lightlevel += 8;
                    if s.lightlevel >= l.maxlight {
                        s.lightlevel -= 8;
                        l.direction = -1;
                    }
                }
            }
        }
        self.level.sectors[sec].lightlevel = self.level.sectors[sec].lightlevel as i16 as i32;
        self.set_kind(id, MoverKind::Light(l));
    }

    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.rng.p_random() & 64) + 1;
        self.add_mover(MoverKind::Light(Light { kind: 0, sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7, darktime: 0, brighttime: 0, direction: 0 }));
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, fasttime: i32, in_sync: bool) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        let count = if !in_sync { (self.rng.p_random() & 7) + 1 } else { 1 };
        self.add_mover(MoverKind::Light(Light { kind: 1, sector: sec, count, maxlight, minlight, maxtime: 0, mintime: 0, darktime: fasttime, brighttime: 5, direction: 0 }));
    }

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.add_mover(MoverKind::Light(Light { kind: 2, sector: sec, count: 4, maxlight, minlight, maxtime: 0, mintime: 0, darktime: 0, brighttime: 0, direction: 0 }));
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.level.sectors[sec].special = 0;
        self.add_mover(MoverKind::Light(Light { kind: 3, sector: sec, count: 0, maxlight, minlight, maxtime: 0, mintime: 0, darktime: 0, brighttime: 0, direction: -1 }));
    }

    pub fn ev_start_light_strobing(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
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

    pub fn ev_turn_tag_lights_off(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
        for s in 0..self.level.numsectors {
            if self.level.sectors[s].tag == tag {
                let mut min = self.level.sectors[s].lightlevel;
                for &l in self.level.sector_lines(s) {
                    if let Some(t) = self.get_next_sector(l, s) {
                        if self.level.sectors[t].lightlevel < min {
                            min = self.level.sectors[t].lightlevel;
                        }
                    }
                }
                self.level.sectors[s].lightlevel = min;
            }
        }
    }

    pub fn ev_light_turn_on(&mut self, li: usize, bright: i32) {
        let tag = self.level.lines[li].tag;
        let mut bright = bright;
        for s in 0..self.level.numsectors {
            if self.level.sectors[s].tag == tag {
                if bright == 0 {
                    for &l in self.level.sector_lines(s) {
                        if let Some(t) = self.get_next_sector(l, s) {
                            if self.level.sectors[t].lightlevel > bright {
                                bright = self.level.sectors[t].lightlevel;
                            }
                        }
                    }
                }
                self.level.sectors[s].lightlevel = bright;
            }
        }
    }
}
