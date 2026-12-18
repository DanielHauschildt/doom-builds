// Sectors and specials (chapter 08).
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::tables::{mf, mt, sfx, ANIMATIONS, SWITCHES};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

// door types
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30_OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE_IN_5: i32 = 4;
pub const DOOR_BLAZE_RAISE: i32 = 5;
pub const DOOR_BLAZE_OPEN: i32 = 6;
pub const DOOR_BLAZE_CLOSE: i32 = 7;

// floor types
pub const FLOOR_LOWER: i32 = 0;
pub const FLOOR_LOWER_LOWEST: i32 = 1;
pub const FLOOR_TURBO_LOWER: i32 = 2;
pub const FLOOR_RAISE: i32 = 3;
pub const FLOOR_RAISE_NEAREST: i32 = 4;
pub const FLOOR_RAISE_TEXTURE: i32 = 5;
pub const FLOOR_LOWER_CHANGE: i32 = 6;
pub const FLOOR_RAISE24: i32 = 7;
pub const FLOOR_RAISE24_CHANGE: i32 = 8;
pub const FLOOR_RAISE_CRUSH: i32 = 9;
pub const FLOOR_RAISE_TURBO: i32 = 10;
pub const FLOOR_DONUT_RAISE: i32 = 11;
pub const FLOOR_RAISE512: i32 = 12;

// ceiling types
pub const CEIL_LOWER_FLOOR: i32 = 0;
pub const CEIL_RAISE_HIGHEST: i32 = 1;
pub const CEIL_LOWER_CRUSH: i32 = 2;
pub const CEIL_CRUSH_RAISE: i32 = 3;
pub const CEIL_FAST_CRUSH_RAISE: i32 = 4;
pub const CEIL_SILENT_CRUSH_RAISE: i32 = 5;

// plat types
pub const PLAT_PERPETUAL: i32 = 0;
pub const PLAT_DWUS: i32 = 1;
pub const PLAT_RAISE_CHANGE: i32 = 2;
pub const PLAT_RAISE_NEAREST_CHANGE: i32 = 3;
pub const PLAT_BLAZE_DWUS: i32 = 4;

const PS_UP: i32 = 0;
const PS_DOWN: i32 = 1;
const PS_WAITING: i32 = 2;
const PS_STASIS: i32 = 3;

const VDOORSPEED: Fixed = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;
const BUTTONTIME: i32 = 35;
const GLOWSPEED: i32 = 8;
const STROBEBRIGHT: i32 = 5;
const FASTDARK: i32 = 15;
const SLOWDARK: i32 = 35;

impl Game {
    // ---------------- thinkers ----------------

    pub fn remove_thinker(&mut self, t: u32) {
        self.thinkers[t as usize].removed = true;
        self.thinkers_dirty = true;
    }

    /// Run all thinkers in order of creation (chapter 04).
    pub fn run_thinkers(&mut self) {
        let _prof = crate::prof::Scope::new(0);
        let mut i = 0;
        while i < self.thinkers.len() {
            let t = self.thinkers[i];
            if !t.removed {
                match t.kind {
                    ThinkerKind::Mobj => {
                        if !self.mobjs[t.idx as usize].removed {
                            self.mobj_thinker(t.idx);
                        }
                    }
                    ThinkerKind::Ceiling => self.t_move_ceiling(t.idx as usize),
                    ThinkerKind::Door => self.t_vertical_door(t.idx as usize),
                    ThinkerKind::Floor => self.t_move_floor(t.idx as usize),
                    ThinkerKind::Plat => self.t_plat_raise(t.idx as usize),
                    ThinkerKind::Flash => self.t_light_flash(t.idx as usize),
                    ThinkerKind::Strobe => self.t_strobe_flash(t.idx as usize),
                    ThinkerKind::Glow => self.t_glow(t.idx as usize),
                    ThinkerKind::Fire => self.t_fire_flicker(t.idx as usize),
                }
            }
            i += 1;
        }
        if self.thinkers_dirty {
            self.thinkers_dirty = false;
            self.compact_thinkers();
        }
    }

    /// Drop removed thinkers, keeping the order.
    pub fn compact_thinkers(&mut self) {
        let _prof = crate::prof::Scope::new(12);
        let mut j = 0usize;
        for i in 0..self.thinkers.len() {
            let t = self.thinkers[i];
            let removed = t.removed || (t.kind == ThinkerKind::Mobj && self.mobjs[t.idx as usize].removed);
            if removed {
                continue;
            }
            self.thinkers[j] = t;
            let nj = j as u32;
            match t.kind {
                ThinkerKind::Ceiling => self.ceilings[t.idx as usize].thinker = nj,
                ThinkerKind::Door => self.doors[t.idx as usize].thinker = nj,
                ThinkerKind::Floor => self.floors[t.idx as usize].thinker = nj,
                ThinkerKind::Plat => self.plats[t.idx as usize].thinker = nj,
                _ => {}
            }
            j += 1;
        }
        self.thinkers.truncate(j);
    }

    // ---------------- neighbors (§0.2) ----------------

    #[inline]
    fn next_sector(&self, l: usize, sec: usize) -> Option<usize> {
        let line = &self.lines[l];
        if line.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if line.frontsector == sec {
            return line.backsector;
        }
        Some(line.frontsector)
    }

    fn lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.sectors[sec].floorheight;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].floorheight < floor {
                    floor = self.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    fn highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].floorheight > floor {
                    floor = self.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    fn next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut limit = current;
        let mut n = 0;
        let mut min: Option<Fixed> = None;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.next_sector(self.sector_line(sec, i), sec) {
                let f = self.sectors[o].floorheight;
                if f > limit {
                    n += 1;
                    if n == 23 {
                        crate::fatal("Sector with more than 22 adjoining sectors");
                    }
                    if n == 22 {
                        limit = f;
                    }
                    min = Some(match min {
                        Some(m) if m <= f => m,
                        _ => f,
                    });
                }
            }
        }
        min.unwrap_or(current)
    }

    fn lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].ceilingheight < height {
                    height = self.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    fn highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].ceilingheight > height {
                    height = self.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    fn min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].lightlevel < min {
                    min = self.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    /// Tagged sectors after `start` (exclusive, -1 for all).
    fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.numsectors {
            if self.sectors[i].tag == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    // ---------------- moving planes (§5.1) ----------------

    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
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
                    return MoveResult::PastDest;
                } else {
                    self.sectors[sec].floorheight = cur.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].floorheight = cur;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if cur.wrapping_add(speed) > dest {
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].floorheight = cur;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.sectors[sec].floorheight = cur.wrapping_add(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.sectors[sec].floorheight = cur;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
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
                    return MoveResult::PastDest;
                } else {
                    self.sectors[sec].ceilingheight = cur.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveResult::Crushed;
                        }
                        self.sectors[sec].ceilingheight = cur;
                        self.change_sector(sec, crunch);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if cur.wrapping_add(speed) > dest {
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.sectors[sec].ceilingheight = cur;
                        self.change_sector(sec, crunch);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.sectors[sec].ceilingheight = cur.wrapping_add(speed);
                    self.change_sector(sec, crunch);
                }
            }
        }
        MoveResult::Ok
    }

    fn sec_sound(&mut self, sec: usize, s: i32) {
        self.start_sound(SoundOrigin::Sector(sec), s);
    }

    // ---------------- doors (§5) ----------------

    fn new_door(&mut self, sec: usize, type_: i32) -> usize {
        let idx = self.doors.len();
        let t = self.add_thinker(ThinkerKind::Door, idx as u32);
        self.doors.push(Door {
            type_,
            sector: sec,
            topheight: 0,
            speed: VDOORSPEED,
            direction: 0,
            topwait: 0,
            topcountdown: 0,
            thinker: t,
        });
        self.sectors[sec].specialdata = MoverRef::Door(idx as u32);
        idx
    }

    fn end_door(&mut self, d: usize) {
        let sec = self.doors[d].sector;
        self.sectors[sec].specialdata = MoverRef::None;
        let t = self.doors[d].thinker;
        self.remove_thinker(t);
    }

    fn t_vertical_door(&mut self, d: usize) {
        let door = self.doors[d];
        let sec = door.sector;
        match door.direction {
            0 => {
                self.doors[d].topcountdown -= 1;
                if self.doors[d].topcountdown == 0 {
                    match door.type_ {
                        DOOR_BLAZE_RAISE => {
                            self.doors[d].direction = -1;
                            self.sec_sound(sec, sfx::BDCLS);
                        }
                        DOOR_NORMAL => {
                            self.doors[d].direction = -1;
                            self.sec_sound(sec, sfx::DORCLS);
                        }
                        DOOR_CLOSE30_OPEN => {
                            self.doors[d].direction = 1;
                            self.sec_sound(sec, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                self.doors[d].topcountdown -= 1;
                if self.doors[d].topcountdown == 0 && door.type_ == DOOR_RAISE_IN_5 {
                    self.doors[d].direction = 1;
                    self.doors[d].type_ = DOOR_NORMAL;
                    self.sec_sound(sec, sfx::DOROPN);
                }
            }
            -1 => {
                let floor = self.sectors[sec].floorheight;
                let res = self.move_plane(sec, door.speed, floor, 0, true, -1);
                if res == MoveResult::PastDest {
                    match door.type_ {
                        DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE => {
                            self.end_door(d);
                            self.sec_sound(sec, sfx::BDCLS);
                        }
                        DOOR_NORMAL | DOOR_CLOSE => self.end_door(d),
                        DOOR_CLOSE30_OPEN => {
                            self.doors[d].direction = 0;
                            self.doors[d].topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match door.type_ {
                        DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                        _ => {
                            self.doors[d].direction = 1;
                            self.sec_sound(sec, sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, door.speed, door.topheight, 0, true, 1);
                if res == MoveResult::PastDest {
                    match door.type_ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => {
                            self.doors[d].direction = 0;
                            self.doors[d].topcountdown = self.doors[d].topwait;
                        }
                        DOOR_CLOSE30_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => self.end_door(d),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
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
            if self.sectors[sec].specialdata != MoverRef::None {
                continue;
            }
            rtn = true;
            let d = self.new_door(sec, type_);
            self.doors[d].topwait = VDOORWAIT;
            let ceil = self.sectors[sec].ceilingheight;
            match type_ {
                DOOR_BLAZE_CLOSE => {
                    self.doors[d].topheight = self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.doors[d].direction = -1;
                    self.doors[d].speed = VDOORSPEED * 4;
                    self.sec_sound(sec, sfx::BDCLS);
                }
                DOOR_CLOSE => {
                    self.doors[d].topheight = self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.doors[d].direction = -1;
                    self.sec_sound(sec, sfx::DORCLS);
                }
                DOOR_CLOSE30_OPEN => {
                    self.doors[d].topheight = ceil;
                    self.doors[d].direction = -1;
                    self.sec_sound(sec, sfx::DORCLS);
                }
                DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                    self.doors[d].direction = 1;
                    let th = self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.doors[d].topheight = th;
                    self.doors[d].speed = VDOORSPEED * 4;
                    if th != ceil {
                        self.sec_sound(sec, sfx::BDOPN);
                    }
                }
                DOOR_NORMAL | DOOR_OPEN => {
                    self.doors[d].direction = 1;
                    let th = self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    self.doors[d].topheight = th;
                    if th != ceil {
                        self.sec_sound(sec, sfx::DOROPN);
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    fn ev_do_door(&mut self, line: usize, type_: i32) -> bool {
        let tag = self.lines[line].tag;
        self.ev_do_door_tag(tag, type_)
    }

    fn has_key(&self, p: usize, card: usize, skull: usize) -> bool {
        self.players[p].cards[card] || self.players[p].cards[skull]
    }

    fn key_fail(&mut self, p: usize, msg: &str) {
        let t = self.texts.get(msg).to_string();
        self.players[p].message = Some(t);
        self.start_sound(SoundOrigin::None, sfx::OOF);
    }

    fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: MobjId) -> bool {
        let p = self.mo(thing).player;
        if p < 0 {
            return false;
        }
        let p = p as usize;
        match self.lines[line].special {
            99 | 133 => {
                if !self.has_key(p, 0, 3) {
                    self.key_fail(p, "PD_BLUEO");
                    return false;
                }
            }
            134 | 135 => {
                if !self.has_key(p, 2, 5) {
                    self.key_fail(p, "PD_REDO");
                    return false;
                }
            }
            136 | 137 => {
                if !self.has_key(p, 1, 4) {
                    self.key_fail(p, "PD_YELLOWO");
                    return false;
                }
            }
            _ => {}
        }
        self.ev_do_door(line, type_)
    }

    fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let pl = self.mo(thing).player;
        let special = self.lines[line].special;
        match special {
            26 | 32 | 27 | 34 | 28 | 33 => {
                if pl < 0 {
                    return;
                }
                let p = pl as usize;
                let (card, skull, msg) = match special {
                    26 | 32 => (0, 3, "PD_BLUEK"),
                    27 | 34 => (1, 4, "PD_YELLOWK"),
                    _ => (2, 5, "PD_REDK"),
                };
                if !self.has_key(p, card, skull) {
                    self.key_fail(p, msg);
                    return;
                }
            }
            _ => {}
        }
        if self.lines[line].sidenum[1] == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.sides[self.lines[line].sidenum[1] as usize].sector;
        let sd = self.sectors[sec].specialdata;
        if sd != MoverRef::None {
            if let 1 | 26 | 27 | 28 | 117 = special {
                let is_player = pl >= 0;
                let change = |v: i32| -> Option<i32> {
                    if v == -1 {
                        Some(1)
                    } else if is_player {
                        Some(-1)
                    } else {
                        None
                    }
                };
                match sd {
                    MoverRef::Door(d) => {
                        if let Some(v) = change(self.doors[d as usize].direction) {
                            self.doors[d as usize].direction = v;
                        }
                    }
                    MoverRef::Plat(p) => {
                        if let Some(v) = change(self.plats[p as usize].wait) {
                            self.plats[p as usize].wait = v;
                        }
                    }
                    MoverRef::Ceiling(c) => {
                        if let Some(v) = change(self.ceilings[c as usize].speed) {
                            self.ceilings[c as usize].speed = v;
                        }
                    }
                    MoverRef::Floor(f) => {
                        if let Some(v) = change(self.floors[f as usize].newspecial) {
                            self.floors[f as usize].newspecial = v;
                        }
                    }
                    MoverRef::None => {}
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sec_sound(sec, sfx::BDOPN),
            _ => self.sec_sound(sec, sfx::DOROPN),
        }
        let d = self.new_door(sec, DOOR_NORMAL);
        self.doors[d].direction = 1;
        self.doors[d].topwait = VDOORWAIT;
        match special {
            1 | 26 | 27 | 28 => self.doors[d].type_ = DOOR_NORMAL,
            31 | 32 | 33 | 34 => {
                self.doors[d].type_ = DOOR_OPEN;
                self.lines[line].special = 0;
            }
            117 => {
                self.doors[d].type_ = DOOR_BLAZE_RAISE;
                self.doors[d].speed = VDOORSPEED * 4;
            }
            118 => {
                self.doors[d].type_ = DOOR_BLAZE_OPEN;
                self.lines[line].special = 0;
                self.doors[d].speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        self.doors[d].topheight = self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
    }

    fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = self.new_door(sec, DOOR_NORMAL);
        self.sectors[sec].special = 0;
        self.doors[d].direction = 0;
        self.doors[d].topcountdown = 30 * 35;
    }

    fn spawn_door_raise_in_5(&mut self, sec: usize) {
        let d = self.new_door(sec, DOOR_RAISE_IN_5);
        self.sectors[sec].special = 0;
        self.doors[d].direction = 2;
        self.doors[d].topheight = self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        self.doors[d].topwait = VDOORWAIT;
        self.doors[d].topcountdown = 5 * 60 * 35;
    }

    // ---------------- floors (§6) ----------------

    fn new_floor(&mut self, sec: usize, type_: i32) -> usize {
        let idx = self.floors.len();
        let t = self.add_thinker(ThinkerKind::Floor, idx as u32);
        self.floors.push(Floor {
            type_,
            crush: 0,
            sector: sec,
            direction: 0,
            newspecial: 0,
            texture: 0,
            floordestheight: 0,
            speed: 0,
            thinker: t,
        });
        self.sectors[sec].specialdata = MoverRef::Floor(idx as u32);
        idx
    }

    fn t_move_floor(&mut self, f: usize) {
        let fl = self.floors[f];
        let sec = fl.sector;
        let res = self.move_plane(sec, fl.speed, fl.floordestheight, fl.crush, false, fl.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(sec, sfx::STNMOV);
        }
        if res == MoveResult::PastDest {
            let fl = self.floors[f];
            self.sectors[sec].specialdata = MoverRef::None;
            if (fl.direction == 1 && fl.type_ == FLOOR_DONUT_RAISE) || (fl.direction == -1 && fl.type_ == FLOOR_LOWER_CHANGE) {
                self.sectors[sec].special = fl.newspecial;
                self.sectors[sec].floorpic = fl.texture;
            }
            self.remove_thinker(fl.thinker);
            self.sec_sound(sec, sfx::PSTOP);
        }
    }

    fn texture_height(&self, t: i32) -> Fixed {
        let tex = &self.assets.textures;
        if t >= 0 && (t as usize) < tex.len() { tex[t as usize].height << FRACBITS } else { 0 }
    }

    /// Line of the concatenated sector lists, by position from `sec`'s start.
    fn sector_line_flat(&self, sec: usize, i: usize) -> Option<usize> {
        let k = self.sectors[sec].lines_start + i;
        self.sector_lines.get(k).copied()
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, type_: i32) -> bool {
        self.ev_do_floor_impl(tag, None, type_)
    }

    fn ev_do_floor(&mut self, line: usize, type_: i32) -> bool {
        let tag = self.lines[line].tag;
        self.ev_do_floor_impl(tag, Some(line), type_)
    }

    fn ev_do_floor_impl(&mut self, tag: i32, line: Option<usize>, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata != MoverRef::None {
                continue;
            }
            rtn = true;
            let f = self.new_floor(sec, type_);
            let s = self.sectors[sec].clone();
            let fl_ = &mut self.floors[f];
            let _ = fl_;
            match type_ {
                FLOOR_LOWER => {
                    let d = self.highest_floor_surrounding(sec);
                    let fl = &mut self.floors[f];
                    fl.direction = -1;
                    fl.speed = FLOORSPEED;
                    fl.floordestheight = d;
                }
                FLOOR_LOWER_LOWEST => {
                    let d = self.lowest_floor_surrounding(sec);
                    let fl = &mut self.floors[f];
                    fl.direction = -1;
                    fl.speed = FLOORSPEED;
                    fl.floordestheight = d;
                }
                FLOOR_TURBO_LOWER => {
                    let mut d = self.highest_floor_surrounding(sec);
                    if d != s.floorheight {
                        d = d.wrapping_add(8 * FRACUNIT);
                    }
                    let fl = &mut self.floors[f];
                    fl.direction = -1;
                    fl.speed = FLOORSPEED * 4;
                    fl.floordestheight = d;
                }
                FLOOR_RAISE_CRUSH | FLOOR_RAISE => {
                    let mut d = self.lowest_ceiling_surrounding(sec);
                    if d > s.ceilingheight {
                        d = s.ceilingheight;
                    }
                    if type_ == FLOOR_RAISE_CRUSH {
                        d = d.wrapping_sub(8 * FRACUNIT);
                    }
                    let fl = &mut self.floors[f];
                    if type_ == FLOOR_RAISE_CRUSH {
                        fl.crush = 1;
                    }
                    fl.direction = 1;
                    fl.speed = FLOORSPEED;
                    fl.floordestheight = d;
                }
                FLOOR_RAISE_TURBO | FLOOR_RAISE_NEAREST => {
                    let d = self.next_highest_floor(sec, s.floorheight);
                    let fl = &mut self.floors[f];
                    fl.direction = 1;
                    fl.speed = if type_ == FLOOR_RAISE_TURBO { FLOORSPEED * 4 } else { FLOORSPEED };
                    fl.floordestheight = d;
                }
                FLOOR_RAISE24 | FLOOR_RAISE512 | FLOOR_RAISE24_CHANGE => {
                    let amount = if type_ == FLOOR_RAISE512 { 512 } else { 24 };
                    let fl = &mut self.floors[f];
                    fl.direction = 1;
                    fl.speed = FLOORSPEED;
                    fl.floordestheight = s.floorheight.wrapping_add(amount * FRACUNIT);
                    if type_ == FLOOR_RAISE24_CHANGE {
                        if let Some(l) = line {
                            let front = self.lines[l].frontsector;
                            self.sectors[sec].floorpic = self.sectors[front].floorpic;
                            self.sectors[sec].special = self.sectors[front].special;
                        }
                    }
                }
                FLOOR_RAISE_TEXTURE => {
                    let mut minsize = i32::MAX;
                    for i in 0..s.linecount {
                        let l = self.sector_line(sec, i);
                        if self.lines[l].flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                let sn = self.lines[l].sidenum[side];
                                if sn < 0 {
                                    continue;
                                }
                                let bt = self.sides[sn as usize].bottomtexture;
                                if bt >= 0 {
                                    let h = self.texture_height(bt);
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    let fl = &mut self.floors[f];
                    fl.direction = 1;
                    fl.speed = FLOORSPEED;
                    fl.floordestheight = s.floorheight.wrapping_add(minsize);
                }
                FLOOR_LOWER_CHANGE => {
                    let d = self.lowest_floor_surrounding(sec);
                    {
                        let fl = &mut self.floors[f];
                        fl.direction = -1;
                        fl.speed = FLOORSPEED;
                        fl.floordestheight = d;
                        fl.texture = s.floorpic;
                    }
                    let mut count_sec = sec;
                    let mut i = 0usize;
                    while i < self.sectors[count_sec].linecount {
                        let Some(l) = self.sector_line_flat(sec, i) else { break };
                        if self.lines[l].flags & ML_TWOSIDED != 0 {
                            let s0 = self.lines[l].sidenum[0];
                            let s1 = self.lines[l].sidenum[1];
                            let side0sec = if s0 >= 0 { self.sides[s0 as usize].sector } else { usize::MAX };
                            let other = if side0sec == sec {
                                if s1 >= 0 { self.sides[s1 as usize].sector } else { usize::MAX }
                            } else {
                                side0sec
                            };
                            if other != usize::MAX {
                                count_sec = other;
                                if self.sectors[other].floorheight == d {
                                    let fl = &mut self.floors[f];
                                    fl.texture = self.sectors[other].floorpic;
                                    fl.newspecial = self.sectors[other].special;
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

    fn ev_build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.lines[line].tag;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum: i32 = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.sectors[sec].specialdata != MoverRef::None {
                continue;
            }
            rtn = true;
            let f = self.new_floor(sec, FLOOR_LOWER);
            let mut height = self.sectors[sec].floorheight.wrapping_add(stairsize);
            {
                let fl = &mut self.floors[f];
                fl.direction = 1;
                fl.speed = speed;
                fl.floordestheight = height;
                fl.crush = 10;
            }
            let texture = self.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.sectors[sec].linecount {
                    let l = self.sector_line(sec, i);
                    if self.lines[l].flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if self.lines[l].frontsector != secnum as usize {
                        continue;
                    }
                    let Some(tsec) = self.lines[l].backsector else { continue };
                    if self.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec].specialdata != MoverRef::None {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = self.new_floor(sec, FLOOR_LOWER);
                    let fl = &mut self.floors[f];
                    fl.direction = 1;
                    fl.speed = speed;
                    fl.floordestheight = height;
                    fl.crush = 10;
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

    fn ev_do_donut(&mut self, line: usize) -> bool {
        let tag = self.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.sectors[s1].specialdata != MoverRef::None {
                continue;
            }
            rtn = true;
            if self.sectors[s1].linecount == 0 {
                break;
            }
            let l0 = self.sector_line(s1, 0);
            let Some(s2) = self.next_sector(l0, s1) else { break };
            for i in 0..self.sectors[s2].linecount {
                let l = self.sector_line(s2, i);
                let back = self.lines[l].backsector;
                if back == Some(s1) {
                    continue;
                }
                let (dest, pic) = match back {
                    Some(s3) => (self.sectors[s3].floorheight, self.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = self.new_floor(s2, FLOOR_DONUT_RAISE);
                {
                    let fl = &mut self.floors[f];
                    fl.direction = 1;
                    fl.speed = FLOORSPEED / 2;
                    fl.texture = pic;
                    fl.newspecial = 0;
                    fl.floordestheight = dest;
                }
                let f = self.new_floor(s1, FLOOR_LOWER);
                let fl = &mut self.floors[f];
                fl.direction = -1;
                fl.speed = FLOORSPEED / 2;
                fl.floordestheight = dest;
                break;
            }
        }
        rtn
    }

    // ---------------- ceilings (§7) ----------------

    fn t_move_ceiling(&mut self, c: usize) {
        let ce = self.ceilings[c];
        let sec = ce.sector;
        match ce.direction {
            1 => {
                let res = self.move_plane(sec, ce.speed, ce.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && ce.type_ != CEIL_SILENT_CRUSH_RAISE {
                    self.sec_sound(sec, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match ce.type_ {
                        CEIL_RAISE_HIGHEST => self.remove_active_ceiling(c),
                        CEIL_SILENT_CRUSH_RAISE => {
                            self.sec_sound(sec, sfx::PSTOP);
                            self.ceilings[c].direction = -1;
                        }
                        CEIL_FAST_CRUSH_RAISE | CEIL_CRUSH_RAISE => self.ceilings[c].direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, ce.speed, ce.bottomheight, ce.crush as i32, true, -1);
                if self.leveltime & 7 == 0 && ce.type_ != CEIL_SILENT_CRUSH_RAISE {
                    self.sec_sound(sec, sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match ce.type_ {
                        CEIL_SILENT_CRUSH_RAISE => {
                            self.sec_sound(sec, sfx::PSTOP);
                            self.ceilings[c].speed = CEILSPEED;
                            self.ceilings[c].direction = 1;
                        }
                        CEIL_CRUSH_RAISE => {
                            self.ceilings[c].speed = CEILSPEED;
                            self.ceilings[c].direction = 1;
                        }
                        CEIL_FAST_CRUSH_RAISE => self.ceilings[c].direction = 1,
                        CEIL_LOWER_CRUSH | CEIL_LOWER_FLOOR => self.remove_active_ceiling(c),
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match ce.type_ {
                        CEIL_SILENT_CRUSH_RAISE | CEIL_CRUSH_RAISE | CEIL_LOWER_CRUSH => {
                            self.ceilings[c].speed = CEILSPEED / 8;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_ceiling(&mut self, c: usize) {
        for i in 0..30 {
            if self.activeceilings[i] == c as i32 {
                let sec = self.ceilings[c].sector;
                self.sectors[sec].specialdata = MoverRef::None;
                let t = self.ceilings[c].thinker;
                self.remove_thinker(t);
                self.activeceilings[i] = -1;
                break;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            let c = self.activeceilings[i];
            if c >= 0 {
                let ce = &mut self.ceilings[c as usize];
                if ce.tag == tag && ce.direction == 0 {
                    ce.direction = ce.olddirection;
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.lines[line].tag;
        let mut rtn = false;
        for i in 0..30 {
            let c = self.activeceilings[i];
            if c >= 0 {
                let ce = &mut self.ceilings[c as usize];
                if ce.tag == tag && ce.direction != 0 {
                    ce.olddirection = ce.direction;
                    ce.direction = 0;
                    rtn = true;
                }
            }
        }
        rtn
    }

    fn ev_do_ceiling(&mut self, line: usize, type_: i32) -> bool {
        let tag = self.lines[line].tag;
        if matches!(type_, CEIL_FAST_CRUSH_RAISE | CEIL_SILENT_CRUSH_RAISE | CEIL_CRUSH_RAISE) {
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
            if self.sectors[sec].specialdata != MoverRef::None {
                continue;
            }
            rtn = true;
            let idx = self.ceilings.len();
            let t = self.add_thinker(ThinkerKind::Ceiling, idx as u32);
            let s = &self.sectors[sec];
            let mut ce = Ceiling {
                type_,
                sector: sec,
                bottomheight: 0,
                topheight: 0,
                speed: 0,
                crush: false,
                direction: 0,
                tag: s.tag,
                olddirection: 0,
                thinker: t,
                listed: -1,
            };
            match type_ {
                CEIL_FAST_CRUSH_RAISE => {
                    ce.crush = true;
                    ce.topheight = s.ceilingheight;
                    ce.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    ce.direction = -1;
                    ce.speed = CEILSPEED * 2;
                }
                CEIL_SILENT_CRUSH_RAISE | CEIL_CRUSH_RAISE | CEIL_LOWER_CRUSH | CEIL_LOWER_FLOOR => {
                    if type_ == CEIL_SILENT_CRUSH_RAISE || type_ == CEIL_CRUSH_RAISE {
                        ce.crush = true;
                        ce.topheight = s.ceilingheight;
                    }
                    ce.bottomheight = s.floorheight;
                    if type_ != CEIL_LOWER_FLOOR {
                        ce.bottomheight = ce.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    ce.direction = -1;
                    ce.speed = CEILSPEED;
                }
                CEIL_RAISE_HIGHEST => {
                    ce.topheight = self.highest_ceiling_surrounding(sec);
                    ce.direction = 1;
                    ce.speed = CEILSPEED;
                }
                _ => {}
            }
            self.ceilings.push(ce);
            self.sectors[sec].specialdata = MoverRef::Ceiling(idx as u32);
            for i in 0..30 {
                if self.activeceilings[i] < 0 {
                    self.activeceilings[i] = idx as i32;
                    self.ceilings[idx].listed = i as i32;
                    break;
                }
            }
        }
        rtn
    }

    // ---------------- lifts (§8) ----------------

    fn t_plat_raise(&mut self, p: usize) {
        let pl = self.plats[p];
        let sec = pl.sector;
        match pl.status {
            PS_UP => {
                let res = self.move_plane(sec, pl.speed, pl.high, pl.crush as i32, false, 1);
                if (pl.type_ == PLAT_RAISE_CHANGE || pl.type_ == PLAT_RAISE_NEAREST_CHANGE) && self.leveltime & 7 == 0 {
                    self.sec_sound(sec, sfx::STNMOV);
                }
                if res == MoveResult::Crushed && !pl.crush {
                    self.plats[p].count = pl.wait;
                    self.plats[p].status = PS_DOWN;
                    self.sec_sound(sec, sfx::PSTART);
                } else if res == MoveResult::PastDest {
                    self.plats[p].count = pl.wait;
                    self.plats[p].status = PS_WAITING;
                    self.sec_sound(sec, sfx::PSTOP);
                    match pl.type_ {
                        PLAT_BLAZE_DWUS | PLAT_DWUS | PLAT_RAISE_CHANGE | PLAT_RAISE_NEAREST_CHANGE => {
                            self.remove_active_plat(p)
                        }
                        _ => {}
                    }
                }
            }
            PS_DOWN => {
                let res = self.move_plane(sec, pl.speed, pl.low, 0, false, -1);
                if res == MoveResult::PastDest {
                    self.plats[p].count = pl.wait;
                    self.plats[p].status = PS_WAITING;
                    self.sec_sound(sec, sfx::PSTOP);
                }
            }
            PS_WAITING => {
                self.plats[p].count -= 1;
                if self.plats[p].count == 0 {
                    if self.sectors[sec].floorheight == pl.low {
                        self.plats[p].status = PS_UP;
                    } else {
                        self.plats[p].status = PS_DOWN;
                    }
                    self.sec_sound(sec, sfx::PSTART);
                }
            }
            _ => {}
        }
    }

    fn remove_active_plat(&mut self, p: usize) {
        for i in 0..30 {
            if self.activeplats[i] == p as i32 {
                let sec = self.plats[p].sector;
                self.sectors[sec].specialdata = MoverRef::None;
                let t = self.plats[p].thinker;
                self.remove_thinker(t);
                self.activeplats[i] = -1;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..30 {
            let p = self.activeplats[i];
            if p >= 0 {
                let pl = &mut self.plats[p as usize];
                if pl.tag == tag && pl.status == PS_STASIS {
                    pl.status = pl.oldstatus;
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.lines[line].tag;
        for i in 0..30 {
            let p = self.activeplats[i];
            if p >= 0 {
                let pl = &mut self.plats[p as usize];
                if pl.status != PS_STASIS && pl.tag == tag {
                    pl.oldstatus = pl.status;
                    pl.status = PS_STASIS;
                }
            }
        }
    }

    fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.lines[line].tag;
        if type_ == PLAT_PERPETUAL {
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
            if self.sectors[sec].specialdata != MoverRef::None {
                continue;
            }
            rtn = true;
            let idx = self.plats.len();
            let t = self.add_thinker(ThinkerKind::Plat, idx as u32);
            let mut pl = Plat {
                sector: sec,
                speed: 0,
                low: 0,
                high: 0,
                wait: 0,
                count: 0,
                status: 0,
                oldstatus: 0,
                crush: false,
                tag,
                type_,
                thinker: t,
                listed: -1,
            };
            self.sectors[sec].specialdata = MoverRef::Plat(idx as u32);
            let floorh = self.sectors[sec].floorheight;
            let s0 = self.lines[line].sidenum[0];
            let frontsec = if s0 >= 0 { self.sides[s0 as usize].sector } else { self.lines[line].frontsector };
            match type_ {
                PLAT_RAISE_NEAREST_CHANGE => {
                    pl.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = self.sectors[frontsec].floorpic;
                    pl.high = self.next_highest_floor(sec, floorh);
                    pl.wait = 0;
                    pl.status = PS_UP;
                    self.sectors[sec].special = 0;
                    self.sec_sound(sec, sfx::STNMOV);
                }
                PLAT_RAISE_CHANGE => {
                    pl.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = self.sectors[frontsec].floorpic;
                    pl.high = floorh.wrapping_add(amount * FRACUNIT);
                    pl.wait = 0;
                    pl.status = PS_UP;
                    self.sec_sound(sec, sfx::STNMOV);
                }
                PLAT_DWUS | PLAT_BLAZE_DWUS => {
                    pl.speed = if type_ == PLAT_DWUS { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    pl.low = self.lowest_floor_surrounding(sec);
                    if pl.low > floorh {
                        pl.low = floorh;
                    }
                    pl.high = floorh;
                    pl.wait = 35 * PLATWAIT;
                    pl.status = PS_DOWN;
                    self.sec_sound(sec, sfx::PSTART);
                }
                PLAT_PERPETUAL => {
                    pl.speed = PLATSPEED;
                    pl.low = self.lowest_floor_surrounding(sec);
                    if pl.low > floorh {
                        pl.low = floorh;
                    }
                    pl.high = self.highest_floor_surrounding(sec);
                    if pl.high < floorh {
                        pl.high = floorh;
                    }
                    pl.wait = 35 * PLATWAIT;
                    pl.status = self.p_random() & 1;
                    self.sec_sound(sec, sfx::PSTART);
                }
                _ => {}
            }
            self.plats.push(pl);
            let mut placed = false;
            for i in 0..30 {
                if self.activeplats[i] < 0 {
                    self.activeplats[i] = idx as i32;
                    self.plats[idx].listed = i as i32;
                    placed = true;
                    break;
                }
            }
            if !placed {
                crate::fatal("P_AddActivePlat: no more plats!");
            }
        }
        rtn
    }

    // ---------------- lights (§4) ----------------

    fn new_light(&mut self, kind: ThinkerKind, l: Light) {
        let idx = self.lights.len();
        self.add_thinker(kind, idx as u32);
        self.lights.push(l);
    }

    fn blank_light(sec: usize) -> Light {
        Light { sector: sec, count: 0, maxlight: 0, minlight: 0, maxtime: 0, mintime: 0, darktime: 0, brighttime: 0, direction: 0 }
    }

    fn spawn_fire_flicker(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let mut l = Self::blank_light(sec);
        l.maxlight = self.sectors[sec].lightlevel;
        l.minlight = self.min_surrounding_light(sec, self.sectors[sec].lightlevel) + 16;
        l.count = 4;
        self.new_light(ThinkerKind::Fire, l);
    }

    fn spawn_light_flash(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let mut l = Self::blank_light(sec);
        l.maxlight = self.sectors[sec].lightlevel;
        l.minlight = self.min_surrounding_light(sec, self.sectors[sec].lightlevel);
        l.maxtime = 64;
        l.mintime = 7;
        l.count = (self.p_random() & l.maxtime) + 1;
        self.new_light(ThinkerKind::Flash, l);
    }

    fn spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let mut l = Self::blank_light(sec);
        l.darktime = fast_or_slow;
        l.brighttime = STROBEBRIGHT;
        l.maxlight = self.sectors[sec].lightlevel;
        l.minlight = self.min_surrounding_light(sec, self.sectors[sec].lightlevel);
        if l.minlight == l.maxlight {
            l.minlight = 0;
        }
        self.sectors[sec].special = 0;
        l.count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.new_light(ThinkerKind::Strobe, l);
    }

    fn spawn_glowing_light(&mut self, sec: usize) {
        let mut l = Self::blank_light(sec);
        l.minlight = self.min_surrounding_light(sec, self.sectors[sec].lightlevel);
        l.maxlight = self.sectors[sec].lightlevel;
        l.direction = -1;
        self.sectors[sec].special = 0;
        self.new_light(ThinkerKind::Glow, l);
    }

    fn t_fire_flicker(&mut self, i: usize) {
        self.lights[i].count -= 1;
        if self.lights[i].count != 0 {
            return;
        }
        let amount = (self.p_random() & 3) * 16;
        let l = self.lights[i];
        let s = &mut self.sectors[l.sector];
        if s.lightlevel - amount < l.minlight {
            s.lightlevel = l.minlight;
        } else {
            s.lightlevel = l.maxlight - amount;
        }
        self.lights[i].count = 4;
    }

    fn t_light_flash(&mut self, i: usize) {
        self.lights[i].count -= 1;
        if self.lights[i].count != 0 {
            return;
        }
        let l = self.lights[i];
        if self.sectors[l.sector].lightlevel == l.maxlight {
            self.sectors[l.sector].lightlevel = l.minlight;
            self.lights[i].count = (self.p_random() & l.mintime) + 1;
        } else {
            self.sectors[l.sector].lightlevel = l.maxlight;
            self.lights[i].count = (self.p_random() & l.maxtime) + 1;
        }
    }

    fn t_strobe_flash(&mut self, i: usize) {
        self.lights[i].count -= 1;
        if self.lights[i].count != 0 {
            return;
        }
        let l = self.lights[i];
        if self.sectors[l.sector].lightlevel == l.minlight {
            self.sectors[l.sector].lightlevel = l.maxlight;
            self.lights[i].count = l.brighttime;
        } else {
            self.sectors[l.sector].lightlevel = l.minlight;
            self.lights[i].count = l.darktime;
        }
    }

    fn t_glow(&mut self, i: usize) {
        let l = self.lights[i];
        let s = &mut self.sectors[l.sector];
        match l.direction {
            -1 => {
                s.lightlevel -= GLOWSPEED;
                if s.lightlevel <= l.minlight {
                    s.lightlevel += GLOWSPEED;
                    self.lights[i].direction = 1;
                }
            }
            1 => {
                s.lightlevel += GLOWSPEED;
                if s.lightlevel >= l.maxlight {
                    s.lightlevel -= GLOWSPEED;
                    self.lights[i].direction = -1;
                }
            }
            _ => {}
        }
    }

    fn ev_start_light_strobing(&mut self, line: usize) {
        let tag = self.lines[line].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata != MoverRef::None {
                continue;
            }
            self.spawn_strobe_flash(sec, SLOWDARK, false);
        }
    }

    fn ev_turn_tag_lights_off(&mut self, line: usize) {
        let tag = self.lines[line].tag;
        for j in 0..self.numsectors {
            if self.sectors[j].tag == tag {
                let mut min = self.sectors[j].lightlevel;
                for i in 0..self.sectors[j].linecount {
                    if let Some(o) = self.next_sector(self.sector_line(j, i), j) {
                        if self.sectors[o].lightlevel < min {
                            min = self.sectors[o].lightlevel;
                        }
                    }
                }
                self.sectors[j].lightlevel = min;
            }
        }
    }

    fn ev_light_turn_on(&mut self, line: usize, mut bright: i32) {
        let tag = self.lines[line].tag;
        for i in 0..self.numsectors {
            if self.sectors[i].tag == tag {
                if bright == 0 {
                    for j in 0..self.sectors[i].linecount {
                        if let Some(o) = self.next_sector(self.sector_line(i, j), i) {
                            if self.sectors[o].lightlevel > bright {
                                bright = self.sectors[o].lightlevel;
                            }
                        }
                    }
                }
                self.sectors[i].lightlevel = bright;
            }
        }
    }

    // ---------------- teleport (§9) ----------------

    fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mo(thing).flags & mf::MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lines[line].tag;
        for i in 0..self.numsectors {
            if self.sectors[i].tag != tag {
                continue;
            }
            for ti in 0..self.thinkers.len() {
                let t = self.thinkers[ti];
                if t.removed || t.kind != ThinkerKind::Mobj {
                    continue;
                }
                let m = &self.mobjs[t.idx as usize];
                if m.removed || m.type_ != mt::TELEPORT_DESTINATION {
                    continue;
                }
                if self.subsectors[m.subsector].sector != i {
                    continue;
                }
                let (mx, my, mangle) = (m.x, m.y, m.angle);
                let (oldx, oldy, oldz) = {
                    let th = self.mo(thing);
                    (th.x, th.y, th.z)
                };
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                let fz = self.mo(thing).floorz;
                self.mo_mut(thing).z = fz;
                let pl = self.mo(thing).player;
                if pl >= 0 {
                    let p = &mut self.players[pl as usize];
                    p.viewz = fz.wrapping_add(p.viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let an = fine(mangle);
                let fog = self.spawn_mobj(
                    mx.wrapping_add(20 * finecosine(an)),
                    my.wrapping_add(20 * finesine(an)),
                    fz,
                    mt::TELEPORT_FOG,
                );
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let th = self.mo_mut(thing);
                if pl >= 0 {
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

    // ---------------- switches (§10) ----------------

    pub fn init_switchlist(&mut self) {
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHES.iter() {
            if game <= episode {
                let a = self.assets.texture_num(off.as_bytes());
                let b = self.assets.texture_num(on.as_bytes());
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.lines[line].special = 0;
        }
        let sn = self.lines[line].sidenum[0] as usize;
        let side = self.sides[sn];
        let origin = if self.buttonlist[0].used { SoundOrigin::Sector(self.buttonlist[0].sector) } else { SoundOrigin::None };
        for i in 0..self.switchlist.len() {
            let sw = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            let where_ = if sw == side.toptexture {
                0
            } else if sw == side.midtexture {
                1
            } else if sw == side.bottomtexture {
                2
            } else {
                continue;
            };
            self.start_sound(origin, sfx::SWTCHN);
            self.sides_dirty.push(sn as u32);
            match where_ {
                0 => self.sides[sn].toptexture = other,
                1 => self.sides[sn].midtexture = other,
                _ => self.sides[sn].bottomtexture = other,
            }
            if use_again {
                self.start_button(line, where_, sw, BUTTONTIME);
            }
            return;
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line {
                return;
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer == 0 {
                let front = self.lines[line].frontsector;
                self.buttonlist[i] = SwitchButton { line, where_, btexture: texture, btimer: time, sector: front, used: true };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------------- animations (§11) ----------------

    pub fn init_picanims(&mut self) {
        self.anims.clear();
        for &(istex, first, last, _speed) in ANIMATIONS.iter() {
            if istex {
                if self.assets.check_texture(first.as_bytes()).is_none() {
                    continue;
                }
                let picnum = self.assets.texture_num(last.as_bytes());
                let basepic = self.assets.texture_num(first.as_bytes());
                let numpics = picnum - basepic + 1;
                if numpics < 2 {
                    crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
                }
                self.anims.push((true, picnum, basepic, numpics));
            } else {
                if self.wad.check_n(first.as_bytes()).is_none() {
                    continue;
                }
                let picnum = self.assets.flat_num(self.wad, last.as_bytes());
                let basepic = self.assets.flat_num(self.wad, first.as_bytes());
                let numpics = picnum - basepic + 1;
                if numpics < 2 {
                    crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
                }
                self.anims.push((false, picnum, basepic, numpics));
            }
        }
    }

    // ---------------- per tic (§1, §11) ----------------

    pub fn update_specials(&mut self) {
        let _prof = crate::prof::Scope::new(10);
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        let lt = self.leveltime;
        for a in 0..self.anims.len() {
            let (istex, _picnum, basepic, numpics) = self.anims[a];
            for i in basepic..basepic + numpics {
                let pic = basepic + ((lt / 8 + i) % numpics);
                if istex {
                    if (i as usize) < self.texturetranslation.len() {
                        self.texturetranslation[i as usize] = pic;
                    }
                } else if i >= 0 && (i as usize) < self.flattranslation.len() {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let l = self.linespeciallist[k];
            if self.lines[l].special == 48 {
                let sn = self.lines[l].sidenum[0] as usize;
                self.sides[sn].textureoffset = self.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sn = self.lines[b.line].sidenum[0] as usize;
                    self.sides_dirty.push(sn as u32);
                    match b.where_ {
                        0 => self.sides[sn].toptexture = b.btexture,
                        1 => self.sides[sn].midtexture = b.btexture,
                        _ => self.sides[sn].bottomtexture = b.btexture,
                    }
                    self.start_sound(SoundOrigin::Switch(i), sfx::SWTCHN);
                    self.buttonlist[i] = SwitchButton { line: 0, where_: 0, btexture: 0, btimer: 0, sector: 0, used: false };
                }
            }
        }
    }

    /// Chapter 08 §12.
    pub fn spawn_specials(&mut self) {
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        } else {
            self.level_timer = false;
        }
        for i in 0..self.numsectors {
            match self.sectors[i].special {
                1 => self.spawn_light_flash(i),
                2 => self.spawn_strobe_flash(i, FASTDARK, false),
                3 => self.spawn_strobe_flash(i, SLOWDARK, false),
                4 => {
                    self.spawn_strobe_flash(i, FASTDARK, false);
                    self.sectors[i].special = 4;
                }
                8 => self.spawn_glowing_light(i),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(i),
                12 => self.spawn_strobe_flash(i, SLOWDARK, true),
                13 => self.spawn_strobe_flash(i, FASTDARK, true),
                14 => self.spawn_door_raise_in_5(i),
                17 => self.spawn_fire_flicker(i),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.lines.len() {
            if self.lines[i].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    crate::fatal("Too many scrolling wall linedefs");
                }
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [-1; 30];
        self.activeplats = [-1; 30];
        for b in self.buttonlist.iter_mut() {
            *b = SwitchButton { line: 0, where_: 0, btexture: 0, btimer: 0, sector: 0, used: false };
        }
    }

    /// Chapter 08 §3.2.
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo;
        let sec = self.subsectors[self.mo(mo).subsector].sector;
        if self.mo(mo).z != self.sectors[sec].floorheight {
            return;
        }
        let lt0 = self.leveltime & 0x1f == 0;
        match self.sectors[sec].special {
            5 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && lt0 {
                    self.damage_mobj(mo, NONE, NONE, 10);
                }
            }
            7 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && lt0 {
                    self.damage_mobj(mo, NONE, NONE, 5);
                }
            }
            16 | 4 => {
                if self.players[p].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if lt0 {
                        self.damage_mobj(mo, NONE, NONE, 20);
                    }
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if lt0 {
                    self.damage_mobj(mo, NONE, NONE, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    // ---------------- line triggers (§1) ----------------

    pub fn cross_special_line(&mut self, l: usize, side: i32, thing: MobjId) {
        let is_player = self.mo(thing).player >= 0;
        let special = self.lines[l].special;
        if !is_player {
            match self.mo(thing).type_ {
                mt::ROCKET | mt::PLASMA_SHOT | mt::BFG_SHOT | mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT => return,
                _ => {}
            }
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let once = |g: &mut Game| g.lines[l].special = 0;
        match special {
            2 => {
                self.ev_do_door(l, DOOR_OPEN);
                once(self)
            }
            3 => {
                self.ev_do_door(l, DOOR_CLOSE);
                once(self)
            }
            4 => {
                self.ev_do_door(l, DOOR_NORMAL);
                once(self)
            }
            5 => {
                self.ev_do_floor(l, FLOOR_RAISE);
                once(self)
            }
            6 => {
                self.ev_do_ceiling(l, CEIL_FAST_CRUSH_RAISE);
                once(self)
            }
            8 => {
                self.ev_build_stairs(l, false);
                once(self)
            }
            10 => {
                self.ev_do_plat(l, PLAT_DWUS, 0);
                once(self)
            }
            12 => {
                self.ev_light_turn_on(l, 0);
                once(self)
            }
            13 => {
                self.ev_light_turn_on(l, 255);
                once(self)
            }
            16 => {
                self.ev_do_door(l, DOOR_CLOSE30_OPEN);
                once(self)
            }
            17 => {
                self.ev_start_light_strobing(l);
                once(self)
            }
            19 => {
                self.ev_do_floor(l, FLOOR_LOWER);
                once(self)
            }
            22 => {
                self.ev_do_plat(l, PLAT_RAISE_NEAREST_CHANGE, 0);
                once(self)
            }
            25 => {
                self.ev_do_ceiling(l, CEIL_CRUSH_RAISE);
                once(self)
            }
            30 => {
                self.ev_do_floor(l, FLOOR_RAISE_TEXTURE);
                once(self)
            }
            35 => {
                self.ev_light_turn_on(l, 35);
                once(self)
            }
            36 => {
                self.ev_do_floor(l, FLOOR_TURBO_LOWER);
                once(self)
            }
            37 => {
                self.ev_do_floor(l, FLOOR_LOWER_CHANGE);
                once(self)
            }
            38 => {
                self.ev_do_floor(l, FLOOR_LOWER_LOWEST);
                once(self)
            }
            39 => {
                self.ev_teleport(l, side, thing);
                once(self)
            }
            40 => {
                self.ev_do_ceiling(l, CEIL_RAISE_HIGHEST);
                self.ev_do_floor(l, FLOOR_LOWER_LOWEST);
                once(self)
            }
            44 => {
                self.ev_do_ceiling(l, CEIL_LOWER_CRUSH);
                once(self)
            }
            52 => self.exit_level(),
            53 => {
                self.ev_do_plat(l, PLAT_PERPETUAL, 0);
                once(self)
            }
            54 => {
                self.ev_stop_plat(l);
                once(self)
            }
            56 => {
                self.ev_do_floor(l, FLOOR_RAISE_CRUSH);
                once(self)
            }
            57 => {
                self.ev_ceiling_crush_stop(l);
                once(self)
            }
            58 => {
                self.ev_do_floor(l, FLOOR_RAISE24);
                once(self)
            }
            59 => {
                self.ev_do_floor(l, FLOOR_RAISE24_CHANGE);
                once(self)
            }
            104 => {
                self.ev_turn_tag_lights_off(l);
                once(self)
            }
            108 => {
                self.ev_do_door(l, DOOR_BLAZE_RAISE);
                once(self)
            }
            109 => {
                self.ev_do_door(l, DOOR_BLAZE_OPEN);
                once(self)
            }
            100 => {
                self.ev_build_stairs(l, true);
                once(self)
            }
            110 => {
                self.ev_do_door(l, DOOR_BLAZE_CLOSE);
                once(self)
            }
            119 => {
                self.ev_do_floor(l, FLOOR_RAISE_NEAREST);
                once(self)
            }
            121 => {
                self.ev_do_plat(l, PLAT_BLAZE_DWUS, 0);
                once(self)
            }
            124 => self.secret_exit_level(),
            125 => {
                if !is_player {
                    self.ev_teleport(l, side, thing);
                    once(self)
                }
            }
            130 => {
                self.ev_do_floor(l, FLOOR_RAISE_TURBO);
                once(self)
            }
            141 => {
                self.ev_do_ceiling(l, CEIL_SILENT_CRUSH_RAISE);
                once(self)
            }
            // repeatable
            72 => {
                self.ev_do_ceiling(l, CEIL_LOWER_CRUSH);
            }
            73 => {
                self.ev_do_ceiling(l, CEIL_CRUSH_RAISE);
            }
            74 => {
                self.ev_ceiling_crush_stop(l);
            }
            75 => {
                self.ev_do_door(l, DOOR_CLOSE);
            }
            76 => {
                self.ev_do_door(l, DOOR_CLOSE30_OPEN);
            }
            77 => {
                self.ev_do_ceiling(l, CEIL_FAST_CRUSH_RAISE);
            }
            79 => self.ev_light_turn_on(l, 35),
            80 => self.ev_light_turn_on(l, 0),
            81 => self.ev_light_turn_on(l, 255),
            82 => {
                self.ev_do_floor(l, FLOOR_LOWER_LOWEST);
            }
            83 => {
                self.ev_do_floor(l, FLOOR_LOWER);
            }
            84 => {
                self.ev_do_floor(l, FLOOR_LOWER_CHANGE);
            }
            86 => {
                self.ev_do_door(l, DOOR_OPEN);
            }
            87 => {
                self.ev_do_plat(l, PLAT_PERPETUAL, 0);
            }
            88 => {
                self.ev_do_plat(l, PLAT_DWUS, 0);
            }
            89 => self.ev_stop_plat(l),
            90 => {
                self.ev_do_door(l, DOOR_NORMAL);
            }
            91 => {
                self.ev_do_floor(l, FLOOR_RAISE);
            }
            92 => {
                self.ev_do_floor(l, FLOOR_RAISE24);
            }
            93 => {
                self.ev_do_floor(l, FLOOR_RAISE24_CHANGE);
            }
            94 => {
                self.ev_do_floor(l, FLOOR_RAISE_CRUSH);
            }
            95 => {
                self.ev_do_plat(l, PLAT_RAISE_NEAREST_CHANGE, 0);
            }
            96 => {
                self.ev_do_floor(l, FLOOR_RAISE_TEXTURE);
            }
            97 => {
                self.ev_teleport(l, side, thing);
            }
            98 => {
                self.ev_do_floor(l, FLOOR_TURBO_LOWER);
            }
            105 => {
                self.ev_do_door(l, DOOR_BLAZE_RAISE);
            }
            106 => {
                self.ev_do_door(l, DOOR_BLAZE_OPEN);
            }
            107 => {
                self.ev_do_door(l, DOOR_BLAZE_CLOSE);
            }
            120 => {
                self.ev_do_plat(l, PLAT_BLAZE_DWUS, 0);
            }
            126 => {
                if !is_player {
                    self.ev_teleport(l, side, thing);
                }
            }
            128 => {
                self.ev_do_floor(l, FLOOR_RAISE_NEAREST);
            }
            129 => {
                self.ev_do_floor(l, FLOOR_RAISE_TURBO);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, l: usize, side: i32) -> bool {
        let special = self.lines[l].special;
        if side != 0 {
            return special == 124;
        }
        if self.mo(thing).player < 0 {
            if self.lines[l].flags & ML_SECRET != 0 {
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
                    self.change_switch_texture(l, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(l, thing),
            7 => sw!(self.ev_build_stairs(l, false), false),
            9 => sw!(self.ev_do_donut(l), false),
            11 => {
                self.change_switch_texture(l, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(l, PLAT_RAISE_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(l, PLAT_RAISE_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(l, FLOOR_RAISE_NEAREST), false),
            20 => sw!(self.ev_do_plat(l, PLAT_RAISE_NEAREST_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(l, PLAT_DWUS, 0), false),
            23 => sw!(self.ev_do_floor(l, FLOOR_LOWER_LOWEST), false),
            29 => sw!(self.ev_do_door(l, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(l, CEIL_LOWER_FLOOR), false),
            71 => sw!(self.ev_do_floor(l, FLOOR_TURBO_LOWER), false),
            49 => sw!(self.ev_do_ceiling(l, CEIL_CRUSH_RAISE), false),
            50 => sw!(self.ev_do_door(l, DOOR_CLOSE), false),
            51 => {
                self.change_switch_texture(l, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(l, FLOOR_RAISE_CRUSH), false),
            101 => sw!(self.ev_do_floor(l, FLOOR_RAISE), false),
            102 => sw!(self.ev_do_floor(l, FLOOR_LOWER), false),
            103 => sw!(self.ev_do_door(l, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(l, DOOR_BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(l, DOOR_BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(l, DOOR_BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(l, PLAT_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(l, true), false),
            131 => sw!(self.ev_do_floor(l, FLOOR_RAISE_TURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(l, DOOR_BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(l, FLOOR_RAISE512), false),
            42 => sw!(self.ev_do_door(l, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(l, CEIL_LOWER_FLOOR), true),
            45 => sw!(self.ev_do_floor(l, FLOOR_LOWER), true),
            60 => sw!(self.ev_do_floor(l, FLOOR_LOWER_LOWEST), true),
            61 => sw!(self.ev_do_door(l, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(l, PLAT_DWUS, 1), true),
            63 => sw!(self.ev_do_door(l, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(l, FLOOR_RAISE), true),
            66 => sw!(self.ev_do_plat(l, PLAT_RAISE_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(l, PLAT_RAISE_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(l, FLOOR_RAISE_CRUSH), true),
            68 => sw!(self.ev_do_plat(l, PLAT_RAISE_NEAREST_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(l, FLOOR_RAISE_NEAREST), true),
            70 => sw!(self.ev_do_floor(l, FLOOR_TURBO_LOWER), true),
            114 => sw!(self.ev_do_door(l, DOOR_BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(l, DOOR_BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(l, DOOR_BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(l, PLAT_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(l, FLOOR_RAISE_TURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(l, DOOR_BLAZE_OPEN, thing), true),
            138 => {
                self.ev_light_turn_on(l, 255);
                self.change_switch_texture(l, true);
            }
            139 => {
                self.ev_light_turn_on(l, 35);
                self.change_switch_texture(l, true);
            }
            _ => {}
        }
        true
    }

    pub fn shoot_special_line(&mut self, thing: MobjId, l: usize) {
        let special = self.lines[l].special;
        if self.mo(thing).player < 0 && special != 46 {
            return;
        }
        match special {
            24 => {
                self.ev_do_floor(l, FLOOR_RAISE);
                self.change_switch_texture(l, false);
            }
            46 => {
                self.ev_do_door(l, DOOR_OPEN);
                self.change_switch_texture(l, true);
            }
            47 => {
                self.ev_do_plat(l, PLAT_RAISE_NEAREST_CHANGE, 0);
                self.change_switch_texture(l, false);
            }
            _ => {}
        }
    }
}
