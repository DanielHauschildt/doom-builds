//! Doors, floors, ceilings, lifts and changing lights (chapter 08 §4–8).
use super::data::sfx;
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::sound::Origin;
use super::{Game, Thinker};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum CeilingType {
    LowerToFloor = 0,
    RaiseToHighest = 1,
    LowerAndCrush = 2,
    CrushAndRaise = 3,
    FastCrushAndRaise = 4,
    SilentCrushAndRaise = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PlatType {
    PerpetualRaise = 0,
    DownWaitUpStay = 1,
    RaiseAndChange = 2,
    RaiseToNearestAndChange = 3,
    BlazeDwus = 4,
}

pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_IN_STASIS: i32 = 3;

#[derive(Clone, Debug)]
pub struct Door {
    pub dtype: DoorType,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Debug)]
pub struct Floor {
    pub ftype: FloorType,
    pub crush: i32,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

#[derive(Clone, Debug)]
pub struct Ceiling {
    pub ctype: CeilingType,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}

#[derive(Clone, Debug)]
pub struct Plat {
    pub ptype: PlatType,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
}

#[derive(Clone, Debug)]
pub enum MoverKind {
    Door(Door),
    Floor(Floor),
    Ceiling(Ceiling),
    Plat(Plat),
    /// broken light: count, maxlight, minlight, maxtime, mintime
    Flash { count: i32, maxlight: i32, minlight: i32, maxtime: i32, mintime: i32 },
    Strobe { count: i32, minlight: i32, maxlight: i32, darktime: i32, brighttime: i32 },
    Fire { count: i32, maxlight: i32, minlight: i32 },
    Glow { minlight: i32, maxlight: i32, direction: i32 },
}

#[derive(Clone, Debug)]
pub struct Mover {
    pub sector: usize,
    pub kind: MoverKind,
    pub removed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

const VDOORSPEED: Fixed = FRACUNIT * 2;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;
const STROBEBRIGHT: i32 = 5;
const GLOWSPEED: i32 = 8;

impl Game {
    // ------------------------------------------------------------ helpers
    pub fn add_mover(&mut self, sector: usize, kind: MoverKind) -> usize {
        let id = self.movers.len();
        self.movers.push(Mover { sector, kind, removed: false });
        self.thinkers.push(Thinker::Mover(id));
        id
    }

    pub fn remove_mover(&mut self, id: usize) {
        self.movers[id].removed = true;
    }

    /// Neighbor across a line (chapter 08 §0.1).
    pub fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.map.lines[line];
        if l.flags as i32 & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            l.backsector
        } else {
            Some(l.frontsector)
        }
    }

    fn neighbors(&self, sec: usize) -> Vec<usize> {
        let n = self.map.sectors[sec].linecount;
        (0..n).filter_map(|i| self.next_sector(self.map.sector_line(sec, i), sec)).collect()
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.map.sectors[sec].floorheight;
        for o in self.neighbors(sec) {
            let h = self.map.sectors[o].floorheight;
            if h < floor {
                floor = h;
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for o in self.neighbors(sec) {
            let h = self.map.sectors[o].floorheight;
            if h > floor {
                floor = h;
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut limit = current;
        let mut list: Vec<Fixed> = Vec::new();
        for o in self.neighbors(sec) {
            let h = self.map.sectors[o].floorheight;
            if h > limit {
                if list.len() == 22 {
                    super::mobj::fatal_error("Sector with more than 22 adjoining sectors".into());
                }
                list.push(h);
                if list.len() == 22 {
                    limit = h;
                }
            }
        }
        if list.is_empty() {
            if self.gameversion == GameVersion::V1_2 {
                return 0;
            }
            return current;
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for o in self.neighbors(sec) {
            let h = self.map.sectors[o].ceilingheight;
            if h < height {
                height = h;
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for o in self.neighbors(sec) {
            let h = self.map.sectors[o].ceilingheight;
            if h > height {
                height = h;
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for o in self.neighbors(sec) {
            let l = self.map.sectors[o].lightlevel as i32;
            if l < min {
                min = l;
            }
        }
        min
    }

    /// Next sector with the tag, after `start` (−1 for the first).
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.map.sectors.len() {
            if self.map.sectors[i].tag as i32 == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    fn snd_sector(&mut self, sec: usize, s: usize) {
        self.start_sound(Origin::Sector(sec), s);
    }

    // ------------------------------------------------------------ plane movement (§5.1)
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        if !ceiling {
            let old = self.map.sectors[sec].floorheight;
            match direction {
                -1 => {
                    if old.wrapping_sub(speed) < dest {
                        self.map.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.map.sectors[sec].floorheight = old;
                            self.change_sector(sec, crunch);
                        }
                        return MoveResult::PastDest;
                    }
                    self.map.sectors[sec].floorheight = old.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        self.map.sectors[sec].floorheight = old;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
                1 => {
                    if old.wrapping_add(speed) > dest {
                        self.map.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.map.sectors[sec].floorheight = old;
                            self.change_sector(sec, crunch);
                        }
                        return MoveResult::PastDest;
                    }
                    self.map.sectors[sec].floorheight = old.wrapping_add(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.map.sectors[sec].floorheight = old;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
                _ => {}
            }
        } else {
            let old = self.map.sectors[sec].ceilingheight;
            match direction {
                -1 => {
                    if old.wrapping_sub(speed) < dest {
                        self.map.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.map.sectors[sec].ceilingheight = old;
                            self.change_sector(sec, crunch);
                        }
                        return MoveResult::PastDest;
                    }
                    self.map.sectors[sec].ceilingheight = old.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.map.sectors[sec].ceilingheight = old;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
                1 => {
                    if old.wrapping_add(speed) > dest {
                        self.map.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.map.sectors[sec].ceilingheight = old;
                            self.change_sector(sec, crunch);
                        }
                        return MoveResult::PastDest;
                    }
                    self.map.sectors[sec].ceilingheight = old.wrapping_add(speed);
                    self.change_sector(sec, crunch);
                }
                _ => {}
            }
        }
        MoveResult::Ok
    }

    // ------------------------------------------------------------ turns
    pub fn run_mover(&mut self, id: usize) {
        if self.movers[id].removed {
            return;
        }
        let sec = self.movers[id].sector;
        let mut kind = self.movers[id].kind.clone();
        match &mut kind {
            MoverKind::Door(d) => {
                let ended = self.door_turn(id, sec, d);
                if !ended {
                    // write back only if still present
                }
            }
            MoverKind::Floor(f) => self.floor_turn(id, sec, f),
            MoverKind::Ceiling(c) => self.ceiling_turn(id, sec, c),
            MoverKind::Plat(p) => self.plat_turn(id, sec, p),
            MoverKind::Flash { count, maxlight, minlight, maxtime, mintime } => {
                *count -= 1;
                if *count == 0 {
                    let s = &mut self.map.sectors[sec];
                    if s.lightlevel as i32 == *maxlight {
                        s.lightlevel = *minlight as i16;
                        *count = (self.rng.p_random() & *mintime) + 1;
                    } else {
                        s.lightlevel = *maxlight as i16;
                        *count = (self.rng.p_random() & *maxtime) + 1;
                    }
                }
            }
            MoverKind::Strobe { count, minlight, maxlight, darktime, brighttime } => {
                *count -= 1;
                if *count == 0 {
                    let s = &mut self.map.sectors[sec];
                    if s.lightlevel as i32 == *minlight {
                        s.lightlevel = *maxlight as i16;
                        *count = *brighttime;
                    } else {
                        s.lightlevel = *minlight as i16;
                        *count = *darktime;
                    }
                }
            }
            MoverKind::Fire { count, maxlight, minlight } => {
                *count -= 1;
                if *count == 0 {
                    let amount = (self.rng.p_random() & 3) * 16;
                    let s = &mut self.map.sectors[sec];
                    if (s.lightlevel as i32) - amount < *minlight {
                        s.lightlevel = *minlight as i16;
                    } else {
                        s.lightlevel = (*maxlight - amount) as i16;
                    }
                    *count = 4;
                }
            }
            MoverKind::Glow { minlight, maxlight, direction } => {
                let s = &mut self.map.sectors[sec];
                let mut l = s.lightlevel as i32;
                if *direction == -1 {
                    l -= GLOWSPEED;
                    if l <= *minlight {
                        l += GLOWSPEED;
                        *direction = 1;
                    }
                } else if *direction == 1 {
                    l += GLOWSPEED;
                    if l >= *maxlight {
                        l -= GLOWSPEED;
                        *direction = -1;
                    }
                }
                s.lightlevel = l as i16;
            }
        }
        self.movers[id].kind = kind;
    }

    fn end_mover(&mut self, id: usize, sec: usize) {
        self.map.sectors[sec].specialdata = None;
        self.remove_mover(id);
    }

    fn door_turn(&mut self, id: usize, sec: usize, d: &mut Door) -> bool {
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.dtype {
                        DoorType::BlazeRaise => {
                            d.direction = -1;
                            self.snd_sector(sec, sfx::BDCLS);
                        }
                        DoorType::Normal => {
                            d.direction = -1;
                            self.snd_sector(sec, sfx::DORCLS);
                        }
                        DoorType::Close30ThenOpen => {
                            d.direction = 1;
                            self.snd_sector(sec, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.dtype == DoorType::RaiseIn5Mins {
                    d.direction = 1;
                    d.dtype = DoorType::Normal;
                    self.snd_sector(sec, sfx::DOROPN);
                }
            }
            -1 => {
                let fh = self.map.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, true, -1);
                if res == MoveResult::PastDest {
                    match d.dtype {
                        DoorType::BlazeRaise | DoorType::BlazeClose => {
                            self.end_mover(id, sec);
                            self.snd_sector(sec, sfx::BDCLS);
                            return true;
                        }
                        DoorType::Normal | DoorType::Close => {
                            self.end_mover(id, sec);
                            return true;
                        }
                        DoorType::Close30ThenOpen => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.dtype {
                        DoorType::BlazeClose | DoorType::Close => {}
                        _ => {
                            d.direction = 1;
                            self.snd_sector(sec, sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, true, 1);
                if res == MoveResult::PastDest {
                    match d.dtype {
                        DoorType::BlazeRaise | DoorType::Normal => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DoorType::Close30ThenOpen | DoorType::BlazeOpen | DoorType::Open => {
                            self.end_mover(id, sec);
                            return true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        false
    }

    fn floor_turn(&mut self, id: usize, sec: usize, f: &mut Floor) {
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.snd_sector(sec, sfx::STNMOV);
        }
        if res == MoveResult::PastDest {
            self.map.sectors[sec].specialdata = None;
            if (f.direction == 1 && f.ftype == FloorType::DonutRaise)
                || (f.direction == -1 && f.ftype == FloorType::LowerAndChange)
            {
                self.map.sectors[sec].special = f.newspecial as i16;
                self.map.sectors[sec].floorpic = f.texture;
            }
            self.remove_mover(id);
            self.snd_sector(sec, sfx::PSTOP);
        }
    }

    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..self.activeceilings.len() {
            if self.activeceilings[i] == Some(id) {
                let sec = self.movers[id].sector;
                self.map.sectors[sec].specialdata = None;
                self.remove_mover(id);
                self.activeceilings[i] = None;
                return;
            }
        }
    }

    fn ceiling_turn(&mut self, id: usize, sec: usize, c: &mut Ceiling) {
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.ctype != CeilingType::SilentCrushAndRaise {
                    self.snd_sector(sec, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.ctype {
                        CeilingType::RaiseToHighest => self.remove_active_ceiling(id),
                        CeilingType::SilentCrushAndRaise => {
                            self.snd_sector(sec, sfx::PSTOP);
                            c.direction = -1;
                        }
                        CeilingType::FastCrushAndRaise | CeilingType::CrushAndRaise => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.ctype != CeilingType::SilentCrushAndRaise {
                    self.snd_sector(sec, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.ctype {
                        CeilingType::SilentCrushAndRaise => {
                            self.snd_sector(sec, sfx::PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CeilingType::CrushAndRaise => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CeilingType::FastCrushAndRaise => c.direction = 1,
                        CeilingType::LowerAndCrush | CeilingType::LowerToFloor => self.remove_active_ceiling(id),
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.ctype {
                        CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::LowerAndCrush => {
                            c.speed = CEILSPEED / 8;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..self.activeplats.len() {
            if self.activeplats[i] == Some(id) {
                let sec = self.movers[id].sector;
                self.map.sectors[sec].specialdata = None;
                self.remove_mover(id);
                self.activeplats[i] = None;
                return;
            }
        }
        super::mobj::fatal_error("P_RemoveActivePlat: can't find plat!".into());
    }

    fn plat_turn(&mut self, id: usize, sec: usize, p: &mut Plat) {
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                if (p.ptype == PlatType::RaiseAndChange || p.ptype == PlatType::RaiseToNearestAndChange)
                    && self.leveltime & 7 == 0
                {
                    self.snd_sector(sec, sfx::STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.snd_sector(sec, sfx::PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.snd_sector(sec, sfx::PSTOP);
                    match p.ptype {
                        PlatType::BlazeDwus
                        | PlatType::DownWaitUpStay
                        | PlatType::RaiseAndChange
                        | PlatType::RaiseToNearestAndChange => self.remove_active_plat(id),
                        _ => {}
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, false, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.snd_sector(sec, sfx::PSTOP);
                }
            }
            PLAT_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    if self.map.sectors[sec].floorheight == p.low {
                        p.status = PLAT_UP;
                    } else {
                        p.status = PLAT_DOWN;
                    }
                    self.snd_sector(sec, sfx::PSTART);
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ doors (§5)
    pub fn ev_do_door_tag(&mut self, tag: i32, dtype: DoorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.map.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door {
                dtype,
                topheight: 0,
                speed: VDOORSPEED,
                direction: 0,
                topwait: VDOORWAIT,
                topcountdown: 0,
            };
            let ceil = self.map.sectors[sec].ceilingheight;
            match dtype {
                DoorType::BlazeClose => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.snd_sector(sec, sfx::BDCLS);
                }
                DoorType::Close => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.snd_sector(sec, sfx::DORCLS);
                }
                DoorType::Close30ThenOpen => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.snd_sector(sec, sfx::DORCLS);
                }
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ceil {
                        self.snd_sector(sec, sfx::BDOPN);
                    }
                }
                DoorType::Normal | DoorType::Open => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ceil {
                        self.snd_sector(sec, sfx::DOROPN);
                    }
                }
                _ => {}
            }
            let id = self.add_mover(sec, MoverKind::Door(d));
            self.map.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    fn has_key(&self, pn: usize, a: usize, b: usize) -> bool {
        let p = &self.players[pn];
        p.cards[a] || p.cards[b]
    }

    /// Specials 99 and 133–137.
    pub fn ev_do_locked_door(&mut self, line: usize, dtype: DoorType, thing: MobjId) -> bool {
        let Some(pn) = self.mobjs[thing].player else { return false };
        let special = self.map.lines[line].special;
        let (ok, msg) = match special {
            99 | 133 => (self.has_key(pn, IT_BLUECARD, IT_BLUESKULL), "PD_BLUEO"),
            134 | 135 => (self.has_key(pn, IT_REDCARD, IT_REDSKULL), "PD_REDO"),
            136 | 137 => (self.has_key(pn, IT_YELLOWCARD, IT_YELLOWSKULL), "PD_YELLOWO"),
            _ => (true, ""),
        };
        if !ok {
            self.players[pn].message = Some(self.text(msg));
            self.start_sound(Origin::None, sfx::OOF);
            return false;
        }
        let tag = self.map.lines[line].tag as i32;
        self.ev_do_door_tag(tag, dtype)
    }

    /// Value of an attached mover that a direct door reads as its direction (§5.4).
    fn alias_direction(&mut self, id: usize) -> &mut i32 {
        match &mut self.movers[id].kind {
            MoverKind::Door(d) => &mut d.direction,
            MoverKind::Plat(p) => &mut p.wait,
            MoverKind::Ceiling(c) => &mut c.speed,
            MoverKind::Floor(f) => &mut f.newspecial,
            MoverKind::Flash { maxtime, .. } => maxtime,
            MoverKind::Strobe { darktime, .. } => darktime,
            MoverKind::Fire { count, .. } => count,
            MoverKind::Glow { direction, .. } => direction,
        }
    }

    /// Direct doors (§5.4).
    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.map.lines[line].special as i32;
        let player = self.mobjs[thing].player;
        let need = match special {
            26 | 32 => Some((IT_BLUECARD, IT_BLUESKULL, "PD_BLUEK")),
            27 | 34 => Some((IT_YELLOWCARD, IT_YELLOWSKULL, "PD_YELLOWK")),
            28 | 33 => Some((IT_REDCARD, IT_REDSKULL, "PD_REDK")),
            _ => None,
        };
        if let Some((a, b, msg)) = need {
            let Some(pn) = player else { return };
            if !self.has_key(pn, a, b) {
                self.players[pn].message = Some(self.text(msg));
                self.start_sound(Origin::None, sfx::OOF);
                return;
            }
        }
        let side1 = self.map.lines[line].sidenum[1];
        if side1 == -1 {
            super::mobj::fatal_error("EV_VerticalDoor: DR special type on 1-sided linedef".into());
        }
        let sec = self.map.sides[side1 as usize].sector;
        if let Some(id) = self.map.sectors[sec].specialdata {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    let is_player = player.is_some();
                    let dir = self.alias_direction(id);
                    if *dir == -1 {
                        *dir = 1;
                    } else if is_player {
                        *dir = -1;
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.snd_sector(sec, sfx::BDOPN),
            _ => self.snd_sector(sec, sfx::DOROPN),
        }
        let mut d = Door {
            dtype: DoorType::Normal,
            topheight: 0,
            speed: VDOORSPEED,
            direction: 1,
            topwait: VDOORWAIT,
            topcountdown: 0,
        };
        match special {
            1 | 26 | 27 | 28 => d.dtype = DoorType::Normal,
            31 | 32 | 33 | 34 => {
                d.dtype = DoorType::Open;
                self.map.lines[line].special = 0;
            }
            117 => {
                d.dtype = DoorType::BlazeRaise;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.dtype = DoorType::BlazeOpen;
                d.speed = VDOORSPEED * 4;
                self.map.lines[line].special = 0;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_mover(sec, MoverKind::Door(d));
        self.map.sectors[sec].specialdata = Some(id);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door {
            dtype: DoorType::Normal,
            topheight: 0,
            speed: VDOORSPEED,
            direction: 0,
            topwait: 0,
            topcountdown: 30 * 35,
        };
        let id = self.add_mover(sec, MoverKind::Door(d));
        self.map.sectors[sec].specialdata = Some(id);
        self.map.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let d = Door {
            dtype: DoorType::RaiseIn5Mins,
            topheight: self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT),
            speed: VDOORSPEED,
            direction: 2,
            topwait: VDOORWAIT,
            topcountdown: 5 * 60 * 35,
        };
        let id = self.add_mover(sec, MoverKind::Door(d));
        self.map.sectors[sec].specialdata = Some(id);
        self.map.sectors[sec].special = 0;
    }

    // ------------------------------------------------------------ floors (§6)
    pub fn ev_do_floor_tag(&mut self, tag: i32, ftype: FloorType, line: Option<usize>) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.map.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.map.sectors[sec].clone();
            let mut f = Floor {
                ftype,
                crush: 0,
                direction: 0,
                newspecial: 0,
                texture: 0,
                floordestheight: 0,
                speed: FLOORSPEED,
            };
            match ftype {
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
                    if f.floordestheight != s.floorheight {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if ftype == FloorType::RaiseFloorCrush {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    let mut d = self.find_lowest_ceiling_surrounding(sec);
                    if d > s.ceilingheight {
                        d = s.ceilingheight;
                    }
                    if ftype == FloorType::RaiseFloorCrush {
                        d = d.wrapping_sub(8 * FRACUNIT);
                    }
                    f.floordestheight = d;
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
                        let fs = self.map.lines[l].frontsector;
                        self.map.sectors[sec].floorpic = self.map.sectors[fs].floorpic;
                        self.map.sectors[sec].special = self.map.sectors[fs].special;
                    }
                }
                FloorType::RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    for i in 0..s.linecount {
                        let li = self.map.sector_line(sec, i);
                        let l = &self.map.lines[li];
                        if l.flags as i32 & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for k in 0..2 {
                            let sn = l.sidenum[k];
                            if sn < 0 {
                                continue;
                            }
                            let bt = self.map.sides[sn as usize].bottomtexture;
                            let h = self.texture_height(bt.max(0));
                            if h < minsize {
                                minsize = h;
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
                        let idx = s.line_start + i;
                        if idx >= self.map.linebuffer.len() {
                            break;
                        }
                        let li = self.map.linebuffer[idx];
                        let l = &self.map.lines[li];
                        if l.flags as i32 & ML_TWOSIDED != 0 {
                            let s0 = self.map.sides[l.sidenum[0] as usize].sector;
                            let other_side = if s0 == sec { l.sidenum[1] } else { l.sidenum[0] };
                            if other_side >= 0 {
                                let other = self.map.sides[other_side as usize].sector;
                                count = self.map.sectors[other].linecount;
                                if self.map.sectors[other].floorheight == f.floordestheight {
                                    f.texture = self.map.sectors[other].floorpic;
                                    f.newspecial = self.map.sectors[other].special as i32;
                                    break;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                FloorType::DonutRaise => {}
            }
            let id = self.add_mover(sec, MoverKind::Floor(f));
            self.map.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.map.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.map.sectors[sec].floorheight.wrapping_add(stairsize);
            let mk = |h: Fixed| Floor {
                ftype: FloorType::LowerFloor,
                crush: 10,
                direction: 1,
                newspecial: 0,
                texture: 0,
                floordestheight: h,
                speed,
            };
            let id = self.add_mover(sec, MoverKind::Floor(mk(height)));
            self.map.sectors[sec].specialdata = Some(id);
            let texture = self.map.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                let n = self.map.sectors[sec].linecount;
                for i in 0..n {
                    let li = self.map.sector_line(sec, i);
                    let l = &self.map.lines[li];
                    if l.flags as i32 & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != sec {
                        continue;
                    }
                    let Some(tsec) = l.backsector else { continue };
                    if self.map.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.map.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let id = self.add_mover(sec, MoverKind::Floor(mk(height)));
                    self.map.sectors[sec].specialdata = Some(id);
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
            if self.map.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            if self.map.sectors[s1].linecount == 0 {
                break;
            }
            let l0 = self.map.sector_line(s1, 0);
            let Some(s2) = self.next_sector(l0, s1) else { break };
            let n = self.map.sectors[s2].linecount;
            for i in 0..n {
                let li = self.map.sector_line(s2, i);
                let l = &self.map.lines[li];
                if l.backsector == Some(s1) {
                    continue;
                }
                let (dest, pic) = match l.backsector {
                    Some(s3) => (self.map.sectors[s3].floorheight, self.map.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let ring = Floor {
                    ftype: FloorType::DonutRaise,
                    crush: 0,
                    direction: 1,
                    newspecial: 0,
                    texture: pic,
                    floordestheight: dest,
                    speed: FLOORSPEED / 2,
                };
                let id = self.add_mover(s2, MoverKind::Floor(ring));
                self.map.sectors[s2].specialdata = Some(id);
                let hole = Floor {
                    ftype: FloorType::LowerFloor,
                    crush: 0,
                    direction: -1,
                    newspecial: 0,
                    texture: 0,
                    floordestheight: dest,
                    speed: FLOORSPEED / 2,
                };
                let id = self.add_mover(s1, MoverKind::Floor(hole));
                self.map.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ------------------------------------------------------------ ceilings (§7)
    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..self.activeceilings.len() {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..self.activeceilings.len() {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
                    if c.direction != 0 && c.tag == tag {
                        c.olddirection = c.direction;
                        c.direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    pub fn ev_do_ceiling(&mut self, tag: i32, ctype: CeilingType) -> bool {
        match ctype {
            CeilingType::FastCrushAndRaise | CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise => {
                self.activate_in_stasis_ceiling(tag)
            }
            _ => {}
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.map.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = &self.map.sectors[sec];
            let mut c = Ceiling {
                ctype,
                bottomheight: 0,
                topheight: 0,
                speed: CEILSPEED,
                crush: 0,
                direction: 0,
                tag: s.tag as i32,
                olddirection: 0,
            };
            match ctype {
                CeilingType::FastCrushAndRaise => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                }
                CeilingType::LowerAndCrush => {
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                }
                CeilingType::LowerToFloor => {
                    c.bottomheight = s.floorheight;
                    c.direction = -1;
                }
                CeilingType::RaiseToHighest => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                }
            }
            let id = self.add_mover(sec, MoverKind::Ceiling(c));
            self.map.sectors[sec].specialdata = Some(id);
            if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) {
                self.activeceilings[slot] = Some(id);
            }
        }
        rtn
    }

    // ------------------------------------------------------------ lifts (§8)
    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..self.activeplats.len() {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = &mut self.movers[id].kind {
                    if p.tag == tag && p.status == PLAT_IN_STASIS {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..self.activeplats.len() {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = &mut self.movers[id].kind {
                    if p.status != PLAT_IN_STASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PLAT_IN_STASIS;
                    }
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, line: usize, ptype: PlatType, amount: i32) -> bool {
        let tag = self.map.lines[line].tag as i32;
        if ptype == PlatType::PerpetualRaise {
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
            if self.map.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut p = Plat {
                ptype,
                speed: PLATSPEED,
                low: 0,
                high: 0,
                wait: 0,
                count: 0,
                status: PLAT_UP,
                oldstatus: 0,
                crush: 0,
                tag,
            };
            let fh = self.map.sectors[sec].floorheight;
            let front = self.map.sides[self.map.lines[line].sidenum[0] as usize].sector;
            match ptype {
                PlatType::RaiseToNearestAndChange => {
                    p.speed = PLATSPEED / 2;
                    self.map.sectors[sec].floorpic = self.map.sectors[front].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.status = PLAT_UP;
                    self.map.sectors[sec].special = 0;
                    self.snd_sector(sec, sfx::STNMOV);
                }
                PlatType::RaiseAndChange => {
                    p.speed = PLATSPEED / 2;
                    self.map.sectors[sec].floorpic = self.map.sectors[front].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.status = PLAT_UP;
                    self.snd_sector(sec, sfx::STNMOV);
                }
                PlatType::DownWaitUpStay | PlatType::BlazeDwus => {
                    p.speed = if ptype == PlatType::BlazeDwus { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PLAT_DOWN;
                    self.snd_sector(sec, sfx::PSTART);
                }
                PlatType::PerpetualRaise => {
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < fh {
                        p.high = fh;
                    }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.rng.p_random() & 1;
                    self.snd_sector(sec, sfx::PSTART);
                }
            }
            let id = self.add_mover(sec, MoverKind::Plat(p));
            self.map.sectors[sec].specialdata = Some(id);
            match self.activeplats.iter().position(|x| x.is_none()) {
                Some(slot) => self.activeplats[slot] = Some(id),
                None => super::mobj::fatal_error("P_AddActivePlat: no more plats!".into()),
            }
        }
        rtn
    }

    // ------------------------------------------------------------ lights (§4)
    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.map.sectors[sec].special = 0;
        let maxlight = self.map.sectors[sec].lightlevel as i32;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.rng.p_random() & 64) + 1;
        self.add_mover(sec, MoverKind::Flash { count, maxlight, minlight, maxtime: 64, mintime: 7 });
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let maxlight = self.map.sectors[sec].lightlevel as i32;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.map.sectors[sec].special = 0;
        let count = if in_sync { 1 } else { (self.rng.p_random() & 7) + 1 };
        self.add_mover(sec, MoverKind::Strobe { count, minlight, maxlight, darktime, brighttime: STROBEBRIGHT });
    }

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.map.sectors[sec].special = 0;
        let maxlight = self.map.sectors[sec].lightlevel as i32;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.add_mover(sec, MoverKind::Fire { count: 4, maxlight, minlight });
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let maxlight = self.map.sectors[sec].lightlevel as i32;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.add_mover(sec, MoverKind::Glow { minlight, maxlight, direction: -1 });
        self.map.sectors[sec].special = 0;
    }

    pub fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.map.sectors[sec].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(sec, SLOWDARK, false);
        }
    }

    pub fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for sec in 0..self.map.sectors.len() {
            if self.map.sectors[sec].tag as i32 != tag {
                continue;
            }
            let mut min = self.map.sectors[sec].lightlevel as i32;
            for o in self.neighbors(sec) {
                let l = self.map.sectors[o].lightlevel as i32;
                if l < min {
                    min = l;
                }
            }
            self.map.sectors[sec].lightlevel = min as i16;
        }
    }

    pub fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for sec in 0..self.map.sectors.len() {
            if self.map.sectors[sec].tag as i32 != tag {
                continue;
            }
            if bright == 0 {
                for o in self.neighbors(sec) {
                    let l = self.map.sectors[o].lightlevel as i32;
                    if l > bright {
                        bright = l;
                    }
                }
            }
            self.map.sectors[sec].lightlevel = bright as i16;
        }
    }
}
