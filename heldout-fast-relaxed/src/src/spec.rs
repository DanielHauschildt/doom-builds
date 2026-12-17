// Sectors, movers and line specials (chapter 08).
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::ML_TWOSIDED;
use crate::tables::*;
use crate::wad::{fatal, name8};

pub const MK_DOOR: u8 = 1;
pub const MK_FLOOR: u8 = 2;
pub const MK_CEILING: u8 = 3;
pub const MK_PLAT: u8 = 4;
pub const MK_FLASH: u8 = 5;
pub const MK_STROBE: u8 = 6;
pub const MK_GLOW: u8 = 7;
pub const MK_FIRE: u8 = 8;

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
pub const FL_LOWER: i32 = 0;
pub const FL_LOWER_TO_LOWEST: i32 = 1;
pub const FL_TURBO_LOWER: i32 = 2;
pub const FL_RAISE: i32 = 3;
pub const FL_RAISE_TO_NEAREST: i32 = 4;
pub const FL_RAISE_TO_TEXTURE: i32 = 5;
pub const FL_LOWER_AND_CHANGE: i32 = 6;
pub const FL_RAISE24: i32 = 7;
pub const FL_RAISE24_CHANGE: i32 = 8;
pub const FL_RAISE_CRUSH: i32 = 9;
pub const FL_RAISE_TURBO: i32 = 10;
pub const FL_DONUT_RAISE: i32 = 11;
pub const FL_RAISE512: i32 = 12;
// ceiling types
pub const CE_LOWER_TO_FLOOR: i32 = 0;
pub const CE_RAISE_TO_HIGHEST: i32 = 1;
pub const CE_LOWER_AND_CRUSH: i32 = 2;
pub const CE_CRUSH_RAISE: i32 = 3;
pub const CE_FAST_CRUSH_RAISE: i32 = 4;
pub const CE_SILENT_CRUSH_RAISE: i32 = 5;
// plat types
pub const PL_PERPETUAL: i32 = 0;
pub const PL_DWUS: i32 = 1;
pub const PL_RAISE_CHANGE: i32 = 2;
pub const PL_RAISE_NEAREST_CHANGE: i32 = 3;
pub const PL_BLAZE_DWUS: i32 = 4;
// plat status
const PS_UP: i32 = 0;
const PS_DOWN: i32 = 1;
const PS_WAITING: i32 = 2;
const PS_STASIS: i32 = 3;

const VDOORSPEED: Fixed = FRACUNIT * 2;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;

#[derive(Clone, Copy, Default, Debug)]
pub struct Mover {
    pub kind: u8,
    pub removed: bool,
    pub paused: bool,
    pub sector: i32,
    pub type_: i32,
    pub speed: Fixed,
    pub direction: i32,
    pub crush: i32,
    pub topheight: Fixed,
    pub topwait: i32,
    pub topcountdown: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub bottomheight: Fixed,
    pub tag: i32,
    pub olddirection: i32,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub mintime: i32,
    pub maxtime: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Button {
    pub line: i32,
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Res {
    Ok,
    Crushed,
    PastDest,
}

impl Game {
    // ---------- helpers (§0.2) ----------
    #[inline]
    fn sec_line(&self, sec: i32, i: i32) -> usize {
        self.lv.linebuffer[(self.lv.sectors[sec as usize].lines_start + i) as usize] as usize
    }
    fn next_sector(&self, li: usize, sec: i32) -> i32 {
        let l = &self.lv.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return -1;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        l.frontsector
    }
    fn neighbors(&self, sec: i32) -> Vec<i32> {
        let n = self.lv.sectors[sec as usize].linecount;
        let mut v = Vec::with_capacity(n as usize);
        for i in 0..n {
            let o = self.next_sector(self.sec_line(sec, i), sec);
            if o >= 0 {
                v.push(o);
            }
        }
        v
    }
    pub fn find_lowest_floor_surrounding(&self, sec: i32) -> Fixed {
        let mut floor = self.lv.sectors[sec as usize].floorheight;
        for o in self.neighbors(sec) {
            let f = self.lv.sectors[o as usize].floorheight;
            if f < floor {
                floor = f;
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: i32) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for o in self.neighbors(sec) {
            let f = self.lv.sectors[o as usize].floorheight;
            if f > floor {
                floor = f;
            }
        }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: i32, current: Fixed) -> Fixed {
        let mut height = current;
        let mut list: Vec<Fixed> = Vec::new();
        for o in self.neighbors(sec) {
            let f = self.lv.sectors[o as usize].floorheight;
            if f > height {
                if list.len() == 21 {
                    height = f;
                } else if list.len() == 22 {
                    fatal("Sector with more than 22 adjoining sectors. Vanilla will crash here");
                }
                list.push(f);
            }
        }
        if list.is_empty() {
            return current;
        }
        *list.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: i32) -> Fixed {
        let mut h = i32::MAX;
        for o in self.neighbors(sec) {
            let c = self.lv.sectors[o as usize].ceilingheight;
            if c < h {
                h = c;
            }
        }
        h
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: i32) -> Fixed {
        let mut h = 0;
        for o in self.neighbors(sec) {
            let c = self.lv.sectors[o as usize].ceilingheight;
            if c > h {
                h = c;
            }
        }
        h
    }
    fn find_min_surrounding_light(&self, sec: i32, max: i32) -> i32 {
        let mut min = max;
        for o in self.neighbors(sec) {
            let l = self.lv.sectors[o as usize].lightlevel;
            if l < min {
                min = l;
            }
        }
        min
    }
    fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let n = self.lv.numsectors as i32;
        let mut i = start + 1;
        while i < n {
            if self.lv.sectors[i as usize].tag == tag {
                return i;
            }
            i += 1;
        }
        -1
    }
    fn line_tag(&self, line: i32, tag: i32) -> i32 {
        if line >= 0 { self.lv.lines[line as usize].tag } else { tag }
    }

    // ---------- moving planes (§5.1) ----------
    fn move_plane(&mut self, sec: i32, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> Res {
        let s = sec as usize;
        if floor_or_ceiling == 0 {
            match direction {
                -1 => {
                    let cur = self.lv.sectors[s].floorheight;
                    if cur.wrapping_sub(speed) < dest {
                        self.lv.sectors[s].floorheight = dest;
                        if self.change_sector(sec, crush) == 1 {
                            self.lv.sectors[s].floorheight = cur;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        self.lv.sectors[s].floorheight = cur.wrapping_sub(speed);
                        if self.change_sector(sec, crush) == 1 {
                            self.lv.sectors[s].floorheight = cur;
                            self.change_sector(sec, crush);
                            return Res::Crushed;
                        }
                    }
                }
                1 => {
                    let cur = self.lv.sectors[s].floorheight;
                    if cur.wrapping_add(speed) > dest {
                        self.lv.sectors[s].floorheight = dest;
                        if self.change_sector(sec, crush) == 1 {
                            self.lv.sectors[s].floorheight = cur;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        self.lv.sectors[s].floorheight = cur.wrapping_add(speed);
                        if self.change_sector(sec, crush) == 1 {
                            if crush == 1 {
                                return Res::Crushed;
                            }
                            self.lv.sectors[s].floorheight = cur;
                            self.change_sector(sec, crush);
                            return Res::Crushed;
                        }
                    }
                }
                _ => {}
            }
        } else {
            match direction {
                -1 => {
                    let cur = self.lv.sectors[s].ceilingheight;
                    if cur.wrapping_sub(speed) < dest {
                        self.lv.sectors[s].ceilingheight = dest;
                        if self.change_sector(sec, crush) == 1 {
                            self.lv.sectors[s].ceilingheight = cur;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        self.lv.sectors[s].ceilingheight = cur.wrapping_sub(speed);
                        if self.change_sector(sec, crush) == 1 {
                            if crush == 1 {
                                return Res::Crushed;
                            }
                            self.lv.sectors[s].ceilingheight = cur;
                            self.change_sector(sec, crush);
                            return Res::Crushed;
                        }
                    }
                }
                1 => {
                    let cur = self.lv.sectors[s].ceilingheight;
                    if cur.wrapping_add(speed) > dest {
                        self.lv.sectors[s].ceilingheight = dest;
                        if self.change_sector(sec, crush) == 1 {
                            self.lv.sectors[s].ceilingheight = cur;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        self.lv.sectors[s].ceilingheight = cur.wrapping_add(speed);
                        self.change_sector(sec, crush);
                    }
                }
                _ => {}
            }
        }
        Res::Ok
    }

    fn end_mover(&mut self, k: i32) {
        let sec = self.movers[k as usize].sector;
        self.lv.sectors[sec as usize].specialdata = -1;
        self.movers[k as usize].removed = true;
    }

    pub fn run_mover(&mut self, k: i32) {
        match self.movers[k as usize].kind {
            MK_DOOR => self.t_vertical_door(k),
            MK_FLOOR => self.t_move_floor(k),
            MK_CEILING => self.t_move_ceiling(k),
            MK_PLAT => self.t_plat_raise(k),
            MK_FLASH => self.t_light_flash(k),
            MK_STROBE => self.t_strobe_flash(k),
            MK_GLOW => self.t_glow(k),
            MK_FIRE => self.t_fire_flicker(k),
            _ => {}
        }
    }

    // ---------- doors ----------
    fn t_vertical_door(&mut self, k: i32) {
        let d = self.movers[k as usize];
        let ku = k as usize;
        match d.direction {
            0 => {
                self.movers[ku].topcountdown -= 1;
                if self.movers[ku].topcountdown == 0 {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => self.movers[ku].direction = -1,
                        DOOR_CLOSE30_OPEN => self.movers[ku].direction = 1,
                        _ => {}
                    }
                }
            }
            2 => {
                self.movers[ku].topcountdown -= 1;
                if self.movers[ku].topcountdown == 0 && d.type_ == DOOR_RAISE_IN_5 {
                    self.movers[ku].direction = 1;
                    self.movers[ku].type_ = DOOR_NORMAL;
                }
            }
            -1 => {
                let floor = self.lv.sectors[d.sector as usize].floorheight;
                let res = self.move_plane(d.sector, d.speed, floor, 0, 1, -1);
                if res == Res::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE | DOOR_NORMAL | DOOR_CLOSE => self.end_mover(k),
                        DOOR_CLOSE30_OPEN => {
                            self.movers[ku].direction = 0;
                            self.movers[ku].topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == Res::Crushed {
                    match d.type_ {
                        DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                        _ => self.movers[ku].direction = 1,
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, 1, 1);
                if res == Res::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => {
                            self.movers[ku].direction = 0;
                            self.movers[ku].topcountdown = d.topwait;
                        }
                        DOOR_CLOSE30_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => self.end_mover(k),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    pub fn ev_do_door(&mut self, line: i32, tag: i32, type_: i32) -> bool {
        let tag = self.line_tag(line, tag);
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            if self.lv.sectors[secnum as usize].specialdata >= 0 {
                continue;
            }
            rtn = true;
            let mut d = Mover { kind: MK_DOOR, sector: secnum, type_, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            match type_ {
                DOOR_BLAZE_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                }
                DOOR_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                }
                DOOR_CLOSE30_OPEN => {
                    d.topheight = self.lv.sectors[secnum as usize].ceilingheight;
                    d.direction = -1;
                }
                DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                }
                DOOR_NORMAL | DOOR_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                }
                _ => {}
            }
            let k = self.add_mover(d);
            self.lv.sectors[secnum as usize].specialdata = k;
        }
        rtn
    }

    fn has_key(&self, pn: usize, color: usize) -> bool {
        // color: 0 blue, 1 yellow, 2 red
        let p = &self.players[pn];
        p.cards[color] || p.cards[color + 3]
    }

    fn ev_do_locked_door(&mut self, line: i32, type_: i32, thing: i32) -> bool {
        let pn = self.mo(thing).player;
        if pn < 0 {
            return false;
        }
        let pn = pn as usize;
        let (color, msg) = match self.lv.lines[line as usize].special {
            99 | 133 => (0, "PD_BLUEO"),
            134 | 135 => (2, "PD_REDO"),
            136 | 137 => (1, "PD_YELLOWO"),
            _ => (9, ""),
        };
        if color != 9 && !self.has_key(pn, color) {
            self.players[pn].message = Some(self.text(msg));
            return false;
        }
        self.ev_do_door(line, 0, type_)
    }

    fn ev_vertical_door(&mut self, line: i32, thing: i32) {
        let special = self.lv.lines[line as usize].special;
        let pn = self.mo(thing).player;
        let key = match special {
            26 | 32 => Some((0, "PD_BLUEK")),
            27 | 34 => Some((1, "PD_YELLOWK")),
            28 | 33 => Some((2, "PD_REDK")),
            _ => None,
        };
        if let Some((color, msg)) = key {
            if pn < 0 {
                return;
            }
            if !self.has_key(pn as usize, color) {
                self.players[pn as usize].message = Some(self.text(msg));
                return;
            }
        }
        let s1 = self.lv.lines[line as usize].sidenum[1];
        if s1 == -1 {
            fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.lv.sides[s1 as usize].sector;
        let sd = self.lv.sectors[sec as usize].specialdata;
        if sd >= 0 {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    // field at the position of a door's direction
                    let is_player = pn >= 0;
                    let m = &mut self.movers[sd as usize];
                    let field: &mut i32 = match m.kind {
                        MK_DOOR => &mut m.direction,
                        MK_PLAT => &mut m.wait,
                        MK_CEILING => &mut m.speed,
                        MK_FLOOR => &mut m.newspecial,
                        _ => &mut m.direction,
                    };
                    if *field == -1 {
                        *field = 1;
                    } else {
                        if !is_player {
                            return;
                        }
                        *field = -1;
                    }
                    return;
                }
                _ => {}
            }
        }
        let mut d = Mover { kind: MK_DOOR, sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DOOR_NORMAL,
            31 | 32 | 33 | 34 => {
                d.type_ = DOOR_OPEN;
                self.lv.lines[line as usize].special = 0;
            }
            117 => {
                d.type_ = DOOR_BLAZE_RAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = DOOR_BLAZE_OPEN;
                self.lv.lines[line as usize].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let k = self.add_mover(d);
        self.lv.sectors[sec as usize].specialdata = k;
    }

    // ---------- floors ----------
    fn t_move_floor(&mut self, k: i32) {
        let f = self.movers[k as usize];
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if res == Res::PastDest {
            let s = f.sector as usize;
            self.lv.sectors[s].specialdata = -1;
            if (f.direction == 1 && f.type_ == FL_DONUT_RAISE) || (f.direction == -1 && f.type_ == FL_LOWER_AND_CHANGE) {
                self.lv.sectors[s].special = f.newspecial;
                self.lv.sectors[s].floorpic = f.texture;
            }
            self.movers[k as usize].removed = true;
        }
    }

    pub fn ev_do_floor(&mut self, line: i32, tag: i32, type_: i32) -> bool {
        let tag = self.line_tag(line, tag);
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let su = secnum as usize;
            if self.lv.sectors[su].specialdata >= 0 {
                continue;
            }
            rtn = true;
            let fh = self.lv.sectors[su].floorheight;
            let mut f = Mover { kind: MK_FLOOR, type_, sector: secnum, speed: FLOORSPEED, ..Default::default() };
            match type_ {
                FL_LOWER => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(secnum);
                }
                FL_LOWER_TO_LOWEST => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(secnum);
                }
                FL_TURBO_LOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(secnum);
                    if f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FL_RAISE_CRUSH | FL_RAISE => {
                    if type_ == FL_RAISE_CRUSH {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(secnum);
                    let ch = self.lv.sectors[su].ceilingheight;
                    if f.floordestheight > ch {
                        f.floordestheight = ch;
                    }
                    if type_ == FL_RAISE_CRUSH {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                FL_RAISE_TURBO => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(secnum, fh);
                }
                FL_RAISE_TO_NEAREST => {
                    f.direction = 1;
                    f.floordestheight = self.find_next_highest_floor(secnum, fh);
                }
                FL_RAISE24 => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                }
                FL_RAISE512 => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(512 * FRACUNIT);
                }
                FL_RAISE24_CHANGE => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if line >= 0 {
                        let fs = self.lv.lines[line as usize].frontsector as usize;
                        self.lv.sectors[su].floorpic = self.lv.sectors[fs].floorpic;
                        self.lv.sectors[su].special = self.lv.sectors[fs].special;
                    }
                }
                FL_RAISE_TO_TEXTURE => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    let n = self.lv.sectors[su].linecount;
                    for i in 0..n {
                        let li = self.sec_line(secnum, i);
                        let l = &self.lv.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for s in 0..2 {
                                let sn = l.sidenum[s];
                                if sn < 0 {
                                    continue;
                                }
                                let bt = self.lv.sides[sn as usize].bottomtexture;
                                if bt >= 0 {
                                    let h = self.texdefs.textures[bt as usize].height << FRACBITS;
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FL_LOWER_AND_CHANGE => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(secnum);
                    f.texture = self.lv.sectors[su].floorpic;
                    // original mistake: the line count of the last looked-at sector
                    let start = self.lv.sectors[su].lines_start as usize;
                    let mut count = self.lv.sectors[su].linecount as usize;
                    let mut i = 0usize;
                    while i < count {
                        if start + i >= self.lv.linebuffer.len() {
                            break;
                        }
                        let li = self.lv.linebuffer[start + i] as usize;
                        let l = &self.lv.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            let s0 = l.sidenum[0];
                            let s1 = l.sidenum[1];
                            let other = if self.lv.sides[s0 as usize].sector == secnum {
                                if s1 < 0 { -1 } else { self.lv.sides[s1 as usize].sector }
                            } else {
                                self.lv.sides[s0 as usize].sector
                            };
                            if other >= 0 {
                                let o = &self.lv.sectors[other as usize];
                                if o.floorheight == f.floordestheight {
                                    f.texture = o.floorpic;
                                    f.newspecial = o.special;
                                    break;
                                }
                                count = o.linecount as usize;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            let k = self.add_mover(f);
            self.lv.sectors[su].specialdata = k;
        }
        rtn
    }

    fn ev_build_stairs(&mut self, line: i32, turbo: bool) -> bool {
        let tag = self.lv.lines[line as usize].tag;
        let mut secnum = -1;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            if self.lv.sectors[secnum as usize].specialdata >= 0 {
                continue;
            }
            rtn = true;
            let mut height = self.lv.sectors[secnum as usize].floorheight.wrapping_add(stairsize);
            let f = Mover { kind: MK_FLOOR, type_: FL_LOWER, sector: secnum, direction: 1, speed, floordestheight: height, crush: 10, ..Default::default() };
            let k = self.add_mover(f);
            self.lv.sectors[secnum as usize].specialdata = k;
            let texture = self.lv.sectors[secnum as usize].floorpic;
            let mut sec = secnum;
            loop {
                let mut ok = false;
                let n = self.lv.sectors[sec as usize].linecount;
                for i in 0..n {
                    let li = self.sec_line(sec, i);
                    let l = &self.lv.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != secnum {
                        continue;
                    }
                    let tsec = l.backsector;
                    if tsec < 0 {
                        continue;
                    }
                    if self.lv.sectors[tsec as usize].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.lv.sectors[tsec as usize].specialdata >= 0 {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec;
                    let f = Mover { kind: MK_FLOOR, type_: FL_LOWER, sector: sec, direction: 1, speed, floordestheight: height, crush: 10, ..Default::default() };
                    let k = self.add_mover(f);
                    self.lv.sectors[sec as usize].specialdata = k;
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

    fn ev_do_donut(&mut self, line: i32) -> bool {
        let tag = self.lv.lines[line as usize].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum;
            if self.lv.sectors[s1 as usize].specialdata >= 0 {
                continue;
            }
            rtn = true;
            let l0 = self.sec_line(s1, 0);
            let s2 = self.next_sector(l0, s1);
            if s2 < 0 {
                break;
            }
            let n = self.lv.sectors[s2 as usize].linecount;
            for i in 0..n {
                let li = self.sec_line(s2, i);
                let s3 = self.lv.lines[li].backsector;
                if s3 == s1 {
                    continue;
                }
                let (h, pic) = if s3 < 0 {
                    (0, 22)
                } else {
                    (self.lv.sectors[s3 as usize].floorheight, self.lv.sectors[s3 as usize].floorpic)
                };
                let f = Mover {
                    kind: MK_FLOOR,
                    type_: FL_DONUT_RAISE,
                    direction: 1,
                    sector: s2,
                    speed: FLOORSPEED / 2,
                    texture: pic,
                    newspecial: 0,
                    floordestheight: h,
                    ..Default::default()
                };
                let k = self.add_mover(f);
                self.lv.sectors[s2 as usize].specialdata = k;
                let f = Mover { kind: MK_FLOOR, type_: FL_LOWER, direction: -1, sector: s1, speed: FLOORSPEED / 2, floordestheight: h, ..Default::default() };
                let k = self.add_mover(f);
                self.lv.sectors[s1 as usize].specialdata = k;
                break;
            }
        }
        rtn
    }

    // ---------- ceilings ----------
    fn remove_active_ceiling(&mut self, k: i32) {
        for i in 0..30 {
            if self.activeceilings[i] == k {
                self.end_mover(k);
                self.activeceilings[i] = -1;
                break;
            }
        }
    }

    fn t_move_ceiling(&mut self, k: i32) {
        let c = self.movers[k as usize];
        let ku = k as usize;
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, 1, 1);
                if res == Res::PastDest {
                    match c.type_ {
                        CE_RAISE_TO_HIGHEST => self.remove_active_ceiling(k),
                        CE_SILENT_CRUSH_RAISE | CE_FAST_CRUSH_RAISE | CE_CRUSH_RAISE => self.movers[ku].direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, 1, -1);
                if res == Res::PastDest {
                    match c.type_ {
                        CE_SILENT_CRUSH_RAISE | CE_CRUSH_RAISE => {
                            self.movers[ku].speed = CEILSPEED;
                            self.movers[ku].direction = 1;
                        }
                        CE_FAST_CRUSH_RAISE => self.movers[ku].direction = 1,
                        CE_LOWER_AND_CRUSH | CE_LOWER_TO_FLOOR => self.remove_active_ceiling(k),
                        _ => {}
                    }
                } else if res == Res::Crushed {
                    match c.type_ {
                        CE_SILENT_CRUSH_RAISE | CE_CRUSH_RAISE | CE_LOWER_AND_CRUSH => self.movers[ku].speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            let k = self.activeceilings[i];
            if k >= 0 {
                let m = &mut self.movers[k as usize];
                if m.tag == tag && m.direction == 0 {
                    m.direction = m.olddirection;
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, line: i32) -> bool {
        let tag = self.lv.lines[line as usize].tag;
        let mut rtn = false;
        for i in 0..30 {
            let k = self.activeceilings[i];
            if k >= 0 {
                let m = &mut self.movers[k as usize];
                if m.tag == tag && m.direction != 0 {
                    m.olddirection = m.direction;
                    m.direction = 0;
                    rtn = true;
                }
            }
        }
        rtn
    }

    fn ev_do_ceiling(&mut self, line: i32, type_: i32) -> bool {
        let tag = self.lv.lines[line as usize].tag;
        if type_ == CE_FAST_CRUSH_RAISE || type_ == CE_SILENT_CRUSH_RAISE || type_ == CE_CRUSH_RAISE {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let su = secnum as usize;
            if self.lv.sectors[su].specialdata >= 0 {
                continue;
            }
            rtn = true;
            let (fh, ch) = (self.lv.sectors[su].floorheight, self.lv.sectors[su].ceilingheight);
            let mut c = Mover { kind: MK_CEILING, sector: secnum, type_, ..Default::default() };
            match type_ {
                CE_FAST_CRUSH_RAISE => {
                    c.crush = 1;
                    c.topheight = ch;
                    c.bottomheight = fh.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CE_SILENT_CRUSH_RAISE | CE_CRUSH_RAISE | CE_LOWER_AND_CRUSH | CE_LOWER_TO_FLOOR => {
                    if type_ == CE_SILENT_CRUSH_RAISE || type_ == CE_CRUSH_RAISE {
                        c.crush = 1;
                        c.topheight = ch;
                    }
                    c.bottomheight = fh;
                    if type_ != CE_LOWER_TO_FLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                CE_RAISE_TO_HIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(secnum);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            c.tag = self.lv.sectors[su].tag;
            let k = self.add_mover(c);
            self.lv.sectors[su].specialdata = k;
            for i in 0..30 {
                if self.activeceilings[i] == -1 {
                    self.activeceilings[i] = k;
                    break;
                }
            }
        }
        rtn
    }

    // ---------- plats ----------
    fn t_plat_raise(&mut self, k: i32) {
        let p = self.movers[k as usize];
        let ku = k as usize;
        match p.status {
            PS_UP => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, 0, 1);
                if res == Res::Crushed && p.crush == 0 {
                    self.movers[ku].count = p.wait;
                    self.movers[ku].status = PS_DOWN;
                } else if res == Res::PastDest {
                    self.movers[ku].count = p.wait;
                    self.movers[ku].status = PS_WAITING;
                    match p.type_ {
                        PL_BLAZE_DWUS | PL_DWUS | PL_RAISE_CHANGE | PL_RAISE_NEAREST_CHANGE => self.remove_active_plat(k),
                        _ => {}
                    }
                }
            }
            PS_DOWN => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, 0, -1);
                if res == Res::PastDest {
                    self.movers[ku].count = p.wait;
                    self.movers[ku].status = PS_WAITING;
                }
            }
            PS_WAITING => {
                self.movers[ku].count -= 1;
                if self.movers[ku].count == 0 {
                    if self.lv.sectors[p.sector as usize].floorheight == p.low {
                        self.movers[ku].status = PS_UP;
                    } else {
                        self.movers[ku].status = PS_DOWN;
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_plat(&mut self, k: i32) {
        for i in 0..30 {
            if self.activeplats[i] == k {
                self.end_mover(k);
                self.activeplats[i] = -1;
                return;
            }
        }
        fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..30 {
            let k = self.activeplats[i];
            if k >= 0 {
                let m = &mut self.movers[k as usize];
                if m.tag == tag && m.status == PS_STASIS {
                    m.status = m.oldstatus;
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, line: i32) {
        let tag = self.lv.lines[line as usize].tag;
        for i in 0..30 {
            let k = self.activeplats[i];
            if k >= 0 {
                let m = &mut self.movers[k as usize];
                if m.status != PS_STASIS && m.tag == tag {
                    m.oldstatus = m.status;
                    m.status = PS_STASIS;
                }
            }
        }
    }

    fn ev_do_plat(&mut self, line: i32, type_: i32, amount: i32) -> bool {
        let tag = self.lv.lines[line as usize].tag;
        if type_ == PL_PERPETUAL {
            self.activate_in_stasis_plat(tag);
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let su = secnum as usize;
            if self.lv.sectors[su].specialdata >= 0 {
                continue;
            }
            rtn = true;
            let fh = self.lv.sectors[su].floorheight;
            let mut p = Mover { kind: MK_PLAT, type_, sector: secnum, tag, ..Default::default() };
            match type_ {
                PL_RAISE_NEAREST_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lv.sides[self.lv.lines[line as usize].sidenum[0] as usize].sector;
                    self.lv.sectors[su].floorpic = self.lv.sectors[fs as usize].floorpic;
                    p.high = self.find_next_highest_floor(secnum, fh);
                    p.wait = 0;
                    p.status = PS_UP;
                    self.lv.sectors[su].special = 0;
                }
                PL_RAISE_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lv.sides[self.lv.lines[line as usize].sidenum[0] as usize].sector;
                    self.lv.sectors[su].floorpic = self.lv.sectors[fs as usize].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PS_UP;
                }
                PL_DWUS | PL_BLAZE_DWUS => {
                    p.speed = if type_ == PL_DWUS { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    p.low = self.find_lowest_floor_surrounding(secnum);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PS_DOWN;
                }
                PL_PERPETUAL => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(secnum);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = self.find_highest_floor_surrounding(secnum);
                    if p.high < fh {
                        p.high = fh;
                    }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                }
                _ => {}
            }
            let k = self.add_mover(p);
            self.lv.sectors[su].specialdata = k;
            let mut placed = false;
            for i in 0..30 {
                if self.activeplats[i] == -1 {
                    self.activeplats[i] = k;
                    placed = true;
                    break;
                }
            }
            if !placed {
                fatal("P_AddActivePlat: no more plats!");
            }
        }
        rtn
    }

    // ---------- lights ----------
    fn t_light_flash(&mut self, k: i32) {
        let ku = k as usize;
        self.movers[ku].count -= 1;
        if self.movers[ku].count != 0 {
            return;
        }
        let f = self.movers[ku];
        let s = f.sector as usize;
        if self.lv.sectors[s].lightlevel == f.maxlight {
            self.lv.sectors[s].lightlevel = f.minlight;
            self.movers[ku].count = (self.p_random() & f.mintime) + 1;
        } else {
            self.lv.sectors[s].lightlevel = f.maxlight;
            self.movers[ku].count = (self.p_random() & f.maxtime) + 1;
        }
    }

    fn t_strobe_flash(&mut self, k: i32) {
        let ku = k as usize;
        self.movers[ku].count -= 1;
        if self.movers[ku].count != 0 {
            return;
        }
        let f = self.movers[ku];
        let s = f.sector as usize;
        if self.lv.sectors[s].lightlevel == f.minlight {
            self.lv.sectors[s].lightlevel = f.maxlight;
            self.movers[ku].count = f.brighttime;
        } else {
            self.lv.sectors[s].lightlevel = f.minlight;
            self.movers[ku].count = f.darktime;
        }
    }

    fn t_glow(&mut self, k: i32) {
        let ku = k as usize;
        let g = self.movers[ku];
        let s = g.sector as usize;
        let light = &mut self.lv.sectors[s].lightlevel;
        match g.direction {
            -1 => {
                *light = (*light - 8) as i16 as i32;
                if *light <= g.minlight {
                    *light += 8;
                    self.movers[ku].direction = 1;
                }
            }
            1 => {
                *light = (*light + 8) as i16 as i32;
                if *light >= g.maxlight {
                    *light -= 8;
                    self.movers[ku].direction = -1;
                }
            }
            _ => {}
        }
    }

    fn t_fire_flicker(&mut self, k: i32) {
        let ku = k as usize;
        self.movers[ku].count -= 1;
        if self.movers[ku].count != 0 {
            return;
        }
        let amount = (self.p_random() & 3) * 16;
        let f = self.movers[ku];
        let s = f.sector as usize;
        if self.lv.sectors[s].lightlevel - amount < f.minlight {
            self.lv.sectors[s].lightlevel = f.minlight;
        } else {
            self.lv.sectors[s].lightlevel = f.maxlight - amount;
        }
        self.movers[ku].count = 4;
    }

    fn spawn_fire_flicker(&mut self, sec: i32) {
        self.lv.sectors[sec as usize].special = 0;
        let l = self.lv.sectors[sec as usize].lightlevel;
        let m = Mover { kind: MK_FIRE, sector: sec, maxlight: l, minlight: self.find_min_surrounding_light(sec, l) + 16, count: 4, ..Default::default() };
        self.add_mover(m);
    }

    fn spawn_light_flash(&mut self, sec: i32) {
        self.lv.sectors[sec as usize].special = 0;
        let l = self.lv.sectors[sec as usize].lightlevel;
        let mut m = Mover { kind: MK_FLASH, sector: sec, maxlight: l, minlight: self.find_min_surrounding_light(sec, l), maxtime: 64, mintime: 7, ..Default::default() };
        m.count = (self.p_random() & m.maxtime) + 1;
        self.add_mover(m);
    }

    fn spawn_strobe_flash(&mut self, sec: i32, fast_or_slow: i32, in_sync: bool) {
        let l = self.lv.sectors[sec as usize].lightlevel;
        let mut m = Mover { kind: MK_STROBE, sector: sec, darktime: fast_or_slow, brighttime: 5, maxlight: l, minlight: self.find_min_surrounding_light(sec, l), ..Default::default() };
        if m.minlight == m.maxlight {
            m.minlight = 0;
        }
        self.lv.sectors[sec as usize].special = 0;
        m.count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_mover(m);
    }

    fn spawn_glowing_light(&mut self, sec: i32) {
        let l = self.lv.sectors[sec as usize].lightlevel;
        let m = Mover { kind: MK_GLOW, sector: sec, minlight: self.find_min_surrounding_light(sec, l), maxlight: l, direction: -1, ..Default::default() };
        self.lv.sectors[sec as usize].special = 0;
        self.add_mover(m);
    }

    fn ev_start_light_strobing(&mut self, line: i32) {
        let tag = self.lv.lines[line as usize].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            if self.lv.sectors[secnum as usize].specialdata >= 0 {
                continue;
            }
            self.spawn_strobe_flash(secnum, 35, false);
        }
    }

    fn ev_turn_tag_lights_off(&mut self, line: i32) {
        let tag = self.lv.lines[line as usize].tag;
        for j in 0..self.lv.numsectors {
            if self.lv.sectors[j].tag == tag {
                let mut min = self.lv.sectors[j].lightlevel;
                for o in self.neighbors(j as i32) {
                    let l = self.lv.sectors[o as usize].lightlevel;
                    if l < min {
                        min = l;
                    }
                }
                self.lv.sectors[j].lightlevel = min;
            }
        }
    }

    fn ev_light_turn_on(&mut self, line: i32, mut bright: i32) {
        let tag = self.lv.lines[line as usize].tag;
        for i in 0..self.lv.numsectors {
            if self.lv.sectors[i].tag == tag {
                if bright == 0 {
                    for o in self.neighbors(i as i32) {
                        let l = self.lv.sectors[o as usize].lightlevel;
                        if l > bright {
                            bright = l;
                        }
                    }
                }
                self.lv.sectors[i].lightlevel = bright;
            }
        }
    }

    // ---------- teleport (§9) ----------
    fn ev_teleport(&mut self, line: i32, side: i32, thing: i32) -> bool {
        if self.mo(thing).flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lv.lines[line as usize].tag;
        for i in 0..self.lv.numsectors {
            if self.lv.sectors[i].tag != tag {
                continue;
            }
            let mut dest = -1;
            for t in self.thinkers.iter() {
                if let Thinker::Mobj(m) = *t {
                    let o = &self.mobjs[m as usize];
                    if !o.removed && o.type_ == MT_TELEPORTMAN && o.sector == i as i32 {
                        dest = m as i32;
                        break;
                    }
                }
            }
            if dest < 0 {
                continue;
            }
            let (ox, oy, oz) = (self.mo(thing).x, self.mo(thing).y, self.mo(thing).z);
            let (dx, dy, da) = (self.mo(dest).x, self.mo(dest).y, self.mo(dest).angle);
            if !self.teleport_move(thing, dx, dy) {
                return false;
            }
            let fz = self.mo(thing).floorz;
            self.mom(thing).z = fz;
            let pn = self.mo(thing).player;
            if pn >= 0 {
                let p = &mut self.players[pn as usize];
                p.viewz = fz.wrapping_add(p.viewheight);
            }
            self.spawn_mobj(ox, oy, oz, MT_TFOG);
            let an = (da >> ANGLETOFINESHIFT) as usize;
            self.spawn_mobj(dx.wrapping_add(20i32.wrapping_mul(finecosine(an))), dy.wrapping_add(20i32.wrapping_mul(finesine(an))), fz, MT_TFOG);
            let m = self.mom(thing);
            if pn >= 0 {
                m.reactiontime = 18;
            }
            m.angle = da;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            return true;
        }
        false
    }

    // ---------- switches (§10) ----------
    pub fn init_switch_list(&mut self) {
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        self.switchlist.clear();
        for &(a, b, g) in SWITCHES.iter() {
            if g <= episode {
                for n in [a, b] {
                    let t = self.texdefs.tex_by_name.get(&name8(n)).copied();
                    match t {
                        Some(t) => self.switchlist.push(t),
                        None => fatal(&format!("R_TextureNumForName: {} not found", n)),
                    }
                }
            }
        }
    }

    fn change_switch_texture(&mut self, line: i32, use_again: bool) {
        if !use_again {
            self.lv.lines[line as usize].special = 0;
        }
        let s0 = self.lv.lines[line as usize].sidenum[0] as usize;
        self.sides_version = self.sides_version.wrapping_add(1);
        let (top, mid, bot) = (self.lv.sides[s0].toptexture, self.lv.sides[s0].midtexture, self.lv.sides[s0].bottomtexture);
        for i in 0..self.switchlist.len() {
            let sw = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            let where_ = if sw == top {
                self.lv.sides[s0].toptexture = other;
                0
            } else if sw == mid {
                self.lv.sides[s0].midtexture = other;
                1
            } else if sw == bot {
                self.lv.sides[s0].bottomtexture = other;
                2
            } else {
                continue;
            };
            if use_again {
                self.start_button(line, where_, sw, 35);
            }
            return;
        }
    }

    fn start_button(&mut self, line: i32, where_: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line {
                return;
            }
        }
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                b.line = line;
                b.where_ = where_;
                b.btexture = texture;
                b.btimer = time;
                return;
            }
        }
        fatal("P_StartButton: no button slots left!");
    }

    // ---------- animations (§11) ----------
    pub fn init_picanims(&mut self) {
        self.anims.clear();
        for &(istex, start, end, speed) in ANIMDEFS.iter() {
            let (basepic, picnum);
            if istex {
                let b = self.texdefs.tex_by_name.get(&name8(start)).copied();
                let Some(b) = b else { continue };
                let p = self.texdefs.tex_by_name.get(&name8(end)).copied();
                let Some(p) = p else { fatal(&format!("R_TextureNumForName: {} not found", end)) };
                basepic = b;
                picnum = p;
            } else {
                let Some(b) = self.wad.check(start) else { continue };
                let Some(p) = self.wad.check(end) else { fatal(&format!("R_FlatNumForName: {} not found", end)) };
                basepic = b as i32 - self.texdefs.firstflat as i32;
                picnum = p as i32 - self.texdefs.firstflat as i32;
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end));
            }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics, speed });
        }
    }

    pub fn update_specials(&mut self) {
        if self.levelTimer {
            self.levelTimeCount -= 1;
            if self.levelTimeCount == 0 {
                self.exit_level();
            }
        }
        let lt = self.leveltime;
        for a in self.anims.iter() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                let slot = if a.istexture { &mut self.texturetranslation[i as usize] } else { &mut self.flattranslation[i as usize] };
                if *slot != pic {
                    *slot = pic;
                    self.trans_version = self.trans_version.wrapping_add(1);
                }
            }
        }
        for &li in self.linespeciallist.iter() {
            let l = &self.lv.lines[li as usize];
            if l.special == 48 {
                let s = l.sidenum[0] as usize;
                self.lv.sides[s].textureoffset = self.lv.sides[s].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            let b = self.buttonlist[i];
            if b.btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let s = self.lv.lines[b.line as usize].sidenum[0] as usize;
                    self.sides_version = self.sides_version.wrapping_add(1);
                    match b.where_ {
                        0 => self.lv.sides[s].toptexture = b.btexture,
                        1 => self.lv.sides[s].midtexture = b.btexture,
                        _ => self.lv.sides[s].bottomtexture = b.btexture,
                    }
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    // ---------- level start (§12) ----------
    pub fn spawn_specials(&mut self) {
        self.levelTimer = false;
        for s in 0..self.lv.numsectors {
            let sec = s as i32;
            match self.lv.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(sec),
                2 => self.spawn_strobe_flash(sec, 15, false),
                3 => self.spawn_strobe_flash(sec, 35, false),
                4 => {
                    self.spawn_strobe_flash(sec, 15, false);
                    self.lv.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(sec),
                9 => self.totalsecret += 1,
                10 => {
                    let d = Mover { kind: MK_DOOR, sector: sec, direction: 0, type_: DOOR_NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
                    let k = self.add_mover(d);
                    self.lv.sectors[s].specialdata = k;
                    self.lv.sectors[s].special = 0;
                }
                12 => self.spawn_strobe_flash(sec, 35, true),
                13 => self.spawn_strobe_flash(sec, 15, true),
                14 => {
                    let d = Mover {
                        kind: MK_DOOR,
                        sector: sec,
                        direction: 2,
                        type_: DOOR_RAISE_IN_5,
                        speed: VDOORSPEED,
                        topheight: self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT),
                        topwait: VDOORWAIT,
                        topcountdown: 5 * 60 * 35,
                        ..Default::default()
                    };
                    let k = self.add_mover(d);
                    self.lv.sectors[s].specialdata = k;
                    self.lv.sectors[s].special = 0;
                }
                17 => self.spawn_fire_flicker(sec),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.lv.lines.len() {
            if self.lv.lines[i].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    fatal("Too many scrolling wall linedefs! (Vanilla limit is 64)");
                }
                self.linespeciallist.push(i as i32);
            }
        }
        self.activeceilings = [-1; 30];
        self.activeplats = [-1; 30];
        self.buttonlist = [Button::default(); 16];
    }

    // ---------- line specials (§1, §2) ----------
    pub fn cross_special_line(&mut self, linenum: i32, side: i32, thing: i32) {
        let l = linenum as usize;
        let is_player = self.mo(thing).player >= 0;
        if !is_player {
            match self.mo(thing).type_ {
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT => return,
                _ => {}
            }
            match self.lv.lines[l].special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let special = self.lv.lines[l].special;
        let mut once = true;
        match special {
            2 => {
                self.ev_do_door(linenum, 0, DOOR_OPEN);
            }
            3 => {
                self.ev_do_door(linenum, 0, DOOR_CLOSE);
            }
            4 => {
                self.ev_do_door(linenum, 0, DOOR_NORMAL);
            }
            5 => {
                self.ev_do_floor(linenum, 0, FL_RAISE);
            }
            6 => {
                self.ev_do_ceiling(linenum, CE_FAST_CRUSH_RAISE);
            }
            8 => {
                self.ev_build_stairs(linenum, false);
            }
            10 => {
                self.ev_do_plat(linenum, PL_DWUS, 0);
            }
            12 => self.ev_light_turn_on(linenum, 0),
            13 => self.ev_light_turn_on(linenum, 255),
            16 => {
                self.ev_do_door(linenum, 0, DOOR_CLOSE30_OPEN);
            }
            17 => self.ev_start_light_strobing(linenum),
            19 => {
                self.ev_do_floor(linenum, 0, FL_LOWER);
            }
            22 => {
                self.ev_do_plat(linenum, PL_RAISE_NEAREST_CHANGE, 0);
            }
            25 => {
                self.ev_do_ceiling(linenum, CE_CRUSH_RAISE);
            }
            30 => {
                self.ev_do_floor(linenum, 0, FL_RAISE_TO_TEXTURE);
            }
            35 => self.ev_light_turn_on(linenum, 35),
            36 => {
                self.ev_do_floor(linenum, 0, FL_TURBO_LOWER);
            }
            37 => {
                self.ev_do_floor(linenum, 0, FL_LOWER_AND_CHANGE);
            }
            38 => {
                self.ev_do_floor(linenum, 0, FL_LOWER_TO_LOWEST);
            }
            39 => {
                self.ev_teleport(linenum, side, thing);
            }
            40 => {
                self.ev_do_ceiling(linenum, CE_RAISE_TO_HIGHEST);
                self.ev_do_floor(linenum, 0, FL_LOWER_TO_LOWEST);
            }
            44 => {
                self.ev_do_ceiling(linenum, CE_LOWER_AND_CRUSH);
            }
            52 => {
                self.exit_level();
                once = false;
            }
            53 => {
                self.ev_do_plat(linenum, PL_PERPETUAL, 0);
            }
            54 => self.ev_stop_plat(linenum),
            56 => {
                self.ev_do_floor(linenum, 0, FL_RAISE_CRUSH);
            }
            57 => {
                self.ev_ceiling_crush_stop(linenum);
            }
            58 => {
                self.ev_do_floor(linenum, 0, FL_RAISE24);
            }
            59 => {
                self.ev_do_floor(linenum, 0, FL_RAISE24_CHANGE);
            }
            104 => self.ev_turn_tag_lights_off(linenum),
            108 => {
                self.ev_do_door(linenum, 0, DOOR_BLAZE_RAISE);
            }
            109 => {
                self.ev_do_door(linenum, 0, DOOR_BLAZE_OPEN);
            }
            100 => {
                self.ev_build_stairs(linenum, true);
            }
            110 => {
                self.ev_do_door(linenum, 0, DOOR_BLAZE_CLOSE);
            }
            119 => {
                self.ev_do_floor(linenum, 0, FL_RAISE_TO_NEAREST);
            }
            130 => {
                self.ev_do_floor(linenum, 0, FL_RAISE_TURBO);
            }
            141 => {
                self.ev_do_ceiling(linenum, CE_SILENT_CRUSH_RAISE);
            }
            121 => {
                self.ev_do_plat(linenum, PL_BLAZE_DWUS, 0);
            }
            125 => {
                if !is_player {
                    self.ev_teleport(linenum, side, thing);
                } else {
                    once = false;
                }
            }
            _ => {
                once = false;
                match special {
                    72 => {
                        self.ev_do_ceiling(linenum, CE_LOWER_AND_CRUSH);
                    }
                    73 => {
                        self.ev_do_ceiling(linenum, CE_CRUSH_RAISE);
                    }
                    74 => {
                        self.ev_ceiling_crush_stop(linenum);
                    }
                    75 => {
                        self.ev_do_door(linenum, 0, DOOR_CLOSE);
                    }
                    76 => {
                        self.ev_do_door(linenum, 0, DOOR_CLOSE30_OPEN);
                    }
                    77 => {
                        self.ev_do_ceiling(linenum, CE_FAST_CRUSH_RAISE);
                    }
                    79 => self.ev_light_turn_on(linenum, 35),
                    80 => self.ev_light_turn_on(linenum, 0),
                    81 => self.ev_light_turn_on(linenum, 255),
                    82 => {
                        self.ev_do_floor(linenum, 0, FL_LOWER_TO_LOWEST);
                    }
                    83 => {
                        self.ev_do_floor(linenum, 0, FL_LOWER);
                    }
                    84 => {
                        self.ev_do_floor(linenum, 0, FL_LOWER_AND_CHANGE);
                    }
                    86 => {
                        self.ev_do_door(linenum, 0, DOOR_OPEN);
                    }
                    87 => {
                        self.ev_do_plat(linenum, PL_PERPETUAL, 0);
                    }
                    88 => {
                        self.ev_do_plat(linenum, PL_DWUS, 0);
                    }
                    89 => self.ev_stop_plat(linenum),
                    90 => {
                        self.ev_do_door(linenum, 0, DOOR_NORMAL);
                    }
                    91 => {
                        self.ev_do_floor(linenum, 0, FL_RAISE);
                    }
                    92 => {
                        self.ev_do_floor(linenum, 0, FL_RAISE24);
                    }
                    93 => {
                        self.ev_do_floor(linenum, 0, FL_RAISE24_CHANGE);
                    }
                    94 => {
                        self.ev_do_floor(linenum, 0, FL_RAISE_CRUSH);
                    }
                    95 => {
                        self.ev_do_plat(linenum, PL_RAISE_NEAREST_CHANGE, 0);
                    }
                    96 => {
                        self.ev_do_floor(linenum, 0, FL_RAISE_TO_TEXTURE);
                    }
                    97 => {
                        self.ev_teleport(linenum, side, thing);
                    }
                    98 => {
                        self.ev_do_floor(linenum, 0, FL_TURBO_LOWER);
                    }
                    105 => {
                        self.ev_do_door(linenum, 0, DOOR_BLAZE_RAISE);
                    }
                    106 => {
                        self.ev_do_door(linenum, 0, DOOR_BLAZE_OPEN);
                    }
                    107 => {
                        self.ev_do_door(linenum, 0, DOOR_BLAZE_CLOSE);
                    }
                    120 => {
                        self.ev_do_plat(linenum, PL_BLAZE_DWUS, 0);
                    }
                    124 => self.secret_exit_level(),
                    126 => {
                        if !is_player {
                            self.ev_teleport(linenum, side, thing);
                        }
                    }
                    128 => {
                        self.ev_do_floor(linenum, 0, FL_RAISE_TO_NEAREST);
                    }
                    129 => {
                        self.ev_do_floor(linenum, 0, FL_RAISE_TURBO);
                    }
                    _ => {}
                }
            }
        }
        if once {
            self.lv.lines[l].special = 0;
        }
    }

    pub fn use_special_line(&mut self, thing: i32, line: i32, side: i32) -> bool {
        let l = line as usize;
        let special = self.lv.lines[l].special;
        if side != 0 {
            if special == 124 {
                return true;
            }
            return false;
        }
        if self.mo(thing).player < 0 {
            if self.lv.lines[l].flags & crate::level::ML_SECRET != 0 {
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
                    self.change_switch_texture(line, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(line, false), false),
            9 => sw!(self.ev_do_donut(line), false),
            11 => {
                self.change_switch_texture(line, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(line, 0, FL_RAISE_TO_NEAREST), false),
            20 => sw!(self.ev_do_plat(line, PL_RAISE_NEAREST_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(line, PL_DWUS, 0), false),
            23 => sw!(self.ev_do_floor(line, 0, FL_LOWER_TO_LOWEST), false),
            29 => sw!(self.ev_do_door(line, 0, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(line, CE_LOWER_TO_FLOOR), false),
            71 => sw!(self.ev_do_floor(line, 0, FL_TURBO_LOWER), false),
            49 => sw!(self.ev_do_ceiling(line, CE_CRUSH_RAISE), false),
            50 => sw!(self.ev_do_door(line, 0, DOOR_CLOSE), false),
            51 => {
                self.change_switch_texture(line, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(line, 0, FL_RAISE_CRUSH), false),
            101 => sw!(self.ev_do_floor(line, 0, FL_RAISE), false),
            102 => sw!(self.ev_do_floor(line, 0, FL_LOWER), false),
            103 => sw!(self.ev_do_door(line, 0, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(line, 0, DOOR_BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(line, 0, DOOR_BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(line, 0, DOOR_BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(line, PL_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(line, true), false),
            131 => sw!(self.ev_do_floor(line, 0, FL_RAISE_TURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(line, 0, FL_RAISE512), false),
            42 => sw!(self.ev_do_door(line, 0, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(line, CE_LOWER_TO_FLOOR), true),
            45 => sw!(self.ev_do_floor(line, 0, FL_LOWER), true),
            60 => sw!(self.ev_do_floor(line, 0, FL_LOWER_TO_LOWEST), true),
            61 => sw!(self.ev_do_door(line, 0, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(line, PL_DWUS, 0), true),
            63 => sw!(self.ev_do_door(line, 0, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(line, 0, FL_RAISE), true),
            66 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(line, 0, FL_RAISE_CRUSH), true),
            68 => sw!(self.ev_do_plat(line, PL_RAISE_NEAREST_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(line, 0, FL_RAISE_TO_NEAREST), true),
            70 => sw!(self.ev_do_floor(line, 0, FL_TURBO_LOWER), true),
            114 => sw!(self.ev_do_door(line, 0, DOOR_BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(line, 0, DOOR_BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(line, 0, DOOR_BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(line, PL_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(line, 0, FL_RAISE_TURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), true),
            138 => {
                self.ev_light_turn_on(line, 255);
                self.change_switch_texture(line, true);
            }
            139 => {
                self.ev_light_turn_on(line, 35);
                self.change_switch_texture(line, true);
            }
            _ => {}
        }
        true
    }

    pub fn shoot_special_line(&mut self, thing: i32, line: i32) {
        let special = self.lv.lines[line as usize].special;
        if self.mo(thing).player < 0 && special != 46 {
            return;
        }
        match special {
            24 => {
                self.ev_do_floor(line, 0, FL_RAISE);
                self.change_switch_texture(line, false);
            }
            46 => {
                self.ev_do_door(line, 0, DOOR_OPEN);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, PL_RAISE_NEAREST_CHANGE, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }
}
