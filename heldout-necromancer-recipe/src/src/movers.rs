//! Doors, floors, stairs, donut, ceilings and lifts (chapter 08 §5–§8).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::wad::fatal;

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MoveResult { Ok, Crushed, PastDest }

macro_rules! mover_get {
    ($g:expr, $id:expr, $variant:ident) => {
        match &$g.movers[$id].kind { MoverKind::$variant(x) => x.clone(), _ => unreachable!() }
    };
}

impl Game {
    fn set_plane(&mut self, s: usize, floor: bool, v: Fixed) {
        if floor { self.level.sectors[s].floorheight = v; } else { self.level.sectors[s].ceilingheight = v; }
    }
    fn plane(&self, s: usize, floor: bool) -> Fixed {
        if floor { self.level.sectors[s].floorheight } else { self.level.sectors[s].ceilingheight }
    }

    /// §5.1. `floor` = move the floor (else the ceiling).
    pub fn move_plane(&mut self, s: usize, speed: Fixed, dest: Fixed, crush: i32, floor: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        let last = self.plane(s, floor);
        if direction == -1 {
            if last.wrapping_sub(speed) < dest {
                self.set_plane(s, floor, dest);
                if self.change_sector(s, crunch) {
                    self.set_plane(s, floor, last);
                    self.change_sector(s, crunch);
                }
                return MoveResult::PastDest;
            }
            self.set_plane(s, floor, last.wrapping_sub(speed));
            if self.change_sector(s, crunch) {
                if !floor && crush == 1 { return MoveResult::Crushed; }
                self.set_plane(s, floor, last);
                self.change_sector(s, crunch);
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if last.wrapping_add(speed) > dest {
                self.set_plane(s, floor, dest);
                if self.change_sector(s, crunch) {
                    self.set_plane(s, floor, last);
                    self.change_sector(s, crunch);
                }
                return MoveResult::PastDest;
            }
            self.set_plane(s, floor, last.wrapping_add(speed));
            let flag = self.change_sector(s, crunch);
            if flag && floor {
                if crush == 1 { return MoveResult::Crushed; }
                self.set_plane(s, floor, last);
                self.change_sector(s, crunch);
                return MoveResult::Crushed;
            }
        }
        MoveResult::Ok
    }

    fn sec_sound(&mut self, s: usize, sfx: usize) { self.start_sound(SoundOrigin::Sector(s), sfx); }

    fn end_mover(&mut self, id: usize, s: usize) {
        self.level.sectors[s].specialdata = None;
        self.remove_mover(id);
    }

    // ---------------- doors ----------------
    pub fn t_vertical_door(&mut self, id: usize) {
        let mut d = mover_get!(self, id, Door);
        let s = d.sector;
        let mut ended = false;
        match d.direction {
            0 => {
                d.topcountdown = d.topcountdown.wrapping_sub(1);
                if d.topcountdown == 0 {
                    match d.type_ {
                        5 => { d.direction = -1; self.sec_sound(s, SFX_BDCLS); }
                        0 => { d.direction = -1; self.sec_sound(s, SFX_DORCLS); }
                        1 => { d.direction = 1; self.sec_sound(s, SFX_DOROPN); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown = d.topcountdown.wrapping_sub(1);
                if d.topcountdown == 0 && d.type_ == 4 {
                    d.direction = 1; d.type_ = 0; self.sec_sound(s, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.level.sectors[s].floorheight;
                let res = self.move_plane(s, d.speed, fh, 0, false, -1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        5 | 7 => { self.end_mover(id, s); ended = true; self.sec_sound(s, SFX_BDCLS); }
                        0 | 2 => { self.end_mover(id, s); ended = true; }
                        1 => { d.direction = 0; d.topcountdown = 35 * 30; }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        7 | 2 => {}
                        _ => { d.direction = 1; self.sec_sound(s, SFX_DOROPN); }
                    }
                }
            }
            1 => {
                let res = self.move_plane(s, d.speed, d.topheight, 0, false, 1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        5 | 0 => { d.direction = 0; d.topcountdown = d.topwait; }
                        1 | 6 | 3 => { self.end_mover(id, s); ended = true; }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let _ = ended;
        self.movers[id].kind = MoverKind::Door(d);
    }

    fn new_door(&mut self, s: usize, d: Door) -> usize {
        let id = self.add_mover(MoverKind::Door(d));
        self.level.sectors[s].specialdata = Some(id);
        id
    }

    pub fn ev_do_door(&mut self, tag: i32, type_: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let ceil = self.level.sectors[s].ceilingheight;
            let mut d = Door { type_, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let low = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
            let mut sound = None;
            match type_ {
                7 => { d.topheight = low; d.direction = -1; d.speed = VDOORSPEED * 4; sound = Some(SFX_BDCLS); }
                2 => { d.topheight = low; d.direction = -1; sound = Some(SFX_DORCLS); }
                1 => { d.topheight = ceil; d.direction = -1; sound = Some(SFX_DORCLS); }
                5 | 6 => { d.direction = 1; d.topheight = low; d.speed = VDOORSPEED * 4; if low != ceil { sound = Some(SFX_BDOPN); } }
                0 | 3 => { d.direction = 1; d.topheight = low; if low != ceil { sound = Some(SFX_DOROPN); } }
                _ => {}
            }
            self.new_door(s, d);
            if let Some(sfx) = sound { self.sec_sound(s, sfx); }
        }
        rtn
    }

    fn need_key(&mut self, p: usize, a: usize, b: usize, msg: &str) -> bool {
        if !self.players[p].cards[a] && !self.players[p].cards[b] {
            self.players[p].message = Some(self.text(msg));
            self.start_sound(SoundOrigin::None, SFX_OOF);
            return true;
        }
        false
    }

    pub fn ev_do_locked_door(&mut self, ln: usize, type_: i32, thing: usize) -> bool {
        let Some(p) = self.mobjs[thing].player else { return false; };
        let special = self.level.lines[ln].special;
        let missing = match special {
            99 | 133 => self.need_key(p, IT_BLUECARD, IT_BLUESKULL, "need blue key for switch"),
            134 | 135 => self.need_key(p, IT_REDCARD, IT_REDSKULL, "need red key for switch"),
            136 | 137 => self.need_key(p, IT_YELLOWCARD, IT_YELLOWSKULL, "need yellow key for switch"),
            _ => false,
        };
        if missing { return false; }
        let tag = self.level.lines[ln].tag;
        self.ev_do_door(tag, type_)
    }

    pub fn ev_vertical_door(&mut self, ln: usize, thing: usize) {
        let special = self.level.lines[ln].special;
        let player = self.mobjs[thing].player;
        let key = match special {
            26 | 32 => Some((IT_BLUECARD, IT_BLUESKULL, "need blue key for door")),
            27 | 34 => Some((IT_YELLOWCARD, IT_YELLOWSKULL, "need yellow key for door")),
            28 | 33 => Some((IT_REDCARD, IT_REDSKULL, "need red key for door")),
            _ => None,
        };
        if let Some((a, b, m)) = key {
            let Some(p) = player else { return; };
            if self.need_key(p, a, b, m) { return; }
        }
        let back = self.level.lines[ln].sidenum[1];
        if back < 0 { fatal("EV_VerticalDoor: DR special type on 1-sided linedef"); }
        let s = self.level.sides[back as usize].sector;
        if let Some(md) = self.level.sectors[s].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // The attached mover's "direction" slot (§5.4).
                let is_player = player.is_some();
                let fix = |v: i32| -> Option<i32> {
                    if v == -1 { Some(1) } else if is_player { Some(-1) } else { None }
                };
                match &mut self.movers[md].kind {
                    MoverKind::Door(d) => { if let Some(v) = fix(d.direction) { d.direction = v; } }
                    MoverKind::Plat(p) => { if let Some(v) = fix(p.wait) { p.wait = v; } }
                    MoverKind::Ceiling(c) => { if let Some(v) = fix(c.speed) { c.speed = v; } }
                    MoverKind::Floor(f) => { if let Some(v) = fix(f.newspecial) { f.newspecial = v; } }
                    _ => {}
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sec_sound(s, SFX_BDOPN),
            _ => self.sec_sound(s, SFX_DOROPN),
        }
        let mut d = Door { type_: 0, sector: s, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.type_ = 0,
            31 | 32 | 33 | 34 => { d.type_ = 3; self.level.lines[ln].special = 0; }
            117 => { d.type_ = 5; d.speed = VDOORSPEED * 4; }
            118 => { d.type_ = 6; self.level.lines[ln].special = 0; d.speed = VDOORSPEED * 4; }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
        self.new_door(s, d);
    }

    pub fn spawn_door_close_in_30(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let d = Door { type_: 0, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        self.new_door(s, d);
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let top = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
        let d = Door { type_: 4, sector: s, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        self.new_door(s, d);
    }

    // ---------------- floors ----------------
    pub fn t_move_floor(&mut self, id: usize) {
        let f = mover_get!(self, id, Floor);
        let s = f.sector;
        let res = self.move_plane(s, f.speed, f.floordestheight, f.crush, true, f.direction);
        if self.leveltime & 7 == 0 { self.sec_sound(s, SFX_STNMOV); }
        if res == MoveResult::PastDest {
            self.level.sectors[s].specialdata = None;
            if (f.direction == 1 && f.type_ == 11) || (f.direction == -1 && f.type_ == 6) {
                self.level.sectors[s].special = f.newspecial;
                self.level.sectors[s].floorpic = f.texture;
            }
            self.remove_mover(id);
            if self.gameversion != GameVersion::V1_2 { self.sec_sound(s, SFX_PSTOP); }
        }
    }

    fn new_floor(&mut self, f: Floor) -> usize {
        let s = f.sector;
        let id = self.add_mover(MoverKind::Floor(f));
        self.level.sectors[s].specialdata = Some(id);
        id
    }

    pub fn ev_do_floor(&mut self, ln: usize, type_: i32) -> bool {
        let tag = self.level.lines[ln].tag;
        self.ev_do_floor_impl(tag, Some(ln), type_)
    }
    pub fn ev_do_floor_tag(&mut self, tag: i32, type_: i32) -> bool { self.ev_do_floor_impl(tag, None, type_) }
    pub fn ev_do_door_tag(&mut self, tag: i32, type_: i32) -> bool { self.ev_do_door(tag, type_) }

    fn ev_do_floor_impl(&mut self, tag: i32, ln: Option<usize>, type_: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let fh = self.level.sectors[s].floorheight;
            let mut f = Floor { type_, crush: 0, sector: s, direction: 1, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match type_ {
                0 => { f.direction = -1; f.floordestheight = self.find_highest_floor_surrounding(s); }
                1 => { f.direction = -1; f.floordestheight = self.find_lowest_floor_surrounding(s); }
                2 => {
                    f.direction = -1; f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                    if f.floordestheight != fh || self.gameversion == GameVersion::V1_2 {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                3 | 9 => {
                    if type_ == 9 { f.crush = 1; }
                    let mut d = self.find_lowest_ceiling_surrounding(s);
                    let ch = self.level.sectors[s].ceilingheight;
                    if d > ch { d = ch; }
                    if type_ == 9 { d = d.wrapping_sub(8 * FRACUNIT); }
                    f.floordestheight = d;
                }
                10 => { f.speed = FLOORSPEED * 4; f.floordestheight = self.find_next_highest_floor(s, fh); }
                4 => { f.floordestheight = self.find_next_highest_floor(s, fh); }
                7 => { f.floordestheight = fh.wrapping_add(24 * FRACUNIT); }
                12 => { f.floordestheight = fh.wrapping_add(512 * FRACUNIT); }
                8 => {
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    let fs = self.level.lines[ln.unwrap()].frontsector.unwrap();
                    self.level.sectors[s].floorpic = self.level.sectors[fs].floorpic;
                    self.level.sectors[s].special = self.level.sectors[fs].special;
                }
                5 => {
                    let mut minsize: i32 = i32::MAX;
                    for &l in self.level.sector_lines(s) {
                        let line = &self.level.lines[l];
                        if line.flags & ML_TWOSIDED == 0 { continue; }
                        for k in 0..2 {
                            let sd = line.sidenum[k];
                            if sd < 0 { continue; }
                            let bt = self.level.sides[sd as usize].bottomtexture;
                            if bt >= 0 {
                                let h = self.td.textures[bt as usize].height << FRACBITS;
                                if h < minsize { minsize = h; }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                6 => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                    f.texture = self.level.sectors[s].floorpic;
                    self.lower_and_change_search(s, &mut f);
                }
                _ => {}
            }
            self.new_floor(f);
        }
        rtn
    }

    /// §6.2 "lower to lowest and change", with the original line-count mistake.
    fn lower_and_change_search(&mut self, secnum: usize, f: &mut Floor) {
        let start = self.level.sectors[secnum].lines_start;
        let buf_len = self.level.linebuffer.len();
        let mut count_sec = secnum;
        let mut i = 0usize;
        while i < self.level.sectors[count_sec].linecount {
            if start + i >= buf_len { break; }
            let l = self.level.linebuffer[start + i];
            let line = &self.level.lines[l];
            if line.flags & ML_TWOSIDED != 0 {
                let s0 = self.level.sides[line.sidenum[0] as usize].sector;
                let other_side = if s0 == secnum { 1 } else { 0 };
                let sd = line.sidenum[other_side];
                if sd >= 0 {
                    let o = self.level.sides[sd as usize].sector;
                    count_sec = o;
                    if self.level.sectors[o].floorheight == f.floordestheight {
                        f.texture = self.level.sectors[o].floorpic;
                        f.newspecial = self.level.sectors[o].special;
                        return;
                    }
                }
            }
            i += 1;
        }
    }

    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        let mut secnum: isize = -1;
        loop {
            // find next tagged sector after secnum
            let mut found = None;
            for i in (secnum + 1) as usize..self.level.numsectors {
                if self.level.sectors[i].tag == tag { found = Some(i); break; }
            }
            let Some(sn) = found else { break; };
            secnum = sn as isize;
            if self.level.sectors[sn].specialdata.is_some() { continue; }
            rtn = true;
            let mut height = self.level.sectors[sn].floorheight.wrapping_add(stairsize);
            self.new_floor(Floor { type_: 0, crush: 10, sector: sn, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed });
            let texture = self.level.sectors[sn].floorpic;
            let mut sec = sn;
            loop {
                let mut ok = false;
                let lines: Vec<usize> = self.level.sector_lines(sec).to_vec();
                for l in lines {
                    let line = &self.level.lines[l];
                    if line.flags & ML_TWOSIDED == 0 { continue; }
                    if line.frontsector != Some(sec) { continue; }
                    let Some(t) = line.backsector else { continue; };
                    if self.level.sectors[t].floorpic != texture { continue; }
                    height = height.wrapping_add(stairsize);
                    if self.level.sectors[t].specialdata.is_some() { continue; }
                    sec = t;
                    secnum = t as isize;
                    self.new_floor(Floor { type_: 0, crush: 10, sector: t, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed });
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    pub fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s1 in self.tagged_sectors(tag) {
            if self.level.sectors[s1].specialdata.is_some() { continue; }
            rtn = true;
            let first = self.level.linebuffer[self.level.sectors[s1].lines_start];
            let Some(s2) = self.next_sector(first, s1) else { break; };
            let lines: Vec<usize> = self.level.sector_lines(s2).to_vec();
            for l in lines {
                let s3 = self.level.lines[l].backsector;
                if s3 == Some(s1) { continue; }
                let (h, pic) = match s3 {
                    Some(s3) => (self.level.sectors[s3].floorheight, self.level.sectors[s3].floorpic),
                    None => (0, 22),
                };
                self.new_floor(Floor { type_: 11, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: h, speed: FLOORSPEED / 2 });
                self.new_floor(Floor { type_: 0, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: h, speed: FLOORSPEED / 2 });
                break;
            }
        }
        rtn
    }

    // ---------------- ceilings ----------------
    pub fn t_move_ceiling(&mut self, id: usize) {
        let mut c = mover_get!(self, id, Ceiling);
        let s = c.sector;
        match c.direction {
            1 => {
                let res = self.move_plane(s, c.speed, c.topheight, 0, false, 1);
                if self.leveltime & 7 == 0 && c.type_ != 5 { self.sec_sound(s, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        1 => { self.remove_active_ceiling(id); }
                        5 => { self.sec_sound(s, SFX_PSTOP); c.direction = -1; }
                        3 | 4 => { c.direction = -1; }
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(s, c.speed, c.bottomheight, c.crush as i32, false, -1);
                if self.leveltime & 7 == 0 && c.type_ != 5 { self.sec_sound(s, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        5 => { self.sec_sound(s, SFX_PSTOP); c.speed = CEILSPEED; c.direction = 1; }
                        3 => { c.speed = CEILSPEED; c.direction = 1; }
                        4 => { c.direction = 1; }
                        2 | 0 => { self.remove_active_ceiling(id); }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    if matches!(c.type_, 5 | 3 | 2) { c.speed = CEILSPEED / 8; }
                }
            }
            _ => {}
        }
        if let MoverKind::Ceiling(cur) = &mut self.movers[id].kind {
            // keep direction/speed changes; other fields can't change during the turn
            *cur = c;
        }
    }

    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] == Some(id) {
                let s = mover_get!(self, id, Ceiling).sector;
                self.level.sectors[s].specialdata = None;
                self.remove_mover(id);
                self.activeceilings[i] = None;
                break;
            }
        }
    }

    pub fn ev_do_ceiling(&mut self, tag: i32, type_: i32) -> bool {
        if matches!(type_, 3 | 4 | 5) {
            for i in 0..MAXCEILINGS {
                if let Some(id) = self.activeceilings[i] {
                    if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
                        if c.tag == tag && c.direction == 0 { c.direction = c.olddirection; }
                    }
                }
            }
        }
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let fh = self.level.sectors[s].floorheight;
            let ch = self.level.sectors[s].ceilingheight;
            let mut c = Ceiling { type_, sector: s, bottomheight: 0, topheight: 0, speed: 0, crush: false, direction: 0, tag: self.level.sectors[s].tag, olddirection: 0 };
            match type_ {
                4 => { c.crush = true; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; c.speed = CEILSPEED * 2; }
                3 | 5 | 2 | 0 => {
                    if type_ == 3 || type_ == 5 { c.crush = true; c.topheight = ch; }
                    c.bottomheight = fh;
                    if type_ != 0 { c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT); }
                    c.direction = -1; c.speed = CEILSPEED;
                }
                1 => { c.topheight = self.find_highest_ceiling_surrounding(s); c.direction = 1; c.speed = CEILSPEED; }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Ceiling(c));
            self.level.sectors[s].specialdata = Some(id);
            for i in 0..MAXCEILINGS {
                if self.activeceilings[i].is_none() { self.activeceilings[i] = Some(id); break; }
            }
        }
        rtn
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..MAXCEILINGS {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction; c.direction = 0; rtn = true;
                    }
                }
            }
        }
        rtn
    }

    // ---------------- lifts ----------------
    pub fn t_plat_raise(&mut self, id: usize) {
        let mut p = mover_get!(self, id, Plat);
        let s = p.sector;
        let mut removed = false;
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(s, p.speed, p.high, p.crush as i32, true, 1);
                if (p.type_ == 2 || p.type_ == 3) && self.leveltime & 7 == 0 { self.sec_sound(s, SFX_STNMOV); }
                if res == MoveResult::Crushed && !p.crush {
                    p.count = p.wait; p.status = PLAT_DOWN; self.sec_sound(s, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait; p.status = PLAT_WAITING; self.sec_sound(s, SFX_PSTOP);
                    match p.type_ {
                        1 | 4 => { self.remove_active_plat(id); removed = true; }
                        2 | 3 => { if self.gameversion != GameVersion::V1_2 { self.remove_active_plat(id); removed = true; } }
                        _ => {}
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(s, p.speed, p.low, 0, true, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait; p.status = PLAT_WAITING; self.sec_sound(s, SFX_PSTOP);
                }
            }
            PLAT_WAITING => {
                p.count = p.count.wrapping_sub(1);
                if p.count == 0 {
                    p.status = if self.level.sectors[s].floorheight == p.low { PLAT_UP } else { PLAT_DOWN };
                    self.sec_sound(s, SFX_PSTART);
                }
            }
            _ => {}
        }
        let _ = removed;
        self.movers[id].kind = MoverKind::Plat(p);
    }

    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i] == Some(id) {
                let s = mover_get!(self, id, Plat).sector;
                self.level.sectors[s].specialdata = None;
                self.remove_mover(id);
                self.activeplats[i] = None;
                return;
            }
        }
        fatal("P_RemoveActivePlat: can't find plat!");
    }

    pub fn ev_do_plat(&mut self, ln: usize, type_: i32, amount: i32) -> bool {
        let tag = self.level.lines[ln].tag;
        if type_ == 0 {
            for i in 0..MAXPLATS {
                if let Some(id) = self.activeplats[i] {
                    if let MoverKind::Plat(p) = &mut self.movers[id].kind {
                        if p.tag == tag && p.status == PLAT_INSTASIS { p.status = p.oldstatus; }
                    }
                }
            }
        }
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let fh = self.level.sectors[s].floorheight;
            let mut p = Plat { sector: s, speed: 0, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: false, tag, type_ };
            let mut sound = SFX_PSTART;
            match type_ {
                3 => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.lines[ln].frontsector.unwrap();
                    self.level.sectors[s].floorpic = self.level.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(s, fh);
                    p.status = PLAT_UP;
                    self.level.sectors[s].special = 0;
                    sound = SFX_STNMOV;
                }
                2 => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.lines[ln].frontsector.unwrap();
                    self.level.sectors[s].floorpic = self.level.sectors[fs].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.status = PLAT_UP;
                    sound = SFX_STNMOV;
                }
                1 | 4 => {
                    p.speed = if type_ == 1 { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > fh { p.low = fh; }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PLAT_DOWN;
                }
                0 => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > fh { p.low = fh; }
                    p.high = self.find_highest_floor_surrounding(s);
                    if p.high < fh { p.high = fh; }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Plat(p));
            self.level.sectors[s].specialdata = Some(id);
            self.sec_sound(s, sound);
            let mut placed = false;
            for i in 0..MAXPLATS {
                if self.activeplats[i].is_none() { self.activeplats[i] = Some(id); placed = true; break; }
            }
            if !placed { fatal("P_AddActivePlat: no more plats!"); }
        }
        rtn
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..MAXPLATS {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = &mut self.movers[id].kind {
                    if p.status != PLAT_INSTASIS && p.tag == tag { p.oldstatus = p.status; p.status = PLAT_INSTASIS; }
                }
            }
        }
    }
}
