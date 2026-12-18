//! Doors, floors, stairs, donuts, ceilings, lifts and lights (chapter 08 §0, §4 to §8).
#![allow(dead_code)]
use super::*;
use super::level::ML_TWOSIDED;

pub const MP_OK: i32 = 0;
pub const MP_CRUSHED: i32 = 1;
pub const MP_PASTDEST: i32 = 2;

const VDOORSPEED: Fixed = FRACUNIT * 2;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;

// door types
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE5MIN: i32 = 4;
pub const DOOR_BLAZERAISE: i32 = 5;
pub const DOOR_BLAZEOPEN: i32 = 6;
pub const DOOR_BLAZECLOSE: i32 = 7;
// floor types
pub const FL_LOWER: i32 = 0;
pub const FL_LOWEST: i32 = 1;
pub const FL_TURBOLOWER: i32 = 2;
pub const FL_RAISE: i32 = 3;
pub const FL_RAISENEAREST: i32 = 4;
pub const FL_RAISETEXTURE: i32 = 5;
pub const FL_LOWERCHANGE: i32 = 6;
pub const FL_RAISE24: i32 = 7;
pub const FL_RAISE24CHANGE: i32 = 8;
pub const FL_RAISECRUSH: i32 = 9;
pub const FL_RAISETURBO: i32 = 10;
pub const FL_DONUTRAISE: i32 = 11;
pub const FL_RAISE512: i32 = 12;
// ceiling types
pub const CL_LOWERTOFLOOR: i32 = 0;
pub const CL_RAISETOHIGHEST: i32 = 1;
pub const CL_LOWERANDCRUSH: i32 = 2;
pub const CL_CRUSHRAISE: i32 = 3;
pub const CL_FASTCRUSHRAISE: i32 = 4;
pub const CL_SILENTCRUSHRAISE: i32 = 5;
// plat types
pub const PL_PERPETUAL: i32 = 0;
pub const PL_DWUS: i32 = 1;
pub const PL_RAISECHANGE: i32 = 2;
pub const PL_RAISENEARESTCHANGE: i32 = 3;
pub const PL_BLAZEDWUS: i32 = 4;
// plat status
pub const PS_UP: i32 = 0;
pub const PS_DOWN: i32 = 1;
pub const PS_WAITING: i32 = 2;
pub const PS_STASIS: i32 = 3;

impl Game {
    // ---------- helpers (chapter 08 §0.2) ----------
    pub fn next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lv.lines[li];
        if l.flags & ML_TWOSIDED == 0 { return None; }
        if l.frontsector == sec { return l.backsector; }
        Some(l.frontsector)
    }
    fn neighbors(&self, sec: usize) -> Vec<usize> {
        let mut v = Vec::new();
        for i in 0..self.lv.sectors[sec].linecount {
            let li = self.lv.sec_line(sec, i);
            if let Some(o) = self.next_sector(li, sec) { v.push(o); }
        }
        v
    }
    pub fn lowest_floor(&self, sec: usize) -> Fixed {
        let mut f = self.lv.sectors[sec].floorheight;
        for o in self.neighbors(sec) { f = f.min(self.lv.sectors[o].floorheight); }
        f
    }
    pub fn highest_floor(&self, sec: usize) -> Fixed {
        let mut f = -500 * FRACUNIT;
        for o in self.neighbors(sec) { f = f.max(self.lv.sectors[o].floorheight); }
        f
    }
    pub fn next_floor(&self, sec: usize) -> Fixed {
        let own = self.lv.sectors[sec].floorheight;
        let mut limit = own;
        let mut list: Vec<Fixed> = Vec::new();
        for o in self.neighbors(sec) {
            let f = self.lv.sectors[o].floorheight;
            if f > limit {
                list.push(f);
                if list.len() == 22 { limit = f; }
                if list.len() >= 23 { crate::fatal("Sector with more than 22 adjoining sectors"); }
            }
        }
        list.into_iter().min().unwrap_or(own)
    }
    pub fn lowest_ceiling(&self, sec: usize) -> Fixed {
        let mut c = i32::MAX;
        for o in self.neighbors(sec) { c = c.min(self.lv.sectors[o].ceilingheight); }
        c
    }
    pub fn highest_ceiling(&self, sec: usize) -> Fixed {
        let mut c = 0;
        for o in self.neighbors(sec) { c = c.max(self.lv.sectors[o].ceilingheight); }
        c
    }
    pub fn min_light(&self, sec: usize, max: i32) -> i32 {
        let mut m = max;
        for o in self.neighbors(sec) { m = m.min(self.lv.sectors[o].lightlevel); }
        m
    }
    /// Next sector with the tag after `start` (-1 for the first).
    pub fn find_sector_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.lv.sectors.len() {
            if self.lv.sectors[i].tag == tag { return i as i32; }
            i += 1;
        }
        -1
    }

    pub fn add_mover(&mut self, m: Mover) -> usize {
        self.movers.push(MoverSlot { m, removed: false, paused: false });
        let id = self.movers.len() - 1;
        self.thinkers.push(Th::Mover(id));
        id
    }
    fn remove_mover(&mut self, id: usize) { self.movers[id].removed = true; }

    fn sec_sound(&mut self, sec: usize, name: &str) { self.start_sound_at(sound::Origin::Sector(sec), sound_num(name)); }

    // ---------- §5.1 ----------
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> i32 {
        let crunch = crush != 0;
        if !ceiling {
            let s = &mut self.lv.sectors[sec];
            if direction == -1 {
                if s.floorheight.wrapping_sub(speed) < dest {
                    let last = s.floorheight;
                    s.floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.lv.sectors[sec].floorheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MP_PASTDEST;
                }
                let last = s.floorheight;
                s.floorheight = s.floorheight.wrapping_sub(speed);
                if self.change_sector(sec, crunch) {
                    self.lv.sectors[sec].floorheight = last;
                    self.change_sector(sec, crunch);
                    return MP_CRUSHED;
                }
            } else if direction == 1 {
                if s.floorheight.wrapping_add(speed) > dest {
                    let last = s.floorheight;
                    s.floorheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.lv.sectors[sec].floorheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MP_PASTDEST;
                }
                let last = s.floorheight;
                s.floorheight = s.floorheight.wrapping_add(speed);
                if self.change_sector(sec, crunch) {
                    if crush == 1 { return MP_CRUSHED; }
                    self.lv.sectors[sec].floorheight = last;
                    self.change_sector(sec, crunch);
                    return MP_CRUSHED;
                }
            }
        } else {
            let s = &mut self.lv.sectors[sec];
            if direction == -1 {
                if s.ceilingheight.wrapping_sub(speed) < dest {
                    let last = s.ceilingheight;
                    s.ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.lv.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MP_PASTDEST;
                }
                let last = s.ceilingheight;
                s.ceilingheight = s.ceilingheight.wrapping_sub(speed);
                if self.change_sector(sec, crunch) {
                    if crush == 1 { return MP_CRUSHED; }
                    self.lv.sectors[sec].ceilingheight = last;
                    self.change_sector(sec, crunch);
                    return MP_CRUSHED;
                }
            } else if direction == 1 {
                if s.ceilingheight.wrapping_add(speed) > dest {
                    let last = s.ceilingheight;
                    s.ceilingheight = dest;
                    if self.change_sector(sec, crunch) {
                        self.lv.sectors[sec].ceilingheight = last;
                        self.change_sector(sec, crunch);
                    }
                    return MP_PASTDEST;
                }
                s.ceilingheight = s.ceilingheight.wrapping_add(speed);
                self.change_sector(sec, crunch);
            }
        }
        MP_OK
    }

    pub fn run_mover(&mut self, id: usize) {
        let m = self.movers[id].m.clone();
        match m {
            Mover::Door(d) => self.t_door(id, d),
            Mover::Floor(f) => self.t_floor(id, f),
            Mover::Ceiling(c) => self.t_ceiling(id, c),
            Mover::Plat(p) => self.t_plat(id, p),
            Mover::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = f.sector;
                    if self.lv.sectors[s].lightlevel == f.maxlight {
                        self.lv.sectors[s].lightlevel = f.minlight;
                        f.count = (self.rng.p() & f.mintime) + 1;
                    } else {
                        self.lv.sectors[s].lightlevel = f.maxlight;
                        f.count = (self.rng.p() & f.maxtime) + 1;
                    }
                }
                self.movers[id].m = Mover::Flash(f);
            }
            Mover::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = f.sector;
                    if self.lv.sectors[s].lightlevel == f.minlight {
                        self.lv.sectors[s].lightlevel = f.maxlight;
                        f.count = f.brighttime;
                    } else {
                        self.lv.sectors[s].lightlevel = f.minlight;
                        f.count = f.darktime;
                    }
                }
                self.movers[id].m = Mover::Strobe(f);
            }
            Mover::Glow(mut g) => {
                let s = &mut self.lv.sectors[g.sector];
                if g.direction == -1 {
                    s.lightlevel -= 8;
                    if s.lightlevel <= g.minlight { s.lightlevel += 8; g.direction = 1; }
                } else if g.direction == 1 {
                    s.lightlevel += 8;
                    if s.lightlevel >= g.maxlight { s.lightlevel -= 8; g.direction = -1; }
                }
                self.movers[id].m = Mover::Glow(g);
            }
            Mover::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.rng.p() & 3) * 16;
                    let s = &mut self.lv.sectors[f.sector];
                    if s.lightlevel - amount < f.minlight { s.lightlevel = f.minlight; } else { s.lightlevel = f.maxlight - amount; }
                    f.count = 4;
                }
                self.movers[id].m = Mover::Fire(f);
            }
        }
    }

    // ---------- doors ----------
    fn end_attached(&mut self, id: usize, sec: usize) {
        self.lv.sectors[sec].specialdata = None;
        self.remove_mover(id);
    }

    fn t_door(&mut self, id: usize, mut d: Door) {
        let sec = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        DOOR_BLAZERAISE => { d.direction = -1; self.sec_sound(sec, "bdcls"); }
                        DOOR_NORMAL => { d.direction = -1; self.sec_sound(sec, "dorcls"); }
                        DOOR_CLOSE30OPEN => { d.direction = 1; self.sec_sound(sec, "doropn"); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.typ == DOOR_RAISE5MIN {
                    d.direction = 1;
                    d.typ = DOOR_NORMAL;
                    self.sec_sound(sec, "doropn");
                }
            }
            -1 => {
                let fh = self.lv.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, true, d.direction);
                if res == MP_PASTDEST {
                    match d.typ {
                        DOOR_BLAZERAISE | DOOR_BLAZECLOSE => { self.end_attached(id, sec); self.sec_sound(sec, "bdcls"); }
                        DOOR_NORMAL | DOOR_CLOSE => { self.end_attached(id, sec); }
                        DOOR_CLOSE30OPEN => { d.direction = 0; d.topcountdown = 35 * 30; }
                        _ => {}
                    }
                } else if res == MP_CRUSHED {
                    match d.typ {
                        DOOR_BLAZECLOSE | DOOR_CLOSE => {}
                        _ => { d.direction = 1; self.sec_sound(sec, "doropn"); }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, true, d.direction);
                if res == MP_PASTDEST {
                    match d.typ {
                        DOOR_BLAZERAISE | DOOR_NORMAL => { d.direction = 0; d.topcountdown = d.topwait; }
                        DOOR_CLOSE30OPEN | DOOR_BLAZEOPEN | DOOR_OPEN => { self.end_attached(id, sec); }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if !self.movers[id].removed { self.movers[id].m = Mover::Door(d); }
    }

    pub fn ev_do_door(&mut self, line: Option<usize>, tag: i32, typ: i32) -> bool {
        let _ = line;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut d = Door { typ, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ceil = self.lv.sectors[sec].ceilingheight;
            match typ {
                DOOR_BLAZECLOSE => {
                    d.topheight = self.lowest_ceiling(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1; d.speed = VDOORSPEED * 4;
                    self.sec_sound(sec, "bdcls");
                }
                DOOR_CLOSE => {
                    d.topheight = self.lowest_ceiling(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.sec_sound(sec, "dorcls");
                }
                DOOR_CLOSE30OPEN => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.sec_sound(sec, "dorcls");
                }
                DOOR_BLAZERAISE | DOOR_BLAZEOPEN => {
                    d.direction = 1;
                    d.topheight = self.lowest_ceiling(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ceil { self.sec_sound(sec, "bdopn"); }
                }
                DOOR_NORMAL | DOOR_OPEN => {
                    d.direction = 1;
                    d.topheight = self.lowest_ceiling(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ceil { self.sec_sound(sec, "doropn"); }
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Door(d));
            self.lv.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    fn has_key(&self, p: usize, color: usize) -> bool {
        // color: 0 blue, 1 yellow, 2 red
        self.players[p].cards[color] || self.players[p].cards[color + 3]
    }

    pub fn ev_do_locked_door(&mut self, li: usize, typ: i32, thing: Mid) -> bool {
        let p = match self.mobjs[thing].player { Some(p) => p, None => return false };
        let (color, key) = match self.lv.lines[li].special {
            99 | 133 => (0, "need blue key for switch"),
            134 | 135 => (2, "need red key for switch"),
            136 | 137 => (1, "need yellow key for switch"),
            _ => return self.ev_do_door(Some(li), self.lv.lines[li].tag, typ),
        };
        if !self.has_key(p, color) {
            self.set_msg(p, key);
            self.start_sound(None, sound_num("oof"));
            return false;
        }
        self.ev_do_door(Some(li), self.lv.lines[li].tag, typ)
    }

    pub fn ev_vertical_door(&mut self, li: usize, thing: Mid) {
        let player = self.mobjs[thing].player;
        let special = self.lv.lines[li].special;
        let need = match special { 26 | 32 => Some((0, "need blue key for door")), 27 | 34 => Some((1, "need yellow key for door")), 28 | 33 => Some((2, "need red key for door")), _ => None };
        if let Some((color, key)) = need {
            let p = match player { Some(p) => p, None => return };
            if !self.has_key(p, color) {
                self.set_msg(p, key);
                self.start_sound(None, sound_num("oof"));
                return;
            }
        }
        let l = &self.lv.lines[li];
        if l.sidenum[1] == -1 { crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef"); }
        let sec = self.lv.sides[l.sidenum[1] as usize].sector;
        if let Some(mid) = self.lv.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // the value at the place of a door's direction
                let is_player = player.is_some();
                let change = |v: i32| -> i32 { if v == -1 { 1 } else if is_player { -1 } else { v } };
                match &mut self.movers[mid].m {
                    Mover::Door(d) => d.direction = change(d.direction),
                    Mover::Plat(p) => p.wait = change(p.wait),
                    Mover::Ceiling(c) => c.speed = change(c.speed),
                    Mover::Floor(f) => f.newspecial = change(f.newspecial),
                    _ => {}
                }
                return;
            }
        }
        if special == 117 || special == 118 { self.sec_sound(sec, "bdopn"); } else { self.sec_sound(sec, "doropn"); }
        let mut d = Door { typ: DOOR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.typ = DOOR_NORMAL,
            31..=34 => { d.typ = DOOR_OPEN; self.lv.lines[li].special = 0; }
            117 => { d.typ = DOOR_BLAZERAISE; d.speed = VDOORSPEED * 4; }
            118 => { d.typ = DOOR_BLAZEOPEN; self.lv.lines[li].special = 0; d.speed = VDOORSPEED * 4; }
            _ => {}
        }
        d.topheight = self.lowest_ceiling(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_mover(Mover::Door(d));
        self.lv.sectors[sec].specialdata = Some(id);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { typ: DOOR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        let id = self.add_mover(Mover::Door(d));
        self.lv.sectors[sec].specialdata = Some(id);
        self.lv.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in_5(&mut self, sec: usize) {
        let top = self.lowest_ceiling(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door { typ: DOOR_RAISE5MIN, sector: sec, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let id = self.add_mover(Mover::Door(d));
        self.lv.sectors[sec].specialdata = Some(id);
        self.lv.sectors[sec].special = 0;
    }

    // ---------- floors ----------
    fn t_floor(&mut self, id: usize, f: Floor) {
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 { self.sec_sound(sec, "stnmov"); }
        if res == MP_PASTDEST {
            self.lv.sectors[sec].specialdata = None;
            if (f.direction == 1 && f.typ == FL_DONUTRAISE) || (f.direction == -1 && f.typ == FL_LOWERCHANGE) {
                self.lv.sectors[sec].special = f.newspecial;
                self.lv.sectors[sec].floorpic = f.texture;
            }
            self.remove_mover(id);
            self.sec_sound(sec, "pstop");
        }
    }

    /// `line` is None for the bosses' deaths (a made-up line with only a tag).
    pub fn ev_do_floor(&mut self, line: Option<usize>, tag: i32, typ: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let s = self.lv.sectors[sec].clone();
            let mut f = Floor { typ, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match typ {
                FL_LOWER => { f.direction = -1; f.floordestheight = self.highest_floor(sec); }
                FL_LOWEST => { f.direction = -1; f.floordestheight = self.lowest_floor(sec); }
                FL_TURBOLOWER => {
                    f.direction = -1; f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.highest_floor(sec);
                    if f.floordestheight != s.floorheight { f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT); }
                }
                FL_RAISE | FL_RAISECRUSH => {
                    if typ == FL_RAISECRUSH { f.crush = 1; }
                    f.direction = 1;
                    f.floordestheight = self.lowest_ceiling(sec);
                    if f.floordestheight > s.ceilingheight { f.floordestheight = s.ceilingheight; }
                    if typ == FL_RAISECRUSH { f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT); }
                }
                FL_RAISETURBO => { f.direction = 1; f.speed = FLOORSPEED * 4; f.floordestheight = self.next_floor(sec); }
                FL_RAISENEAREST => { f.direction = 1; f.floordestheight = self.next_floor(sec); }
                FL_RAISE24 => { f.direction = 1; f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT); }
                FL_RAISE512 => { f.direction = 1; f.floordestheight = s.floorheight.wrapping_add(512 * FRACUNIT); }
                FL_RAISE24CHANGE => {
                    f.direction = 1; f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                    if let Some(li) = line {
                        let fs = self.lv.lines[li].frontsector;
                        self.lv.sectors[sec].floorpic = self.lv.sectors[fs].floorpic;
                        self.lv.sectors[sec].special = self.lv.sectors[fs].special;
                    }
                }
                FL_RAISETEXTURE => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    for i in 0..s.linecount {
                        let li = self.lv.sec_line(sec, i);
                        let l = &self.lv.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                let sn = l.sidenum[side];
                                if sn < 0 { continue; }
                                let bt = self.lv.sides[sn as usize].bottomtexture;
                                let h = self.res.tex_height(bt) << FRACBITS;
                                if h < minsize { minsize = h; }
                            }
                        }
                    }
                    f.floordestheight = s.floorheight.wrapping_add(minsize);
                }
                FL_LOWERCHANGE => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor(sec);
                    f.texture = s.floorpic;
                    let mut count = s.linecount;
                    let mut i = 0;
                    let base = s.lines_start;
                    while i < count {
                        if base + i >= self.lv.linebuffer.len() { break; }
                        let li = self.lv.linebuffer[base + i];
                        let l = &self.lv.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            let front = self.lv.sides[l.sidenum[0] as usize].sector;
                            let other = if front == sec {
                                if l.sidenum[1] < 0 { i += 1; continue; }
                                self.lv.sides[l.sidenum[1] as usize].sector
                            } else { front };
                            count = self.lv.sectors[other].linecount;
                            if self.lv.sectors[other].floorheight == f.floordestheight {
                                f.texture = self.lv.sectors[other].floorpic;
                                f.newspecial = self.lv.sectors[other].special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Floor(f));
            self.lv.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum: i32 = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_tag(tag, secnum);
            if secnum < 0 { break; }
            let mut sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut height = self.lv.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { typ: 0, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let id = self.add_mover(Mover::Floor(f));
            self.lv.sectors[sec].specialdata = Some(id);
            let texture = self.lv.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.lv.sectors[sec].linecount {
                    let li = self.lv.sec_line(sec, i);
                    let l = &self.lv.lines[li];
                    if l.flags & ML_TWOSIDED == 0 { continue; }
                    if l.frontsector != sec { continue; }
                    let tsec = match l.backsector { Some(b) => b, None => continue };
                    if self.lv.sectors[tsec].floorpic != texture { continue; }
                    height = height.wrapping_add(stairsize);
                    if self.lv.sectors[tsec].specialdata.is_some() { continue; }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = Floor { typ: 0, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let id = self.add_mover(Mover::Floor(f));
                    self.lv.sectors[sec].specialdata = Some(id);
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    pub fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_tag(tag, secnum);
            if secnum < 0 { break; }
            let s1 = secnum as usize;
            if self.lv.sectors[s1].specialdata.is_some() { continue; }
            rtn = true;
            let l0 = self.lv.sec_line(s1, 0);
            let s2 = match self.next_sector(l0, s1) { Some(s) => s, None => break };
            for i in 0..self.lv.sectors[s2].linecount {
                let li = self.lv.sec_line(s2, i);
                let l = &self.lv.lines[li];
                if l.backsector == Some(s1) { continue; }
                let (dest, pic) = match l.backsector {
                    Some(s3) => (self.lv.sectors[s3].floorheight, self.lv.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = Floor { typ: FL_DONUTRAISE, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: dest, speed: FLOORSPEED / 2 };
                let id = self.add_mover(Mover::Floor(f));
                self.lv.sectors[s2].specialdata = Some(id);
                let f = Floor { typ: FL_LOWER, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: dest, speed: FLOORSPEED / 2 };
                let id = self.add_mover(Mover::Floor(f));
                self.lv.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---------- ceilings ----------
    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeceilings[i] == Some(id) {
                if let Mover::Ceiling(c) = &self.movers[id].m { let s = c.sector; self.lv.sectors[s].specialdata = None; }
                self.remove_mover(id);
                self.activeceilings[i] = None;
                break;
            }
        }
    }

    fn t_ceiling(&mut self, id: usize, mut c: Ceiling) {
        let sec = c.sector;
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.typ != CL_SILENTCRUSHRAISE { self.sec_sound(sec, "stnmov"); }
                if res == MP_PASTDEST {
                    match c.typ {
                        CL_RAISETOHIGHEST => { self.movers[id].m = Mover::Ceiling(c); self.remove_active_ceiling(id); return; }
                        CL_SILENTCRUSHRAISE => { self.sec_sound(sec, "pstop"); c.direction = -1; }
                        CL_FASTCRUSHRAISE | CL_CRUSHRAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.typ != CL_SILENTCRUSHRAISE { self.sec_sound(sec, "stnmov"); }
                if res == MP_PASTDEST {
                    match c.typ {
                        CL_SILENTCRUSHRAISE => { self.sec_sound(sec, "pstop"); c.speed = CEILSPEED; c.direction = 1; }
                        CL_CRUSHRAISE => { c.speed = CEILSPEED; c.direction = 1; }
                        CL_FASTCRUSHRAISE => c.direction = 1,
                        CL_LOWERANDCRUSH | CL_LOWERTOFLOOR => { self.movers[id].m = Mover::Ceiling(c); self.remove_active_ceiling(id); return; }
                        _ => {}
                    }
                } else if res == MP_CRUSHED {
                    match c.typ {
                        CL_SILENTCRUSHRAISE | CL_CRUSHRAISE | CL_LOWERANDCRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.movers[id].m = Mover::Ceiling(c);
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut self.movers[id].m {
                    if c.tag == tag && c.direction == 0 { c.direction = c.olddirection; }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut self.movers[id].m {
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

    pub fn ev_do_ceiling(&mut self, tag: i32, typ: i32) -> bool {
        if matches!(typ, CL_FASTCRUSHRAISE | CL_SILENTCRUSHRAISE | CL_CRUSHRAISE) { self.activate_in_stasis_ceiling(tag); }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let s = self.lv.sectors[sec].clone();
            let mut c = Ceiling { typ, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: s.tag, olddirection: 0 };
            match typ {
                CL_FASTCRUSHRAISE => {
                    c.crush = 1; c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1; c.speed = CEILSPEED * 2;
                }
                CL_SILENTCRUSHRAISE | CL_CRUSHRAISE | CL_LOWERANDCRUSH | CL_LOWERTOFLOOR => {
                    if typ == CL_SILENTCRUSHRAISE || typ == CL_CRUSHRAISE { c.crush = 1; c.topheight = s.ceilingheight; }
                    c.bottomheight = s.floorheight;
                    if typ != CL_LOWERTOFLOOR { c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT); }
                    c.direction = -1;
                }
                CL_RAISETOHIGHEST => { c.topheight = self.highest_ceiling(sec); c.direction = 1; }
                _ => {}
            }
            let id = self.add_mover(Mover::Ceiling(c));
            self.lv.sectors[sec].specialdata = Some(id);
            if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) { self.activeceilings[slot] = Some(id); }
        }
        rtn
    }

    // ---------- lifts ----------
    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeplats[i] == Some(id) {
                if let Mover::Plat(p) = &self.movers[id].m { let s = p.sector; self.lv.sectors[s].specialdata = None; }
                self.remove_mover(id);
                self.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn t_plat(&mut self, id: usize, mut p: Plat) {
        let sec = p.sector;
        match p.status {
            PS_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                if (p.typ == PL_RAISECHANGE || p.typ == PL_RAISENEARESTCHANGE) && self.leveltime & 7 == 0 { self.sec_sound(sec, "stnmov"); }
                if res == MP_CRUSHED && p.crush == 0 {
                    p.count = p.wait; p.status = PS_DOWN; self.sec_sound(sec, "pstart");
                } else if res == MP_PASTDEST {
                    p.count = p.wait; p.status = PS_WAITING; self.sec_sound(sec, "pstop");
                    if matches!(p.typ, PL_BLAZEDWUS | PL_DWUS | PL_RAISECHANGE | PL_RAISENEARESTCHANGE) {
                        self.movers[id].m = Mover::Plat(p);
                        self.remove_active_plat(id);
                        return;
                    }
                }
            }
            PS_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, false, -1);
                if res == MP_PASTDEST { p.count = p.wait; p.status = PS_WAITING; self.sec_sound(sec, "pstop"); }
            }
            PS_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.lv.sectors[sec].floorheight == p.low { PS_UP } else { PS_DOWN };
                    self.sec_sound(sec, "pstart");
                }
            }
            _ => {}
        }
        self.movers[id].m = Mover::Plat(p);
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let Mover::Plat(p) = &mut self.movers[id].m {
                    if p.tag == tag && p.status == PS_STASIS { p.status = p.oldstatus; }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let Mover::Plat(p) = &mut self.movers[id].m {
                    if p.status != PS_STASIS && p.tag == tag { p.oldstatus = p.status; p.status = PS_STASIS; }
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, li: usize, typ: i32, amount: i32) -> bool {
        let tag = self.lv.lines[li].tag;
        if typ == PL_PERPETUAL { self.activate_in_stasis_plat(tag); }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let fh = self.lv.sectors[sec].floorheight;
            let mut p = Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, typ };
            let front = self.lv.sides[self.lv.lines[li].sidenum[0] as usize].sector;
            match typ {
                PL_RAISENEARESTCHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.lv.sectors[sec].floorpic = self.lv.sectors[front].floorpic;
                    p.high = self.next_floor(sec);
                    p.wait = 0; p.status = PS_UP;
                    self.lv.sectors[sec].special = 0;
                    self.sec_sound(sec, "stnmov");
                }
                PL_RAISECHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.lv.sectors[sec].floorpic = self.lv.sectors[front].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0; p.status = PS_UP;
                    self.sec_sound(sec, "stnmov");
                }
                PL_DWUS | PL_BLAZEDWUS => {
                    p.speed = if typ == PL_DWUS { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    p.low = self.lowest_floor(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = fh;
                    p.wait = 35 * 3; p.status = PS_DOWN;
                    self.sec_sound(sec, "pstart");
                }
                PL_PERPETUAL => {
                    p.low = self.lowest_floor(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = self.highest_floor(sec);
                    if p.high < fh { p.high = fh; }
                    p.wait = 35 * 3;
                    p.status = self.rng.p() & 1;
                    self.sec_sound(sec, "pstart");
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Plat(p));
            self.lv.sectors[sec].specialdata = Some(id);
            match self.activeplats.iter().position(|x| x.is_none()) {
                Some(slot) => self.activeplats[slot] = Some(id),
                None => crate::fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    // ---------- lights ----------
    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let maxlight = self.lv.sectors[sec].lightlevel;
        let minlight = self.min_light(sec, maxlight);
        let count = (self.rng.p() & 64) + 1;
        self.add_mover(Mover::Flash(LightFlash { sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }
    pub fn spawn_strobe(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let maxlight = self.lv.sectors[sec].lightlevel;
        let mut minlight = self.min_light(sec, maxlight);
        if minlight == maxlight { minlight = 0; }
        self.lv.sectors[sec].special = 0;
        let count = if in_sync { 1 } else { (self.rng.p() & 7) + 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime, brighttime: 5 }));
    }
    pub fn spawn_glow(&mut self, sec: usize) {
        let maxlight = self.lv.sectors[sec].lightlevel;
        let minlight = self.min_light(sec, maxlight);
        self.add_mover(Mover::Glow(Glow { sector: sec, minlight, maxlight, direction: -1 }));
        self.lv.sectors[sec].special = 0;
    }
    pub fn spawn_fire(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let maxlight = self.lv.sectors[sec].lightlevel;
        let minlight = self.min_light(sec, maxlight) + 16;
        self.add_mover(Mover::Fire(Fire { sector: sec, count: 4, maxlight, minlight }));
    }
    pub fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            self.spawn_strobe(sec, 35, false);
        }
    }
    pub fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for s in 0..self.lv.sectors.len() {
            if self.lv.sectors[s].tag != tag { continue; }
            let mut min = self.lv.sectors[s].lightlevel;
            for o in self.neighbors(s) { min = min.min(self.lv.sectors[o].lightlevel); }
            self.lv.sectors[s].lightlevel = min;
        }
    }
    pub fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for s in 0..self.lv.sectors.len() {
            if self.lv.sectors[s].tag != tag { continue; }
            if bright == 0 {
                for o in self.neighbors(s) { if self.lv.sectors[o].lightlevel > bright { bright = self.lv.sectors[o].lightlevel; } }
            }
            self.lv.sectors[s].lightlevel = bright;
        }
    }
}
