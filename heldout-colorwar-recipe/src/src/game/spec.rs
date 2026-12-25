//! Sectors and specials (chapter 08): movers, line specials, switches, teleports, animations.
use super::fixed::*;
use super::info::*;
use super::level::*;
use super::mobj::*;
use super::sound::Origin;
use super::*;

pub use floors::FloorType;
pub use doors::DoorType;

pub mod floors {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
}
pub mod doors {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
}

pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;

#[derive(Clone, Debug)]
pub struct Door {
    pub ty: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Debug)]
pub struct Floor {
    pub ty: i32,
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
    pub ty: i32,
    pub sector: usize,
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
    pub ty: i32,
}

#[derive(Clone, Debug)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone, Debug)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Debug)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Debug)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Debug)]
pub enum Mover {
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

#[derive(Clone, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

impl Game {
    pub fn add_mover(&mut self, m: Mover) -> usize {
        let i = self.movers.len();
        self.movers.push(m);
        self.thinkers.push(Thinker::Mover(i));
        i
    }
    pub fn remove_mover(&mut self, i: usize) {
        self.movers[i] = Mover::Removed;
    }

    fn sec_origin(&self, s: usize) -> Origin {
        Origin::Sector(s)
    }

    // ---------------------------------------------------------------- utility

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
                floor = floor.min(self.level.sectors[o].floorheight);
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                floor = floor.max(self.level.sectors[o].floorheight);
            }
        }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut height = currentheight;
        let mut list: Vec<Fixed> = Vec::new();
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                let fh = self.level.sectors[o].floorheight;
                if fh > height {
                    list.push(fh);
                    if list.len() == 22 {
                        height = fh;
                    }
                    if list.len() >= 23 {
                        fatal("P_FindNextHighestFloor: too many adjoining sectors");
                    }
                }
            }
        }
        if list.is_empty() {
            return currentheight;
        }
        *list.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = MAXINT;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                height = height.min(self.level.sectors[o].ceilingheight);
            }
        }
        height
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                height = height.max(self.level.sectors[o].ceilingheight);
            }
        }
        height
    }
    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &li in self.level.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                min = min.min(self.level.sectors[o].lightlevel);
            }
        }
        min
    }

    fn tagged_sectors(&self, tag: i32) -> Vec<usize> {
        (0..self.level.numsectors).filter(|&i| self.level.sectors[i].tag == tag).collect()
    }

    // ---------------------------------------------------------------- planes

    pub fn move_plane(&mut self, sector: usize, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        macro_rules! h {
            () => {
                if floor_or_ceiling == 0 { self.level.sectors[sector].floorheight } else { self.level.sectors[sector].ceilingheight }
            };
        }
        macro_rules! set {
            ($v:expr) => {{
                let v = $v;
                if floor_or_ceiling == 0 {
                    self.level.sectors[sector].floorheight = v
                } else {
                    self.level.sectors[sector].ceilingheight = v
                }
            }};
        }
        let lastpos = h!();
        if direction == -1 {
            if lastpos.wrapping_sub(speed) < dest {
                set!(dest);
                if self.change_sector(sector, crunch) {
                    set!(lastpos);
                    self.change_sector(sector, crunch);
                }
                return MoveResult::PastDest;
            }
            set!(lastpos.wrapping_sub(speed));
            if self.change_sector(sector, crunch) {
                if floor_or_ceiling == 1 && crush == 1 {
                    return MoveResult::Crushed;
                }
                set!(lastpos);
                self.change_sector(sector, crunch);
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if lastpos.wrapping_add(speed) > dest {
                set!(dest);
                if self.change_sector(sector, crunch) {
                    set!(lastpos);
                    self.change_sector(sector, crunch);
                }
                return MoveResult::PastDest;
            }
            set!(lastpos.wrapping_add(speed));
            let flag = self.change_sector(sector, crunch);
            if flag && floor_or_ceiling == 0 {
                if crush == 1 {
                    return MoveResult::Crushed;
                }
                set!(lastpos);
                self.change_sector(sector, crunch);
                return MoveResult::Crushed;
            }
        }
        MoveResult::Ok
    }

    // ---------------------------------------------------------------- thinkers

    pub fn run_mover(&mut self, i: usize) {
        let m = std::mem::replace(&mut self.movers[i], Mover::Removed);
        let keep = match m {
            Mover::Door(mut d) => {
                let k = self.t_vertical_door(i, &mut d);
                if k {
                    self.movers[i] = Mover::Door(d);
                }
                return;
            }
            Mover::Floor(mut f) => {
                let k = self.t_move_floor(&mut f);
                if k {
                    self.movers[i] = Mover::Floor(f);
                }
                return;
            }
            Mover::Ceiling(mut c) => {
                self.movers[i] = Mover::Ceiling(c.clone());
                self.t_move_ceiling(i, &mut c);
                if let Mover::Ceiling(_) = self.movers[i] {
                    self.movers[i] = Mover::Ceiling(c);
                }
                return;
            }
            Mover::Plat(mut p) => {
                self.movers[i] = Mover::Plat(p.clone());
                self.t_plat_raise(i, &mut p);
                if let Mover::Plat(_) = self.movers[i] {
                    self.movers[i] = Mover::Plat(p);
                }
                return;
            }
            Mover::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = &self.level.sectors[f.sector];
                    if s.lightlevel == f.maxlight {
                        self.level.sectors[f.sector].lightlevel = f.minlight;
                        f.count = (self.p_random() & f.mintime) + 1;
                    } else {
                        self.level.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = (self.p_random() & f.maxtime) + 1;
                    }
                }
                Mover::Flash(f)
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
                Mover::Strobe(f)
            }
            Mover::Glow(mut g) => {
                let s = &mut self.level.sectors[g.sector];
                if g.direction == -1 {
                    s.lightlevel -= 8;
                    if s.lightlevel <= g.minlight {
                        s.lightlevel += 8;
                        g.direction = 1;
                    }
                } else if g.direction == 1 {
                    s.lightlevel += 8;
                    if s.lightlevel >= g.maxlight {
                        s.lightlevel -= 8;
                        g.direction = -1;
                    }
                }
                Mover::Glow(g)
            }
            Mover::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let s = &mut self.level.sectors[f.sector];
                    if s.lightlevel - amount < f.minlight {
                        s.lightlevel = f.minlight;
                    } else {
                        s.lightlevel = f.maxlight - amount;
                    }
                    f.count = 4;
                }
                Mover::Fire(f)
            }
            Mover::Removed => Mover::Removed,
        };
        self.movers[i] = keep;
    }

    /// returns false if the door ended
    fn t_vertical_door(&mut self, _i: usize, d: &mut Door) -> bool {
        let so = self.sec_origin(d.sector);
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.ty {
                        5 => {
                            d.direction = -1;
                            self.start_sound(so, sfx::BDCLS);
                        }
                        0 => {
                            d.direction = -1;
                            self.start_sound(so, sfx::DORCLS);
                        }
                        1 => {
                            d.direction = 1;
                            self.start_sound(so, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.ty == 4 {
                    d.direction = 1;
                    d.ty = 0;
                    self.start_sound(so, sfx::DOROPN);
                }
            }
            -1 => {
                let fh = self.level.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, fh, 0, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.ty {
                        5 | 7 => {
                            self.level.sectors[d.sector].specialdata = None;
                            self.start_sound(so, sfx::BDCLS);
                            return false;
                        }
                        0 | 2 => {
                            self.level.sectors[d.sector].specialdata = None;
                            return false;
                        }
                        1 => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.ty {
                        7 | 2 => {}
                        _ => {
                            d.direction = 1;
                            self.start_sound(so, sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.ty {
                        5 | 0 => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        1 | 6 | 3 => {
                            self.level.sectors[d.sector].specialdata = None;
                            return false;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        true
    }

    fn t_move_floor(&mut self, f: &mut Floor) -> bool {
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, 0, f.direction);
        let so = self.sec_origin(f.sector);
        if self.leveltime & 7 == 0 {
            self.start_sound(so, sfx::STNMOV);
        }
        if res == MoveResult::PastDest {
            self.level.sectors[f.sector].specialdata = None;
            if (f.direction == 1 && f.ty == 11) || (f.direction == -1 && f.ty == 6) {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            }
            self.start_sound(so, sfx::PSTOP);
            return false;
        }
        true
    }

    fn remove_active_ceiling(&mut self, i: usize) {
        for slot in 0..MAXCEILINGS {
            if self.activeceilings[slot] == Some(i) {
                if let Mover::Ceiling(c) = &self.movers[i] {
                    let s = c.sector;
                    self.level.sectors[s].specialdata = None;
                }
                self.remove_mover(i);
                self.activeceilings[slot] = None;
                break;
            }
        }
    }

    fn t_move_ceiling(&mut self, i: usize, c: &mut Ceiling) {
        let so = self.sec_origin(c.sector);
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, 1, c.direction);
                if self.leveltime & 7 == 0 && c.ty != 5 {
                    self.start_sound(so, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.ty {
                        1 => {
                            self.movers[i] = Mover::Ceiling(c.clone());
                            self.remove_active_ceiling(i);
                        }
                        5 => {
                            self.start_sound(so, sfx::PSTOP);
                            c.direction = -1;
                        }
                        4 | 3 => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.ty != 5 {
                    self.start_sound(so, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.ty {
                        5 => {
                            self.start_sound(so, sfx::PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        3 => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        4 => c.direction = 1,
                        2 | 0 => {
                            self.movers[i] = Mover::Ceiling(c.clone());
                            self.remove_active_ceiling(i);
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.ty {
                        5 | 3 | 2 => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_plat(&mut self, i: usize) {
        for slot in 0..MAXPLATS {
            if self.activeplats[slot] == Some(i) {
                if let Mover::Plat(p) = &self.movers[i] {
                    let s = p.sector;
                    self.level.sectors[s].specialdata = None;
                }
                self.remove_mover(i);
                self.activeplats[slot] = None;
                return;
            }
        }
        fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn t_plat_raise(&mut self, i: usize, p: &mut Plat) {
        let so = self.sec_origin(p.sector);
        match p.status {
            0 => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, 0, 1);
                if (p.ty == 2 || p.ty == 3) && self.leveltime & 7 == 0 {
                    self.start_sound(so, sfx::STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.start_sound(so, sfx::PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.start_sound(so, sfx::PSTOP);
                    match p.ty {
                        4 | 1 | 2 | 3 => {
                            self.movers[i] = Mover::Plat(p.clone());
                            self.remove_active_plat(i);
                        }
                        _ => {}
                    }
                }
            }
            1 => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, 0, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.start_sound(so, sfx::PSTOP);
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
                    self.start_sound(so, sfx::PSTART);
                }
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- EV functions

    pub fn ev_do_door(&mut self, li: usize, ty: DoorType) -> bool {
        let tag = self.level.lines[li].tag;
        self.ev_do_door_tag(tag, ty)
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, ty: DoorType) -> bool {
        let mut rtn = false;
        for sec in self.tagged_sectors(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let so = self.sec_origin(sec);
            let mut d = Door { ty: ty as i32, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ceil = self.level.sectors[sec].ceilingheight;
            match ty {
                DoorType::BlazeClose => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                }
                DoorType::Close => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                }
                DoorType::Close30ThenOpen => {
                    d.topheight = ceil;
                    d.direction = -1;
                }
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                }
                DoorType::Normal | DoorType::Open => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                }
                _ => {}
            }
            let idx = self.add_mover(Mover::Door(d.clone()));
            self.level.sectors[sec].specialdata = Some(idx);
            match ty {
                DoorType::BlazeClose => self.start_sound(so, sfx::BDCLS),
                DoorType::Close | DoorType::Close30ThenOpen => self.start_sound(so, sfx::DORCLS),
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    if d.topheight != ceil {
                        self.start_sound(so, sfx::BDOPN)
                    }
                }
                DoorType::Normal | DoorType::Open => {
                    if d.topheight != ceil {
                        self.start_sound(so, sfx::DOROPN)
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    fn has_key(&self, pn: usize, a: usize, b: usize) -> bool {
        self.players[pn].cards[a] || self.players[pn].cards[b]
    }

    fn ev_do_locked_door(&mut self, li: usize, ty: DoorType, thing: MobjId) -> bool {
        let Some(pn) = self.mobjs[thing as usize].player else { return false };
        let (a, b, msg) = match self.level.lines[li].special {
            99 | 133 => (0, 3, "need blue key for switch"),
            134 | 135 => (2, 5, "need red key for switch"),
            136 | 137 => (1, 4, "need yellow key for switch"),
            _ => return self.ev_do_door(li, ty),
        };
        if !self.has_key(pn, a, b) {
            self.players[pn].message = Some(self.text(msg));
            self.start_sound(Origin::None, sfx::OOF);
            return false;
        }
        self.ev_do_door(li, ty)
    }

    fn ev_vertical_door(&mut self, li: usize, thing: MobjId) {
        let player = self.mobjs[thing as usize].player;
        let special = self.level.lines[li].special;
        let key = match special {
            26 | 32 => Some((0, 3, "need blue key for door")),
            27 | 34 => Some((1, 4, "need yellow key for door")),
            28 | 33 => Some((2, 5, "need red key for door")),
            _ => None,
        };
        if let Some((a, b, msg)) = key {
            let Some(pn) = player else { return };
            if !self.has_key(pn, a, b) {
                self.players[pn].message = Some(self.text(msg));
                self.start_sound(Origin::None, sfx::OOF);
                return;
            }
        }
        let sn = self.level.lines[li].sidenum[1];
        if sn == -1 {
            fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.level.sides[sn as usize].sector;
        if let Some(md) = self.level.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let is_player = player.is_some();
                // the value at the place of the door's direction
                let val: &mut i32 = match &mut self.movers[md] {
                    Mover::Door(d) => &mut d.direction,
                    Mover::Plat(p) => &mut p.wait,
                    Mover::Ceiling(c) => &mut c.speed,
                    Mover::Floor(f) => &mut f.newspecial,
                    _ => return,
                };
                if *val == -1 {
                    *val = 1;
                } else {
                    if !is_player {
                        return;
                    }
                    *val = -1;
                }
                return;
            }
        }
        let so = self.sec_origin(sec);
        match special {
            117 | 118 => self.start_sound(so, sfx::BDOPN),
            _ => self.start_sound(so, sfx::DOROPN),
        }
        let mut d = Door { ty: 0, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.ty = DoorType::Normal as i32,
            31 | 32 | 33 | 34 => {
                d.ty = DoorType::Open as i32;
                self.level.lines[li].special = 0;
            }
            117 => {
                d.ty = DoorType::BlazeRaise as i32;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.ty = DoorType::BlazeOpen as i32;
                self.level.lines[li].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let idx = self.add_mover(Mover::Door(d));
        self.level.sectors[sec].specialdata = Some(idx);
    }

    pub fn ev_do_floor(&mut self, li: usize, ty: FloorType) -> bool {
        let tag = self.level.lines[li].tag;
        self.ev_do_floor_impl(tag, ty, Some(li))
    }
    pub fn ev_do_floor_tag(&mut self, tag: i32, ty: FloorType) -> bool {
        self.ev_do_floor_impl(tag, ty, None)
    }

    fn ev_do_floor_impl(&mut self, tag: i32, ty: FloorType, line: Option<usize>) -> bool {
        let mut rtn = false;
        for secnum in self.tagged_sectors(tag) {
            if self.level.sectors[secnum].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let sec = secnum;
            let fh = self.level.sectors[sec].floorheight;
            let mut f = Floor { ty: ty as i32, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match ty {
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
                    if f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if ty == FloorType::RaiseFloorCrush {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    let ch = self.level.sectors[sec].ceilingheight;
                    if f.floordestheight > ch {
                        f.floordestheight = ch;
                    }
                    if ty == FloorType::RaiseFloorCrush {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                FloorType::RaiseFloorTurbo => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(sec, fh);
                }
                FloorType::RaiseFloorToNearest => {
                    f.direction = 1;
                    f.floordestheight = self.find_next_highest_floor(sec, fh);
                }
                FloorType::RaiseFloor24 => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                }
                FloorType::RaiseFloor512 => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(512 * FRACUNIT);
                }
                FloorType::RaiseFloor24AndChange => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.level.lines[l].frontsector;
                        self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                        self.level.sectors[sec].special = self.level.sectors[fs].special;
                    }
                }
                FloorType::RaiseToTexture => {
                    let mut minsize = MAXINT;
                    f.direction = 1;
                    for &l in self.level.sector_lines(sec) {
                        let line = &self.level.lines[l];
                        if line.flags & ML_TWOSIDED != 0 {
                            for s in 0..2 {
                                let sn = line.sidenum[s];
                                if sn < 0 {
                                    continue;
                                }
                                let bt = self.level.sides[sn as usize].bottomtexture;
                                if bt >= 0 {
                                    let th = self.assets.textures.get(bt as usize).map(|t| t.height << FRACBITS).unwrap_or(0);
                                    if th < minsize {
                                        minsize = th;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = self.level.sectors[sec].floorpic;
                    let base = self.level.sectors[secnum].lines_start;
                    let mut count = self.level.sectors[secnum].linecount;
                    let mut i = 0;
                    while i < count {
                        let Some(&l) = self.level.linebuffer.get(base + i) else { break };
                        let line = &self.level.lines[l];
                        if line.flags & ML_TWOSIDED != 0 {
                            let s0 = line.sidenum[0];
                            let s1 = line.sidenum[1];
                            let other = if self.level.sides[s0 as usize].sector == secnum {
                                if s1 < 0 { None } else { Some(self.level.sides[s1 as usize].sector) }
                            } else {
                                Some(self.level.sides[s0 as usize].sector)
                            };
                            if let Some(o) = other {
                                if self.level.sectors[o].floorheight == f.floordestheight {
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
            let idx = self.add_mover(Mover::Floor(f));
            self.level.sectors[sec].specialdata = Some(idx);
        }
        rtn
    }

    fn ev_build_stairs(&mut self, li: usize, turbo: bool) -> bool {
        let tag = self.level.lines[li].tag;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum: i32 = -1;
        loop {
            // P_FindSectorFromLineTag from secnum
            let mut next = None;
            for i in (secnum + 1).max(0) as usize..self.level.numsectors {
                if self.level.sectors[i].tag == tag {
                    next = Some(i);
                    break;
                }
            }
            let Some(s) = next else { break };
            secnum = s as i32;
            let mut sec = s;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { ty: 0, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let idx = self.add_mover(Mover::Floor(f));
            self.level.sectors[sec].specialdata = Some(idx);
            let texture = self.level.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                let lines: Vec<usize> = self.level.sector_lines(sec).to_vec();
                for l in lines {
                    let line = &self.level.lines[l];
                    if line.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if line.frontsector != secnum as usize {
                        continue;
                    }
                    let Some(tsec) = line.backsector else { continue };
                    if self.level.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.level.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = Floor { ty: 0, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let idx = self.add_mover(Mover::Floor(f));
                    self.level.sectors[sec].specialdata = Some(idx);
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

    fn ev_do_donut(&mut self, li: usize) -> bool {
        let tag = self.level.lines[li].tag;
        let mut rtn = false;
        for s1 in self.tagged_sectors(tag) {
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let Some(&first) = self.level.sector_lines(s1).first() else { return rtn };
            let Some(s2) = self.get_next_sector(first, s1) else { return rtn };
            let lines: Vec<usize> = self.level.sector_lines(s2).to_vec();
            for l in lines {
                let back = self.level.lines[l].backsector;
                if back == Some(s1) {
                    continue;
                }
                let (dest, tex) = match back {
                    Some(s3) => (self.level.sectors[s3].floorheight, self.level.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = Floor { ty: FloorType::DonutRaise as i32, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: tex, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.add_mover(Mover::Floor(f));
                self.level.sectors[s2].specialdata = Some(idx);
                let f = Floor { ty: FloorType::LowerFloor as i32, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.add_mover(Mover::Floor(f));
                self.level.sectors[s1].specialdata = Some(idx);
                break;
            }
        }
        rtn
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for slot in 0..MAXCEILINGS {
            if let Some(i) = self.activeceilings[slot] {
                if let Mover::Ceiling(c) = &mut self.movers[i] {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, li: usize) -> bool {
        let tag = self.level.lines[li].tag;
        let mut rtn = false;
        for slot in 0..MAXCEILINGS {
            if let Some(i) = self.activeceilings[slot] {
                if let Mover::Ceiling(c) = &mut self.movers[i] {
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

    fn ev_do_ceiling(&mut self, li: usize, ty: i32) -> bool {
        let tag = self.level.lines[li].tag;
        if ty == 3 || ty == 4 || ty == 5 {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut rtn = false;
        for sec in self.tagged_sectors(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = &self.level.sectors[sec];
            let mut c = Ceiling { ty, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: s.tag, olddirection: 0 };
            match ty {
                4 => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                5 | 3 | 2 | 0 => {
                    if ty == 5 || ty == 3 {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if ty != 0 {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                }
                1 => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                }
                _ => {}
            }
            let idx = self.add_mover(Mover::Ceiling(c));
            self.level.sectors[sec].specialdata = Some(idx);
            if let Some(slot) = self.activeceilings.iter().position(|s| s.is_none()) {
                self.activeceilings[slot] = Some(idx);
            }
        }
        rtn
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for slot in 0..MAXPLATS {
            if let Some(i) = self.activeplats[slot] {
                if let Mover::Plat(p) = &mut self.movers[i] {
                    if p.tag == tag && p.status == 3 {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
        for slot in 0..MAXPLATS {
            if let Some(i) = self.activeplats[slot] {
                if let Mover::Plat(p) = &mut self.movers[i] {
                    if p.status != 3 && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = 3;
                    }
                }
            }
        }
    }

    fn ev_do_plat(&mut self, li: usize, ty: i32, amount: i32) -> bool {
        let tag = self.level.lines[li].tag;
        if ty == 0 {
            self.activate_in_stasis_plat(tag);
        }
        let mut rtn = false;
        for sec in self.tagged_sectors(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let so = self.sec_origin(sec);
            let fh = self.level.sectors[sec].floorheight;
            let mut p = Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, ty };
            let snd;
            match ty {
                3 => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.sides[self.level.lines[li].sidenum[0] as usize].sector;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = 0;
                    self.level.sectors[sec].special = 0;
                    snd = sfx::STNMOV;
                }
                2 => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.sides[self.level.lines[li].sidenum[0] as usize].sector;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = 0;
                    snd = sfx::STNMOV;
                }
                1 | 4 => {
                    p.speed = PLATSPEED * if ty == 1 { 4 } else { 8 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * 3;
                    p.status = 1;
                    snd = sfx::PSTART;
                }
                _ => {
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < fh {
                        p.high = fh;
                    }
                    p.wait = 35 * 3;
                    p.status = self.p_random() & 1;
                    snd = sfx::PSTART;
                }
            }
            let idx = self.add_mover(Mover::Plat(p));
            self.level.sectors[sec].specialdata = Some(idx);
            self.start_sound(so, snd);
            match self.activeplats.iter().position(|s| s.is_none()) {
                Some(slot) => self.activeplats[slot] = Some(idx),
                None => fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    fn ev_light_turn_on(&mut self, li: usize, mut bright: i32) {
        let tag = self.level.lines[li].tag;
        for sec in self.tagged_sectors(tag) {
            if bright == 0 {
                for &l in self.level.sector_lines(sec) {
                    if let Some(t) = self.get_next_sector(l, sec) {
                        if self.level.sectors[t].lightlevel > bright {
                            bright = self.level.sectors[t].lightlevel;
                        }
                    }
                }
            }
            self.level.sectors[sec].lightlevel = bright;
        }
    }

    fn ev_turn_tag_lights_off(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
        for sec in self.tagged_sectors(tag) {
            let mut min = self.level.sectors[sec].lightlevel;
            for &l in self.level.sector_lines(sec) {
                if let Some(t) = self.get_next_sector(l, sec) {
                    if self.level.sectors[t].lightlevel < min {
                        min = self.level.sectors[t].lightlevel;
                    }
                }
            }
            self.level.sectors[sec].lightlevel = min;
        }
    }

    fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime, brighttime: 5 }));
    }

    fn ev_start_light_strobing(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
        for sec in self.tagged_sectors(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(sec, 35, false);
        }
    }

    // ---------------------------------------------------------------- teleport

    fn ev_teleport(&mut self, li: usize, side: usize, thing: MobjId) -> bool {
        if self.mobjs[thing as usize].flags & mf::MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.level.lines[li].tag;
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag != tag {
                continue;
            }
            for t in 0..self.thinkers.len() {
                let Thinker::Mobj(m) = self.thinkers[t] else { continue };
                let mo = &self.mobjs[m as usize];
                if mo.removed || mo.ty != mt::TELEPORT_DESTINATION {
                    continue;
                }
                if mo.sector(&self.level) != i {
                    continue;
                }
                let (mx, my, mangle) = (mo.x, mo.y, mo.angle);
                let (oldx, oldy, oldz) = {
                    let th = &self.mobjs[thing as usize];
                    (th.x, th.y, th.z)
                };
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                let fz = self.mobjs[thing as usize].floorz;
                self.mobjs[thing as usize].z = fz;
                if let Some(p) = self.mobjs[thing as usize].player {
                    let vh = self.players[p].viewheight;
                    self.players[p].viewz = fz.wrapping_add(vh);
                    if self.players[p].mo == Some(thing) {
                        self.paint.camera_reset = true;
                    }
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TELEPORT_FOG);
                self.start_sound(Origin::Mobj(fog), sfx::TELEPT);
                let tz = self.mobjs[thing as usize].z;
                let fog = self.spawn_mobj(mx.wrapping_add(20 * cos_a(mangle)), my.wrapping_add(20 * sin_a(mangle)), tz, mt::TELEPORT_FOG);
                self.start_sound(Origin::Mobj(fog), sfx::TELEPT);
                let th = &mut self.mobjs[thing as usize];
                if th.player.is_some() {
                    th.reactiontime = 18;
                }
                th.angle = mangle;
                th.momx = 0;
                th.momy = 0;
                th.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------------------------------------------------------------- lines

    pub fn cross_special_line(&mut self, li: usize, side: usize, thing: MobjId) {
        let is_player = self.mobjs[thing as usize].player.is_some();
        let special = self.level.lines[li].special;
        if !is_player {
            match self.mobjs[thing as usize].ty {
                mt::ROCKET | mt::PLASMA_SHOT | mt::BFG_SHOT | mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT => return,
                _ => {}
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let once = |g: &mut Game| g.level.lines[li].special = 0;
        use DoorType as D;
        use FloorType as F;
        match special {
            2 => {
                self.ev_do_door(li, D::Open);
                once(self)
            }
            3 => {
                self.ev_do_door(li, D::Close);
                once(self)
            }
            4 => {
                self.ev_do_door(li, D::Normal);
                once(self)
            }
            5 => {
                self.ev_do_floor(li, F::RaiseFloor);
                once(self)
            }
            6 => {
                self.ev_do_ceiling(li, 4);
                once(self)
            }
            8 => {
                self.ev_build_stairs(li, false);
                once(self)
            }
            10 => {
                self.ev_do_plat(li, 1, 0);
                once(self)
            }
            12 => {
                self.ev_light_turn_on(li, 0);
                once(self)
            }
            13 => {
                self.ev_light_turn_on(li, 255);
                once(self)
            }
            16 => {
                self.ev_do_door(li, D::Close30ThenOpen);
                once(self)
            }
            17 => {
                self.ev_start_light_strobing(li);
                once(self)
            }
            19 => {
                self.ev_do_floor(li, F::LowerFloor);
                once(self)
            }
            22 => {
                self.ev_do_plat(li, 3, 0);
                once(self)
            }
            25 => {
                self.ev_do_ceiling(li, 3);
                once(self)
            }
            30 => {
                self.ev_do_floor(li, F::RaiseToTexture);
                once(self)
            }
            35 => {
                self.ev_light_turn_on(li, 35);
                once(self)
            }
            36 => {
                self.ev_do_floor(li, F::TurboLower);
                once(self)
            }
            37 => {
                self.ev_do_floor(li, F::LowerAndChange);
                once(self)
            }
            38 => {
                self.ev_do_floor(li, F::LowerFloorToLowest);
                once(self)
            }
            39 => {
                self.ev_teleport(li, side, thing);
                once(self)
            }
            40 => {
                self.ev_do_ceiling(li, 1);
                self.ev_do_floor(li, F::LowerFloorToLowest);
                once(self)
            }
            44 => {
                self.ev_do_ceiling(li, 2);
                once(self)
            }
            52 => self.exit_level(),
            53 => {
                self.ev_do_plat(li, 0, 0);
                once(self)
            }
            54 => {
                self.ev_stop_plat(li);
                once(self)
            }
            56 => {
                self.ev_do_floor(li, F::RaiseFloorCrush);
                once(self)
            }
            57 => {
                self.ev_ceiling_crush_stop(li);
                once(self)
            }
            58 => {
                self.ev_do_floor(li, F::RaiseFloor24);
                once(self)
            }
            59 => {
                self.ev_do_floor(li, F::RaiseFloor24AndChange);
                once(self)
            }
            104 => {
                self.ev_turn_tag_lights_off(li);
                once(self)
            }
            108 => {
                self.ev_do_door(li, D::BlazeRaise);
                once(self)
            }
            109 => {
                self.ev_do_door(li, D::BlazeOpen);
                once(self)
            }
            100 => {
                self.ev_build_stairs(li, true);
                once(self)
            }
            110 => {
                self.ev_do_door(li, D::BlazeClose);
                once(self)
            }
            119 => {
                self.ev_do_floor(li, F::RaiseFloorToNearest);
                once(self)
            }
            121 => {
                self.ev_do_plat(li, 4, 0);
                once(self)
            }
            124 => self.secret_exit_level(),
            125 => {
                if !is_player {
                    self.ev_teleport(li, side, thing);
                    once(self)
                }
            }
            130 => {
                self.ev_do_floor(li, F::RaiseFloorTurbo);
                once(self)
            }
            141 => {
                self.ev_do_ceiling(li, 5);
                once(self)
            }
            72 => {
                self.ev_do_ceiling(li, 2);
            }
            73 => {
                self.ev_do_ceiling(li, 3);
            }
            74 => {
                self.ev_ceiling_crush_stop(li);
            }
            75 => {
                self.ev_do_door(li, D::Close);
            }
            76 => {
                self.ev_do_door(li, D::Close30ThenOpen);
            }
            77 => {
                self.ev_do_ceiling(li, 4);
            }
            79 => self.ev_light_turn_on(li, 35),
            80 => self.ev_light_turn_on(li, 0),
            81 => self.ev_light_turn_on(li, 255),
            82 => {
                self.ev_do_floor(li, F::LowerFloorToLowest);
            }
            83 => {
                self.ev_do_floor(li, F::LowerFloor);
            }
            84 => {
                self.ev_do_floor(li, F::LowerAndChange);
            }
            86 => {
                self.ev_do_door(li, D::Open);
            }
            87 => {
                self.ev_do_plat(li, 0, 0);
            }
            88 => {
                self.ev_do_plat(li, 1, 0);
            }
            89 => self.ev_stop_plat(li),
            90 => {
                self.ev_do_door(li, D::Normal);
            }
            91 => {
                self.ev_do_floor(li, F::RaiseFloor);
            }
            92 => {
                self.ev_do_floor(li, F::RaiseFloor24);
            }
            93 => {
                self.ev_do_floor(li, F::RaiseFloor24AndChange);
            }
            94 => {
                self.ev_do_floor(li, F::RaiseFloorCrush);
            }
            95 => {
                self.ev_do_plat(li, 3, 0);
            }
            96 => {
                self.ev_do_floor(li, F::RaiseToTexture);
            }
            97 => {
                self.ev_teleport(li, side, thing);
            }
            98 => {
                self.ev_do_floor(li, F::TurboLower);
            }
            105 => {
                self.ev_do_door(li, D::BlazeRaise);
            }
            106 => {
                self.ev_do_door(li, D::BlazeOpen);
            }
            107 => {
                self.ev_do_door(li, D::BlazeClose);
            }
            120 => {
                self.ev_do_plat(li, 4, 0);
            }
            126 => {
                if !is_player {
                    self.ev_teleport(li, side, thing);
                }
            }
            128 => {
                self.ev_do_floor(li, F::RaiseFloorToNearest);
            }
            129 => {
                self.ev_do_floor(li, F::RaiseFloorTurbo);
            }
            _ => {}
        }
    }

    pub fn shoot_special_line(&mut self, thing: MobjId, li: usize) {
        let special = self.level.lines[li].special;
        if self.mobjs[thing as usize].player.is_none() && special != 46 {
            return;
        }
        match special {
            24 => {
                self.ev_do_floor(li, FloorType::RaiseFloor);
                self.change_switch_texture(li, false);
            }
            46 => {
                self.ev_do_door(li, DoorType::Open);
                self.change_switch_texture(li, true);
            }
            47 => {
                self.ev_do_plat(li, 3, 0);
                self.change_switch_texture(li, false);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, li: usize, side: usize) -> bool {
        let special = self.level.lines[li].special;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mobjs[thing as usize].player.is_none() {
            if self.level.lines[li].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        use DoorType as D;
        use FloorType as F;
        macro_rules! sw {
            ($e:expr, $again:expr) => {
                if $e {
                    self.change_switch_texture(li, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => sw!(self.ev_build_stairs(li, false), false),
            9 => sw!(self.ev_do_donut(li), false),
            11 => {
                self.change_switch_texture(li, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(li, 2, 32), false),
            15 => sw!(self.ev_do_plat(li, 2, 24), false),
            18 => sw!(self.ev_do_floor(li, F::RaiseFloorToNearest), false),
            20 => sw!(self.ev_do_plat(li, 3, 0), false),
            21 => sw!(self.ev_do_plat(li, 1, 0), false),
            23 => sw!(self.ev_do_floor(li, F::LowerFloorToLowest), false),
            29 => sw!(self.ev_do_door(li, D::Normal), false),
            41 => sw!(self.ev_do_ceiling(li, 0), false),
            71 => sw!(self.ev_do_floor(li, F::TurboLower), false),
            49 => sw!(self.ev_do_ceiling(li, 3), false),
            50 => sw!(self.ev_do_door(li, D::Close), false),
            51 => {
                self.change_switch_texture(li, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(li, F::RaiseFloorCrush), false),
            101 => sw!(self.ev_do_floor(li, F::RaiseFloor), false),
            102 => sw!(self.ev_do_floor(li, F::LowerFloor), false),
            103 => sw!(self.ev_do_door(li, D::Open), false),
            111 => sw!(self.ev_do_door(li, D::BlazeRaise), false),
            112 => sw!(self.ev_do_door(li, D::BlazeOpen), false),
            113 => sw!(self.ev_do_door(li, D::BlazeClose), false),
            122 => sw!(self.ev_do_plat(li, 4, 0), false),
            127 => sw!(self.ev_build_stairs(li, true), false),
            131 => sw!(self.ev_do_floor(li, F::RaiseFloorTurbo), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor(li, F::RaiseFloor512), false),
            42 => sw!(self.ev_do_door(li, D::Close), true),
            43 => sw!(self.ev_do_ceiling(li, 0), true),
            45 => sw!(self.ev_do_floor(li, F::LowerFloor), true),
            60 => sw!(self.ev_do_floor(li, F::LowerFloorToLowest), true),
            61 => sw!(self.ev_do_door(li, D::Open), true),
            62 => sw!(self.ev_do_plat(li, 1, 1), true),
            63 => sw!(self.ev_do_door(li, D::Normal), true),
            64 => sw!(self.ev_do_floor(li, F::RaiseFloor), true),
            66 => sw!(self.ev_do_plat(li, 2, 24), true),
            67 => sw!(self.ev_do_plat(li, 2, 32), true),
            65 => sw!(self.ev_do_floor(li, F::RaiseFloorCrush), true),
            68 => sw!(self.ev_do_plat(li, 3, 0), true),
            69 => sw!(self.ev_do_floor(li, F::RaiseFloorToNearest), true),
            70 => sw!(self.ev_do_floor(li, F::TurboLower), true),
            114 => sw!(self.ev_do_door(li, D::BlazeRaise), true),
            115 => sw!(self.ev_do_door(li, D::BlazeOpen), true),
            116 => sw!(self.ev_do_door(li, D::BlazeClose), true),
            123 => sw!(self.ev_do_plat(li, 4, 0), true),
            132 => sw!(self.ev_do_floor(li, F::RaiseFloorTurbo), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), true),
            138 => {
                self.ev_light_turn_on(li, 255);
                self.change_switch_texture(li, true);
            }
            139 => {
                self.ev_light_turn_on(li, 35);
                self.change_switch_texture(li, true);
            }
            _ => {}
        }
        true
    }

    // ---------------------------------------------------------------- switches

    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again {
            self.level.lines[li].special = 0;
        }
        let sn = self.level.lines[li].sidenum[0] as usize;
        let (top, mid, bot) = {
            let s = &self.level.sides[sn];
            (s.toptexture, s.midtexture, s.bottomtexture)
        };
        let origin = match self.buttonlist[0].btimer {
            0 => Origin::None,
            _ => Origin::Sector(self.buttonlist[0].sector),
        };
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            let w = if t == top {
                0
            } else if t == mid {
                1
            } else if t == bot {
                2
            } else {
                continue;
            };
            self.start_sound(origin, sfx::SWTCHN);
            let s = &mut self.level.sides[sn];
            match w {
                0 => s.toptexture = other,
                1 => s.midtexture = other,
                _ => s.bottomtexture = other,
            }
            if use_again {
                self.start_button(li, w, t, BUTTONTIME);
            }
            return;
        }
    }

    fn start_button(&mut self, li: usize, w: i32, texture: i32, time: i32) {
        for b in &self.buttonlist {
            if b.btimer != 0 && b.line == li {
                return;
            }
        }
        let fs = self.level.lines[li].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = switch::Button { line: li, where_: w, btexture: texture, btimer: time, sector: fs };
                return;
            }
        }
        fatal("P_StartButton: no button slots left!");
    }

    // ---------------------------------------------------------------- per tic

    pub fn update_specials(&mut self) {
        if self.levelTimer {
            self.levelTimeCount -= 1;
            if self.levelTimeCount == 0 {
                self.exit_level();
            }
        }
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((self.leveltime / a.speed + i) % a.numpics);
                if a.istexture {
                    if let Some(t) = self.texturetranslation.get_mut(i as usize) {
                        *t = pic;
                    }
                } else if i >= 0 {
                    if let Some(t) = self.flattranslation.get_mut(i as usize) {
                        *t = pic;
                    }
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.level.lines[li].special == 48 {
                let sn = self.level.lines[li].sidenum[0] as usize;
                self.level.sides[sn].textureoffset = self.level.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i].clone();
                    let sn = self.level.lines[b.line].sidenum[0] as usize;
                    let s = &mut self.level.sides[sn];
                    match b.where_ {
                        0 => s.toptexture = b.btexture,
                        1 => s.midtexture = b.btexture,
                        _ => s.bottomtexture = b.btexture,
                    }
                    self.buttonlist[i] = switch::Button::default();
                    self.start_sound(Origin::Button(i), sfx::SWTCHN);
                }
            }
        }
    }

    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.mobjs[mo as usize].sector(&self.level);
        if self.mobjs[mo as usize].z != self.level.sectors[sec].floorheight {
            return;
        }
        let special = self.level.sectors[sec].special;
        let ironfeet = self.players[pn].powers[PW_IRONFEET] != 0;
        match special {
            5 => {
                if !ironfeet && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if !ironfeet && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if !ironfeet || self.p_random() < 5 {
                    if self.leveltime & 0x1f == 0 {
                        self.damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.level.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[pn].health <= 10 {
                    self.exit_level();
                }
            }
            _ => fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }

    pub fn spawn_specials(&mut self) {
        self.levelTimer = false;
        if self.timelimit != 0 && self.deathmatch != 0 {
            self.levelTimer = true;
            self.levelTimeCount = self.timelimit * 60 * 35;
        }
        for i in 0..self.level.numsectors {
            let special = self.level.sectors[i].special;
            match special {
                1 => {
                    self.level.sectors[i].special = 0;
                    let maxlight = self.level.sectors[i].lightlevel;
                    let minlight = self.find_min_surrounding_light(i, maxlight);
                    let count = (self.p_random() & 64) + 1;
                    self.add_mover(Mover::Flash(LightFlash { sector: i, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
                }
                2 => self.spawn_strobe_flash(i, 15, false),
                3 => self.spawn_strobe_flash(i, 35, false),
                4 => {
                    self.spawn_strobe_flash(i, 15, false);
                    self.level.sectors[i].special = 4;
                }
                8 => {
                    let maxlight = self.level.sectors[i].lightlevel;
                    let minlight = self.find_min_surrounding_light(i, maxlight);
                    self.level.sectors[i].special = 0;
                    self.add_mover(Mover::Glow(Glow { sector: i, minlight, maxlight, direction: -1 }));
                }
                9 => self.totalsecret += 1,
                10 => {
                    let idx = self.add_mover(Mover::Door(Door { ty: 0, sector: i, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 }));
                    self.level.sectors[i].specialdata = Some(idx);
                    self.level.sectors[i].special = 0;
                }
                12 => self.spawn_strobe_flash(i, 35, true),
                13 => self.spawn_strobe_flash(i, 15, true),
                14 => {
                    let top = self.find_lowest_ceiling_surrounding(i).wrapping_sub(4 * FRACUNIT);
                    let idx = self.add_mover(Mover::Door(Door { ty: 4, sector: i, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 }));
                    self.level.sectors[i].specialdata = Some(idx);
                    self.level.sectors[i].special = 0;
                }
                17 => {
                    self.level.sectors[i].special = 0;
                    let maxlight = self.level.sectors[i].lightlevel;
                    let minlight = self.find_min_surrounding_light(i, maxlight) + 16;
                    self.add_mover(Mover::Fire(FireFlicker { sector: i, count: 4, maxlight, minlight }));
                }
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.level.lines.len() {
            if self.level.lines[i].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    fatal("Too many scrolling wall linedefs");
                }
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = vec![None; MAXCEILINGS];
        self.activeplats = vec![None; MAXPLATS];
        self.buttonlist = vec![switch::Button::default(); MAXBUTTONS];
    }

    /// Switch textures and animations (at program start).
    pub fn init_switches_and_anims(&mut self) {
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        self.switchlist.clear();
        for (off, on, game) in SWITCHES.iter() {
            if *game <= episode {
                let a = self.assets.texture_num_str(off).unwrap_or_else(|| fatal(&format!("R_TextureNumForName: {} not found", off)));
                let b = self.assets.texture_num_str(on).unwrap_or_else(|| fatal(&format!("R_TextureNumForName: {} not found", on)));
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.anims.clear();
        for (istex, first, last) in ANIMS.iter() {
            if *istex {
                let Some(base) = self.assets.texture_num_str(first) else { continue };
                let Some(pic) = self.assets.texture_num_str(last) else { fatal(&format!("R_TextureNumForName: {} not found", last)) };
                let n = pic - base + 1;
                if n < 2 {
                    fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
                }
                self.anims.push(Anim { istexture: true, picnum: pic, basepic: base, numpics: n, speed: 8 });
            } else {
                if self.wad.check_num(first).is_none() {
                    continue;
                }
                let base = self.assets.flat_num(&self.wad, first);
                let pic = self.assets.flat_num(&self.wad, last);
                let n = pic - base + 1;
                if n < 2 {
                    fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
                }
                self.anims.push(Anim { istexture: false, picnum: pic, basepic: base, numpics: n, speed: 8 });
            }
        }
        self.texturetranslation = (0..=self.assets.textures.len() as i32).collect();
        self.flattranslation = (0..=self.assets.numflats as i32).collect();
    }
}
