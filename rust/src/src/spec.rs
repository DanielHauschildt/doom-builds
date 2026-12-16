//! Sector and line specials, movers, lights, switches, teleport (spec chapter 08).
use crate::fixed::*;
use crate::game::*;
use crate::level::*;
use crate::tables::*;

// vldoor_e
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30_THEN_OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE_IN_5_MINS: i32 = 4;
pub const DOOR_BLAZE_RAISE: i32 = 5;
pub const DOOR_BLAZE_OPEN: i32 = 6;
pub const DOOR_BLAZE_CLOSE: i32 = 7;
// floor_e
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
// ceiling_e
pub const CEIL_LOWER_TO_FLOOR: i32 = 0;
pub const CEIL_RAISE_TO_HIGHEST: i32 = 1;
pub const CEIL_LOWER_AND_CRUSH: i32 = 2;
pub const CEIL_CRUSH_AND_RAISE: i32 = 3;
pub const CEIL_FAST_CRUSH_AND_RAISE: i32 = 4;
pub const CEIL_SILENT_CRUSH_AND_RAISE: i32 = 5;
// plat
pub const PLAT_PERPETUAL_RAISE: i32 = 0;
pub const PLAT_DOWN_WAIT_UP_STAY: i32 = 1;
pub const PLAT_RAISE_AND_CHANGE: i32 = 2;
pub const PLAT_RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
pub const PLAT_BLAZE_DWUS: i32 = 4;
pub const PS_UP: i32 = 0;
pub const PS_DOWN: i32 = 1;
pub const PS_WAITING: i32 = 2;
pub const PS_IN_STASIS: i32 = 3;

/// Stair floors leave `crush` uninitialized in the original. The reference port's state
/// hash shows the value 10 for every stair step (freedoom1 DEMO2, tics 5177-5188), so we
/// use that (it is non-zero, i.e. P_ChangeSector crunches, but != 1, so the step still
/// backs off when blocked). See spec/CHANGELOG.md.
const STAIR_CRUSH: i32 = 10;
const VDOORSPEED: i32 = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: i32 = FRACUNIT;
const CEILSPEED: i32 = FRACUNIT;
const PLATSPEED: i32 = FRACUNIT;
const PLATWAIT: i32 = 3;
const GLOWSPEED: i32 = 8;
const STROBEBRIGHT: i32 = 5;
const FASTDARK: i32 = 15;
const SLOWDARK: i32 = 35;

#[derive(PartialEq, Eq)]
pub enum MoveRes {
    Ok,
    Crushed,
    PastDest,
}

impl Game {
    // ---------------- utilities ----------------
    fn get_next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lv.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == Some(sec) {
            return l.backsector;
        }
        l.frontsector
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> i32 {
        let mut floor = self.lv.sectors[sec].floorheight;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].floorheight < floor {
                    floor = self.lv.sectors[o].floorheight;
                }
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> i32 {
        let mut floor = -500 * FRACUNIT;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].floorheight > floor {
                    floor = self.lv.sectors[o].floorheight;
                }
            }
        }
        floor
    }
    /// DOS v1.9 behaviour (chapter 13 #9).
    pub fn find_next_highest_floor(&self, sec: usize, currentheight: i32) -> i32 {
        let mut height = currentheight;
        let mut list: Vec<i32> = Vec::new();
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                let fh = self.lv.sectors[o].floorheight;
                if fh > height {
                    if list.len() == 22 {
                        panic!("Sector with more than 22 adjoining sectors");
                    }
                    if list.len() == 21 {
                        height = fh;
                    }
                    list.push(fh);
                }
            }
        }
        if list.is_empty() {
            return currentheight;
        }
        *list.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> i32 {
        let mut height = MAXINT;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].ceilingheight < height {
                    height = self.lv.sectors[o].ceilingheight;
                }
            }
        }
        height
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> i32 {
        let mut height = 0;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].ceilingheight > height {
                    height = self.lv.sectors[o].ceilingheight;
                }
            }
        }
        height
    }
    pub fn find_sector_from_line_tag(&self, li: usize, start: i32) -> i32 {
        let tag = self.lv.lines[li].tag;
        for i in (start + 1) as usize..self.lv.sectors.len() {
            if self.lv.sectors[i].tag == tag {
                return i as i32;
            }
        }
        -1
    }
    fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].lightlevel < min {
                    min = self.lv.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    // ---------------- T_MovePlane ----------------
    pub fn t_move_plane(&mut self, sector: usize, speed: i32, dest: i32, crush: i32, floor_or_ceiling: i32, direction: i32) -> MoveRes {
        let crunch = crush != 0;
        if floor_or_ceiling == 0 {
            if direction == -1 {
                let fh = self.lv.sectors[sector].floorheight;
                if fh.wrapping_sub(speed) < dest {
                    let lastpos = fh;
                    self.lv.sectors[sector].floorheight = dest;
                    if self.p_change_sector(sector, crunch) {
                        self.lv.sectors[sector].floorheight = lastpos;
                        self.p_change_sector(sector, crunch);
                    }
                    return MoveRes::PastDest;
                } else {
                    let lastpos = fh;
                    self.lv.sectors[sector].floorheight = fh.wrapping_sub(speed);
                    if self.p_change_sector(sector, crunch) {
                        self.lv.sectors[sector].floorheight = lastpos;
                        self.p_change_sector(sector, crunch);
                        return MoveRes::Crushed;
                    }
                }
            } else if direction == 1 {
                let fh = self.lv.sectors[sector].floorheight;
                if fh.wrapping_add(speed) > dest {
                    let lastpos = fh;
                    self.lv.sectors[sector].floorheight = dest;
                    if self.p_change_sector(sector, crunch) {
                        self.lv.sectors[sector].floorheight = lastpos;
                        self.p_change_sector(sector, crunch);
                    }
                    return MoveRes::PastDest;
                } else {
                    let lastpos = fh;
                    self.lv.sectors[sector].floorheight = fh.wrapping_add(speed);
                    if self.p_change_sector(sector, crunch) {
                        if crush == 1 {
                            return MoveRes::Crushed;
                        }
                        self.lv.sectors[sector].floorheight = lastpos;
                        self.p_change_sector(sector, crunch);
                        return MoveRes::Crushed;
                    }
                }
            }
        } else if floor_or_ceiling == 1 {
            if direction == -1 {
                let ch = self.lv.sectors[sector].ceilingheight;
                if ch.wrapping_sub(speed) < dest {
                    let lastpos = ch;
                    self.lv.sectors[sector].ceilingheight = dest;
                    if self.p_change_sector(sector, crunch) {
                        self.lv.sectors[sector].ceilingheight = lastpos;
                        self.p_change_sector(sector, crunch);
                    }
                    return MoveRes::PastDest;
                } else {
                    let lastpos = ch;
                    self.lv.sectors[sector].ceilingheight = ch.wrapping_sub(speed);
                    if self.p_change_sector(sector, crunch) {
                        if crush == 1 {
                            return MoveRes::Crushed;
                        }
                        self.lv.sectors[sector].ceilingheight = lastpos;
                        self.p_change_sector(sector, crunch);
                        return MoveRes::Crushed;
                    }
                }
            } else if direction == 1 {
                let ch = self.lv.sectors[sector].ceilingheight;
                if ch.wrapping_add(speed) > dest {
                    let lastpos = ch;
                    self.lv.sectors[sector].ceilingheight = dest;
                    if self.p_change_sector(sector, crunch) {
                        self.lv.sectors[sector].ceilingheight = lastpos;
                        self.p_change_sector(sector, crunch);
                    }
                    return MoveRes::PastDest;
                } else {
                    self.lv.sectors[sector].ceilingheight = ch.wrapping_add(speed);
                    self.p_change_sector(sector, crunch);
                }
            }
        }
        MoveRes::Ok
    }

    fn sec_sound(&mut self, sec: usize, sfx: i32) {
        self.start_sound(SoundOrigin::Sector(sec), sfx);
    }

    // ---------------- doors ----------------
    fn get_door(&self, id: usize) -> VlDoor {
        match self.thinkers[id].data {
            TData::Door(d) => d,
            _ => unreachable!(),
        }
    }
    pub fn t_vertical_door(&mut self, id: usize) {
        let mut d = self.get_door(id);
        let mut removed = false;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DOOR_BLAZE_RAISE => {
                            d.direction = -1;
                            self.sec_sound(d.sector, sfx_bdcls);
                        }
                        DOOR_NORMAL => {
                            d.direction = -1;
                            self.sec_sound(d.sector, sfx_dorcls);
                        }
                        DOOR_CLOSE30_THEN_OPEN => {
                            d.direction = 1;
                            self.sec_sound(d.sector, sfx_doropn);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DOOR_RAISE_IN_5_MINS {
                    d.direction = 1;
                    d.type_ = DOOR_NORMAL;
                    self.sec_sound(d.sector, sfx_doropn);
                }
            }
            -1 => {
                let fh = self.lv.sectors[d.sector].floorheight;
                let res = self.t_move_plane(d.sector, d.speed, fh, 0, 1, -1);
                if res == MoveRes::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE => {
                            self.lv.sectors[d.sector].specialdata = None;
                            self.p_remove_thinker(id);
                            removed = true;
                            self.sec_sound(d.sector, sfx_bdcls);
                        }
                        DOOR_NORMAL | DOOR_CLOSE => {
                            self.lv.sectors[d.sector].specialdata = None;
                            self.p_remove_thinker(id);
                            removed = true;
                        }
                        DOOR_CLOSE30_THEN_OPEN => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    match d.type_ {
                        DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                        _ => {
                            d.direction = 1;
                            self.sec_sound(d.sector, sfx_doropn);
                        }
                    }
                }
            }
            1 => {
                let res = self.t_move_plane(d.sector, d.speed, d.topheight, 0, 1, 1);
                if res == MoveRes::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DOOR_CLOSE30_THEN_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => {
                            self.lv.sectors[d.sector].specialdata = None;
                            self.p_remove_thinker(id);
                            removed = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let _ = removed;
        self.thinkers[id].data = TData::Door(d);
    }

    fn new_door(&mut self, sec: usize, d: VlDoor) -> usize {
        let id = self.p_add_thinker(TData::Door(d));
        self.lv.sectors[sec].specialdata = Some(id);
        id
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, type_: i32) -> i32 {
        // used by boss deaths: a fake line with the given tag
        let mut rtn = 0;
        for secnum in 0..self.lv.sectors.len() {
            if self.lv.sectors[secnum].tag != tag {
                continue;
            }
            rtn |= self.do_door_sector(secnum, type_);
        }
        rtn
    }

    pub fn ev_do_door(&mut self, li: usize, type_: i32) -> i32 {
        let mut secnum = -1;
        let mut rtn = 0;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            rtn |= self.do_door_sector(secnum as usize, type_);
        }
        rtn
    }

    fn do_door_sector(&mut self, sec: usize, type_: i32) -> i32 {
        if self.lv.sectors[sec].specialdata.is_some() {
            return 0;
        }
        let mut d = VlDoor { type_, sector: sec, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
        let ch = self.lv.sectors[sec].ceilingheight;
        match type_ {
            DOOR_BLAZE_CLOSE => {
                d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                d.direction = -1;
                d.speed = VDOORSPEED * 4;
                self.sec_sound(sec, sfx_bdcls);
            }
            DOOR_CLOSE => {
                d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                d.direction = -1;
                self.sec_sound(sec, sfx_dorcls);
            }
            DOOR_CLOSE30_THEN_OPEN => {
                d.topheight = ch;
                d.direction = -1;
                self.sec_sound(sec, sfx_dorcls);
            }
            DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                d.direction = 1;
                d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                d.speed = VDOORSPEED * 4;
                if d.topheight != ch {
                    self.sec_sound(sec, sfx_bdopn);
                }
            }
            DOOR_NORMAL | DOOR_OPEN => {
                d.direction = 1;
                d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                if d.topheight != ch {
                    self.sec_sound(sec, sfx_doropn);
                }
            }
            _ => {}
        }
        self.new_door(sec, d);
        1
    }

    fn set_msg_str(&mut self, pn: usize, id: &str) {
        let s = self.strings.get(id).cloned().unwrap_or_else(|| id.to_string());
        self.players[pn].message = Some(s);
    }

    pub fn ev_do_locked_door(&mut self, li: usize, type_: i32, thing: usize) -> i32 {
        let Some(pn) = self.mobjs[thing].player else { return 0 };
        let c = self.players[pn].cards;
        let (ok, msg) = match self.lv.lines[li].special {
            99 | 133 => (c[0] || c[3], "PD_BLUEO"),
            134 | 135 => (c[2] || c[5], "PD_REDO"),
            136 | 137 => (c[1] || c[4], "PD_YELLOWO"),
            _ => (true, ""),
        };
        if !ok {
            self.set_msg_str(pn, msg);
            self.start_sound(SoundOrigin::None, sfx_oof);
            return 0;
        }
        self.ev_do_door(li, type_)
    }

    pub fn ev_vertical_door(&mut self, li: usize, thing: usize) {
        let player = self.mobjs[thing].player;
        let special = self.lv.lines[li].special;
        let key = match special {
            26 | 32 => Some((0, 3, "PD_BLUEK")),
            27 | 34 => Some((1, 4, "PD_YELLOWK")),
            28 | 33 => Some((2, 5, "PD_REDK")),
            _ => None,
        };
        if let Some((a, b, msg)) = key {
            let Some(pn) = player else { return };
            if !self.players[pn].cards[a] && !self.players[pn].cards[b] {
                self.set_msg_str(pn, msg);
                self.start_sound(SoundOrigin::None, sfx_oof);
                return;
            }
        }
        let side1 = self.lv.lines[li].sidenum[1];
        let sec = self.lv.sides[side1 as usize].sector;
        if let Some(tid) = self.lv.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // door->direction aliasing (chapter 08 quirk 14)
                let dir = self.alias_door_direction(tid);
                if dir == -1 {
                    self.set_alias_door_direction(tid, 1);
                } else {
                    if player.is_none() {
                        return;
                    }
                    self.set_alias_door_direction(tid, -1);
                }
                return;
            }
        }
        if special == 117 || special == 118 {
            self.sec_sound(sec, sfx_bdopn);
        } else {
            self.sec_sound(sec, sfx_doropn);
        }
        let mut d = VlDoor { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DOOR_NORMAL,
            31 | 32 | 33 | 34 => {
                d.type_ = DOOR_OPEN;
                self.lv.lines[li].special = 0;
            }
            117 => {
                d.type_ = DOOR_BLAZE_RAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = DOOR_BLAZE_OPEN;
                d.speed = VDOORSPEED * 4;
                self.lv.lines[li].special = 0;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        self.new_door(sec, d);
    }

    fn alias_door_direction(&self, tid: usize) -> i32 {
        match self.thinkers[tid].data {
            TData::Door(d) => d.direction,
            TData::Ceiling(c) => c.speed,
            TData::Floor(f) => f.newspecial,
            TData::Plat(p) => p.wait,
            _ => 0,
        }
    }
    fn set_alias_door_direction(&mut self, tid: usize, v: i32) {
        match &mut self.thinkers[tid].data {
            TData::Door(d) => d.direction = v,
            TData::Ceiling(c) => c.speed = v,
            TData::Floor(f) => f.newspecial = v,
            TData::Plat(p) => p.wait = v,
            _ => {}
        }
    }

    pub fn p_spawn_door_close_in_30(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let d = VlDoor { sector: sec, direction: 0, type_: DOOR_NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
        self.new_door(sec, d);
    }
    pub fn p_spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let mut d = VlDoor { sector: sec, direction: 2, type_: DOOR_RAISE_IN_5_MINS, speed: VDOORSPEED, ..Default::default() };
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        d.topwait = VDOORWAIT;
        d.topcountdown = 5 * 60 * 35;
        self.new_door(sec, d);
    }

    // ---------------- floors ----------------
    pub fn t_move_floor(&mut self, id: usize) {
        let TData::Floor(mut f) = self.thinkers[id].data else { unreachable!() };
        let res = self.t_move_plane(f.sector, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(f.sector, sfx_stnmov);
        }
        if res == MoveRes::PastDest {
            let s = f.sector;
            self.lv.sectors[s].specialdata = None;
            if (f.direction == 1 && f.type_ == FLOOR_DONUT_RAISE) || (f.direction == -1 && f.type_ == FLOOR_LOWER_AND_CHANGE) {
                self.lv.sectors[s].special = f.newspecial;
                self.lv.sectors[s].floorpic = f.texture;
            }
            self.p_remove_thinker(id);
            self.sec_sound(s, sfx_pstop);
        }
        if let TData::Floor(ref mut ff) = self.thinkers[id].data {
            // keep fields possibly changed by aliasing? none here; write back
            let _ = ff;
        }
        self.thinkers[id].data = TData::Floor(f);
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, type_: i32) -> i32 {
        // boss deaths: equivalent to a line with this tag
        let mut rtn = 0;
        for secnum in 0..self.lv.sectors.len() {
            if self.lv.sectors[secnum].tag == tag {
                rtn |= self.do_floor_sector(None, secnum, type_);
            }
        }
        rtn
    }

    pub fn ev_do_floor(&mut self, li: usize, type_: i32) -> i32 {
        let mut secnum = -1;
        let mut rtn = 0;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            rtn |= self.do_floor_sector(Some(li), secnum as usize, type_);
        }
        rtn
    }

    fn do_floor_sector(&mut self, li: Option<usize>, secnum: usize, type_: i32) -> i32 {
        let sec = secnum;
        if self.lv.sectors[sec].specialdata.is_some() {
            return 0;
        }
        let mut f = FloorMove { type_, crush: 0, sector: sec, ..Default::default() };
        let fh = self.lv.sectors[sec].floorheight;
        let ch = self.lv.sectors[sec].ceilingheight;
        match type_ {
            FLOOR_LOWER => {
                f.direction = -1;
                f.speed = FLOORSPEED;
                f.floordestheight = self.find_highest_floor_surrounding(sec);
            }
            FLOOR_LOWER_TO_LOWEST => {
                f.direction = -1;
                f.speed = FLOORSPEED;
                f.floordestheight = self.find_lowest_floor_surrounding(sec);
            }
            FLOOR_TURBO_LOWER => {
                f.direction = -1;
                f.speed = FLOORSPEED * 4;
                f.floordestheight = self.find_highest_floor_surrounding(sec);
                if f.floordestheight != fh {
                    f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                }
            }
            FLOOR_RAISE_CRUSH | FLOOR_RAISE => {
                if type_ == FLOOR_RAISE_CRUSH {
                    f.crush = 1;
                }
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                if f.floordestheight > ch {
                    f.floordestheight = ch;
                }
                if type_ == FLOOR_RAISE_CRUSH {
                    f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                }
            }
            FLOOR_RAISE_TURBO => {
                f.direction = 1;
                f.speed = FLOORSPEED * 4;
                f.floordestheight = self.find_next_highest_floor(sec, fh);
            }
            FLOOR_RAISE_TO_NEAREST => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = self.find_next_highest_floor(sec, fh);
            }
            FLOOR_RAISE_24 => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
            }
            FLOOR_RAISE_512 => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = fh.wrapping_add(512 * FRACUNIT);
            }
            FLOOR_RAISE_24_AND_CHANGE => {
                f.direction = 1;
                f.speed = FLOORSPEED;
                f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                if let Some(li) = li {
                    let fs = self.lv.lines[li].frontsector.unwrap();
                    self.lv.sectors[sec].floorpic = self.lv.sectors[fs].floorpic;
                    self.lv.sectors[sec].special = self.lv.sectors[fs].special;
                }
            }
            FLOOR_RAISE_TO_TEXTURE => {
                let mut minsize = MAXINT;
                f.direction = 1;
                f.speed = FLOORSPEED;
                let n = self.lv.sectors[sec].lines.len();
                for i in 0..n {
                    let l = self.lv.lines[self.lv.sectors[sec].lines[i]];
                    if l.flags & ML_TWOSIDED != 0 {
                        for s in 0..2 {
                            let side = &self.lv.sides[l.sidenum[s] as usize];
                            if side.bottomtexture >= 0 {
                                let th = self.textureheight[side.bottomtexture as usize];
                                if th < minsize {
                                    minsize = th;
                                }
                            }
                        }
                    }
                }
                f.floordestheight = fh.wrapping_add(minsize);
            }
            FLOOR_LOWER_AND_CHANGE => {
                f.direction = -1;
                f.speed = FLOORSPEED;
                f.floordestheight = self.find_lowest_floor_surrounding(sec);
                f.texture = self.lv.sectors[sec].floorpic;
                let mut cur = sec;
                let mut i = 0;
                while i < self.lv.sectors[cur].lines.len() {
                    // getSide/getSector index the ORIGINAL sector's line list
                    let orig_lines = &self.lv.sectors[secnum].lines;
                    if i >= orig_lines.len() {
                        // reading past the original list: undefined in the original; stop.
                        break;
                    }
                    let l = self.lv.lines[orig_lines[i]];
                    if l.flags & ML_TWOSIDED != 0 {
                        if self.lv.sides[l.sidenum[0] as usize].sector == secnum {
                            cur = self.lv.sides[l.sidenum[1] as usize].sector;
                        } else {
                            cur = self.lv.sides[l.sidenum[0] as usize].sector;
                        }
                        if self.lv.sectors[cur].floorheight == f.floordestheight {
                            f.texture = self.lv.sectors[cur].floorpic;
                            f.newspecial = self.lv.sectors[cur].special;
                            break;
                        }
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        let id = self.p_add_thinker(TData::Floor(f));
        self.lv.sectors[sec].specialdata = Some(id);
        1
    }

    pub fn ev_build_stairs(&mut self, li: usize, build8: bool) -> i32 {
        let (speed, stairsize) = if build8 { (FLOORSPEED / 4, 8 * FRACUNIT) } else { (FLOORSPEED * 4, 16 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = 0;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = 1;
            let mut height = self.lv.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = FloorMove { direction: 1, sector: sec, speed, floordestheight: height, crush: STAIR_CRUSH, ..Default::default() };
            let id = self.p_add_thinker(TData::Floor(f));
            self.lv.sectors[sec].specialdata = Some(id);
            let texture = self.lv.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                let n = self.lv.sectors[sec].lines.len();
                for i in 0..n {
                    let l = self.lv.lines[self.lv.sectors[sec].lines[i]];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != Some(secnum as usize) {
                        continue;
                    }
                    let tsec = l.backsector.unwrap();
                    if self.lv.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.lv.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = FloorMove { direction: 1, sector: sec, speed, floordestheight: height, crush: STAIR_CRUSH, ..Default::default() };
                    let id = self.p_add_thinker(TData::Floor(f));
                    self.lv.sectors[sec].specialdata = Some(id);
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

    pub fn ev_do_donut(&mut self, li: usize) -> i32 {
        let mut secnum = -1;
        let mut rtn = 0;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.lv.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = 1;
            let l0 = self.lv.sectors[s1].lines[0];
            let Some(s2) = self.get_next_sector(l0, s1) else { continue };
            let n = self.lv.sectors[s2].lines.len();
            for i in 0..n {
                let l = self.lv.lines[self.lv.sectors[s2].lines[i]];
                if l.backsector == Some(s1) {
                    continue;
                }
                let Some(s3) = l.backsector else { break }; // chapter 13 #23: no donut
                let s3f = self.lv.sectors[s3].floorheight;
                let a = FloorMove {
                    type_: FLOOR_DONUT_RAISE,
                    crush: 0,
                    direction: 1,
                    sector: s2,
                    speed: FLOORSPEED / 2,
                    texture: self.lv.sectors[s3].floorpic,
                    newspecial: 0,
                    floordestheight: s3f,
                };
                let id = self.p_add_thinker(TData::Floor(a));
                self.lv.sectors[s2].specialdata = Some(id);
                let b = FloorMove { type_: FLOOR_LOWER, crush: 0, direction: -1, sector: s1, speed: FLOORSPEED / 2, floordestheight: s3f, ..Default::default() };
                let id = self.p_add_thinker(TData::Floor(b));
                self.lv.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---------------- ceilings ----------------
    pub fn t_move_ceiling(&mut self, id: usize) {
        let TData::Ceiling(mut c) = self.thinkers[id].data else { unreachable!() };
        match c.direction {
            1 => {
                let res = self.t_move_plane(c.sector, c.speed, c.topheight, 0, 1, 1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sec_sound(c.sector, sfx_stnmov);
                }
                if res == MoveRes::PastDest {
                    match c.type_ {
                        CEIL_RAISE_TO_HIGHEST => {
                            self.thinkers[id].data = TData::Ceiling(c);
                            self.p_remove_active_ceiling(id);
                            return;
                        }
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sec_sound(c.sector, sfx_pstop);
                            c.direction = -1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.t_move_plane(c.sector, c.speed, c.bottomheight, c.crush, 1, -1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sec_sound(c.sector, sfx_stnmov);
                }
                if res == MoveRes::PastDest {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sec_sound(c.sector, sfx_pstop);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CEIL_CRUSH_AND_RAISE => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE => c.direction = 1,
                        CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                            self.thinkers[id].data = TData::Ceiling(c);
                            self.p_remove_active_ceiling(id);
                            return;
                        }
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.thinkers[id].data = TData::Ceiling(c);
    }

    pub fn ev_do_ceiling(&mut self, li: usize, type_: i32) -> i32 {
        let mut rtn = 0;
        if matches!(type_, CEIL_FAST_CRUSH_AND_RAISE | CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE) {
            self.p_activate_in_stasis_ceiling(li);
        }
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = 1;
            let s = &self.lv.sectors[sec];
            let mut c = Ceiling { sector: sec, crush: 0, ..Default::default() };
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
            c.tag = self.lv.sectors[sec].tag;
            c.type_ = type_;
            let id = self.p_add_thinker(TData::Ceiling(c));
            self.lv.sectors[sec].specialdata = Some(id);
            self.p_add_active_ceiling(id);
        }
        rtn
    }

    fn p_add_active_ceiling(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeceilings[i].is_none() {
                self.activeceilings[i] = Some(id);
                return;
            }
        }
    }
    fn p_remove_active_ceiling(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeceilings[i] == Some(id) {
                let TData::Ceiling(c) = self.thinkers[id].data else { unreachable!() };
                self.lv.sectors[c.sector].specialdata = None;
                self.p_remove_thinker(id);
                self.activeceilings[i] = None;
                break;
            }
        }
    }
    fn p_activate_in_stasis_ceiling(&mut self, li: usize) {
        let tag = self.lv.lines[li].tag;
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let TData::Ceiling(ref mut c) = self.thinkers[id].data {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                        self.thinkers[id].func = ThinkFn::Active;
                    }
                }
            }
        }
    }
    pub fn ev_ceiling_crush_stop(&mut self, li: usize) -> i32 {
        let tag = self.lv.lines[li].tag;
        let mut rtn = 0;
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let TData::Ceiling(ref mut c) = self.thinkers[id].data {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.direction = 0;
                        self.thinkers[id].func = ThinkFn::Null;
                        rtn = 1;
                    }
                }
            }
        }
        rtn
    }

    // ---------------- plats ----------------
    pub fn t_plat_raise(&mut self, id: usize) {
        let TData::Plat(mut p) = self.thinkers[id].data else { unreachable!() };
        match p.status {
            PS_UP => {
                let res = self.t_move_plane(p.sector, p.speed, p.high, p.crush, 0, 1);
                if (p.type_ == PLAT_RAISE_AND_CHANGE || p.type_ == PLAT_RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.sec_sound(p.sector, sfx_stnmov);
                }
                if res == MoveRes::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PS_DOWN;
                    self.sec_sound(p.sector, sfx_pstart);
                } else if res == MoveRes::PastDest {
                    p.count = p.wait;
                    p.status = PS_WAITING;
                    self.sec_sound(p.sector, sfx_pstop);
                    if matches!(p.type_, PLAT_BLAZE_DWUS | PLAT_DOWN_WAIT_UP_STAY | PLAT_RAISE_AND_CHANGE | PLAT_RAISE_TO_NEAREST_AND_CHANGE) {
                        self.thinkers[id].data = TData::Plat(p);
                        self.p_remove_active_plat(id);
                        return;
                    }
                }
            }
            PS_DOWN => {
                let res = self.t_move_plane(p.sector, p.speed, p.low, 0, 0, -1);
                if res == MoveRes::PastDest {
                    p.count = p.wait;
                    p.status = PS_WAITING;
                    self.sec_sound(p.sector, sfx_pstop);
                }
            }
            PS_WAITING => {
                p.count = p.count.wrapping_sub(1);
                if p.count == 0 {
                    p.status = if self.lv.sectors[p.sector].floorheight == p.low { PS_UP } else { PS_DOWN };
                    self.sec_sound(p.sector, sfx_pstart);
                }
            }
            _ => {}
        }
        self.thinkers[id].data = TData::Plat(p);
    }

    pub fn ev_do_plat(&mut self, li: usize, type_: i32, amount: i32) -> i32 {
        let mut rtn = 0;
        if type_ == PLAT_PERPETUAL_RAISE {
            let tag = self.lv.lines[li].tag;
            self.p_activate_in_stasis(tag);
        }
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = 1;
            let mut p = Plat { type_, sector: sec, crush: 0, tag: self.lv.lines[li].tag, ..Default::default() };
            let fh = self.lv.sectors[sec].floorheight;
            match type_ {
                PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lv.sides[self.lv.lines[li].sidenum[0] as usize].sector;
                    self.lv.sectors[sec].floorpic = self.lv.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PS_UP;
                    self.lv.sectors[sec].special = 0;
                    self.sec_sound(sec, sfx_stnmov);
                }
                PLAT_RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lv.sides[self.lv.lines[li].sidenum[0] as usize].sector;
                    self.lv.sectors[sec].floorpic = self.lv.sectors[fs].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PS_UP;
                    self.sec_sound(sec, sfx_stnmov);
                }
                PLAT_DOWN_WAIT_UP_STAY | PLAT_BLAZE_DWUS => {
                    p.speed = if type_ == PLAT_BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PS_DOWN;
                    self.sec_sound(sec, sfx_pstart);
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
                    p.status = self.p_random() & 1;
                    self.sec_sound(sec, sfx_pstart);
                }
                _ => {}
            }
            let id = self.p_add_thinker(TData::Plat(p));
            self.lv.sectors[sec].specialdata = Some(id);
            self.p_add_active_plat(id);
        }
        rtn
    }

    fn p_activate_in_stasis(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let TData::Plat(ref mut p) = self.thinkers[id].data {
                    if p.tag == tag && p.status == PS_IN_STASIS {
                        p.status = p.oldstatus;
                        self.thinkers[id].func = ThinkFn::Active;
                    }
                }
            }
        }
    }
    pub fn ev_stop_plat(&mut self, li: usize) {
        let tag = self.lv.lines[li].tag;
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let TData::Plat(ref mut p) = self.thinkers[id].data {
                    if p.status != PS_IN_STASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PS_IN_STASIS;
                        self.thinkers[id].func = ThinkFn::Null;
                    }
                }
            }
        }
    }
    fn p_add_active_plat(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeplats[i].is_none() {
                self.activeplats[i] = Some(id);
                return;
            }
        }
        panic!("P_AddActivePlat: no more plats!");
    }
    fn p_remove_active_plat(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeplats[i] == Some(id) {
                let TData::Plat(p) = self.thinkers[id].data else { unreachable!() };
                self.lv.sectors[p.sector].specialdata = None;
                self.p_remove_thinker(id);
                self.activeplats[i] = None;
                return;
            }
        }
        panic!("P_RemoveActivePlat: can't find plat!");
    }

    // ---------------- lights ----------------
    pub fn t_fire_flicker(&mut self, id: usize) {
        let TData::Fire(mut f) = self.thinkers[id].data else { unreachable!() };
        f.count -= 1;
        if f.count == 0 {
            let amount = (self.p_random() & 3) * 16;
            let s = &mut self.lv.sectors[f.sector];
            if s.lightlevel - amount < f.minlight {
                s.lightlevel = f.minlight;
            } else {
                s.lightlevel = f.maxlight - amount;
            }
            f.count = 4;
        }
        self.thinkers[id].data = TData::Fire(f);
    }
    fn p_spawn_fire_flicker(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let ll = self.lv.sectors[sec].lightlevel;
        let f = FireFlicker { sector: sec, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll) + 16, count: 4 };
        self.p_add_thinker(TData::Fire(f));
    }
    pub fn t_light_flash(&mut self, id: usize) {
        let TData::Flash(mut f) = self.thinkers[id].data else { unreachable!() };
        f.count -= 1;
        if f.count == 0 {
            if self.lv.sectors[f.sector].lightlevel == f.maxlight {
                self.lv.sectors[f.sector].lightlevel = f.minlight;
                f.count = (self.p_random() & f.mintime) + 1;
            } else {
                self.lv.sectors[f.sector].lightlevel = f.maxlight;
                f.count = (self.p_random() & f.maxtime) + 1;
            }
        }
        self.thinkers[id].data = TData::Flash(f);
    }
    fn p_spawn_light_flash(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let ll = self.lv.sectors[sec].lightlevel;
        let mut f = LightFlash { sector: sec, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll), maxtime: 64, mintime: 7, count: 0 };
        f.count = (self.p_random() & f.maxtime) + 1;
        self.p_add_thinker(TData::Flash(f));
    }
    pub fn t_strobe_flash(&mut self, id: usize) {
        let TData::Strobe(mut f) = self.thinkers[id].data else { unreachable!() };
        f.count -= 1;
        if f.count == 0 {
            let s = &mut self.lv.sectors[f.sector];
            if s.lightlevel == f.minlight {
                s.lightlevel = f.maxlight;
                f.count = f.brighttime;
            } else {
                s.lightlevel = f.minlight;
                f.count = f.darktime;
            }
        }
        self.thinkers[id].data = TData::Strobe(f);
    }
    fn p_spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let ll = self.lv.sectors[sec].lightlevel;
        let mut f = Strobe { sector: sec, darktime: fast_or_slow, brighttime: STROBEBRIGHT, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll), count: 0 };
        if f.minlight == f.maxlight {
            f.minlight = 0;
        }
        self.lv.sectors[sec].special = 0;
        f.count = if in_sync { 1 } else { (self.p_random() & 7) + 1 };
        self.p_add_thinker(TData::Strobe(f));
    }
    pub fn t_glow(&mut self, id: usize) {
        let TData::Glow(mut g) = self.thinkers[id].data else { unreachable!() };
        let s = &mut self.lv.sectors[g.sector];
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
        self.thinkers[id].data = TData::Glow(g);
    }
    fn p_spawn_glowing_light(&mut self, sec: usize) {
        let ll = self.lv.sectors[sec].lightlevel;
        let g = Glow { sector: sec, minlight: self.find_min_surrounding_light(sec, ll), maxlight: ll, direction: -1 };
        self.lv.sectors[sec].special = 0;
        self.p_add_thinker(TData::Glow(g));
    }
    fn ev_start_light_strobing(&mut self, li: usize) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_line_tag(li, secnum);
            if secnum < 0 {
                break;
            }
            if self.lv.sectors[secnum as usize].specialdata.is_some() {
                continue;
            }
            self.p_spawn_strobe_flash(secnum as usize, SLOWDARK, false);
        }
    }
    fn ev_turn_tag_lights_off(&mut self, li: usize) {
        let tag = self.lv.lines[li].tag;
        for j in 0..self.lv.sectors.len() {
            if self.lv.sectors[j].tag == tag {
                let mut min = self.lv.sectors[j].lightlevel;
                for &l in &self.lv.sectors[j].lines {
                    if let Some(o) = self.get_next_sector(l, j) {
                        if self.lv.sectors[o].lightlevel < min {
                            min = self.lv.sectors[o].lightlevel;
                        }
                    }
                }
                self.lv.sectors[j].lightlevel = min;
            }
        }
    }
    fn ev_light_turn_on(&mut self, li: usize, bright: i32) {
        let mut bright = bright;
        let tag = self.lv.lines[li].tag;
        for j in 0..self.lv.sectors.len() {
            if self.lv.sectors[j].tag == tag {
                if bright == 0 {
                    for &l in &self.lv.sectors[j].lines {
                        if let Some(o) = self.get_next_sector(l, j) {
                            if self.lv.sectors[o].lightlevel > bright {
                                bright = self.lv.sectors[o].lightlevel;
                            }
                        }
                    }
                }
                self.lv.sectors[j].lightlevel = bright;
            }
        }
    }

    // ---------------- switches ----------------
    pub fn p_change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again {
            self.lv.lines[li].special = 0;
        }
        let sn = self.lv.lines[li].sidenum[0] as usize;
        let mut sound = sfx_swtchn;
        if self.lv.lines[li].special == 11 {
            sound = sfx_swtchx;
        }
        let origin = match self.buttonlist[0].soundorg {
            Some(s) => SoundOrigin::Sector(s),
            None => SoundOrigin::None,
        };
        for i in 0..self.switchlist.len() {
            let sw = self.switchlist[i];
            let side = self.lv.sides[sn];
            let where_ = if sw == side.toptexture {
                0
            } else if sw == side.midtexture {
                1
            } else if sw == side.bottomtexture {
                2
            } else {
                continue;
            };
            self.start_sound(origin, sound);
            let other = self.switchlist[i ^ 1];
            match where_ {
                0 => self.lv.sides[sn].toptexture = other,
                1 => self.lv.sides[sn].midtexture = other,
                _ => self.lv.sides[sn].bottomtexture = other,
            }
            if use_again {
                self.p_start_button(li, where_, sw, 35);
            }
            return;
        }
    }
    fn p_start_button(&mut self, li: usize, where_: i32, texture: i32, time: i32) {
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 && self.buttonlist[i].line == Some(li) {
                return;
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer == 0 {
                self.buttonlist[i] = Button { line: Some(li), where_, btexture: texture, btimer: time, soundorg: self.lv.lines[li].frontsector };
                return;
            }
        }
        panic!("P_StartButton: no button slots left!");
    }

    // ---------------- teleport ----------------
    pub fn ev_teleport(&mut self, li: usize, side: i32, thing: usize) -> i32 {
        if self.mobjs[thing].flags & MF_MISSILE != 0 {
            return 0;
        }
        if side == 1 {
            return 0;
        }
        let tag = self.lv.lines[li].tag;
        for i in 0..self.lv.sectors.len() {
            if self.lv.sectors[i].tag != tag {
                continue;
            }
            let mut t = self.thinkers[0].next;
            while t != 0 {
                let th = self.thinkers[t];
                t = th.next;
                if th.func != ThinkFn::Active {
                    continue;
                }
                let TData::Mobj(m) = th.data else { continue };
                if self.mobjs[m].type_ != MT_TELEPORTMAN {
                    continue;
                }
                if self.mo_sector(m) != i {
                    continue;
                }
                let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
                let (mx, my, mangle) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
                if !self.p_teleport_move(thing, mx, my) {
                    return 0;
                }
                self.mobjs[thing].z = self.mobjs[thing].floorz;
                if let Some(pn) = self.mobjs[thing].player {
                    self.players[pn].viewz = self.mobjs[thing].z.wrapping_add(self.players[pn].viewheight);
                }
                let fog = self.p_spawn_mobj(oldx, oldy, oldz, MT_TFOG);
                self.start_sound_mo(fog, sfx_telept);
                let an = (mangle >> ANGLETOFINESHIFT) as usize;
                let tz = self.mobjs[thing].z;
                let fog = self.p_spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), tz, MT_TFOG);
                self.start_sound_mo(fog, sfx_telept);
                let tm = &mut self.mobjs[thing];
                if tm.player.is_some() {
                    tm.reactiontime = 18;
                }
                tm.angle = mangle;
                tm.momx = 0;
                tm.momy = 0;
                tm.momz = 0;
                return 1;
            }
        }
        0
    }

    // ---------------- line triggers ----------------
    pub fn p_cross_special_line(&mut self, li: usize, side: i32, thing: usize) {
        let special = self.lv.lines[li].special;
        if self.mobjs[thing].player.is_none() {
            let t = self.mobjs[thing].type_;
            if t == MT_ROCKET || t == MT_PLASMA || t == MT_BFG || t == MT_TROOPSHOT || t == MT_HEADSHOT || t == MT_BRUISERSHOT {
                return;
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let clear = |g: &mut Game| g.lv.lines[li].special = 0;
        match special {
            2 => {
                self.ev_do_door(li, DOOR_OPEN);
                clear(self);
            }
            3 => {
                self.ev_do_door(li, DOOR_CLOSE);
                clear(self);
            }
            4 => {
                self.ev_do_door(li, DOOR_NORMAL);
                clear(self);
            }
            5 => {
                self.ev_do_floor(li, FLOOR_RAISE);
                clear(self);
            }
            6 => {
                self.ev_do_ceiling(li, CEIL_FAST_CRUSH_AND_RAISE);
                clear(self);
            }
            8 => {
                self.ev_build_stairs(li, true);
                clear(self);
            }
            10 => {
                self.ev_do_plat(li, PLAT_DOWN_WAIT_UP_STAY, 0);
                clear(self);
            }
            12 => {
                self.ev_light_turn_on(li, 0);
                clear(self);
            }
            13 => {
                self.ev_light_turn_on(li, 255);
                clear(self);
            }
            16 => {
                self.ev_do_door(li, DOOR_CLOSE30_THEN_OPEN);
                clear(self);
            }
            17 => {
                self.ev_start_light_strobing(li);
                clear(self);
            }
            19 => {
                self.ev_do_floor(li, FLOOR_LOWER);
                clear(self);
            }
            22 => {
                self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                clear(self);
            }
            25 => {
                self.ev_do_ceiling(li, CEIL_CRUSH_AND_RAISE);
                clear(self);
            }
            30 => {
                self.ev_do_floor(li, FLOOR_RAISE_TO_TEXTURE);
                clear(self);
            }
            35 => {
                self.ev_light_turn_on(li, 35);
                clear(self);
            }
            36 => {
                self.ev_do_floor(li, FLOOR_TURBO_LOWER);
                clear(self);
            }
            37 => {
                self.ev_do_floor(li, FLOOR_LOWER_AND_CHANGE);
                clear(self);
            }
            38 => {
                self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST);
                clear(self);
            }
            39 => {
                self.ev_teleport(li, side, thing);
                clear(self);
            }
            40 => {
                self.ev_do_ceiling(li, CEIL_RAISE_TO_HIGHEST);
                self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST);
                clear(self);
            }
            44 => {
                self.ev_do_ceiling(li, CEIL_LOWER_AND_CRUSH);
                clear(self);
            }
            52 => self.g_exit_level(),
            53 => {
                self.ev_do_plat(li, PLAT_PERPETUAL_RAISE, 0);
                clear(self);
            }
            54 => {
                self.ev_stop_plat(li);
                clear(self);
            }
            56 => {
                self.ev_do_floor(li, FLOOR_RAISE_CRUSH);
                clear(self);
            }
            57 => {
                self.ev_ceiling_crush_stop(li);
                clear(self);
            }
            58 => {
                self.ev_do_floor(li, FLOOR_RAISE_24);
                clear(self);
            }
            59 => {
                self.ev_do_floor(li, FLOOR_RAISE_24_AND_CHANGE);
                clear(self);
            }
            100 => {
                self.ev_build_stairs(li, false);
                clear(self);
            }
            104 => {
                self.ev_turn_tag_lights_off(li);
                clear(self);
            }
            108 => {
                self.ev_do_door(li, DOOR_BLAZE_RAISE);
                clear(self);
            }
            109 => {
                self.ev_do_door(li, DOOR_BLAZE_OPEN);
                clear(self);
            }
            110 => {
                self.ev_do_door(li, DOOR_BLAZE_CLOSE);
                clear(self);
            }
            119 => {
                self.ev_do_floor(li, FLOOR_RAISE_TO_NEAREST);
                clear(self);
            }
            121 => {
                self.ev_do_plat(li, PLAT_BLAZE_DWUS, 0);
                clear(self);
            }
            124 => self.g_secret_exit_level(),
            125 => {
                if self.mobjs[thing].player.is_none() {
                    self.ev_teleport(li, side, thing);
                    clear(self);
                }
            }
            130 => {
                self.ev_do_floor(li, FLOOR_RAISE_TURBO);
                clear(self);
            }
            141 => {
                self.ev_do_ceiling(li, CEIL_SILENT_CRUSH_AND_RAISE);
                clear(self);
            }
            // retriggers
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
                if self.mobjs[thing].player.is_none() {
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

    pub fn p_use_special_line(&mut self, thing: usize, li: usize, side: i32) -> bool {
        let special = self.lv.lines[li].special;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mobjs[thing].player.is_none() {
            if self.lv.lines[li].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        macro_rules! sw {
            ($e:expr, $again:expr) => {
                if $e != 0 {
                    self.p_change_switch_texture(li, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => sw!(self.ev_build_stairs(li, true), false),
            9 => sw!(self.ev_do_donut(li), false),
            11 => {
                self.p_change_switch_texture(li, false);
                self.g_exit_level();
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
                self.p_change_switch_texture(li, false);
                self.g_secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(li, FLOOR_RAISE_CRUSH), false),
            101 => sw!(self.ev_do_floor(li, FLOOR_RAISE), false),
            102 => sw!(self.ev_do_floor(li, FLOOR_LOWER), false),
            103 => sw!(self.ev_do_door(li, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(li, DOOR_BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(li, DOOR_BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(li, DOOR_BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(li, PLAT_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(li, false), false),
            131 => sw!(self.ev_do_floor(li, FLOOR_RAISE_TURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, DOOR_BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(li, FLOOR_RAISE_512), false),
            // repeatable
            42 => sw!(self.ev_do_door(li, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(li, CEIL_LOWER_TO_FLOOR), true),
            45 => sw!(self.ev_do_floor(li, FLOOR_LOWER), true),
            60 => sw!(self.ev_do_floor(li, FLOOR_LOWER_TO_LOWEST), true),
            61 => sw!(self.ev_do_door(li, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(li, PLAT_DOWN_WAIT_UP_STAY, 1), true),
            63 => sw!(self.ev_do_door(li, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(li, FLOOR_RAISE), true),
            65 => sw!(self.ev_do_floor(li, FLOOR_RAISE_CRUSH), true),
            66 => sw!(self.ev_do_plat(li, PLAT_RAISE_AND_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(li, PLAT_RAISE_AND_CHANGE, 32), true),
            68 => sw!(self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(li, FLOOR_RAISE_TO_NEAREST), true),
            70 => sw!(self.ev_do_floor(li, FLOOR_TURBO_LOWER), true),
            114 => sw!(self.ev_do_door(li, DOOR_BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(li, DOOR_BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(li, DOOR_BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(li, PLAT_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(li, FLOOR_RAISE_TURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, DOOR_BLAZE_OPEN, thing), true),
            138 => {
                self.ev_light_turn_on(li, 255);
                self.p_change_switch_texture(li, true);
            }
            139 => {
                self.ev_light_turn_on(li, 35);
                self.p_change_switch_texture(li, true);
            }
            _ => {}
        }
        true
    }

    pub fn p_shoot_special_line(&mut self, thing: usize, li: usize) {
        let special = self.lv.lines[li].special;
        if self.mobjs[thing].player.is_none() && special != 46 {
            return;
        }
        match special {
            24 => {
                self.ev_do_floor(li, FLOOR_RAISE);
                self.p_change_switch_texture(li, false);
            }
            46 => {
                self.ev_do_door(li, DOOR_OPEN);
                self.p_change_switch_texture(li, true);
            }
            47 => {
                self.ev_do_plat(li, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                self.p_change_switch_texture(li, false);
            }
            _ => {}
        }
    }

    // ---------------- sector specials ----------------
    pub fn p_player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.mo_sector(mo);
        if self.mobjs[mo].z != self.lv.sectors[sec].floorheight {
            return;
        }
        let ironfeet = self.players[pn].powers[PW_IRONFEET] != 0;
        match self.lv.sectors[sec].special {
            5 => {
                if !ironfeet && self.leveltime & 0x1f == 0 {
                    self.p_damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if !ironfeet && self.leveltime & 0x1f == 0 {
                    self.p_damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if (!ironfeet || self.p_random() < 5) && self.leveltime & 0x1f == 0 {
                    self.p_damage_mobj(mo, None, None, 20);
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.lv.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.p_damage_mobj(mo, None, None, 20);
                }
                if self.players[pn].health <= 10 {
                    self.g_exit_level();
                }
            }
            s => panic!("P_PlayerInSpecialSector: unknown special {}", s),
        }
    }

    pub fn p_spawn_specials(&mut self) {
        self.level_timer = false;
        for i in 0..self.lv.sectors.len() {
            let sp = self.lv.sectors[i].special;
            if sp == 0 {
                continue;
            }
            match sp {
                1 => self.p_spawn_light_flash(i),
                2 => self.p_spawn_strobe_flash(i, FASTDARK, false),
                3 => self.p_spawn_strobe_flash(i, SLOWDARK, false),
                4 => {
                    self.p_spawn_strobe_flash(i, FASTDARK, false);
                    self.lv.sectors[i].special = 4;
                }
                8 => self.p_spawn_glowing_light(i),
                9 => self.totalsecret += 1,
                10 => self.p_spawn_door_close_in_30(i),
                12 => self.p_spawn_strobe_flash(i, SLOWDARK, true),
                13 => self.p_spawn_strobe_flash(i, FASTDARK, true),
                14 => self.p_spawn_door_raise_in_5_mins(i),
                17 => self.p_spawn_fire_flicker(i),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.lv.lines.len() {
            if self.lv.lines[i].special == 48 {
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    pub fn p_update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.g_exit_level();
            }
        }
        for a in 0..self.anims.len() {
            let anim = self.anims[a];
            for i in anim.basepic..anim.basepic + anim.numpics {
                let pic = anim.basepic + ((self.leveltime / anim.speed + i) % anim.numpics);
                if anim.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.lv.lines[li].special == 48 {
                let s = self.lv.lines[li].sidenum[0] as usize;
                self.lv.sides[s].textureoffset = self.lv.sides[s].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let li = b.line.unwrap();
                    let s = self.lv.lines[li].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.lv.sides[s].toptexture = b.btexture,
                        1 => self.lv.sides[s].midtexture = b.btexture,
                        _ => self.lv.sides[s].bottomtexture = b.btexture,
                    }
                    let origin = match b.soundorg {
                        Some(sec) => SoundOrigin::Sector(sec),
                        None => SoundOrigin::None,
                    };
                    // Reference behaviour (CHANGELOG #16): the button-return sound is never
                    // audible and consumes no M_Random, as if S_AdjustSoundParams rejected it.
                    let _ = origin;
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }
}
