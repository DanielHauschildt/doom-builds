// Doors, floors, stairs, donuts, ceilings, lifts and lights (chapter 08 §4-8).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

pub const RES_OK: i32 = 0;
pub const RES_CRUSHED: i32 = 1;
pub const RES_PASTDEST: i32 = 2;

pub const DR_NORMAL: i32 = 0;
pub const DR_CLOSE30_THEN_OPEN: i32 = 1;
pub const DR_CLOSE: i32 = 2;
pub const DR_OPEN: i32 = 3;
pub const DR_RAISE_IN_5_MINS: i32 = 4;
pub const DR_BLAZE_RAISE: i32 = 5;
pub const DR_BLAZE_OPEN: i32 = 6;
pub const DR_BLAZE_CLOSE: i32 = 7;

pub const FL_LOWER_FLOOR: i32 = 0;
pub const FL_LOWER_FLOOR_TO_LOWEST: i32 = 1;
pub const FL_TURBO_LOWER: i32 = 2;
pub const FL_RAISE_FLOOR: i32 = 3;
pub const FL_RAISE_FLOOR_TO_NEAREST: i32 = 4;
pub const FL_RAISE_TO_TEXTURE: i32 = 5;
pub const FL_LOWER_AND_CHANGE: i32 = 6;
pub const FL_RAISE_FLOOR_24: i32 = 7;
pub const FL_RAISE_FLOOR_24_AND_CHANGE: i32 = 8;
pub const FL_RAISE_FLOOR_CRUSH: i32 = 9;
pub const FL_RAISE_FLOOR_TURBO: i32 = 10;
pub const FL_DONUT_RAISE: i32 = 11;
pub const FL_RAISE_FLOOR_512: i32 = 12;

pub const CL_LOWER_TO_FLOOR: i32 = 0;
pub const CL_RAISE_TO_HIGHEST: i32 = 1;
pub const CL_LOWER_AND_CRUSH: i32 = 2;
pub const CL_CRUSH_AND_RAISE: i32 = 3;
pub const CL_FAST_CRUSH_AND_RAISE: i32 = 4;
pub const CL_SILENT_CRUSH_AND_RAISE: i32 = 5;

pub const PL_PERPETUAL_RAISE: i32 = 0;
pub const PL_DOWN_WAIT_UP_STAY: i32 = 1;
pub const PL_RAISE_AND_CHANGE: i32 = 2;
pub const PL_RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
pub const PL_BLAZE_DWUS: i32 = 4;
pub const PS_UP: i32 = 0;
pub const PS_DOWN: i32 = 1;
pub const PS_WAITING: i32 = 2;
pub const PS_IN_STASIS: i32 = 3;

pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const VDOORSPEED: i32 = 2 * FRACUNIT;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: i32 = FRACUNIT;
pub const CEILSPEED: i32 = FRACUNIT;
pub const PLATSPEED: i32 = FRACUNIT;
pub const PLATWAIT: i32 = 3;

impl Game {
    // ---- neighbors (§0.2) ----
    pub fn get_next_sector(&self, line: usize, sec: usize) -> i32 {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return -1;
        }
        if l.frontsector == sec as i32 {
            return l.backsector;
        }
        l.frontsector
    }

    fn sector_line(&self, sec: usize, i: usize) -> usize {
        self.linebuffer[self.sectors[sec].lines + i] as usize
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> i32 {
        let mut floor = self.sectors[sec].floorheight;
        for i in 0..self.sectors[sec].linecount as usize {
            let o = self.get_next_sector(self.sector_line(sec, i), sec);
            if o < 0 {
                continue;
            }
            let h = self.sectors[o as usize].floorheight;
            if h < floor {
                floor = h;
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> i32 {
        let mut floor = -500 * FRACUNIT;
        for i in 0..self.sectors[sec].linecount as usize {
            let o = self.get_next_sector(self.sector_line(sec, i), sec);
            if o < 0 {
                continue;
            }
            let h = self.sectors[o as usize].floorheight;
            if h > floor {
                floor = h;
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, current: i32) -> i32 {
        let mut height = current;
        let mut list: Vec<i32> = Vec::new();
        for i in 0..self.sectors[sec].linecount as usize {
            let o = self.get_next_sector(self.sector_line(sec, i), sec);
            if o < 0 {
                continue;
            }
            let h = self.sectors[o as usize].floorheight;
            if h > height {
                if list.len() == 21 {
                    height = h;
                } else if list.len() == 22 {
                    crate::fatal("Sector with more than 22 adjoining sectors. Vanilla will crash here");
                }
                list.push(h);
            }
        }
        if list.is_empty() {
            return if self.gameversion <= EXE_1_2 { 0 } else { current };
        }
        let mut min = list[0];
        for &h in list.iter().skip(1) {
            if h < min {
                min = h;
            }
        }
        min
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> i32 {
        let mut height = MAXINT;
        for i in 0..self.sectors[sec].linecount as usize {
            let o = self.get_next_sector(self.sector_line(sec, i), sec);
            if o < 0 {
                continue;
            }
            let h = self.sectors[o as usize].ceilingheight;
            if h < height {
                height = h;
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> i32 {
        let mut height = 0;
        for i in 0..self.sectors[sec].linecount as usize {
            let o = self.get_next_sector(self.sector_line(sec, i), sec);
            if o < 0 {
                continue;
            }
            let h = self.sectors[o as usize].ceilingheight;
            if h > height {
                height = h;
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for i in 0..self.sectors[sec].linecount as usize {
            let o = self.get_next_sector(self.sector_line(sec, i), sec);
            if o < 0 {
                continue;
            }
            let l = self.sectors[o as usize].lightlevel;
            if l < min {
                min = l;
            }
        }
        min
    }

    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = start + 1;
        while (i as usize) < self.numsectors {
            if self.sectors[i as usize].tag == tag {
                return i;
            }
            i += 1;
        }
        -1
    }

    // ---- §5.1 ----
    pub fn move_plane(&mut self, sec: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, direction: i32) -> i32 {
        let crunch = crush != 0;
        if !ceiling {
            let cur = self.sectors[sec].floorheight;
            if direction == -1 {
                if cur.wrapping_sub(speed) < dest {
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].floorheight = cur;
                        self.change_sector(sec, crunch);
                    }
                    return RES_PASTDEST;
                }
                self.sectors[sec].floorheight = cur.wrapping_sub(speed);
                if self.change_sector(sec, crunch) {
                    self.sectors[sec].floorheight = cur;
                    self.change_sector(sec, crunch);
                    return RES_CRUSHED;
                }
            } else if direction == 1 {
                if cur.wrapping_add(speed) > dest {
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].floorheight = cur;
                        self.change_sector(sec, crunch);
                    }
                    return RES_PASTDEST;
                }
                self.sectors[sec].floorheight = cur.wrapping_add(speed);
                if self.change_sector(sec, crunch) {
                    if crush == 1 {
                        return RES_CRUSHED;
                    }
                    self.sectors[sec].floorheight = cur;
                    self.change_sector(sec, crunch);
                    return RES_CRUSHED;
                }
            }
        } else {
            let cur = self.sectors[sec].ceilingheight;
            if direction == -1 {
                if cur.wrapping_sub(speed) < dest {
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].ceilingheight = cur;
                        self.change_sector(sec, crunch);
                    }
                    return RES_PASTDEST;
                }
                self.sectors[sec].ceilingheight = cur.wrapping_sub(speed);
                if self.change_sector(sec, crunch) {
                    if crush == 1 {
                        return RES_CRUSHED;
                    }
                    self.sectors[sec].ceilingheight = cur;
                    self.change_sector(sec, crunch);
                    return RES_CRUSHED;
                }
            } else if direction == 1 {
                if cur.wrapping_add(speed) > dest {
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].ceilingheight = cur;
                        self.change_sector(sec, crunch);
                    }
                    return RES_PASTDEST;
                }
                self.sectors[sec].ceilingheight = cur.wrapping_add(speed);
                self.change_sector(sec, crunch);
            }
        }
        RES_OK
    }

    fn remove_thinker_at(&mut self, t: usize) {
        self.thinkers[t] = Think::Removed;
    }

    // ---- doors ----
    pub fn t_vertical_door(&mut self, d: usize) {
        let door = self.doors[d];
        let sec = door.sector as usize;
        match door.direction {
            0 => {
                self.doors[d].topcountdown -= 1;
                if self.doors[d].topcountdown == 0 {
                    match door.type_ {
                        DR_BLAZE_RAISE => {
                            self.doors[d].direction = -1;
                            self.start_sound_sector(sec, SFX_BDCLS);
                        }
                        DR_NORMAL => {
                            self.doors[d].direction = -1;
                            self.start_sound_sector(sec, SFX_DORCLS);
                        }
                        DR_CLOSE30_THEN_OPEN => {
                            self.doors[d].direction = 1;
                            self.start_sound_sector(sec, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                self.doors[d].topcountdown -= 1;
                if self.doors[d].topcountdown == 0 && door.type_ == DR_RAISE_IN_5_MINS {
                    self.doors[d].direction = 1;
                    self.doors[d].type_ = DR_NORMAL;
                    self.start_sound_sector(sec, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.sectors[sec].floorheight;
                let res = self.move_plane(sec, door.speed, fh, 0, true, -1);
                if res == RES_PASTDEST {
                    match door.type_ {
                        DR_BLAZE_RAISE | DR_BLAZE_CLOSE => {
                            self.sectors[sec].specialdata = SpecData::None;
                            self.remove_thinker_at(door.thinker);
                            self.start_sound_sector(sec, SFX_BDCLS);
                        }
                        DR_NORMAL | DR_CLOSE => {
                            self.sectors[sec].specialdata = SpecData::None;
                            self.remove_thinker_at(door.thinker);
                        }
                        DR_CLOSE30_THEN_OPEN => {
                            self.doors[d].direction = 0;
                            self.doors[d].topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == RES_CRUSHED {
                    match door.type_ {
                        DR_BLAZE_CLOSE | DR_CLOSE => {}
                        _ => {
                            self.doors[d].direction = 1;
                            self.start_sound_sector(sec, SFX_DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, door.speed, door.topheight, 0, true, 1);
                if res == RES_PASTDEST {
                    match door.type_ {
                        DR_BLAZE_RAISE | DR_NORMAL => {
                            self.doors[d].direction = 0;
                            self.doors[d].topcountdown = self.doors[d].topwait;
                        }
                        DR_CLOSE30_THEN_OPEN | DR_BLAZE_OPEN | DR_OPEN => {
                            self.sectors[sec].specialdata = SpecData::None;
                            self.remove_thinker_at(door.thinker);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn new_door(&mut self, sec: usize) -> usize {
        let idx = self.doors.len();
        let t = self.add_thinker(Think::Door(idx as i32));
        self.doors.push(Door { type_: 0, sector: sec as i32, topheight: 0, speed: 0, direction: 0, topwait: 0, topcountdown: 0, thinker: t });
        self.sectors[sec].specialdata = SpecData::Door(idx as i32);
        idx
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata != SpecData::None {
                continue;
            }
            rtn = true;
            let d = self.new_door(sec);
            self.doors[d].type_ = type_;
            self.doors[d].topwait = VDOORWAIT;
            self.doors[d].speed = VDOORSPEED;
            let ceil = self.sectors[sec].ceilingheight;
            match type_ {
                DR_BLAZE_CLOSE => {
                    self.doors[d].topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.doors[d].direction = -1;
                    self.doors[d].speed = VDOORSPEED * 4;
                    self.start_sound_sector(sec, SFX_BDCLS);
                }
                DR_CLOSE => {
                    self.doors[d].topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.doors[d].direction = -1;
                    self.start_sound_sector(sec, SFX_DORCLS);
                }
                DR_CLOSE30_THEN_OPEN => {
                    self.doors[d].topheight = ceil;
                    self.doors[d].direction = -1;
                    self.start_sound_sector(sec, SFX_DORCLS);
                }
                DR_BLAZE_RAISE | DR_BLAZE_OPEN => {
                    self.doors[d].direction = 1;
                    self.doors[d].topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.doors[d].speed = VDOORSPEED * 4;
                    if self.doors[d].topheight != ceil {
                        self.start_sound_sector(sec, SFX_BDOPN);
                    }
                }
                DR_NORMAL | DR_OPEN => {
                    self.doors[d].direction = 1;
                    self.doors[d].topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if self.doors[d].topheight != ceil {
                        self.start_sound_sector(sec, SFX_DOROPN);
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    fn has_key(&self, p: usize, a: usize, b: usize) -> bool {
        self.players[p].cards[a] || self.players[p].cards[b]
    }

    pub fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: i32) -> bool {
        let pl = self.mobjs[thing as usize].player;
        if pl < 0 {
            return false;
        }
        let p = pl as usize;
        match self.lines[line].special {
            99 | 133 => {
                if !self.has_key(p, IT_BLUECARD, IT_BLUESKULL) {
                    self.players[p].message = T_NEED_BLUE_KEY_FOR_SWITCH as i32;
                    self.start_sound_mobj(-1, SFX_OOF);
                    return false;
                }
            }
            134 | 135 => {
                if !self.has_key(p, IT_REDCARD, IT_REDSKULL) {
                    self.players[p].message = T_NEED_RED_KEY_FOR_SWITCH as i32;
                    self.start_sound_mobj(-1, SFX_OOF);
                    return false;
                }
            }
            136 | 137 => {
                if !self.has_key(p, IT_YELLOWCARD, IT_YELLOWSKULL) {
                    self.players[p].message = T_NEED_YELLOW_KEY_FOR_SWITCH as i32;
                    self.start_sound_mobj(-1, SFX_OOF);
                    return false;
                }
            }
            _ => {}
        }
        let tag = self.lines[line].tag;
        self.ev_do_door_tag(tag, type_)
    }

    pub fn ev_vertical_door(&mut self, line: usize, thing: i32) {
        let pl = self.mobjs[thing as usize].player;
        let special = self.lines[line].special;
        let need = match special {
            26 | 32 => Some((IT_BLUECARD, IT_BLUESKULL, T_NEED_BLUE_KEY_FOR_DOOR)),
            27 | 34 => Some((IT_YELLOWCARD, IT_YELLOWSKULL, T_NEED_YELLOW_KEY_FOR_DOOR)),
            28 | 33 => Some((IT_REDCARD, IT_REDSKULL, T_NEED_RED_KEY_FOR_DOOR)),
            _ => None,
        };
        if let Some((a, b, msg)) = need {
            if pl < 0 {
                return;
            }
            if !self.has_key(pl as usize, a, b) {
                self.players[pl as usize].message = msg as i32;
                self.start_sound_mobj(-1, SFX_OOF);
                return;
            }
        }
        if self.lines[line].sidenum[1] == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.sides[self.lines[line].sidenum[1] as usize].sector as usize;
        let sd = self.sectors[sec].specialdata;
        if sd != SpecData::None {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    let is_player = pl >= 0;
                    let adjust = |v: i32| -> Option<i32> {
                        if v == -1 {
                            Some(1)
                        } else if is_player {
                            Some(-1)
                        } else {
                            None
                        }
                    };
                    match sd {
                        SpecData::Door(i) => {
                            if let Some(v) = adjust(self.doors[i as usize].direction) {
                                self.doors[i as usize].direction = v;
                            }
                        }
                        SpecData::Plat(i) => {
                            if let Some(v) = adjust(self.plats[i as usize].wait) {
                                self.plats[i as usize].wait = v;
                            }
                        }
                        SpecData::Ceiling(i) => {
                            if let Some(v) = adjust(self.ceilings[i as usize].speed) {
                                self.ceilings[i as usize].speed = v;
                            }
                        }
                        SpecData::Floor(i) => {
                            if let Some(v) = adjust(self.floors[i as usize].newspecial) {
                                self.floors[i as usize].newspecial = v;
                            }
                        }
                        SpecData::None => {}
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.start_sound_sector(sec, SFX_BDOPN),
            _ => self.start_sound_sector(sec, SFX_DOROPN),
        }
        let d = self.new_door(sec);
        self.doors[d].direction = 1;
        self.doors[d].speed = VDOORSPEED;
        self.doors[d].topwait = VDOORWAIT;
        match special {
            1 | 26 | 27 | 28 => self.doors[d].type_ = DR_NORMAL,
            31 | 32 | 33 | 34 => {
                self.doors[d].type_ = DR_OPEN;
                self.lines[line].special = 0;
            }
            117 => {
                self.doors[d].type_ = DR_BLAZE_RAISE;
                self.doors[d].speed = VDOORSPEED * 4;
            }
            118 => {
                self.doors[d].type_ = DR_BLAZE_OPEN;
                self.lines[line].special = 0;
                self.doors[d].speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        self.doors[d].topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = self.new_door(sec);
        self.sectors[sec].special = 0;
        self.doors[d].direction = 0;
        self.doors[d].type_ = DR_NORMAL;
        self.doors[d].speed = VDOORSPEED;
        self.doors[d].topcountdown = 30 * 35;
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let d = self.new_door(sec);
        self.sectors[sec].special = 0;
        self.doors[d].direction = 2;
        self.doors[d].type_ = DR_RAISE_IN_5_MINS;
        self.doors[d].speed = VDOORSPEED;
        self.doors[d].topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        self.doors[d].topwait = VDOORWAIT;
        self.doors[d].topcountdown = 5 * 60 * 35;
    }

    // ---- floors ----
    pub fn t_move_floor(&mut self, f: usize) {
        let fl = self.floors[f];
        let sec = fl.sector as usize;
        let res = self.move_plane(sec, fl.speed, fl.floordestheight, fl.crush, false, fl.direction);
        if self.leveltime & 7 == 0 {
            self.start_sound_sector(sec, SFX_STNMOV);
        }
        if res == RES_PASTDEST {
            let fl = self.floors[f];
            self.sectors[sec].specialdata = SpecData::None;
            if fl.direction == 1 {
                if fl.type_ == FL_DONUT_RAISE {
                    self.sectors[sec].special = fl.newspecial;
                    self.sectors[sec].floorpic = fl.texture;
                }
            } else if fl.direction == -1 {
                if fl.type_ == FL_LOWER_AND_CHANGE {
                    self.sectors[sec].special = fl.newspecial;
                    self.sectors[sec].floorpic = fl.texture;
                }
            }
            self.remove_thinker_at(fl.thinker);
            if self.gameversion > EXE_1_2 {
                self.start_sound_sector(sec, SFX_PSTOP);
            }
        }
    }

    fn new_floor(&mut self, sec: usize) -> usize {
        let idx = self.floors.len();
        let t = self.add_thinker(Think::Floor(idx as i32));
        self.floors.push(Floor { type_: 0, crush: 0, sector: sec as i32, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: 0, thinker: t });
        self.sectors[sec].specialdata = SpecData::Floor(idx as i32);
        idx
    }

    fn side_of_sector_line(&self, sec: usize, i: usize, side: usize) -> i32 {
        // index of side `side` of line i of sector sec, reading on past the list as the original does
        let idx = self.sectors[sec].lines + i;
        if idx >= self.linebuffer.len() {
            return -1;
        }
        let l = &self.lines[self.linebuffer[idx] as usize];
        l.sidenum[side]
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, type_: i32) -> bool {
        self.ev_do_floor(tag, type_, -1)
    }

    pub fn ev_do_floor(&mut self, tag: i32, type_: i32, line: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata != SpecData::None {
                continue;
            }
            rtn = true;
            let f = self.new_floor(sec);
            self.floors[f].type_ = type_;
            self.floors[f].crush = 0;
            let fh = self.sectors[sec].floorheight;
            match type_ {
                FL_LOWER_FLOOR => {
                    self.floors[f].direction = -1;
                    self.floors[f].speed = FLOORSPEED;
                    self.floors[f].floordestheight = self.find_highest_floor_surrounding(sec);
                }
                FL_LOWER_FLOOR_TO_LOWEST => {
                    self.floors[f].direction = -1;
                    self.floors[f].speed = FLOORSPEED;
                    self.floors[f].floordestheight = self.find_lowest_floor_surrounding(sec);
                }
                FL_TURBO_LOWER => {
                    self.floors[f].direction = -1;
                    self.floors[f].speed = FLOORSPEED * 4;
                    let mut d = self.find_highest_floor_surrounding(sec);
                    if self.gameversion <= EXE_1_2 || d != fh {
                        d = d.wrapping_add(8 * FRACUNIT);
                    }
                    self.floors[f].floordestheight = d;
                }
                FL_RAISE_FLOOR_CRUSH | FL_RAISE_FLOOR => {
                    if type_ == FL_RAISE_FLOOR_CRUSH {
                        self.floors[f].crush = 1;
                    }
                    self.floors[f].direction = 1;
                    self.floors[f].speed = FLOORSPEED;
                    let mut d = self.find_lowest_ceiling_surrounding(sec);
                    if d > self.sectors[sec].ceilingheight {
                        d = self.sectors[sec].ceilingheight;
                    }
                    if type_ == FL_RAISE_FLOOR_CRUSH {
                        d = d.wrapping_sub(8 * FRACUNIT);
                    }
                    self.floors[f].floordestheight = d;
                }
                FL_RAISE_FLOOR_TURBO => {
                    self.floors[f].direction = 1;
                    self.floors[f].speed = FLOORSPEED * 4;
                    self.floors[f].floordestheight = self.find_next_highest_floor(sec, fh);
                }
                FL_RAISE_FLOOR_TO_NEAREST => {
                    self.floors[f].direction = 1;
                    self.floors[f].speed = FLOORSPEED;
                    self.floors[f].floordestheight = self.find_next_highest_floor(sec, fh);
                }
                FL_RAISE_FLOOR_24 => {
                    self.floors[f].direction = 1;
                    self.floors[f].speed = FLOORSPEED;
                    self.floors[f].floordestheight = fh.wrapping_add(24 * FRACUNIT);
                }
                FL_RAISE_FLOOR_512 => {
                    self.floors[f].direction = 1;
                    self.floors[f].speed = FLOORSPEED;
                    self.floors[f].floordestheight = fh.wrapping_add(512 * FRACUNIT);
                }
                FL_RAISE_FLOOR_24_AND_CHANGE => {
                    self.floors[f].direction = 1;
                    self.floors[f].speed = FLOORSPEED;
                    self.floors[f].floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if line >= 0 {
                        let fs = self.lines[line as usize].frontsector as usize;
                        self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                        self.sectors[sec].special = self.sectors[fs].special;
                    }
                }
                FL_RAISE_TO_TEXTURE => {
                    let mut minsize = MAXINT;
                    self.floors[f].direction = 1;
                    self.floors[f].speed = FLOORSPEED;
                    for i in 0..self.sectors[sec].linecount as usize {
                        let li = self.sector_line(sec, i);
                        if self.lines[li].flags & ML_TWOSIDED != 0 {
                            for s in 0..2 {
                                let sd = self.lines[li].sidenum[s];
                                if sd < 0 {
                                    continue;
                                }
                                let bt = self.sides[sd as usize].bottomtexture;
                                if bt >= 0 {
                                    let h = self.texture_height(bt);
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    self.floors[f].floordestheight = fh.wrapping_add(minsize);
                }
                FL_LOWER_AND_CHANGE => {
                    self.floors[f].direction = -1;
                    self.floors[f].speed = FLOORSPEED;
                    let dest = self.find_lowest_floor_surrounding(sec);
                    self.floors[f].floordestheight = dest;
                    self.floors[f].texture = self.sectors[sec].floorpic;
                    let mut cur = sec;
                    let mut i = 0usize;
                    while i < self.sectors[cur].linecount as usize {
                        let idx = self.sectors[secnum as usize].lines + i;
                        if idx >= self.linebuffer.len() {
                            break;
                        }
                        let li = self.linebuffer[idx] as usize;
                        if self.lines[li].flags & ML_TWOSIDED != 0 {
                            let s0 = self.side_of_sector_line(secnum as usize, i, 0);
                            let s0sec = if s0 >= 0 { self.sides[s0 as usize].sector } else { -1 };
                            let other = if s0sec == secnum {
                                let s1 = self.side_of_sector_line(secnum as usize, i, 1);
                                if s1 >= 0 { self.sides[s1 as usize].sector } else { -1 }
                            } else {
                                s0sec
                            };
                            if other >= 0 {
                                cur = other as usize;
                                if self.sectors[cur].floorheight == dest {
                                    self.floors[f].texture = self.sectors[cur].floorpic;
                                    self.floors[f].newspecial = self.sectors[cur].special;
                                    break;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.sectors[sec].specialdata != SpecData::None {
                continue;
            }
            rtn = true;
            let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
            let f = self.new_floor(sec);
            self.floors[f].direction = 1;
            self.floors[f].speed = speed;
            let mut height = self.sectors[sec].floorheight.wrapping_add(stairsize);
            self.floors[f].floordestheight = height;
            self.floors[f].type_ = FL_LOWER_FLOOR;
            self.floors[f].crush = 10;
            let texture = self.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.sectors[sec].linecount as usize {
                    let li = self.sector_line(sec, i);
                    let l = self.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != secnum {
                        continue;
                    }
                    if l.backsector < 0 {
                        continue;
                    }
                    let tsec = l.backsector as usize;
                    if self.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec].specialdata != SpecData::None {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = self.new_floor(sec);
                    self.floors[f].direction = 1;
                    self.floors[f].speed = speed;
                    self.floors[f].floordestheight = height;
                    self.floors[f].type_ = FL_LOWER_FLOOR;
                    self.floors[f].crush = 10;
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
            if self.sectors[s1].specialdata != SpecData::None {
                continue;
            }
            rtn = true;
            if self.sectors[s1].linecount == 0 {
                break;
            }
            let s2 = self.get_next_sector(self.sector_line(s1, 0), s1);
            if s2 < 0 {
                break;
            }
            let s2 = s2 as usize;
            for i in 0..self.sectors[s2].linecount as usize {
                let li = self.sector_line(s2, i);
                let s3 = self.lines[li].backsector;
                if s3 == s1 as i32 {
                    continue;
                }
                let (h, pic) = if s3 < 0 { (0, 22) } else { (self.sectors[s3 as usize].floorheight, self.sectors[s3 as usize].floorpic) };
                let f = self.new_floor(s2);
                self.floors[f].type_ = FL_DONUT_RAISE;
                self.floors[f].direction = 1;
                self.floors[f].speed = FLOORSPEED / 2;
                self.floors[f].texture = pic;
                self.floors[f].newspecial = 0;
                self.floors[f].floordestheight = h;
                let f = self.new_floor(s1);
                self.floors[f].type_ = FL_LOWER_FLOOR;
                self.floors[f].direction = -1;
                self.floors[f].speed = FLOORSPEED / 2;
                self.floors[f].floordestheight = h;
                break;
            }
        }
        rtn
    }

    // ---- ceilings ----
    pub fn t_move_ceiling(&mut self, c: usize) {
        let ce = self.ceilings[c];
        let sec = ce.sector as usize;
        match ce.direction {
            1 => {
                let res = self.move_plane(sec, ce.speed, ce.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && ce.type_ != CL_SILENT_CRUSH_AND_RAISE {
                    self.start_sound_sector(sec, SFX_STNMOV);
                }
                if res == RES_PASTDEST {
                    match ce.type_ {
                        CL_RAISE_TO_HIGHEST => self.remove_active_ceiling(c),
                        CL_SILENT_CRUSH_AND_RAISE => {
                            self.start_sound_sector(sec, SFX_PSTOP);
                            self.ceilings[c].direction = -1;
                        }
                        CL_FAST_CRUSH_AND_RAISE | CL_CRUSH_AND_RAISE => self.ceilings[c].direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, ce.speed, ce.bottomheight, ce.crush, true, -1);
                if self.leveltime & 7 == 0 && ce.type_ != CL_SILENT_CRUSH_AND_RAISE {
                    self.start_sound_sector(sec, SFX_STNMOV);
                }
                if res == RES_PASTDEST {
                    match ce.type_ {
                        CL_SILENT_CRUSH_AND_RAISE => {
                            self.start_sound_sector(sec, SFX_PSTOP);
                            self.ceilings[c].speed = CEILSPEED;
                            self.ceilings[c].direction = 1;
                        }
                        CL_CRUSH_AND_RAISE => {
                            self.ceilings[c].speed = CEILSPEED;
                            self.ceilings[c].direction = 1;
                        }
                        CL_FAST_CRUSH_AND_RAISE => self.ceilings[c].direction = 1,
                        CL_LOWER_AND_CRUSH | CL_LOWER_TO_FLOOR => self.remove_active_ceiling(c),
                        _ => {}
                    }
                } else if res == RES_CRUSHED {
                    match ce.type_ {
                        CL_SILENT_CRUSH_AND_RAISE | CL_CRUSH_AND_RAISE | CL_LOWER_AND_CRUSH => self.ceilings[c].speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_ceiling(&mut self, c: usize) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] == c as i32 {
                let sec = self.ceilings[c].sector as usize;
                self.sectors[sec].specialdata = SpecData::None;
                let t = self.ceilings[c].thinker;
                self.remove_thinker_at(t);
                self.activeceilings[i] = -1;
                break;
            }
        }
    }

    fn add_active_ceiling(&mut self, c: usize) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] < 0 {
                self.activeceilings[i] = c as i32;
                return;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..MAXCEILINGS {
            let c = self.activeceilings[i];
            if c >= 0 {
                let c = c as usize;
                if self.ceilings[c].tag == tag && self.ceilings[c].direction == 0 {
                    self.ceilings[c].direction = self.ceilings[c].olddirection;
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..MAXCEILINGS {
            let c = self.activeceilings[i];
            if c >= 0 {
                let c = c as usize;
                if self.ceilings[c].tag == tag && self.ceilings[c].direction != 0 {
                    self.ceilings[c].olddirection = self.ceilings[c].direction;
                    self.ceilings[c].direction = 0;
                    rtn = true;
                }
            }
        }
        rtn
    }

    pub fn ev_do_ceiling(&mut self, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        match type_ {
            CL_FAST_CRUSH_AND_RAISE | CL_SILENT_CRUSH_AND_RAISE | CL_CRUSH_AND_RAISE => self.activate_in_stasis_ceiling(tag),
            _ => {}
        }
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata != SpecData::None {
                continue;
            }
            rtn = true;
            let idx = self.ceilings.len();
            let t = self.add_thinker(Think::Ceiling(idx as i32));
            let mut c = Ceiling { type_, sector: sec as i32, bottomheight: 0, topheight: 0, speed: 0, crush: 0, direction: 0, tag: 0, olddirection: 0, thinker: t };
            let s = self.sectors[sec];
            match type_ {
                CL_FAST_CRUSH_AND_RAISE => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CL_SILENT_CRUSH_AND_RAISE | CL_CRUSH_AND_RAISE | CL_LOWER_AND_CRUSH | CL_LOWER_TO_FLOOR => {
                    if type_ == CL_SILENT_CRUSH_AND_RAISE || type_ == CL_CRUSH_AND_RAISE {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if type_ != CL_LOWER_TO_FLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                CL_RAISE_TO_HIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            c.tag = s.tag;
            self.ceilings.push(c);
            self.sectors[sec].specialdata = SpecData::Ceiling(idx as i32);
            self.add_active_ceiling(idx);
        }
        rtn
    }

    // ---- lifts ----
    pub fn t_plat_raise(&mut self, pi: usize) {
        let p = self.plats[pi];
        let sec = p.sector as usize;
        match p.status {
            PS_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                if p.type_ == PL_RAISE_AND_CHANGE || p.type_ == PL_RAISE_TO_NEAREST_AND_CHANGE {
                    if self.leveltime & 7 == 0 {
                        self.start_sound_sector(sec, SFX_STNMOV);
                    }
                }
                if res == RES_CRUSHED && p.crush == 0 {
                    self.plats[pi].count = p.wait;
                    self.plats[pi].status = PS_DOWN;
                    self.start_sound_sector(sec, SFX_PSTART);
                } else if res == RES_PASTDEST {
                    self.plats[pi].count = p.wait;
                    self.plats[pi].status = PS_WAITING;
                    self.start_sound_sector(sec, SFX_PSTOP);
                    match p.type_ {
                        PL_BLAZE_DWUS | PL_DOWN_WAIT_UP_STAY => self.remove_active_plat(pi),
                        PL_RAISE_AND_CHANGE | PL_RAISE_TO_NEAREST_AND_CHANGE => {
                            if self.gameversion > EXE_1_2 {
                                self.remove_active_plat(pi);
                            }
                        }
                        _ => {}
                    }
                }
            }
            PS_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, false, -1);
                if res == RES_PASTDEST {
                    self.plats[pi].count = p.wait;
                    self.plats[pi].status = PS_WAITING;
                    self.start_sound_sector(sec, SFX_PSTOP);
                }
            }
            PS_WAITING => {
                self.plats[pi].count -= 1;
                if self.plats[pi].count == 0 {
                    if self.sectors[sec].floorheight == p.low {
                        self.plats[pi].status = PS_UP;
                    } else {
                        self.plats[pi].status = PS_DOWN;
                    }
                    self.start_sound_sector(sec, SFX_PSTART);
                }
            }
            _ => {}
        }
    }

    fn remove_active_plat(&mut self, pi: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i] == pi as i32 {
                let sec = self.plats[pi].sector as usize;
                self.sectors[sec].specialdata = SpecData::None;
                let t = self.plats[pi].thinker;
                self.remove_thinker_at(t);
                self.activeplats[i] = -1;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn add_active_plat(&mut self, pi: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i] < 0 {
                self.activeplats[i] = pi as i32;
                return;
            }
        }
        crate::fatal("P_AddActivePlat: no more plats!");
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..MAXPLATS {
            let p = self.activeplats[i];
            if p >= 0 {
                let p = p as usize;
                if self.plats[p].tag == tag && self.plats[p].status == PS_IN_STASIS {
                    self.plats[p].status = self.plats[p].oldstatus;
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..MAXPLATS {
            let p = self.activeplats[i];
            if p >= 0 {
                let p = p as usize;
                if self.plats[p].status != PS_IN_STASIS && self.plats[p].tag == tag {
                    self.plats[p].oldstatus = self.plats[p].status;
                    self.plats[p].status = PS_IN_STASIS;
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        if type_ == PL_PERPETUAL_RAISE {
            self.activate_in_stasis_plat(tag);
        }
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata != SpecData::None {
                continue;
            }
            rtn = true;
            let idx = self.plats.len();
            let t = self.add_thinker(Think::Plat(idx as i32));
            let mut p = Plat { sector: sec as i32, speed: 0, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, type_, thinker: t };
            self.sectors[sec].specialdata = SpecData::Plat(idx as i32);
            let fh = self.sectors[sec].floorheight;
            let front_floorpic = {
                let s0 = self.lines[line].sidenum[0];
                self.sectors[self.sides[s0 as usize].sector as usize].floorpic
            };
            match type_ {
                PL_RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = front_floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PS_UP;
                    self.sectors[sec].special = 0;
                    self.start_sound_sector(sec, SFX_STNMOV);
                }
                PL_RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = front_floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PS_UP;
                    self.start_sound_sector(sec, SFX_STNMOV);
                }
                PL_DOWN_WAIT_UP_STAY | PL_BLAZE_DWUS => {
                    p.speed = if type_ == PL_BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PS_DOWN;
                    self.start_sound_sector(sec, SFX_PSTART);
                }
                PL_PERPETUAL_RAISE => {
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
                    p.status = self.rng.p() & 1;
                    self.start_sound_sector(sec, SFX_PSTART);
                }
                _ => {}
            }
            self.plats.push(p);
            self.add_active_plat(idx);
        }
        rtn
    }

    // ---- lights ----
    fn new_light(&mut self, l: Light) -> usize {
        let idx = self.lights.len();
        let t = self.add_thinker(Think::Light(idx as i32));
        let mut l = l;
        l.thinker = t;
        self.lights.push(l);
        idx
    }

    pub fn t_light(&mut self, i: usize) {
        let l = self.lights[i];
        let sec = l.sector as usize;
        match l.kind {
            0 => {
                self.lights[i].count -= 1;
                if self.lights[i].count != 0 {
                    return;
                }
                if self.sectors[sec].lightlevel == l.maxlight {
                    self.sectors[sec].lightlevel = l.minlight;
                    self.lights[i].count = (self.rng.p() & l.mintime) + 1;
                } else {
                    self.sectors[sec].lightlevel = l.maxlight;
                    self.lights[i].count = (self.rng.p() & l.maxtime) + 1;
                }
            }
            1 => {
                self.lights[i].count -= 1;
                if self.lights[i].count != 0 {
                    return;
                }
                if self.sectors[sec].lightlevel == l.minlight {
                    self.sectors[sec].lightlevel = l.maxlight;
                    self.lights[i].count = l.brighttime;
                } else {
                    self.sectors[sec].lightlevel = l.minlight;
                    self.lights[i].count = l.darktime;
                }
            }
            2 => {
                if l.direction == -1 {
                    self.sectors[sec].lightlevel = (self.sectors[sec].lightlevel - 8) as i16 as i32;
                    if self.sectors[sec].lightlevel <= l.minlight {
                        self.sectors[sec].lightlevel = (self.sectors[sec].lightlevel + 8) as i16 as i32;
                        self.lights[i].direction = 1;
                    }
                } else if l.direction == 1 {
                    self.sectors[sec].lightlevel = (self.sectors[sec].lightlevel + 8) as i16 as i32;
                    if self.sectors[sec].lightlevel >= l.maxlight {
                        self.sectors[sec].lightlevel = (self.sectors[sec].lightlevel - 8) as i16 as i32;
                        self.lights[i].direction = -1;
                    }
                }
            }
            _ => {
                self.lights[i].count -= 1;
                if self.lights[i].count != 0 {
                    return;
                }
                let amount = (self.rng.p() & 3) * 16;
                if self.sectors[sec].lightlevel - amount < l.minlight {
                    self.sectors[sec].lightlevel = l.minlight;
                } else {
                    self.sectors[sec].lightlevel = l.maxlight - amount;
                }
                self.lights[i].count = 4;
            }
        }
    }

    fn blank_light(sec: usize, kind: i32) -> Light {
        Light { kind, sector: sec as i32, count: 0, maxlight: 0, minlight: 0, maxtime: 0, mintime: 0, darktime: 0, brighttime: 0, direction: 0, thinker: 0 }
    }

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let mut l = Game::blank_light(sec, 3);
        let ll = self.sectors[sec].lightlevel;
        l.maxlight = ll;
        l.minlight = self.find_min_surrounding_light(sec, ll) + 16;
        l.count = 4;
        self.new_light(l);
    }

    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let mut l = Game::blank_light(sec, 0);
        let ll = self.sectors[sec].lightlevel;
        l.maxlight = ll;
        l.minlight = self.find_min_surrounding_light(sec, ll);
        l.maxtime = 64;
        l.mintime = 7;
        l.count = (self.rng.p() & l.maxtime) + 1;
        self.new_light(l);
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let mut l = Game::blank_light(sec, 1);
        let ll = self.sectors[sec].lightlevel;
        l.darktime = darktime;
        l.brighttime = 5;
        l.maxlight = ll;
        l.minlight = self.find_min_surrounding_light(sec, ll);
        if l.minlight == l.maxlight {
            l.minlight = 0;
        }
        self.sectors[sec].special = 0;
        l.count = if !in_sync { (self.rng.p() & 7) + 1 } else { 1 };
        self.new_light(l);
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let mut l = Game::blank_light(sec, 2);
        let ll = self.sectors[sec].lightlevel;
        l.minlight = self.find_min_surrounding_light(sec, ll);
        l.maxlight = ll;
        l.direction = -1;
        self.sectors[sec].special = 0;
        self.new_light(l);
    }

    pub fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata != SpecData::None {
                continue;
            }
            self.spawn_strobe_flash(sec, 35, false);
        }
    }

    pub fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for j in 0..self.numsectors {
            if self.sectors[j].tag == tag {
                let mut min = self.sectors[j].lightlevel;
                for i in 0..self.sectors[j].linecount as usize {
                    let o = self.get_next_sector(self.sector_line(j, i), j);
                    if o < 0 {
                        continue;
                    }
                    if self.sectors[o as usize].lightlevel < min {
                        min = self.sectors[o as usize].lightlevel;
                    }
                }
                self.sectors[j].lightlevel = min;
            }
        }
    }

    pub fn ev_light_turn_on(&mut self, tag: i32, bright: i32) {
        let mut bright = bright;
        for j in 0..self.numsectors {
            if self.sectors[j].tag == tag {
                if bright == 0 {
                    for i in 0..self.sectors[j].linecount as usize {
                        let o = self.get_next_sector(self.sector_line(j, i), j);
                        if o < 0 {
                            continue;
                        }
                        if self.sectors[o as usize].lightlevel > bright {
                            bright = self.sectors[o as usize].lightlevel;
                        }
                    }
                }
                self.sectors[j].lightlevel = bright;
            }
        }
    }
}
