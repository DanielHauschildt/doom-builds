// Sectors and specials (spec chapter 08).
use crate::data::sfx;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::sound::SoundOrigin;

// Door types
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30_THEN_OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE_IN_5_MINS: i32 = 4;
pub const DOOR_BLAZE_RAISE: i32 = 5;
pub const DOOR_BLAZE_OPEN: i32 = 6;
pub const DOOR_BLAZE_CLOSE: i32 = 7;
pub const DOOR_NORMAL_OPEN: i32 = DOOR_OPEN;
// Floor types
pub const FLOOR_LOWER: i32 = 0;
pub const FLOOR_LOWER_TO_LOWEST: i32 = 1;
pub const FLOOR_TURBO_LOWER: i32 = 2;
pub const FLOOR_RAISE: i32 = 3;
pub const FLOOR_RAISE_TO_NEAREST: i32 = 4;
pub const FLOOR_RAISE_TO_TEXTURE: i32 = 5;
pub const FLOOR_LOWER_AND_CHANGE: i32 = 6;
pub const FLOOR_RAISE_24: i32 = 7;
pub const FLOOR_RAISE_24_AND_CHANGE: i32 = 8;
pub const FLOOR_RAISE_CRUSH: i32 = 9;
pub const FLOOR_RAISE_TURBO: i32 = 10;
pub const FLOOR_DONUT_RAISE: i32 = 11;
pub const FLOOR_RAISE_512: i32 = 12;
// Ceiling types
pub const CEIL_LOWER_TO_FLOOR: i32 = 0;
pub const CEIL_RAISE_TO_HIGHEST: i32 = 1;
pub const CEIL_LOWER_AND_CRUSH: i32 = 2;
pub const CEIL_CRUSH_AND_RAISE: i32 = 3;
pub const CEIL_FAST_CRUSH_AND_RAISE: i32 = 4;
pub const CEIL_SILENT_CRUSH_AND_RAISE: i32 = 5;
// Plat types
pub const PLAT_PERPETUAL_RAISE: i32 = 0;
pub const PLAT_DOWN_WAIT_UP_STAY: i32 = 1;
pub const PLAT_RAISE_AND_CHANGE: i32 = 2;
pub const PLAT_RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
pub const PLAT_BLAZE_DWUS: i32 = 4;

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;
pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;
pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MoveRes {
    Ok,
    Crushed,
    PastDest,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    pub where_: i32, // 0 top, 1 middle, 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub soundsec: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

impl Game {
    // ---------- helpers ----------
    fn sec_lines(&self, sec: usize) -> std::ops::Range<usize> {
        let s = &self.level.sectors[sec];
        s.line_start..s.line_start + s.linecount
    }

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

    fn neighbors(&self, sec: usize) -> Vec<usize> {
        let mut v = Vec::new();
        for k in self.sec_lines(sec) {
            let li = self.level.linebuffer[k];
            if let Some(o) = self.get_next_sector(li, sec) {
                v.push(o);
            }
        }
        v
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
            let f = self.level.sectors[o].floorheight;
            if f > height {
                if list.len() == 21 {
                    height = f;
                } else if list.len() == 22 {
                    fatal_error("Sector with more than 22 adjoining sectors. Vanilla will crash here");
                }
                list.push(f);
            }
        }
        if list.is_empty() {
            return currentheight;
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = MAXINT;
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

    fn find_sector_from_line_tag(&self, li: usize, start: i32) -> i32 {
        let tag = self.level.lines[li].tag;
        let mut i = (start + 1) as usize;
        while i < self.level.numsectors {
            if self.level.sectors[i].tag == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    fn sector_sound(&mut self, sec: usize, s: i32) {
        self.start_sound(SoundOrigin::Sector(sec), s);
    }

    fn new_mover(&mut self, m: Mover) -> u32 {
        let idx = self.movers.len() as u32;
        self.movers.push(m);
        let t = self.add_thinker(Thinker::Mover(idx));
        self.mover_thinker.push(t);
        idx
    }

    fn remove_mover(&mut self, idx: u32) {
        let t = self.mover_thinker[idx as usize];
        self.thinkers[t] = Thinker::Removed;
    }

    // ---------- moving planes ----------
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> MoveRes {
        let crunch = crush != 0;
        if floor_or_ceiling == 0 {
            let cur = self.level.sectors[sec].floorheight;
            match direction {
                -1 => {
                    if cur.wrapping_sub(speed) < dest {
                        let last = cur;
                        self.level.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        let last = cur;
                        self.level.sectors[sec].floorheight = cur.wrapping_sub(speed);
                        if self.change_sector(sec, crunch) {
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crunch);
                            return MoveRes::Crushed;
                        }
                    }
                }
                1 => {
                    if cur.wrapping_add(speed) > dest {
                        let last = cur;
                        self.level.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        let last = cur;
                        self.level.sectors[sec].floorheight = cur.wrapping_add(speed);
                        if self.change_sector(sec, crunch) {
                            if crush == 1 {
                                return MoveRes::Crushed;
                            }
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crunch);
                            return MoveRes::Crushed;
                        }
                    }
                }
                _ => {}
            }
        } else {
            let cur = self.level.sectors[sec].ceilingheight;
            match direction {
                -1 => {
                    if cur.wrapping_sub(speed) < dest {
                        let last = cur;
                        self.level.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.level.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        let last = cur;
                        self.level.sectors[sec].ceilingheight = cur.wrapping_sub(speed);
                        if self.change_sector(sec, crunch) {
                            if crush == 1 {
                                return MoveRes::Crushed;
                            }
                            self.level.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crunch);
                            return MoveRes::Crushed;
                        }
                    }
                }
                1 => {
                    if cur.wrapping_add(speed) > dest {
                        let last = cur;
                        self.level.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.level.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        self.level.sectors[sec].ceilingheight = cur.wrapping_add(speed);
                        self.change_sector(sec, crunch);
                    }
                }
                _ => {}
            }
        }
        MoveRes::Ok
    }

    // ---------- mover dispatch ----------
    pub fn run_mover(&mut self, idx: u32) {
        match self.movers[idx as usize] {
            Mover::Door(_) => self.t_vertical_door(idx),
            Mover::Floor(_) => self.t_move_floor(idx),
            Mover::Ceiling(_) => self.t_move_ceiling(idx),
            Mover::Plat(_) => self.t_plat_raise(idx),
            Mover::Flash(_) => self.t_light_flash(idx),
            Mover::Strobe(_) => self.t_strobe_flash(idx),
            Mover::Glow(_) => self.t_glow(idx),
            Mover::Fire(_) => self.t_fire_flicker(idx),
        }
    }

    // ---------- doors ----------
    fn door(&mut self, idx: u32) -> &mut Door {
        match &mut self.movers[idx as usize] {
            Mover::Door(d) => d,
            _ => unreachable!(),
        }
    }

    fn t_vertical_door(&mut self, idx: u32) {
        let d = self.door(idx).clone();
        match d.direction {
            0 => {
                let dd = self.door(idx);
                dd.topcountdown -= 1;
                if dd.topcountdown == 0 {
                    match d.typ {
                        DOOR_BLAZE_RAISE => {
                            dd.direction = -1;
                            self.sector_sound(d.sector, sfx::BDCLS);
                        }
                        DOOR_NORMAL => {
                            dd.direction = -1;
                            self.sector_sound(d.sector, sfx::DORCLS);
                        }
                        DOOR_CLOSE30_THEN_OPEN => {
                            dd.direction = 1;
                            self.sector_sound(d.sector, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                let dd = self.door(idx);
                dd.topcountdown -= 1;
                if dd.topcountdown == 0 && d.typ == DOOR_RAISE_IN_5_MINS {
                    dd.direction = 1;
                    dd.typ = DOOR_NORMAL;
                    self.sector_sound(d.sector, sfx::DOROPN);
                }
            }
            -1 => {
                let fh = self.level.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, fh, 0, 1, d.direction);
                if res == MoveRes::PastDest {
                    match d.typ {
                        DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE => {
                            self.level.sectors[d.sector].specialdata = None;
                            self.remove_mover(idx);
                            self.sector_sound(d.sector, sfx::BDCLS);
                        }
                        DOOR_NORMAL | DOOR_CLOSE => {
                            self.level.sectors[d.sector].specialdata = None;
                            self.remove_mover(idx);
                        }
                        DOOR_CLOSE30_THEN_OPEN => {
                            let dd = self.door(idx);
                            dd.direction = 0;
                            dd.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    match d.typ {
                        DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                        _ => {
                            self.door(idx).direction = 1;
                            self.sector_sound(d.sector, sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, 1, d.direction);
                if res == MoveRes::PastDest {
                    match d.typ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => {
                            let dd = self.door(idx);
                            dd.direction = 0;
                            dd.topcountdown = dd.topwait;
                        }
                        DOOR_CLOSE30_THEN_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => {
                            self.level.sectors[d.sector].specialdata = None;
                            self.remove_mover(idx);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn ev_do_locked_door(&mut self, li: usize, typ: i32, thing: MobjId) -> bool {
        let p = match self.mobjs[thing as usize].player {
            Some(p) => p,
            None => return false,
        };
        let c = self.players[p].cards;
        let (ok, msg) = match self.level.lines[li].special {
            99 | 133 => (c[0] || c[3], "PD_BLUEO"),
            134 | 135 => (c[2] || c[5], "PD_REDO"),
            136 | 137 => (c[1] || c[4], "PD_YELLOWO"),
            _ => (true, ""),
        };
        if !ok {
            self.players[p].message = Some(self.text(msg));
            self.start_sound(SoundOrigin::None, sfx::OOF);
            return false;
        }
        self.ev_do_door(li, typ)
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, typ: i32) -> bool {
        // Used by boss deaths: acts like a line with the given tag.
        let mut rtn = false;
        for secnum in 0..self.level.numsectors {
            if self.level.sectors[secnum].tag != tag {
                continue;
            }
            if self.start_door(secnum, typ) {
                rtn = true;
            }
        }
        rtn
    }

    fn ev_do_door(&mut self, li: usize, typ: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            if self.start_door(secnum as usize, typ) {
                rtn = true;
            }
        }
        rtn
    }

    fn start_door(&mut self, sec: usize, typ: i32) -> bool {
        if self.level.sectors[sec].specialdata.is_some() {
            return false;
        }
        let mut door = Door { typ, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
        let ceil = self.level.sectors[sec].ceilingheight;
        let mut snd = 0;
        match typ {
            DOOR_BLAZE_CLOSE => {
                door.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                door.direction = -1;
                door.speed = VDOORSPEED * 4;
                snd = sfx::BDCLS;
            }
            DOOR_CLOSE => {
                door.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                door.direction = -1;
                snd = sfx::DORCLS;
            }
            DOOR_CLOSE30_THEN_OPEN => {
                door.topheight = ceil;
                door.direction = -1;
                snd = sfx::DORCLS;
            }
            DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                door.direction = 1;
                door.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                door.speed = VDOORSPEED * 4;
                if door.topheight != ceil {
                    snd = sfx::BDOPN;
                }
            }
            DOOR_NORMAL | DOOR_OPEN => {
                door.direction = 1;
                door.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                if door.topheight != ceil {
                    snd = sfx::DOROPN;
                }
            }
            _ => {}
        }
        let idx = self.new_mover(Mover::Door(door));
        self.level.sectors[sec].specialdata = Some(idx);
        if snd != 0 {
            self.sector_sound(sec, snd);
        }
        true
    }

    fn ev_vertical_door(&mut self, li: usize, thing: MobjId) {
        let player = self.mobjs[thing as usize].player;
        let special = self.level.lines[li].special;
        let need = match special {
            26 | 32 => Some(((0, 3), "PD_BLUEK")),
            27 | 34 => Some(((1, 4), "PD_YELLOWK")),
            28 | 33 => Some(((2, 5), "PD_REDK")),
            _ => None,
        };
        if let Some(((a, b), msg)) = need {
            let p = match player {
                Some(p) => p,
                None => return,
            };
            if !self.players[p].cards[a] && !self.players[p].cards[b] {
                self.players[p].message = Some(self.text(msg));
                self.start_sound(SoundOrigin::None, sfx::OOF);
                return;
            }
        }
        if self.level.lines[li].sidenum[1] == -1 {
            fatal_error("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.level.sides[self.level.lines[li].sidenum[1] as usize].sector;
        if let Some(sd) = self.level.sectors[sec].specialdata {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    let is_player = player.is_some();
                    // The value that sits where a door keeps its direction.
                    let v: &mut i32 = match &mut self.movers[sd as usize] {
                        Mover::Door(d) => &mut d.direction,
                        Mover::Plat(p) => &mut p.wait,
                        Mover::Ceiling(c) => &mut c.speed,
                        Mover::Floor(f) => &mut f.newspecial,
                        Mover::Flash(f) => &mut f.count,
                        Mover::Strobe(s) => &mut s.count,
                        Mover::Glow(g) => &mut g.direction,
                        Mover::Fire(f) => &mut f.count,
                    };
                    if *v == -1 {
                        *v = 1;
                    } else {
                        if !is_player {
                            return;
                        }
                        *v = -1;
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.sector_sound(sec, sfx::BDOPN),
            _ => self.sector_sound(sec, sfx::DOROPN),
        }
        let mut door = Door { typ: DOOR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => door.typ = DOOR_NORMAL,
            31 | 32 | 33 | 34 => {
                door.typ = DOOR_OPEN;
                self.level.lines[li].special = 0;
            }
            117 => {
                door.typ = DOOR_BLAZE_RAISE;
                door.speed = VDOORSPEED * 4;
            }
            118 => {
                door.typ = DOOR_BLAZE_OPEN;
                self.level.lines[li].special = 0;
                door.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        door.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let idx = self.new_mover(Mover::Door(door));
        self.level.sectors[sec].specialdata = Some(idx);
    }

    fn spawn_door_close_in_30(&mut self, sec: usize) {
        let door = Door { typ: DOOR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        let idx = self.new_mover(Mover::Door(door));
        self.level.sectors[sec].specialdata = Some(idx);
        self.level.sectors[sec].special = 0;
    }

    fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let th = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let door = Door { typ: DOOR_RAISE_IN_5_MINS, sector: sec, topheight: th, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let idx = self.new_mover(Mover::Door(door));
        self.level.sectors[sec].specialdata = Some(idx);
        self.level.sectors[sec].special = 0;
    }

    // ---------- floors ----------
    fn floor(&mut self, idx: u32) -> &mut Floor {
        match &mut self.movers[idx as usize] {
            Mover::Floor(d) => d,
            _ => unreachable!(),
        }
    }

    fn t_move_floor(&mut self, idx: u32) {
        let f = self.floor(idx).clone();
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.sector_sound(f.sector, sfx::STNMOV);
        }
        if res == MoveRes::PastDest {
            self.level.sectors[f.sector].specialdata = None;
            if f.direction == 1 {
                if f.typ == FLOOR_DONUT_RAISE {
                    self.level.sectors[f.sector].special = f.newspecial;
                    self.level.sectors[f.sector].floorpic = f.texture;
                }
            } else if f.direction == -1 && f.typ == FLOOR_LOWER_AND_CHANGE {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            }
            self.remove_mover(idx);
            self.sector_sound(f.sector, sfx::PSTOP);
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, typ: i32, _li: Option<usize>) -> bool {
        let mut rtn = false;
        for sec in 0..self.level.numsectors {
            if self.level.sectors[sec].tag == tag && self.start_floor(sec, typ, None) {
                rtn = true;
            }
        }
        rtn
    }

    fn ev_do_floor(&mut self, li: usize, typ: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            if self.start_floor(secnum as usize, typ, Some(li)) {
                rtn = true;
            }
        }
        rtn
    }

    fn start_floor(&mut self, sec: usize, typ: i32, li: Option<usize>) -> bool {
        if self.level.sectors[sec].specialdata.is_some() {
            return false;
        }
        let s = self.level.sectors[sec].clone();
        let mut f = Floor { typ, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
        match typ {
            FLOOR_LOWER => {
                f.direction = -1;
                f.floordestheight = self.find_highest_floor_surrounding(sec);
            }
            FLOOR_LOWER_TO_LOWEST => {
                f.direction = -1;
                f.floordestheight = self.find_lowest_floor_surrounding(sec);
            }
            FLOOR_TURBO_LOWER => {
                f.direction = -1;
                f.speed = FLOORSPEED * 4;
                f.floordestheight = self.find_highest_floor_surrounding(sec);
                if f.floordestheight != s.floorheight {
                    f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                }
            }
            FLOOR_RAISE_CRUSH | FLOOR_RAISE => {
                if typ == FLOOR_RAISE_CRUSH {
                    f.crush = 1;
                }
                f.direction = 1;
                f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                if f.floordestheight > s.ceilingheight {
                    f.floordestheight = s.ceilingheight;
                }
                if typ == FLOOR_RAISE_CRUSH {
                    f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                }
            }
            FLOOR_RAISE_TURBO => {
                f.direction = 1;
                f.speed = FLOORSPEED * 4;
                f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
            }
            FLOOR_RAISE_TO_NEAREST => {
                f.direction = 1;
                f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
            }
            FLOOR_RAISE_24 => {
                f.direction = 1;
                f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
            }
            FLOOR_RAISE_512 => {
                f.direction = 1;
                f.floordestheight = s.floorheight.wrapping_add(512 * FRACUNIT);
            }
            FLOOR_RAISE_24_AND_CHANGE => {
                f.direction = 1;
                f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                if let Some(li) = li {
                    let fs = self.level.lines[li].frontsector;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    self.level.sectors[sec].special = self.level.sectors[fs].special;
                }
            }
            FLOOR_RAISE_TO_TEXTURE => {
                let mut minsize = MAXINT;
                f.direction = 1;
                for k in self.sec_lines(sec) {
                    let l = &self.level.lines[self.level.linebuffer[k]];
                    if l.flags & ML_TWOSIDED != 0 {
                        for sd in 0..2 {
                            let sn = l.sidenum[sd];
                            if sn < 0 {
                                continue;
                            }
                            let bt = self.level.sides[sn as usize].bottomtexture;
                            if bt >= 0 {
                                let h = self.gfx.texture_height(bt);
                                if h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                }
                f.floordestheight = s.floorheight.wrapping_add(minsize);
            }
            FLOOR_LOWER_AND_CHANGE => {
                f.direction = -1;
                f.floordestheight = self.find_lowest_floor_surrounding(sec);
                f.texture = s.floorpic;
                // Original mistake: the count of lines comes from the sector last looked at.
                let start = s.line_start;
                let mut count = s.linecount;
                let mut i = 0;
                while i < count && start + i < self.level.linebuffer.len() {
                    let l = self.level.lines[self.level.linebuffer[start + i]].clone();
                    if l.flags & ML_TWOSIDED != 0 {
                        let s0 = self.level.sides[l.sidenum[0] as usize].sector;
                        let other = if s0 == sec {
                            if l.sidenum[1] < 0 {
                                i += 1;
                                continue;
                            }
                            self.level.sides[l.sidenum[1] as usize].sector
                        } else {
                            s0
                        };
                        let o = &self.level.sectors[other];
                        count = o.linecount;
                        if o.floorheight == f.floordestheight {
                            f.texture = o.floorpic;
                            f.newspecial = o.special;
                            break;
                        }
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        let idx = self.new_mover(Mover::Floor(f));
        self.level.sectors[sec].specialdata = Some(idx);
        true
    }

    fn ev_build_stairs(&mut self, li: usize, turbo: bool) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { typ: FLOOR_LOWER, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let idx = self.new_mover(Mover::Floor(f));
            self.level.sectors[sec].specialdata = Some(idx);
            let texture = self.level.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for k in self.sec_lines(sec) {
                    let l = &self.level.lines[self.level.linebuffer[k]];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != sec {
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
                    let f = Floor { typ: FLOOR_LOWER, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let idx = self.new_mover(Mover::Floor(f));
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
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let first = self.level.linebuffer[self.level.sectors[s1].line_start];
            let s2 = match self.get_next_sector(first, s1) {
                Some(s) => s,
                None => break,
            };
            for k in self.sec_lines(s2) {
                let l = &self.level.lines[self.level.linebuffer[k]];
                if l.backsector == Some(s1) {
                    continue;
                }
                let (dest, pic) = match l.backsector {
                    Some(s3) => (self.level.sectors[s3].floorheight, self.level.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = Floor { typ: FLOOR_DONUT_RAISE, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.new_mover(Mover::Floor(f));
                self.level.sectors[s2].specialdata = Some(idx);
                let f = Floor { typ: FLOOR_LOWER, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.new_mover(Mover::Floor(f));
                self.level.sectors[s1].specialdata = Some(idx);
                break;
            }
        }
        rtn
    }

    // ---------- ceilings ----------
    fn ceiling(&mut self, idx: u32) -> &mut Ceiling {
        match &mut self.movers[idx as usize] {
            Mover::Ceiling(d) => d,
            _ => unreachable!(),
        }
    }

    fn t_move_ceiling(&mut self, idx: u32) {
        let c = self.ceiling(idx).clone();
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, 1, c.direction);
                if self.leveltime & 7 == 0 && c.typ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sector_sound(c.sector, sfx::STNMOV);
                }
                if res == MoveRes::PastDest {
                    match c.typ {
                        CEIL_RAISE_TO_HIGHEST => self.remove_active_ceiling(idx),
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sector_sound(c.sector, sfx::PSTOP);
                            self.ceiling(idx).direction = -1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => self.ceiling(idx).direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.typ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sector_sound(c.sector, sfx::STNMOV);
                }
                if res == MoveRes::PastDest {
                    match c.typ {
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sector_sound(c.sector, sfx::PSTOP);
                            let cc = self.ceiling(idx);
                            cc.speed = CEILSPEED;
                            cc.direction = 1;
                        }
                        CEIL_CRUSH_AND_RAISE => {
                            let cc = self.ceiling(idx);
                            cc.speed = CEILSPEED;
                            cc.direction = 1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE => self.ceiling(idx).direction = 1,
                        CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => self.remove_active_ceiling(idx),
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    match c.typ {
                        CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH => {
                            self.ceiling(idx).speed = CEILSPEED / 8;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn ev_do_ceiling(&mut self, li: usize, typ: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        if typ == CEIL_FAST_CRUSH_AND_RAISE || typ == CEIL_SILENT_CRUSH_AND_RAISE || typ == CEIL_CRUSH_AND_RAISE {
            self.activate_in_stasis_ceiling(li);
        }
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = &self.level.sectors[sec];
            let mut c = Ceiling { typ, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: s.tag, olddirection: 0 };
            match typ {
                CEIL_FAST_CRUSH_AND_RAISE => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                    if typ == CEIL_SILENT_CRUSH_AND_RAISE || typ == CEIL_CRUSH_AND_RAISE {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if typ != CEIL_LOWER_TO_FLOOR {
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
            let idx = self.new_mover(Mover::Ceiling(c));
            self.level.sectors[sec].specialdata = Some(idx);
            self.add_active_ceiling(idx);
        }
        rtn
    }

    fn add_active_ceiling(&mut self, idx: u32) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i].is_none() {
                self.activeceilings[i] = Some(idx);
                return;
            }
        }
    }

    fn remove_active_ceiling(&mut self, idx: u32) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] == Some(idx) {
                let sec = self.ceiling(idx).sector;
                self.level.sectors[sec].specialdata = None;
                self.remove_mover(idx);
                self.activeceilings[i] = None;
                break;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
        for i in 0..MAXCEILINGS {
            if let Some(idx) = self.activeceilings[i] {
                let c = self.ceiling(idx);
                if c.tag == tag && c.direction == 0 {
                    c.direction = c.olddirection;
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, li: usize) -> bool {
        let tag = self.level.lines[li].tag;
        let mut rtn = false;
        for i in 0..MAXCEILINGS {
            if let Some(idx) = self.activeceilings[i] {
                let c = self.ceiling(idx);
                if c.direction != 0 && c.tag == tag {
                    c.olddirection = c.direction;
                    c.direction = 0;
                    rtn = true;
                }
            }
        }
        rtn
    }

    // ---------- plats ----------
    fn plat(&mut self, idx: u32) -> &mut Plat {
        match &mut self.movers[idx as usize] {
            Mover::Plat(d) => d,
            _ => unreachable!(),
        }
    }

    fn t_plat_raise(&mut self, idx: u32) {
        let p = self.plat(idx).clone();
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, 0, 1);
                if (p.typ == PLAT_RAISE_AND_CHANGE || p.typ == PLAT_RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.sector_sound(p.sector, sfx::STNMOV);
                }
                if res == MoveRes::Crushed && p.crush == 0 {
                    let pp = self.plat(idx);
                    pp.count = pp.wait;
                    pp.status = PLAT_DOWN;
                    self.sector_sound(p.sector, sfx::PSTART);
                } else if res == MoveRes::PastDest {
                    let pp = self.plat(idx);
                    pp.count = pp.wait;
                    pp.status = PLAT_WAITING;
                    self.sector_sound(p.sector, sfx::PSTOP);
                    match p.typ {
                        PLAT_BLAZE_DWUS | PLAT_DOWN_WAIT_UP_STAY | PLAT_RAISE_AND_CHANGE | PLAT_RAISE_TO_NEAREST_AND_CHANGE => self.remove_active_plat(idx),
                        _ => {}
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, 0, -1);
                if res == MoveRes::PastDest {
                    let pp = self.plat(idx);
                    pp.count = pp.wait;
                    pp.status = PLAT_WAITING;
                    self.sector_sound(p.sector, sfx::PSTOP);
                }
            }
            PLAT_WAITING => {
                let fh = self.level.sectors[p.sector].floorheight;
                let pp = self.plat(idx);
                pp.count -= 1;
                if pp.count == 0 {
                    pp.status = if fh == pp.low { PLAT_UP } else { PLAT_DOWN };
                    self.sector_sound(p.sector, sfx::PSTART);
                }
            }
            _ => {}
        }
    }

    fn ev_do_plat(&mut self, li: usize, typ: i32, amount: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        if typ == PLAT_PERPETUAL_RAISE {
            let tag = self.level.lines[li].tag;
            self.activate_in_stasis_plat(tag);
        }
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.level.sectors[sec].floorheight;
            let mut p = Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: PLAT_UP, oldstatus: 0, crush: 0, tag: self.level.lines[li].tag, typ };
            let mut snd = sfx::PSTART;
            let frontpic = self.level.sectors[self.level.sides[self.level.lines[li].sidenum[0] as usize].sector].floorpic;
            match typ {
                PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[sec].floorpic = frontpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.level.sectors[sec].special = 0;
                    snd = sfx::STNMOV;
                }
                PLAT_RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[sec].floorpic = frontpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    snd = sfx::STNMOV;
                }
                PLAT_DOWN_WAIT_UP_STAY | PLAT_BLAZE_DWUS => {
                    p.speed = if typ == PLAT_BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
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
                    p.wait = 35 * PLATWAIT;
                    p.status = self.rng.p_random() & 1;
                }
                _ => {}
            }
            let idx = self.new_mover(Mover::Plat(p));
            self.level.sectors[sec].specialdata = Some(idx);
            self.sector_sound(sec, snd);
            self.add_active_plat(idx);
        }
        rtn
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..MAXPLATS {
            if let Some(idx) = self.activeplats[i] {
                let p = self.plat(idx);
                if p.tag == tag && p.status == PLAT_INSTASIS {
                    p.status = p.oldstatus;
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
        for i in 0..MAXPLATS {
            if let Some(idx) = self.activeplats[i] {
                let p = self.plat(idx);
                if p.status != PLAT_INSTASIS && p.tag == tag {
                    p.oldstatus = p.status;
                    p.status = PLAT_INSTASIS;
                }
            }
        }
    }

    fn add_active_plat(&mut self, idx: u32) {
        for i in 0..MAXPLATS {
            if self.activeplats[i].is_none() {
                self.activeplats[i] = Some(idx);
                return;
            }
        }
        fatal_error("P_AddActivePlat: no more plats!");
    }

    fn remove_active_plat(&mut self, idx: u32) {
        for i in 0..MAXPLATS {
            if self.activeplats[i] == Some(idx) {
                let sec = self.plat(idx).sector;
                self.level.sectors[sec].specialdata = None;
                self.remove_mover(idx);
                self.activeplats[i] = None;
                return;
            }
        }
        fatal_error("P_RemoveActivePlat: can't find plat!");
    }

    // ---------- lights ----------
    fn t_fire_flicker(&mut self, idx: u32) {
        let Mover::Fire(f) = &mut self.movers[idx as usize] else { unreachable!() };
        f.count -= 1;
        if f.count != 0 {
            return;
        }
        let f = f.clone();
        let amount = (self.rng.p_random() & 3) * 16;
        let s = &mut self.level.sectors[f.sector];
        if s.lightlevel - amount < f.minlight {
            s.lightlevel = f.minlight;
        } else {
            s.lightlevel = f.maxlight - amount;
        }
        if let Mover::Fire(ff) = &mut self.movers[idx as usize] {
            ff.count = 4;
        }
    }

    fn spawn_fire_flicker(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.new_mover(Mover::Fire(FireFlicker { sector: sec, count: 4, maxlight, minlight }));
    }

    fn t_light_flash(&mut self, idx: u32) {
        let Mover::Flash(f) = &mut self.movers[idx as usize] else { unreachable!() };
        f.count -= 1;
        if f.count != 0 {
            return;
        }
        let f = f.clone();
        let r = self.rng.p_random();
        let s = &mut self.level.sectors[f.sector];
        let count;
        if s.lightlevel == f.maxlight {
            s.lightlevel = f.minlight;
            count = (r & f.mintime) + 1;
        } else {
            s.lightlevel = f.maxlight;
            count = (r & f.maxtime) + 1;
        }
        if let Mover::Flash(ff) = &mut self.movers[idx as usize] {
            ff.count = count;
        }
    }

    fn spawn_light_flash(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.rng.p_random() & 64) + 1;
        self.new_mover(Mover::Flash(LightFlash { sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }

    fn t_strobe_flash(&mut self, idx: u32) {
        let Mover::Strobe(f) = &mut self.movers[idx as usize] else { unreachable!() };
        f.count -= 1;
        if f.count != 0 {
            return;
        }
        let s = &mut self.level.sectors[f.sector];
        if s.lightlevel == f.minlight {
            s.lightlevel = f.maxlight;
            f.count = f.brighttime;
        } else {
            s.lightlevel = f.minlight;
            f.count = f.darktime;
        }
    }

    fn spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        let count = if !in_sync { (self.rng.p_random() & 7) + 1 } else { 1 };
        self.new_mover(Mover::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime: fast_or_slow, brighttime: STROBEBRIGHT }));
    }

    fn t_glow(&mut self, idx: u32) {
        let Mover::Glow(g) = &mut self.movers[idx as usize] else { unreachable!() };
        let s = &mut self.level.sectors[g.sector];
        match g.direction {
            -1 => {
                s.lightlevel -= GLOWSPEED;
                if s.lightlevel <= g.minlight {
                    s.lightlevel += GLOWSPEED;
                    g.direction = 1;
                }
            }
            1 => {
                s.lightlevel += GLOWSPEED;
                if s.lightlevel >= g.maxlight {
                    s.lightlevel -= GLOWSPEED;
                    g.direction = -1;
                }
            }
            _ => {}
        }
    }

    fn spawn_glowing_light(&mut self, sec: usize) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.level.sectors[sec].special = 0;
        self.new_mover(Mover::Glow(Glow { sector: sec, minlight, maxlight, direction: -1 }));
    }

    fn ev_start_light_strobing(&mut self, li: usize) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            if self.level.sectors[secnum as usize].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(secnum as usize, SLOWDARK, false);
        }
    }

    fn ev_turn_tag_lights_off(&mut self, li: usize) {
        let tag = self.level.lines[li].tag;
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

    fn ev_light_turn_on(&mut self, li: usize, mut bright: i32) {
        let tag = self.level.lines[li].tag;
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

    // ---------- teleport ----------
    fn ev_teleport(&mut self, li: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing as usize].flags & MF_MISSILE != 0 {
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
            for ti in 0..self.thinkers.len() {
                let m = match self.thinkers[ti] {
                    Thinker::Mobj(m) => m,
                    _ => continue,
                };
                if self.mobjs[m as usize].typ != mt::TELEPORTMAN {
                    continue;
                }
                let sec = self.level.subsectors[self.mobjs[m as usize].subsector].sector;
                if sec != i {
                    continue;
                }
                let (oldx, oldy, oldz) = {
                    let t = &self.mobjs[thing as usize];
                    (t.x, t.y, t.z)
                };
                let (mx, my, mangle) = {
                    let d = &self.mobjs[m as usize];
                    (d.x, d.y, d.angle)
                };
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                if self.gameversion != EXE_FINAL {
                    let t = &mut self.mobjs[thing as usize];
                    t.z = t.floorz;
                }
                if let Some(p) = self.mobjs[thing as usize].player {
                    self.players[p].viewz = self.mobjs[thing as usize].z.wrapping_add(self.players[p].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TFOG);
                self.start_sound_mobj(Some(fog), sfx::TELEPT);
                let an = (mangle >> ANGLETOFINESHIFT) as usize;
                let tz = self.mobjs[thing as usize].z;
                let fog = self.spawn_mobj(mx.wrapping_add(20 * finecosine(an)), my.wrapping_add(20 * finesine(an)), tz, mt::TFOG);
                self.start_sound_mobj(Some(fog), sfx::TELEPT);
                let t = &mut self.mobjs[thing as usize];
                if t.player.is_some() {
                    t.reactiontime = 18;
                }
                t.angle = mangle;
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------- switches ----------
    pub fn init_switch_list(&mut self) {
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Commercial => 3,
            _ => 2,
        };
        self.switchlist.clear();
        for (off, on, game) in crate::data::SWITCHES.iter() {
            if *game <= episode {
                let a = self.gfx.texture_num(off.as_bytes());
                let b = self.gfx.texture_num(on.as_bytes());
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again {
            self.level.lines[li].special = 0;
        }
        let sd = self.level.lines[li].sidenum[0] as usize;
        let (top, mid, bot) = {
            let s = &self.level.sides[sd];
            (s.toptexture, s.midtexture, s.bottomtexture)
        };
        let sound = if self.level.lines[li].special == 11 { sfx::SWTCHX } else { sfx::SWTCHN };
        for i in 0..self.switchlist.len() {
            let w = if self.switchlist[i] == top {
                0
            } else if self.switchlist[i] == mid {
                1
            } else if self.switchlist[i] == bot {
                2
            } else {
                continue;
            };
            let org = match self.buttonlist[0].soundsec {
                Some(s) if self.buttonlist[0].btimer != 0 || true => SoundOrigin::Sector(s),
                _ => SoundOrigin::None,
            };
            self.start_sound(org, sound);
            let newtex = self.switchlist[i ^ 1];
            match w {
                0 => self.level.sides[sd].toptexture = newtex,
                1 => self.level.sides[sd].midtexture = newtex,
                _ => self.level.sides[sd].bottomtexture = newtex,
            }
            if use_again {
                self.start_button(li, w, self.switchlist[i], BUTTONTIME);
            }
            return;
        }
    }

    fn start_button(&mut self, li: usize, w: i32, texture: i32, time: i32) {
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 && self.buttonlist[i].line == li {
                return;
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer == 0 {
                self.buttonlist[i] = Button { line: li, where_: w, btexture: texture, btimer: time, soundsec: Some(self.level.lines[li].frontsector) };
                return;
            }
        }
        fatal_error("P_StartButton: no button slots left!");
    }

    // ---------- line triggers ----------
    pub fn cross_special_line(&mut self, li: usize, side: i32, thing: MobjId) {
        let special = self.level.lines[li].special;
        let player = self.mobjs[thing as usize].player.is_some();
        if !player {
            match self.mobjs[thing as usize].typ {
                mt::ROCKET | mt::PLASMA | mt::BFG | mt::TROOPSHOT | mt::HEADSHOT | mt::BRUISERSHOT => return,
                _ => {}
            }
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let once = |g: &mut Game| g.level.lines[li].special = 0;
        match special {
            2 => {
                self.ev_do_door(li, DOOR_OPEN);
                once(self);
            }
            3 => {
                self.ev_do_door(li, DOOR_CLOSE);
                once(self);
            }
            4 => {
                self.ev_do_door(li, DOOR_NORMAL);
                once(self);
            }
            5 => {
                self.ev_do_floor(li, FLOOR_RAISE);
                once(self);
            }
            6 => {
                self.ev_do_ceiling(li, CEIL_FAST_CRUSH_AND_RAISE);
                once(self);
            }
            8 => {
                self.ev_build_stairs(li, false);
                once(self);
            }
            10 => {
                self.ev_do_plat(li, PLAT_DOWN_WAIT_UP_STAY, 0);
                once(self);
            }
            12 => {
                self.ev_light_turn_on(li, 0);
                once(self);
            }
            13 => {
                self.ev_light_turn_on(li, 255);
                once(self);
            }
            16 => {
                self.ev_do_door(li, DOOR_CLOSE30_THEN_OPEN);
                once(self);
            }
            17 => {
                self.ev_start_light_strobing(li);
                once(self);
            }
            19 => {
                self.ev_do_floor(li, FLOOR_LOWER);
                once(self);
            }
            22 => {
                self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                once(self);
            }
            25 => {
                self.ev_do_ceiling(li, CEIL_CRUSH_AND_RAISE);
                once(self);
            }
            30 => {
                self.ev_do_floor(li, FLOOR_RAISE_TO_TEXTURE);
                once(self);
            }
            35 => {
                self.ev_light_turn_on(li, 35);
                once(self);
            }
            36 => {
                self.ev_do_floor(li, FLOOR_TURBO_LOWER);
                once(self);
            }
            37 => {
                self.ev_do_floor(li, FLOOR_LOWER_AND_CHANGE);
                once(self);
            }
            38 => {
                self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST);
                once(self);
            }
            39 => {
                self.ev_teleport(li, side, thing);
                once(self);
            }
            40 => {
                self.ev_do_ceiling(li, CEIL_RAISE_TO_HIGHEST);
                self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST);
                once(self);
            }
            44 => {
                self.ev_do_ceiling(li, CEIL_LOWER_AND_CRUSH);
                once(self);
            }
            52 => self.exit_level(),
            53 => {
                self.ev_do_plat(li, PLAT_PERPETUAL_RAISE, 0);
                once(self);
            }
            54 => {
                self.ev_stop_plat(li);
                once(self);
            }
            56 => {
                self.ev_do_floor(li, FLOOR_RAISE_CRUSH);
                once(self);
            }
            57 => {
                self.ev_ceiling_crush_stop(li);
                once(self);
            }
            58 => {
                self.ev_do_floor(li, FLOOR_RAISE_24);
                once(self);
            }
            59 => {
                self.ev_do_floor(li, FLOOR_RAISE_24_AND_CHANGE);
                once(self);
            }
            104 => {
                self.ev_turn_tag_lights_off(li);
                once(self);
            }
            108 => {
                self.ev_do_door(li, DOOR_BLAZE_RAISE);
                once(self);
            }
            109 => {
                self.ev_do_door(li, DOOR_BLAZE_OPEN);
                once(self);
            }
            100 => {
                self.ev_build_stairs(li, true);
                once(self);
            }
            110 => {
                self.ev_do_door(li, DOOR_BLAZE_CLOSE);
                once(self);
            }
            119 => {
                self.ev_do_floor(li, FLOOR_RAISE_TO_NEAREST);
                once(self);
            }
            121 => {
                self.ev_do_plat(li, PLAT_BLAZE_DWUS, 0);
                once(self);
            }
            124 => self.secret_exit_level(),
            125 => {
                if !player {
                    self.ev_teleport(li, side, thing);
                    once(self);
                }
            }
            130 => {
                self.ev_do_floor(li, FLOOR_RAISE_TURBO);
                once(self);
            }
            141 => {
                self.ev_do_ceiling(li, CEIL_SILENT_CRUSH_AND_RAISE);
                once(self);
            }
            72 => {
                self.ev_do_ceiling(li, CEIL_LOWER_AND_CRUSH);
            }
            73 => {
                self.ev_do_ceiling(li, CEIL_CRUSH_AND_RAISE);
            }
            74 => {
                self.ev_ceiling_crush_stop(li);
            }
            75 => {
                self.ev_do_door(li, DOOR_CLOSE);
            }
            76 => {
                self.ev_do_door(li, DOOR_CLOSE30_THEN_OPEN);
            }
            77 => {
                self.ev_do_ceiling(li, CEIL_FAST_CRUSH_AND_RAISE);
            }
            79 => self.ev_light_turn_on(li, 35),
            80 => self.ev_light_turn_on(li, 0),
            81 => self.ev_light_turn_on(li, 255),
            82 => {
                self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST);
            }
            83 => {
                self.ev_do_floor(li, FLOOR_LOWER);
            }
            84 => {
                self.ev_do_floor(li, FLOOR_LOWER_AND_CHANGE);
            }
            86 => {
                self.ev_do_door(li, DOOR_OPEN);
            }
            87 => {
                self.ev_do_plat(li, PLAT_PERPETUAL_RAISE, 0);
            }
            88 => {
                self.ev_do_plat(li, PLAT_DOWN_WAIT_UP_STAY, 0);
            }
            89 => self.ev_stop_plat(li),
            90 => {
                self.ev_do_door(li, DOOR_NORMAL);
            }
            91 => {
                self.ev_do_floor(li, FLOOR_RAISE);
            }
            92 => {
                self.ev_do_floor(li, FLOOR_RAISE_24);
            }
            93 => {
                self.ev_do_floor(li, FLOOR_RAISE_24_AND_CHANGE);
            }
            94 => {
                self.ev_do_floor(li, FLOOR_RAISE_CRUSH);
            }
            95 => {
                self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
            }
            96 => {
                self.ev_do_floor(li, FLOOR_RAISE_TO_TEXTURE);
            }
            97 => {
                self.ev_teleport(li, side, thing);
            }
            98 => {
                self.ev_do_floor(li, FLOOR_TURBO_LOWER);
            }
            105 => {
                self.ev_do_door(li, DOOR_BLAZE_RAISE);
            }
            106 => {
                self.ev_do_door(li, DOOR_BLAZE_OPEN);
            }
            107 => {
                self.ev_do_door(li, DOOR_BLAZE_CLOSE);
            }
            120 => {
                self.ev_do_plat(li, PLAT_BLAZE_DWUS, 0);
            }
            126 => {
                if !player {
                    self.ev_teleport(li, side, thing);
                }
            }
            128 => {
                self.ev_do_floor(li, FLOOR_RAISE_TO_NEAREST);
            }
            129 => {
                self.ev_do_floor(li, FLOOR_RAISE_TURBO);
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
                self.ev_do_floor(li, FLOOR_RAISE);
                self.change_switch_texture(li, false);
            }
            46 => {
                self.ev_do_door(li, DOOR_OPEN);
                self.change_switch_texture(li, true);
            }
            47 => {
                self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                self.change_switch_texture(li, false);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, li: usize, side: i32) -> bool {
        let special = self.level.lines[li].special;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mobjs[thing as usize].player.is_none() {
            if self.level.lines[li].flags & ML_SECRET != 0 {
                return false;
            }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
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
            14 => sw!(self.ev_do_plat(li, PLAT_RAISE_AND_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(li, PLAT_RAISE_AND_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(li, FLOOR_RAISE_TO_NEAREST), false),
            20 => sw!(self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(li, PLAT_DOWN_WAIT_UP_STAY, 0), false),
            23 => sw!(self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST), false),
            29 => sw!(self.ev_do_door(li, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(li, CEIL_LOWER_TO_FLOOR), false),
            71 => sw!(self.ev_do_floor(li, FLOOR_TURBO_LOWER), false),
            49 => sw!(self.ev_do_ceiling(li, CEIL_CRUSH_AND_RAISE), false),
            50 => sw!(self.ev_do_door(li, DOOR_CLOSE), false),
            51 => {
                self.change_switch_texture(li, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(li, FLOOR_RAISE_CRUSH), false),
            101 => sw!(self.ev_do_floor(li, FLOOR_RAISE), false),
            102 => sw!(self.ev_do_floor(li, FLOOR_LOWER), false),
            103 => sw!(self.ev_do_door(li, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(li, DOOR_BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(li, DOOR_BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(li, DOOR_BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(li, PLAT_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(li, true), false),
            131 => sw!(self.ev_do_floor(li, FLOOR_RAISE_TURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, DOOR_BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(li, FLOOR_RAISE_512), false),
            42 => sw!(self.ev_do_door(li, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(li, CEIL_LOWER_TO_FLOOR), true),
            45 => sw!(self.ev_do_floor(li, FLOOR_LOWER), true),
            60 => sw!(self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST), true),
            61 => sw!(self.ev_do_door(li, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(li, PLAT_DOWN_WAIT_UP_STAY, 1), true),
            63 => sw!(self.ev_do_door(li, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(li, FLOOR_RAISE), true),
            66 => sw!(self.ev_do_plat(li, PLAT_RAISE_AND_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(li, PLAT_RAISE_AND_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(li, FLOOR_RAISE_CRUSH), true),
            68 => sw!(self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(li, FLOOR_RAISE_TO_NEAREST), true),
            70 => sw!(self.ev_do_floor(li, FLOOR_TURBO_LOWER), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, DOOR_BLAZE_OPEN, thing), true),
            114 => sw!(self.ev_do_door(li, DOOR_BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(li, DOOR_BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(li, DOOR_BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(li, PLAT_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(li, FLOOR_RAISE_TURBO), true),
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

    // ---------- player in special sector ----------
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.level.subsectors[self.mobjs[mo as usize].subsector].sector;
        if self.mobjs[mo as usize].z != self.level.sectors[sec].floorheight {
            return;
        }
        let lt = self.leveltime;
        match self.level.sectors[sec].special {
            5 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if (self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p_random() < 5) && lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.level.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            s => fatal_error(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    // ---------- level start / per tic ----------
    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for (istex, last, first, tics) in crate::data::ANIMDEFS.iter() {
            let (picnum, basepic);
            if *istex {
                if self.gfx.check_texture_num(first.as_bytes()) == -1 {
                    continue;
                }
                picnum = self.gfx.texture_num(last.as_bytes());
                basepic = self.gfx.texture_num(first.as_bytes());
            } else {
                if self.wad.check_num_for_name(first).is_none() {
                    continue;
                }
                picnum = self.gfx.flat_num_for_name(&self.wad, last.as_bytes());
                basepic = self.gfx.flat_num_for_name(&self.wad, first.as_bytes());
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                fatal_error(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture: *istex, picnum, basepic, numpics, speed: *tics });
        }
    }

    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        }
        for sec in 0..self.level.numsectors {
            match self.level.sectors[sec].special {
                0 => {}
                1 => self.spawn_light_flash(sec),
                2 => self.spawn_strobe_flash(sec, FASTDARK, false),
                3 => self.spawn_strobe_flash(sec, SLOWDARK, false),
                4 => {
                    self.spawn_strobe_flash(sec, FASTDARK, false);
                    self.level.sectors[sec].special = 4;
                }
                8 => self.spawn_glowing_light(sec),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(sec),
                12 => self.spawn_strobe_flash(sec, SLOWDARK, true),
                13 => self.spawn_strobe_flash(sec, FASTDARK, true),
                14 => self.spawn_door_raise_in_5_mins(sec),
                17 => self.spawn_fire_flicker(sec),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for li in 0..self.level.lines.len() {
            if self.level.lines[li].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    fatal_error("Too many scrolling wall linedefs! (Vanilla limit is 64)");
                }
                self.linespeciallist.push(li);
            }
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        self.buttonlist = [Button::default(); MAXBUTTONS];
    }

    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        let lt = self.leveltime;
        for a in self.anims.clone() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture {
                    self.gfx.texturetranslation[i as usize] = pic;
                } else {
                    self.gfx.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.level.lines[li].special == 48 {
                let sd = self.level.lines[li].sidenum[0] as usize;
                self.level.sides[sd].textureoffset = self.level.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sd = self.level.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.level.sides[sd].toptexture = b.btexture,
                        1 => self.level.sides[sd].midtexture = b.btexture,
                        _ => self.level.sides[sd].bottomtexture = b.btexture,
                    }
                    self.start_sound(SoundOrigin::Button(i), sfx::SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }
}
