//! Doors, floors, ceilings, lifts, lights, switches, teleports and animations (chapter 08).
#![allow(dead_code)]
use super::defs::*;
use super::sound::{sfx, Source};
use super::*;

pub const FLOORSPEED: i32 = FRACUNIT;
pub const CEILSPEED: i32 = FRACUNIT;
pub const VDOORSPEED: i32 = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const PLATSPEED: i32 = FRACUNIT;
pub const PLATWAIT: i32 = 3;

#[derive(Clone, Default, Debug)]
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
#[derive(Clone, Default, Debug)]
pub struct Door {
    pub ty: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
#[derive(Clone, Default, Debug)]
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
#[derive(Clone, Default, Debug)]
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
#[derive(Clone, Default, Debug)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Clone, Default, Debug)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
#[derive(Clone, Default, Debug)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}
#[derive(Clone, Default, Debug)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Button {
    pub line: usize,
    pub where_: i32,
    pub btexture: usize,
    pub btimer: i32,
    pub soundorg: Option<usize>,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

// door types
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISEIN5: i32 = 4;
pub const DOOR_BLAZERAISE: i32 = 5;
pub const DOOR_BLAZEOPEN: i32 = 6;
pub const DOOR_BLAZECLOSE: i32 = 7;
// floor types
pub const FL_LOWER: i32 = 0;
pub const FL_LOWERTOLOWEST: i32 = 1;
pub const FL_TURBOLOWER: i32 = 2;
pub const FL_RAISE: i32 = 3;
pub const FL_RAISETONEAREST: i32 = 4;
pub const FL_RAISETOTEXTURE: i32 = 5;
pub const FL_LOWERANDCHANGE: i32 = 6;
pub const FL_RAISE24: i32 = 7;
pub const FL_RAISE24CHANGE: i32 = 8;
pub const FL_RAISECRUSH: i32 = 9;
pub const FL_RAISETURBO: i32 = 10;
pub const FL_DONUTRAISE: i32 = 11;
pub const FL_RAISE512: i32 = 12;
// ceiling types
pub const CE_LOWERTOFLOOR: i32 = 0;
pub const CE_RAISETOHIGHEST: i32 = 1;
pub const CE_LOWERANDCRUSH: i32 = 2;
pub const CE_CRUSHANDRAISE: i32 = 3;
pub const CE_FASTCRUSHANDRAISE: i32 = 4;
pub const CE_SILENTCRUSHANDRAISE: i32 = 5;
// plat types
pub const PL_PERPETUAL: i32 = 0;
pub const PL_DOWNWAITUP: i32 = 1;
pub const PL_RAISEANDCHANGE: i32 = 2;
pub const PL_RAISENEARESTCHANGE: i32 = 3;
pub const PL_BLAZEDWUS: i32 = 4;

impl Game {
    // ---- helpers of §0.2 ----
    pub fn get_next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.sectors[sec].floorheight;
        for &li in self.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.sectors[o].floorheight < floor {
                    floor = self.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for &li in self.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.sectors[o].floorheight > floor {
                    floor = self.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut limit = current;
        let mut list: Vec<Fixed> = Vec::new();
        for &li in self.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                let h = self.sectors[o].floorheight;
                if h > limit {
                    list.push(h);
                    if list.len() == 22 {
                        limit = h;
                    } else if list.len() >= 23 {
                        crate::fatal("Sector with more than 22 adjoining sectors");
                    }
                }
            }
        }
        if list.is_empty() {
            return current;
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = i32::MAX;
        for &li in self.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.sectors[o].ceilingheight < h {
                    h = self.sectors[o].ceilingheight;
                }
            }
        }
        h
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for &li in self.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.sectors[o].ceilingheight > h {
                    h = self.sectors[o].ceilingheight;
                }
            }
        }
        h
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &li in self.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.sectors[o].lightlevel < min {
                    min = self.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.sectors.len() {
            if self.sectors[i].tag == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    // ---- §5.1 ----
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crushb = crush != 0;
        if !ceiling {
            let floor = self.sectors[sec].floorheight;
            if direction == -1 {
                if floor.wrapping_sub(speed) < dest {
                    let last = floor;
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crushb) {
                        self.sectors[sec].floorheight = last;
                        self.change_sector(sec, crushb);
                    }
                    return MoveResult::PastDest;
                } else {
                    let last = floor;
                    self.sectors[sec].floorheight = floor.wrapping_sub(speed);
                    if self.change_sector(sec, crushb) {
                        self.sectors[sec].floorheight = last;
                        self.change_sector(sec, crushb);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if floor.wrapping_add(speed) > dest {
                    let last = floor;
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crushb) {
                        self.sectors[sec].floorheight = last;
                        self.change_sector(sec, crushb);
                    }
                    return MoveResult::PastDest;
                } else {
                    let last = floor;
                    self.sectors[sec].floorheight = floor.wrapping_add(speed);
                    if self.change_sector(sec, crushb) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.sectors[sec].floorheight = last;
                        self.change_sector(sec, crushb);
                        return MoveResult::Crushed;
                    }
                }
            }
        } else {
            let ceil = self.sectors[sec].ceilingheight;
            if direction == -1 {
                if ceil.wrapping_sub(speed) < dest {
                    let last = ceil;
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crushb) {
                        self.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crushb);
                    }
                    return MoveResult::PastDest;
                } else {
                    let last = ceil;
                    self.sectors[sec].ceilingheight = ceil.wrapping_sub(speed);
                    if self.change_sector(sec, crushb) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crushb);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if ceil.wrapping_add(speed) > dest {
                    let last = ceil;
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crushb) {
                        self.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crushb);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.sectors[sec].ceilingheight = ceil.wrapping_add(speed);
                    self.change_sector(sec, crushb);
                }
            }
        }
        MoveResult::Ok
    }

    pub fn run_mover(&mut self, i: usize) {
        match self.thinkers[i].clone() {
            Thinker::Ceiling(c) => self.t_move_ceiling(i, c),
            Thinker::Door(d) => self.t_vertical_door(i, d),
            Thinker::Floor(f) => self.t_move_floor(i, f),
            Thinker::Plat(p) => self.t_plat_raise(i, p),
            Thinker::LightFlash(mut l) => {
                l.count -= 1;
                if l.count == 0 {
                    if self.sectors[l.sector].lightlevel == l.maxlight {
                        self.sectors[l.sector].lightlevel = l.minlight;
                        l.count = (self.p_random() & l.mintime) + 1;
                    } else {
                        self.sectors[l.sector].lightlevel = l.maxlight;
                        l.count = (self.p_random() & l.maxtime) + 1;
                    }
                }
                self.thinkers[i] = Thinker::LightFlash(l);
            }
            Thinker::Strobe(mut s) => {
                s.count -= 1;
                if s.count == 0 {
                    if self.sectors[s.sector].lightlevel == s.minlight {
                        self.sectors[s.sector].lightlevel = s.maxlight;
                        s.count = s.brighttime;
                    } else {
                        self.sectors[s.sector].lightlevel = s.minlight;
                        s.count = s.darktime;
                    }
                }
                self.thinkers[i] = Thinker::Strobe(s);
            }
            Thinker::Glow(mut g) => {
                let sec = &mut self.sectors[g.sector];
                if g.direction == -1 {
                    sec.lightlevel -= 8;
                    if sec.lightlevel <= g.minlight {
                        sec.lightlevel += 8;
                        g.direction = 1;
                    }
                } else if g.direction == 1 {
                    sec.lightlevel += 8;
                    if sec.lightlevel >= g.maxlight {
                        sec.lightlevel -= 8;
                        g.direction = -1;
                    }
                }
                self.thinkers[i] = Thinker::Glow(g);
            }
            Thinker::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let sec = &mut self.sectors[f.sector];
                    if sec.lightlevel - amount < f.minlight {
                        sec.lightlevel = f.minlight;
                    } else {
                        sec.lightlevel = f.maxlight - amount;
                    }
                    f.count = 4;
                }
                self.thinkers[i] = Thinker::Fire(f);
            }
            _ => {}
        }
    }

    fn sector_sound(&mut self, sec: usize, s: &str) {
        self.start_sound(Source::Sector(sec), sfx(s));
    }

    // ---- doors §5 ----
    fn t_vertical_door(&mut self, i: usize, mut d: Door) {
        let mut removed = false;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.ty {
                        DOOR_BLAZERAISE => {
                            d.direction = -1;
                            self.sector_sound(d.sector, "bdcls");
                        }
                        DOOR_NORMAL => {
                            d.direction = -1;
                            self.sector_sound(d.sector, "dorcls");
                        }
                        DOOR_CLOSE30OPEN => {
                            d.direction = 1;
                            self.sector_sound(d.sector, "doropn");
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.ty == DOOR_RAISEIN5 {
                    d.direction = 1;
                    d.ty = DOOR_NORMAL;
                    self.sector_sound(d.sector, "doropn");
                }
            }
            -1 => {
                let fl = self.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, fl, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.ty {
                        DOOR_BLAZERAISE | DOOR_BLAZECLOSE => {
                            self.sectors[d.sector].specialdata = None;
                            removed = true;
                            self.sector_sound(d.sector, "bdcls");
                        }
                        DOOR_NORMAL | DOOR_CLOSE => {
                            self.sectors[d.sector].specialdata = None;
                            removed = true;
                        }
                        DOOR_CLOSE30OPEN => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.ty {
                        DOOR_BLAZECLOSE | DOOR_CLOSE => {}
                        _ => {
                            d.direction = 1;
                            self.sector_sound(d.sector, "doropn");
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.ty {
                        DOOR_BLAZERAISE | DOOR_NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DOOR_CLOSE30OPEN | DOOR_BLAZEOPEN | DOOR_OPEN => {
                            self.sectors[d.sector].specialdata = None;
                            removed = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.thinkers[i] = if removed { Thinker::Removed } else { Thinker::Door(d) };
    }

    pub fn ev_do_locked_door(&mut self, li: usize, ty: i32, thing: MobjId) -> bool {
        let Some(p) = self.mo(thing).player else { return false };
        let (key, msg) = match self.lines[li].special {
            99 | 133 => (0, "need blue key for switch"),
            134 | 135 => (2, "need red key for switch"),
            136 | 137 => (1, "need yellow key for switch"),
            _ => (9, ""),
        };
        if key < 9 && !self.players[p].cards[key] && !self.players[p].cards[key + 3] {
            let t = self.info.text(msg);
            self.message(p, &t);
            self.start_sound(Source::Nowhere, sfx("oof"));
            return false;
        }
        self.ev_do_door(li, ty)
    }

    pub fn ev_do_door(&mut self, li: usize, ty: i32) -> bool {
        let tag = self.lines[li].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { ty, sector: s, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            match ty {
                DOOR_BLAZECLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.sector_sound(s, "bdcls");
                }
                DOOR_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.sector_sound(s, "dorcls");
                }
                DOOR_CLOSE30OPEN => {
                    d.topheight = self.sectors[s].ceilingheight;
                    d.direction = -1;
                    self.sector_sound(s, "dorcls");
                }
                DOOR_BLAZERAISE | DOOR_BLAZEOPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != self.sectors[s].ceilingheight {
                        self.sector_sound(s, "bdopn");
                    }
                }
                _ => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != self.sectors[s].ceilingheight {
                        self.sector_sound(s, "doropn");
                    }
                }
            }
            let ti = self.add_thinker(Thinker::Door(d));
            self.sectors[s].specialdata = Some(ti);
        }
        rtn
    }

    /// §5.4 direct doors.
    pub fn ev_vertical_door(&mut self, li: usize, thing: MobjId) {
        let special = self.lines[li].special;
        let player = self.mo(thing).player;
        let key = match special {
            26 | 32 => Some((0, "need blue key for door")),
            27 | 34 => Some((1, "need yellow key for door")),
            28 | 33 => Some((2, "need red key for door")),
            _ => None,
        };
        if let Some((k, msg)) = key {
            let Some(p) = player else { return };
            if !self.players[p].cards[k] && !self.players[p].cards[k + 3] {
                let t = self.info.text(msg);
                self.message(p, &t);
                self.start_sound(Source::Nowhere, sfx("oof"));
                return;
            }
        }
        let sn = self.lines[li].sidenum[1];
        if sn < 0 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.sides[sn as usize].sector;
        if let Some(ti) = self.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let flip = |v: i32, is_player: bool| -> Option<i32> {
                    if v == -1 {
                        Some(1)
                    } else if is_player {
                        Some(-1)
                    } else {
                        None
                    }
                };
                let isp = player.is_some();
                match &mut self.thinkers[ti] {
                    Thinker::Door(d) => {
                        if let Some(v) = flip(d.direction, isp) {
                            d.direction = v;
                        }
                    }
                    Thinker::Plat(p) => {
                        if let Some(v) = flip(p.wait, isp) {
                            p.wait = v;
                        }
                    }
                    Thinker::Ceiling(c) => {
                        if let Some(v) = flip(c.speed, isp) {
                            c.speed = v;
                        }
                    }
                    Thinker::Floor(f) => {
                        if let Some(v) = flip(f.newspecial, isp) {
                            f.newspecial = v;
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sector_sound(sec, "bdopn"),
            _ => self.sector_sound(sec, "doropn"),
        }
        let mut d = Door { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.ty = DOOR_NORMAL,
            31 | 32 | 33 | 34 => {
                d.ty = DOOR_OPEN;
                self.lines[li].special = 0;
            }
            117 => {
                d.ty = DOOR_BLAZERAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.ty = DOOR_BLAZEOPEN;
                self.lines[li].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let ti = self.add_thinker(Thinker::Door(d));
        self.sectors[sec].specialdata = Some(ti);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { sector: sec, direction: 0, ty: DOOR_NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
        let ti = self.add_thinker(Thinker::Door(d));
        self.sectors[sec].specialdata = Some(ti);
        self.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in_5(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door { sector: sec, direction: 2, ty: DOOR_RAISEIN5, speed: VDOORSPEED, topheight: top, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let ti = self.add_thinker(Thinker::Door(d));
        self.sectors[sec].specialdata = Some(ti);
        self.sectors[sec].special = 0;
    }

    // ---- floors §6 ----
    fn t_move_floor(&mut self, i: usize, f: Floor) {
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sector_sound(f.sector, "stnmov");
        }
        if res == MoveResult::PastDest {
            // re-read: a direct door use may have changed newspecial
            let f = if let Thinker::Floor(ff) = &self.thinkers[i] { ff.clone() } else { f };
            self.sectors[f.sector].specialdata = None;
            if f.direction == 1 {
                if f.ty == FL_DONUTRAISE {
                    self.sectors[f.sector].special = f.newspecial;
                    self.sectors[f.sector].floorpic = f.texture;
                }
            } else if f.direction == -1 && f.ty == FL_LOWERANDCHANGE {
                self.sectors[f.sector].special = f.newspecial;
                self.sectors[f.sector].floorpic = f.texture;
            }
            self.thinkers[i] = Thinker::Removed;
            self.sector_sound(f.sector, "pstop");
        }
    }

    pub fn ev_do_floor(&mut self, li: usize, ty: i32) -> bool {
        let tag = self.lines[li].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let ti = self.thinkers.len();
            self.thinkers.push(Thinker::Removed);
            self.sectors[s].specialdata = Some(ti);
            let mut f = Floor { ty, crush: 0, sector: s, ..Default::default() };
            let fh = self.sectors[s].floorheight;
            match ty {
                FL_LOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                }
                FL_LOWERTOLOWEST => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                }
                FL_TURBOLOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                    if f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FL_RAISECRUSH | FL_RAISE => {
                    if ty == FL_RAISECRUSH {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(s);
                    if f.floordestheight > self.sectors[s].ceilingheight {
                        f.floordestheight = self.sectors[s].ceilingheight;
                    }
                    if ty == FL_RAISECRUSH {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                FL_RAISETURBO => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(s, fh);
                }
                FL_RAISETONEAREST => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_next_highest_floor(s, fh);
                }
                FL_RAISE24 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                }
                FL_RAISE512 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = fh.wrapping_add(512 * FRACUNIT);
                }
                FL_RAISE24CHANGE => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    let front = self.lines[li].frontsector;
                    self.sectors[s].floorpic = self.sectors[front].floorpic;
                    self.sectors[s].special = self.sectors[front].special;
                }
                FL_RAISETOTEXTURE => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    for &l in self.sector_lines(s).to_vec().iter() {
                        let ld = &self.lines[l];
                        if ld.flags & ML_TWOSIDED != 0 {
                            for k in 0..2 {
                                let sn = ld.sidenum[k];
                                if sn >= 0 {
                                    let t = self.sides[sn as usize].bottomtexture;
                                    let h = self.flow.tex_heights.get(t).copied().unwrap_or(0);
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FL_LOWERANDCHANGE => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                    f.texture = self.sectors[s].floorpic;
                    f.newspecial = 0;
                    let base = self.sectors[s].linestart;
                    let mut count = self.sectors[s].linecount;
                    let mut k = 0;
                    while k < count {
                        let idx = base + k;
                        if idx >= self.linebuffer.len() {
                            break;
                        }
                        let l = self.linebuffer[idx];
                        let ld = &self.lines[l];
                        if ld.flags & ML_TWOSIDED != 0 {
                            let s0 = ld.sidenum[0];
                            let s1 = ld.sidenum[1];
                            let other = if s0 >= 0 && self.sides[s0 as usize].sector == s {
                                if s1 >= 0 { Some(self.sides[s1 as usize].sector) } else { None }
                            } else if s0 >= 0 {
                                Some(self.sides[s0 as usize].sector)
                            } else {
                                None
                            };
                            if let Some(o) = other {
                                count = self.sectors[o].linecount;
                                if self.sectors[o].floorheight == f.floordestheight {
                                    f.texture = self.sectors[o].floorpic;
                                    f.newspecial = self.sectors[o].special;
                                    break;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                _ => {}
            }
            self.thinkers[ti] = Thinker::Floor(f);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, li: usize, turbo: bool) -> bool {
        let tag = self.lines[li].tag;
        let mut secnum: i32 = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut s = secnum as usize;
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
            let mut height = self.sectors[s].floorheight.wrapping_add(stairsize);
            let f = Floor { ty: FL_LOWER, crush: 10, sector: s, direction: 1, speed, floordestheight: height, ..Default::default() };
            let ti = self.add_thinker(Thinker::Floor(f));
            self.sectors[s].specialdata = Some(ti);
            let texture = self.sectors[s].floorpic;
            loop {
                let mut ok = false;
                for &l in self.sector_lines(s).to_vec().iter() {
                    let ld = &self.lines[l];
                    if ld.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if ld.frontsector != secnum as usize {
                        continue;
                    }
                    let Some(tsec) = ld.backsector else { continue };
                    if self.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    s = tsec;
                    secnum = tsec as i32;
                    let f = Floor { ty: FL_LOWER, crush: 10, sector: s, direction: 1, speed, floordestheight: height, ..Default::default() };
                    let ti = self.add_thinker(Thinker::Floor(f));
                    self.sectors[s].specialdata = Some(ti);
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
        let tag = self.lines[li].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let first = match self.sector_lines(s1).first() {
                Some(&l) => l,
                None => break,
            };
            let Some(s2) = self.get_next_sector(first, s1) else { break };
            for &l in self.sector_lines(s2).to_vec().iter() {
                let ld = &self.lines[l];
                if ld.backsector == Some(s1) {
                    continue;
                }
                let (h, pic) = match ld.backsector {
                    Some(s3) => (self.sectors[s3].floorheight, self.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = Floor { ty: FL_DONUTRAISE, crush: 0, direction: 1, sector: s2, speed: FLOORSPEED / 2, texture: pic, newspecial: 0, floordestheight: h };
                let ti = self.add_thinker(Thinker::Floor(f));
                self.sectors[s2].specialdata = Some(ti);
                let f = Floor { ty: FL_LOWER, crush: 0, direction: -1, sector: s1, speed: FLOORSPEED / 2, floordestheight: h, ..Default::default() };
                let ti = self.add_thinker(Thinker::Floor(f));
                self.sectors[s1].specialdata = Some(ti);
                break;
            }
        }
        rtn
    }

    // ---- ceilings §7 ----
    fn t_move_ceiling(&mut self, i: usize, mut c: Ceiling) {
        match c.direction {
            0 => {}
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.ty != CE_SILENTCRUSHANDRAISE {
                    self.sector_sound(c.sector, "stnmov");
                }
                if res == MoveResult::PastDest {
                    match c.ty {
                        CE_RAISETOHIGHEST => {
                            self.remove_active_ceiling(i);
                            return;
                        }
                        CE_SILENTCRUSHANDRAISE => {
                            self.sector_sound(c.sector, "pstop");
                            c.direction = -1;
                        }
                        CE_FASTCRUSHANDRAISE | CE_CRUSHANDRAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.ty != CE_SILENTCRUSHANDRAISE {
                    self.sector_sound(c.sector, "stnmov");
                }
                if res == MoveResult::PastDest {
                    match c.ty {
                        CE_SILENTCRUSHANDRAISE => {
                            self.sector_sound(c.sector, "pstop");
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CE_CRUSHANDRAISE => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CE_FASTCRUSHANDRAISE => c.direction = 1,
                        CE_LOWERANDCRUSH | CE_LOWERTOFLOOR => {
                            self.remove_active_ceiling(i);
                            return;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.ty {
                        CE_SILENTCRUSHANDRAISE | CE_CRUSHANDRAISE | CE_LOWERANDCRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if let Thinker::Ceiling(_) = self.thinkers[i] {
            self.thinkers[i] = Thinker::Ceiling(c);
        }
    }

    fn remove_active_ceiling(&mut self, ti: usize) {
        for k in 0..30 {
            if self.activeceilings[k] == Some(ti) {
                if let Thinker::Ceiling(c) = &self.thinkers[ti] {
                    let s = c.sector;
                    self.sectors[s].specialdata = None;
                }
                self.thinkers[ti] = Thinker::Removed;
                self.activeceilings[k] = None;
                return;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for k in 0..30 {
            if let Some(ti) = self.activeceilings[k] {
                if let Thinker::Ceiling(c) = &mut self.thinkers[ti] {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, li: usize) -> bool {
        let tag = self.lines[li].tag;
        let mut rtn = false;
        for k in 0..30 {
            if let Some(ti) = self.activeceilings[k] {
                if let Thinker::Ceiling(c) = &mut self.thinkers[ti] {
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

    pub fn ev_do_ceiling(&mut self, li: usize, ty: i32) -> bool {
        let tag = self.lines[li].tag;
        if matches!(ty, CE_FASTCRUSHANDRAISE | CE_SILENTCRUSHANDRAISE | CE_CRUSHANDRAISE) {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut c = Ceiling { ty, sector: s, crush: 0, ..Default::default() };
            let (fh, ch) = (self.sectors[s].floorheight, self.sectors[s].ceilingheight);
            match ty {
                CE_FASTCRUSHANDRAISE => {
                    c.crush = 1;
                    c.topheight = ch;
                    c.bottomheight = fh.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CE_SILENTCRUSHANDRAISE | CE_CRUSHANDRAISE | CE_LOWERANDCRUSH | CE_LOWERTOFLOOR => {
                    if ty == CE_SILENTCRUSHANDRAISE || ty == CE_CRUSHANDRAISE {
                        c.crush = 1;
                        c.topheight = ch;
                    }
                    c.bottomheight = fh;
                    if ty != CE_LOWERTOFLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                CE_RAISETOHIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(s);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            c.tag = self.sectors[s].tag;
            let ti = self.add_thinker(Thinker::Ceiling(c));
            self.sectors[s].specialdata = Some(ti);
            if let Some(k) = self.activeceilings.iter().position(|x| x.is_none()) {
                self.activeceilings[k] = Some(ti);
            }
        }
        rtn
    }

    // ---- lifts §8 ----
    fn t_plat_raise(&mut self, i: usize, mut p: Plat) {
        match p.status {
            0 => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if (p.ty == PL_RAISEANDCHANGE || p.ty == PL_RAISENEARESTCHANGE) && self.leveltime & 7 == 0 {
                    self.sector_sound(p.sector, "stnmov");
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.sector_sound(p.sector, "pstart");
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.sector_sound(p.sector, "pstop");
                    match p.ty {
                        PL_BLAZEDWUS | PL_DOWNWAITUP | PL_RAISEANDCHANGE | PL_RAISENEARESTCHANGE => {
                            self.thinkers[i] = Thinker::Plat(p);
                            self.remove_active_plat(i);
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
                    self.sector_sound(p.sector, "pstop");
                }
            }
            2 => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.sectors[p.sector].floorheight == p.low { 0 } else { 1 };
                    self.sector_sound(p.sector, "pstart");
                }
            }
            _ => {}
        }
        if let Thinker::Plat(_) = self.thinkers[i] {
            self.thinkers[i] = Thinker::Plat(p);
        }
    }

    fn remove_active_plat(&mut self, ti: usize) {
        for k in 0..30 {
            if self.activeplats[k] == Some(ti) {
                if let Thinker::Plat(p) = &self.thinkers[ti] {
                    let s = p.sector;
                    self.sectors[s].specialdata = None;
                }
                self.thinkers[ti] = Thinker::Removed;
                self.activeplats[k] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for k in 0..30 {
            if let Some(ti) = self.activeplats[k] {
                if let Thinker::Plat(p) = &mut self.thinkers[ti] {
                    if p.tag == tag && p.status == 3 {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, li: usize) {
        let tag = self.lines[li].tag;
        for k in 0..30 {
            if let Some(ti) = self.activeplats[k] {
                if let Thinker::Plat(p) = &mut self.thinkers[ti] {
                    if p.status != 3 && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = 3;
                    }
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, li: usize, ty: i32, amount: i32) -> bool {
        let tag = self.lines[li].tag;
        if ty == PL_PERPETUAL {
            self.activate_in_stasis_plat(tag);
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut p = Plat { ty, sector: s, crush: 0, tag, ..Default::default() };
            let fh = self.sectors[s].floorheight;
            let front = self.sides[self.lines[li].sidenum[0] as usize].sector;
            match ty {
                PL_RAISENEARESTCHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[s].floorpic = self.sectors[front].floorpic;
                    p.high = self.find_next_highest_floor(s, fh);
                    p.wait = 0;
                    p.status = 0;
                    self.sectors[s].special = 0;
                    self.sector_sound(s, "stnmov");
                }
                PL_RAISEANDCHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[s].floorpic = self.sectors[front].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = 0;
                    self.sector_sound(s, "stnmov");
                }
                PL_DOWNWAITUP | PL_BLAZEDWUS => {
                    p.speed = if ty == PL_BLAZEDWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = 1;
                    self.sector_sound(s, "pstart");
                }
                PL_PERPETUAL => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = self.find_highest_floor_surrounding(s);
                    if p.high < fh {
                        p.high = fh;
                    }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                    self.sector_sound(s, "pstart");
                }
                _ => {}
            }
            let ti = self.add_thinker(Thinker::Plat(p));
            self.sectors[s].specialdata = Some(ti);
            match self.activeplats.iter().position(|x| x.is_none()) {
                Some(k) => self.activeplats[k] = Some(ti),
                None => crate::fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    // ---- lights §4 ----
    pub fn spawn_light_flash(&mut self, s: usize) {
        self.sectors[s].special = 0;
        let maxlight = self.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight);
        let count = (self.p_random() & 64) + 1;
        self.thinkers.push(Thinker::LightFlash(LightFlash { sector: s, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }

    pub fn spawn_strobe_flash(&mut self, s: usize, fast_or_slow: i32, in_sync: bool) {
        let maxlight = self.sectors[s].lightlevel;
        let mut minlight = self.find_min_surrounding_light(s, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.sectors[s].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.thinkers.push(Thinker::Strobe(Strobe { sector: s, count, minlight, maxlight, darktime: fast_or_slow, brighttime: 5 }));
    }

    pub fn spawn_glowing_light(&mut self, s: usize) {
        let maxlight = self.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight);
        self.thinkers.push(Thinker::Glow(Glow { sector: s, minlight, maxlight, direction: -1 }));
        self.sectors[s].special = 0;
    }

    pub fn spawn_fire_flicker(&mut self, s: usize) {
        self.sectors[s].special = 0;
        let maxlight = self.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight) + 16;
        self.thinkers.push(Thinker::Fire(FireFlicker { sector: s, count: 4, maxlight, minlight }));
    }

    pub fn ev_start_light_strobing(&mut self, li: usize) {
        let tag = self.lines[li].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            if self.sectors[secnum as usize].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(secnum as usize, 35, false);
        }
    }

    pub fn ev_turn_tag_lights_off(&mut self, li: usize) {
        let tag = self.lines[li].tag;
        for s in 0..self.sectors.len() {
            if self.sectors[s].tag == tag {
                let mut min = self.sectors[s].lightlevel;
                for &l in self.sector_lines(s).to_vec().iter() {
                    if let Some(o) = self.get_next_sector(l, s) {
                        if self.sectors[o].lightlevel < min {
                            min = self.sectors[o].lightlevel;
                        }
                    }
                }
                self.sectors[s].lightlevel = min;
            }
        }
    }

    pub fn ev_light_turn_on(&mut self, li: usize, mut bright: i32) {
        let tag = self.lines[li].tag;
        for s in 0..self.sectors.len() {
            if self.sectors[s].tag == tag {
                if bright == 0 {
                    for &l in self.sector_lines(s).to_vec().iter() {
                        if let Some(o) = self.get_next_sector(l, s) {
                            if self.sectors[o].lightlevel > bright {
                                bright = self.sectors[o].lightlevel;
                            }
                        }
                    }
                }
                self.sectors[s].lightlevel = bright;
            }
        }
    }

    // ---- switches §10 ----
    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again {
            self.lines[li].special = 0;
        }
        let sd = self.lines[li].sidenum[0] as usize;
        let (top, mid, bot) = (self.sides[sd].toptexture, self.sides[sd].midtexture, self.sides[sd].bottomtexture);
        let src = match self.buttonlist[0].btimer {
            0 => Source::Nowhere,
            _ => match self.buttonlist[0].soundorg {
                Some(s) => Source::Sector(s),
                None => Source::Nowhere,
            },
        };
        let list = self.flow.switchlist.clone();
        for i in 0..list.len() {
            let (which, cur) = if list[i] == top {
                (0, top)
            } else if list[i] == mid {
                (1, mid)
            } else if list[i] == bot {
                (2, bot)
            } else {
                continue;
            };
            self.start_sound(src, sfx("swtchn"));
            let other = list[i ^ 1];
            match which {
                0 => self.sides[sd].toptexture = other,
                1 => self.sides[sd].midtexture = other,
                _ => self.sides[sd].bottomtexture = other,
            }
            if use_again {
                self.start_button(li, which, cur, 35);
            }
            return;
        }
    }

    fn start_button(&mut self, li: usize, where_: i32, tex: usize, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == li {
                return;
            }
        }
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                b.line = li;
                b.where_ = where_;
                b.btexture = tex;
                b.btimer = time;
                b.soundorg = Some(0);
                break;
            }
        }
        let fs = self.lines[li].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == time && b.line == li && b.soundorg == Some(0) {
                b.soundorg = Some(fs);
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---- teleport §9 ----
    pub fn ev_teleport(&mut self, li: usize, side: usize, thing: MobjId) -> bool {
        if self.mo(thing).flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lines[li].tag;
        for s in 0..self.sectors.len() {
            if self.sectors[s].tag != tag {
                continue;
            }
            for t in 0..self.thinkers.len() {
                let Thinker::Mobj(m) = self.thinkers[t] else { continue };
                let mm = self.mo(m);
                if mm.removed || mm.ty != MT_TELEPORTMAN {
                    continue;
                }
                if self.subsectors[mm.subsector].sector != s {
                    continue;
                }
                let racer = self.mo(thing).racer;
                let f = if racer.is_some() { self.racer_f(thing) } else { 0 };
                let (oldx, oldy, oldz) = (self.mo(thing).x, self.mo(thing).y, self.mo(thing).z);
                let (dx, dy, dangle) = (mm.x, mm.y, mm.angle);
                if !self.teleport_move(thing, dx, dy) {
                    return false;
                }
                if self.version != GameVersion::Final {
                    let fz = self.mo(thing).floorz;
                    self.mo_mut(thing).z = fz;
                }
                if let Some(p) = self.mo(thing).player {
                    self.players[p].viewz = self.mo(thing).z.wrapping_add(self.players[p].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TFOG);
                self.start_sound_mobj(fog, sfx("telept"));
                let an = (dangle >> ANGLETOFINESHIFT) as usize;
                let z = self.mo(thing).z;
                let fog = self.spawn_mobj(dx.wrapping_add(20 * finecosine(an)), dy.wrapping_add(20 * finesine(an)), z, MT_TFOG);
                self.start_sound_mobj(fog, sfx("telept"));
                if self.mo(thing).player.is_some() && racer.is_none() {
                    self.mo_mut(thing).reactiontime = 18;
                }
                let m = self.mo_mut(thing);
                m.angle = dangle;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                if racer.is_some() {
                    self.racer_set_fg(thing, f, 0);
                    if let Some(r) = racer {
                        self.race.racers[r].warps = self.race.racers[r].warps.wrapping_add(1);
                    }
                }
                return true;
            }
        }
        false
    }

    // ---- §1.1, §1.2 ----
    pub fn cross_special_line(&mut self, li: usize, side: usize, thing: MobjId) {
        let special = self.lines[li].special;
        let m = self.mo(thing);
        if m.player.is_none() {
            if matches!(m.ty, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT) {
                return;
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        if m.racer.is_some() && (special == 125 || special == 126) {
            return;
        }
        let once = |g: &mut Game| g.lines[li].special = 0;
        match special {
            2 => { self.ev_do_door(li, DOOR_OPEN); once(self); }
            3 => { self.ev_do_door(li, DOOR_CLOSE); once(self); }
            4 => { self.ev_do_door(li, DOOR_NORMAL); once(self); }
            5 => { self.ev_do_floor(li, FL_RAISE); once(self); }
            6 => { self.ev_do_ceiling(li, CE_FASTCRUSHANDRAISE); once(self); }
            8 => { self.ev_build_stairs(li, false); once(self); }
            10 => { self.ev_do_plat(li, PL_DOWNWAITUP, 0); once(self); }
            12 => { self.ev_light_turn_on(li, 0); once(self); }
            13 => { self.ev_light_turn_on(li, 255); once(self); }
            16 => { self.ev_do_door(li, DOOR_CLOSE30OPEN); once(self); }
            17 => { self.ev_start_light_strobing(li); once(self); }
            19 => { self.ev_do_floor(li, FL_LOWER); once(self); }
            22 => { self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0); once(self); }
            25 => { self.ev_do_ceiling(li, CE_CRUSHANDRAISE); once(self); }
            30 => { self.ev_do_floor(li, FL_RAISETOTEXTURE); once(self); }
            35 => { self.ev_light_turn_on(li, 35); once(self); }
            36 => { self.ev_do_floor(li, FL_TURBOLOWER); once(self); }
            37 => { self.ev_do_floor(li, FL_LOWERANDCHANGE); once(self); }
            38 => { self.ev_do_floor(li, FL_LOWERTOLOWEST); once(self); }
            39 => { self.ev_teleport(li, side, thing); once(self); }
            40 => { self.ev_do_ceiling(li, CE_RAISETOHIGHEST); self.ev_do_floor(li, FL_LOWERTOLOWEST); once(self); }
            44 => { self.ev_do_ceiling(li, CE_LOWERANDCRUSH); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(li, PL_PERPETUAL, 0); once(self); }
            54 => { self.ev_stop_plat(li); once(self); }
            56 => { self.ev_do_floor(li, FL_RAISECRUSH); once(self); }
            57 => { self.ev_ceiling_crush_stop(li); once(self); }
            58 => { self.ev_do_floor(li, FL_RAISE24); once(self); }
            59 => { self.ev_do_floor(li, FL_RAISE24CHANGE); once(self); }
            104 => { self.ev_turn_tag_lights_off(li); once(self); }
            108 => { self.ev_do_door(li, DOOR_BLAZERAISE); once(self); }
            109 => { self.ev_do_door(li, DOOR_BLAZEOPEN); once(self); }
            100 => { self.ev_build_stairs(li, true); once(self); }
            110 => { self.ev_do_door(li, DOOR_BLAZECLOSE); once(self); }
            119 => { self.ev_do_floor(li, FL_RAISETONEAREST); once(self); }
            121 => { self.ev_do_plat(li, PL_BLAZEDWUS, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => {
                if self.mo(thing).player.is_none() {
                    self.ev_teleport(li, side, thing);
                    once(self);
                }
            }
            130 => { self.ev_do_floor(li, FL_RAISETURBO); once(self); }
            141 => { self.ev_do_ceiling(li, CE_SILENTCRUSHANDRAISE); once(self); }
            // retriggers
            72 => { self.ev_do_ceiling(li, CE_LOWERANDCRUSH); }
            73 => { self.ev_do_ceiling(li, CE_CRUSHANDRAISE); }
            74 => { self.ev_ceiling_crush_stop(li); }
            75 => { self.ev_do_door(li, DOOR_CLOSE); }
            76 => { self.ev_do_door(li, DOOR_CLOSE30OPEN); }
            77 => { self.ev_do_ceiling(li, CE_FASTCRUSHANDRAISE); }
            79 => self.ev_light_turn_on(li, 35),
            80 => self.ev_light_turn_on(li, 0),
            81 => self.ev_light_turn_on(li, 255),
            82 => { self.ev_do_floor(li, FL_LOWERTOLOWEST); }
            83 => { self.ev_do_floor(li, FL_LOWER); }
            84 => { self.ev_do_floor(li, FL_LOWERANDCHANGE); }
            86 => { self.ev_do_door(li, DOOR_OPEN); }
            87 => { self.ev_do_plat(li, PL_PERPETUAL, 0); }
            88 => { self.ev_do_plat(li, PL_DOWNWAITUP, 0); }
            89 => self.ev_stop_plat(li),
            90 => { self.ev_do_door(li, DOOR_NORMAL); }
            91 => { self.ev_do_floor(li, FL_RAISE); }
            92 => { self.ev_do_floor(li, FL_RAISE24); }
            93 => { self.ev_do_floor(li, FL_RAISE24CHANGE); }
            94 => { self.ev_do_floor(li, FL_RAISECRUSH); }
            95 => { self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0); }
            96 => { self.ev_do_floor(li, FL_RAISETOTEXTURE); }
            97 => { self.ev_teleport(li, side, thing); }
            98 => { self.ev_do_floor(li, FL_TURBOLOWER); }
            105 => { self.ev_do_door(li, DOOR_BLAZERAISE); }
            106 => { self.ev_do_door(li, DOOR_BLAZEOPEN); }
            107 => { self.ev_do_door(li, DOOR_BLAZECLOSE); }
            120 => { self.ev_do_plat(li, PL_BLAZEDWUS, 0); }
            126 => {
                if self.mo(thing).player.is_none() {
                    self.ev_teleport(li, side, thing);
                }
            }
            128 => { self.ev_do_floor(li, FL_RAISETONEAREST); }
            129 => { self.ev_do_floor(li, FL_RAISETURBO); }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, li: usize, side: usize) -> bool {
        let special = self.lines[li].special;
        if side != 0 {
            return special == 124;
        }
        if self.mo(thing).player.is_none() {
            if self.lines[li].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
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
            14 => sw!(self.ev_do_plat(li, PL_RAISEANDCHANGE, 32), false),
            15 => sw!(self.ev_do_plat(li, PL_RAISEANDCHANGE, 24), false),
            18 => sw!(self.ev_do_floor(li, FL_RAISETONEAREST), false),
            20 => sw!(self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0), false),
            21 => sw!(self.ev_do_plat(li, PL_DOWNWAITUP, 0), false),
            23 => sw!(self.ev_do_floor(li, FL_LOWERTOLOWEST), false),
            29 => sw!(self.ev_do_door(li, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(li, CE_LOWERTOFLOOR), false),
            71 => sw!(self.ev_do_floor(li, FL_TURBOLOWER), false),
            49 => sw!(self.ev_do_ceiling(li, CE_CRUSHANDRAISE), false),
            50 => sw!(self.ev_do_door(li, DOOR_CLOSE), false),
            51 => {
                self.change_switch_texture(li, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(li, FL_RAISECRUSH), false),
            101 => sw!(self.ev_do_floor(li, FL_RAISE), false),
            102 => sw!(self.ev_do_floor(li, FL_LOWER), false),
            103 => sw!(self.ev_do_door(li, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(li, DOOR_BLAZERAISE), false),
            112 => sw!(self.ev_do_door(li, DOOR_BLAZEOPEN), false),
            113 => sw!(self.ev_do_door(li, DOOR_BLAZECLOSE), false),
            122 => sw!(self.ev_do_plat(li, PL_BLAZEDWUS, 0), false),
            127 => sw!(self.ev_build_stairs(li, true), false),
            131 => sw!(self.ev_do_floor(li, FL_RAISETURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, DOOR_BLAZEOPEN, thing), false),
            140 => sw!(self.ev_do_floor(li, FL_RAISE512), false),
            42 => sw!(self.ev_do_door(li, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(li, CE_LOWERTOFLOOR), true),
            45 => sw!(self.ev_do_floor(li, FL_LOWER), true),
            60 => sw!(self.ev_do_floor(li, FL_LOWERTOLOWEST), true),
            61 => sw!(self.ev_do_door(li, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(li, PL_DOWNWAITUP, 1), true),
            63 => sw!(self.ev_do_door(li, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(li, FL_RAISE), true),
            66 => sw!(self.ev_do_plat(li, PL_RAISEANDCHANGE, 24), true),
            67 => sw!(self.ev_do_plat(li, PL_RAISEANDCHANGE, 32), true),
            65 => sw!(self.ev_do_floor(li, FL_RAISECRUSH), true),
            68 => sw!(self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0), true),
            69 => sw!(self.ev_do_floor(li, FL_RAISETONEAREST), true),
            70 => sw!(self.ev_do_floor(li, FL_TURBOLOWER), true),
            114 => sw!(self.ev_do_door(li, DOOR_BLAZERAISE), true),
            115 => sw!(self.ev_do_door(li, DOOR_BLAZEOPEN), true),
            116 => sw!(self.ev_do_door(li, DOOR_BLAZECLOSE), true),
            123 => sw!(self.ev_do_plat(li, PL_BLAZEDWUS, 0), true),
            132 => sw!(self.ev_do_floor(li, FL_RAISETURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, DOOR_BLAZEOPEN, thing), true),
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

    /// §3.2 for the variant: only secrets.
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo;
        let sec = self.subsectors[self.mo(mo).subsector].sector;
        if self.mo(mo).z != self.sectors[sec].floorheight {
            return;
        }
        if self.sectors[sec].special == 9 {
            self.players[p].secretcount += 1;
            self.sectors[sec].special = 0;
        }
    }

    /// §12.
    pub fn spawn_specials(&mut self) {
        for s in 0..self.sectors.len() {
            match self.sectors[s].special {
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => {
                    self.spawn_strobe_flash(s, 15, false);
                    self.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in_5(s),
                17 => self.spawn_fire_flicker(s),
                _ => {}
            }
        }
        self.scrollers.clear();
        for (i, l) in self.lines.iter().enumerate() {
            if l.special == 48 {
                self.scrollers.push(i);
            }
        }
        if self.scrollers.len() > 64 {
            crate::fatal("Too many scrolling wall linedefs");
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    /// End of each tic: animations, scrolling walls, switches (§10, §11).
    pub fn update_specials(&mut self) {
        let lt = self.leveltime;
        for a in self.flow.anims.clone() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture {
                    if (i as usize) < self.flow.texturetranslation.len() {
                        self.flow.texturetranslation[i as usize] = pic as usize;
                    }
                } else if i >= 0 && (i as usize) < self.flow.flattranslation.len() {
                    self.flow.flattranslation[i as usize] = pic;
                }
            }
        }
        for &li in &self.scrollers.clone() {
            if self.lines[li].special == 48 {
                let sd = self.lines[li].sidenum[0] as usize;
                self.sides[sd].textureoffset = self.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sd = self.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.sides[sd].toptexture = b.btexture,
                        1 => self.sides[sd].midtexture = b.btexture,
                        _ => self.sides[sd].bottomtexture = b.btexture,
                    }
                    self.start_sound(Source::Button(i), sfx("swtchn"));
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }
}
