// Sectors, movers and line specials (spec chapter 08)
use crate::defs::*;
use crate::fixed::*;
use crate::game::Game;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FloorType { LowerFloor = 0, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture, LowerAndChange, RaiseFloor24, RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512 }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DoorType { Normal = 0, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CeilingType { LowerToFloor = 0, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlatType { PerpetualRaise = 0, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS }

#[derive(PartialEq, Eq, Clone, Copy)]
enum Res { Ok, Crushed, PastDest }

const VDOORSPEED: Fixed = FRACUNIT * 2;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;

impl Game {
    // ---------- helpers ----------
    #[inline]
    fn sec_line(&self, sec: usize, i: usize) -> usize { self.linebuffer[self.sectors[sec].lines + i] as usize }

    pub fn get_next_sector(&self, line: usize, sec: u32) -> u32 {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 { return NIL; }
        if l.frontsector == sec { return l.backsector; }
        l.frontsector
    }

    fn find_lowest_floor_surrounding(&self, sec: u32) -> Fixed {
        let mut floor = self.sectors[sec as usize].floorheight;
        for i in 0..self.sectors[sec as usize].linecount {
            let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
            if o == NIL { continue; }
            let f = self.sectors[o as usize].floorheight;
            if f < floor { floor = f; }
        }
        floor
    }
    fn find_highest_floor_surrounding(&self, sec: u32) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for i in 0..self.sectors[sec as usize].linecount {
            let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
            if o == NIL { continue; }
            let f = self.sectors[o as usize].floorheight;
            if f > floor { floor = f; }
        }
        floor
    }
    fn find_next_highest_floor(&self, sec: u32, current: Fixed) -> Fixed {
        let mut height = current;
        let mut list: Vec<Fixed> = Vec::new();
        for i in 0..self.sectors[sec as usize].linecount {
            let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
            if o == NIL { continue; }
            let f = self.sectors[o as usize].floorheight;
            if f > height {
                if list.len() == 21 { height = f; }
                else if list.len() == 22 { crate::fatal("Sector with more than 22 adjoining sectors. Vanilla will crash here"); }
                list.push(f);
            }
        }
        if list.is_empty() { return current; }
        *list.iter().min().unwrap()
    }
    fn find_lowest_ceiling_surrounding(&self, sec: u32) -> Fixed {
        let mut h = i32::MAX;
        for i in 0..self.sectors[sec as usize].linecount {
            let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
            if o == NIL { continue; }
            let c = self.sectors[o as usize].ceilingheight;
            if c < h { h = c; }
        }
        h
    }
    fn find_highest_ceiling_surrounding(&self, sec: u32) -> Fixed {
        let mut h = 0;
        for i in 0..self.sectors[sec as usize].linecount {
            let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
            if o == NIL { continue; }
            let c = self.sectors[o as usize].ceilingheight;
            if c > h { h = c; }
        }
        h
    }
    fn find_min_surrounding_light(&self, sec: u32, max: i32) -> i32 {
        let mut min = max;
        for i in 0..self.sectors[sec as usize].linecount {
            let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
            if o == NIL { continue; }
            let l = self.sectors[o as usize].lightlevel;
            if l < min { min = l; }
        }
        min
    }
    fn tagged_sectors(&self, tag: i32) -> Vec<u32> {
        (0..self.numsectors as u32).filter(|&i| self.sectors[i as usize].tag == tag).collect()
    }

    // ---------- plane movement ----------
    fn move_plane(&mut self, sec: u32, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> Res {
        let s = sec as usize;
        if !ceiling {
            if direction == -1 {
                let last = self.sectors[s].floorheight;
                if last.wrapping_sub(speed) < dest {
                    self.sectors[s].floorheight = dest;
                    if self.change_sector(sec, crush != 0) {
                        self.sectors[s].floorheight = last;
                        self.change_sector(sec, crush != 0);
                    }
                    return Res::PastDest;
                }
                self.sectors[s].floorheight = last.wrapping_sub(speed);
                if self.change_sector(sec, crush != 0) {
                    self.sectors[s].floorheight = last;
                    self.change_sector(sec, crush != 0);
                    return Res::Crushed;
                }
            } else if direction == 1 {
                let last = self.sectors[s].floorheight;
                if last.wrapping_add(speed) > dest {
                    self.sectors[s].floorheight = dest;
                    if self.change_sector(sec, crush != 0) {
                        self.sectors[s].floorheight = last;
                        self.change_sector(sec, crush != 0);
                    }
                    return Res::PastDest;
                }
                self.sectors[s].floorheight = last.wrapping_add(speed);
                if self.change_sector(sec, crush != 0) {
                    if crush == 1 { return Res::Crushed; }
                    self.sectors[s].floorheight = last;
                    self.change_sector(sec, crush != 0);
                    return Res::Crushed;
                }
            }
        } else if direction == -1 {
            let last = self.sectors[s].ceilingheight;
            if last.wrapping_sub(speed) < dest {
                self.sectors[s].ceilingheight = dest;
                if self.change_sector(sec, crush != 0) {
                    self.sectors[s].ceilingheight = last;
                    self.change_sector(sec, crush != 0);
                }
                return Res::PastDest;
            }
            self.sectors[s].ceilingheight = last.wrapping_sub(speed);
            if self.change_sector(sec, crush != 0) {
                if crush == 1 { return Res::Crushed; }
                self.sectors[s].ceilingheight = last;
                self.change_sector(sec, crush != 0);
                return Res::Crushed;
            }
        } else if direction == 1 {
            let last = self.sectors[s].ceilingheight;
            if last.wrapping_add(speed) > dest {
                self.sectors[s].ceilingheight = dest;
                if self.change_sector(sec, crush != 0) {
                    self.sectors[s].ceilingheight = last;
                    self.change_sector(sec, crush != 0);
                }
                return Res::PastDest;
            }
            self.sectors[s].ceilingheight = last.wrapping_add(speed);
            self.change_sector(sec, crush != 0);
        }
        Res::Ok
    }

    fn end_mover(&mut self, v: u32, sec: u32) {
        self.sectors[sec as usize].specialdata = NIL;
        self.remove_mover(v);
    }

    pub fn mover_think(&mut self, v: u32) {
        let kind = self.movers[v as usize].kind.clone();
        match kind {
            MoverKind::Door(d) => self.t_door(v, d),
            MoverKind::Floor(f) => self.t_floor(v, f),
            MoverKind::Ceiling(c) => self.t_ceiling(v, c),
            MoverKind::Plat(p) => self.t_plat(v, p),
            MoverKind::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = f.sector as usize;
                    if self.sectors[s].lightlevel == f.maxlight {
                        self.sectors[s].lightlevel = f.minlight;
                        f.count = (self.p_random() & f.mintime) + 1;
                    } else {
                        self.sectors[s].lightlevel = f.maxlight;
                        f.count = (self.p_random() & f.maxtime) + 1;
                    }
                }
                self.movers[v as usize].kind = MoverKind::Flash(f);
            }
            MoverKind::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = f.sector as usize;
                    if self.sectors[s].lightlevel == f.minlight {
                        self.sectors[s].lightlevel = f.maxlight;
                        f.count = f.brighttime;
                    } else {
                        self.sectors[s].lightlevel = f.minlight;
                        f.count = f.darktime;
                    }
                }
                self.movers[v as usize].kind = MoverKind::Strobe(f);
            }
            MoverKind::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let s = f.sector as usize;
                    if self.sectors[s].lightlevel - amount < f.minlight {
                        self.sectors[s].lightlevel = f.minlight;
                    } else {
                        self.sectors[s].lightlevel = (f.maxlight - amount) as i16 as i32;
                    }
                    f.count = 4;
                }
                self.movers[v as usize].kind = MoverKind::Fire(f);
            }
            MoverKind::Glow(mut g) => {
                let s = g.sector as usize;
                if g.direction == -1 {
                    self.sectors[s].lightlevel = (self.sectors[s].lightlevel - 8) as i16 as i32;
                    if self.sectors[s].lightlevel <= g.minlight {
                        self.sectors[s].lightlevel = (self.sectors[s].lightlevel + 8) as i16 as i32;
                        g.direction = 1;
                    }
                } else if g.direction == 1 {
                    self.sectors[s].lightlevel = (self.sectors[s].lightlevel + 8) as i16 as i32;
                    if self.sectors[s].lightlevel >= g.maxlight {
                        self.sectors[s].lightlevel = (self.sectors[s].lightlevel - 8) as i16 as i32;
                        g.direction = -1;
                    }
                }
                self.movers[v as usize].kind = MoverKind::Glow(g);
            }
        }
    }

    fn put_back(&mut self, v: u32, k: MoverKind) {
        if !self.movers[v as usize].removed { self.movers[v as usize].kind = k; }
    }

    // ---------- doors ----------
    fn t_door(&mut self, v: u32, mut d: Door) {
        const NORMAL: i32 = DoorType::Normal as i32;
        const C30: i32 = DoorType::Close30ThenOpen as i32;
        const CLOSE: i32 = DoorType::Close as i32;
        const OPEN: i32 = DoorType::Open as i32;
        const R5: i32 = DoorType::RaiseIn5Mins as i32;
        const BRAISE: i32 = DoorType::BlazeRaise as i32;
        const BOPEN: i32 = DoorType::BlazeOpen as i32;
        const BCLOSE: i32 = DoorType::BlazeClose as i32;
        let sec = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        BRAISE => { d.direction = -1; self.start_sound_sector(sec, sfx::BDCLS); }
                        NORMAL => { d.direction = -1; self.start_sound_sector(sec, sfx::DORCLS); }
                        C30 => { d.direction = 1; self.start_sound_sector(sec, sfx::DOROPN); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.typ == R5 {
                    d.direction = 1;
                    d.typ = NORMAL;
                    self.start_sound_sector(sec, sfx::DOROPN);
                }
            }
            -1 => {
                let fl = self.sectors[sec as usize].floorheight;
                let res = self.move_plane(sec, d.speed, fl, 0, true, d.direction);
                if res == Res::PastDest {
                    match d.typ {
                        BRAISE | BCLOSE => { self.end_mover(v, sec); self.start_sound_sector(sec, sfx::BDCLS); return; }
                        NORMAL | CLOSE => { self.end_mover(v, sec); return; }
                        C30 => { d.direction = 0; d.topcountdown = 35 * 30; }
                        _ => {}
                    }
                } else if res == Res::Crushed {
                    match d.typ {
                        BCLOSE | CLOSE => {}
                        _ => { d.direction = 1; self.start_sound_sector(sec, sfx::DOROPN); }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, true, d.direction);
                if res == Res::PastDest {
                    match d.typ {
                        BRAISE | NORMAL => { d.direction = 0; d.topcountdown = d.topwait; }
                        C30 | BOPEN | OPEN => { self.end_mover(v, sec); return; }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.put_back(v, MoverKind::Door(d));
    }

    fn new_door(&mut self, sec: u32, typ: DoorType) -> Door {
        Door { typ: typ as i32, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 }
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, typ: DoorType) -> bool {
        let mut rtn = false;
        for sec in self.tagged_sectors(tag) {
            if self.sectors[sec as usize].specialdata != NIL { continue; }
            rtn = true;
            let mut d = self.new_door(sec, typ);
            let ceil = self.sectors[sec as usize].ceilingheight;
            match typ {
                DoorType::BlazeClose => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.start_sound_sector(sec, sfx::BDCLS);
                }
                DoorType::Close => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.start_sound_sector(sec, sfx::DORCLS);
                }
                DoorType::Close30ThenOpen => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.start_sound_sector(sec, sfx::DORCLS);
                }
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ceil { self.start_sound_sector(sec, sfx::BDOPN); }
                }
                DoorType::Normal | DoorType::Open => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ceil { self.start_sound_sector(sec, sfx::DOROPN); }
                }
                _ => {}
            }
            let v = self.add_mover(MoverKind::Door(d));
            self.sectors[sec as usize].specialdata = v;
        }
        rtn
    }

    fn has_key(&self, pn: usize, a: usize, b: usize) -> bool { self.players[pn].cards[a] || self.players[pn].cards[b] }

    fn ev_do_locked_door(&mut self, line: u32, typ: DoorType, thing: u32) -> bool {
        let p = self.mobjs[thing as usize].player;
        if p < 0 { return false; }
        let pn = p as usize;
        let special = self.lines[line as usize].special;
        let (ok, msg) = match special {
            99 | 133 => (self.has_key(pn, 0, 3), "PD_BLUEO"),
            134 | 135 => (self.has_key(pn, 2, 5), "PD_REDO"),
            136 | 137 => (self.has_key(pn, 1, 4), "PD_YELLOWO"),
            _ => (true, ""),
        };
        if !ok {
            let t = self.text(msg);
            self.players[pn].message = Some(t);
            self.start_sound_global(sfx::OOF);
            return false;
        }
        let tag = self.lines[line as usize].tag;
        self.ev_do_door_tag(tag, typ)
    }

    fn mover_alias(&mut self, v: u32) -> &mut i32 {
        match &mut self.movers[v as usize].kind {
            MoverKind::Door(d) => &mut d.direction,
            MoverKind::Plat(p) => &mut p.wait,
            MoverKind::Ceiling(c) => &mut c.speed,
            MoverKind::Floor(f) => &mut f.newspecial,
            MoverKind::Flash(f) => &mut f.count,
            MoverKind::Strobe(f) => &mut f.count,
            MoverKind::Glow(f) => &mut f.direction,
            MoverKind::Fire(f) => &mut f.count,
        }
    }

    fn ev_vertical_door(&mut self, line: u32, thing: u32) {
        let li = line as usize;
        let special = self.lines[li].special;
        let player = self.mobjs[thing as usize].player;
        let keycheck = match special {
            26 | 32 => Some((0, 3, "PD_BLUEK")),
            27 | 34 => Some((1, 4, "PD_YELLOWK")),
            28 | 33 => Some((2, 5, "PD_REDK")),
            _ => None,
        };
        if let Some((a, b, msg)) = keycheck {
            if player < 0 { return; }
            if !self.has_key(player as usize, a, b) {
                let t = self.text(msg);
                self.players[player as usize].message = Some(t);
                self.start_sound_global(sfx::OOF);
                return;
            }
        }
        if self.lines[li].sidenum[1] == -1 { crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef"); }
        let sec = self.sides[self.lines[li].sidenum[1] as usize].sector;
        let sd = self.sectors[sec as usize].specialdata;
        if sd != NIL {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    let is_player = player >= 0;
                    let a = self.mover_alias(sd);
                    if *a == -1 { *a = 1; }
                    else {
                        if !is_player { return; }
                        *a = -1;
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.start_sound_sector(sec, sfx::BDOPN),
            _ => self.start_sound_sector(sec, sfx::DOROPN),
        }
        let mut d = self.new_door(sec, DoorType::Normal);
        d.direction = 1;
        match special {
            1 | 26 | 27 | 28 => d.typ = DoorType::Normal as i32,
            31 | 32 | 33 | 34 => { d.typ = DoorType::Open as i32; self.lines[li].special = 0; }
            117 => { d.typ = DoorType::BlazeRaise as i32; d.speed = VDOORSPEED * 4; }
            118 => { d.typ = DoorType::BlazeOpen as i32; self.lines[li].special = 0; d.speed = VDOORSPEED * 4; }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let v = self.add_mover(MoverKind::Door(d));
        self.sectors[sec as usize].specialdata = v;
    }

    // ---------- floors ----------
    fn t_floor(&mut self, v: u32, f: Floor) {
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 { self.start_sound_sector(f.sector, sfx::STNMOV); }
        if res == Res::PastDest {
            let s = f.sector as usize;
            self.sectors[s].specialdata = NIL;
            if f.direction == 1 {
                if f.typ == FloorType::DonutRaise as i32 {
                    self.sectors[s].special = f.newspecial;
                    self.sectors[s].floorpic = f.texture;
                }
            } else if f.direction == -1 && f.typ == FloorType::LowerAndChange as i32 {
                self.sectors[s].special = f.newspecial;
                self.sectors[s].floorpic = f.texture;
            }
            self.remove_mover(v);
            self.start_sound_sector(f.sector, sfx::PSTOP);
        }
    }

    fn new_floor(sec: u32, typ: i32) -> Floor {
        Floor { typ, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: 0 }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, ft: FloorType) -> bool { self.ev_do_floor(NIL, tag, ft) }

    fn ev_do_floor(&mut self, line: u32, tag: i32, ft: FloorType) -> bool {
        let mut rtn = false;
        for secnum in self.tagged_sectors(tag) {
            let s = secnum as usize;
            if self.sectors[s].specialdata != NIL { continue; }
            rtn = true;
            let mut f = Self::new_floor(secnum, ft as i32);
            let fh = self.sectors[s].floorheight;
            match ft {
                FloorType::LowerFloor => { f.direction = -1; f.speed = FLOORSPEED; f.floordestheight = self.find_highest_floor_surrounding(secnum); }
                FloorType::LowerFloorToLowest => { f.direction = -1; f.speed = FLOORSPEED; f.floordestheight = self.find_lowest_floor_surrounding(secnum); }
                FloorType::TurboLower => {
                    f.direction = -1; f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(secnum);
                    if f.floordestheight != fh { f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT); }
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if ft == FloorType::RaiseFloorCrush { f.crush = 1; }
                    f.direction = 1; f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(secnum);
                    if f.floordestheight > self.sectors[s].ceilingheight { f.floordestheight = self.sectors[s].ceilingheight; }
                    if ft == FloorType::RaiseFloorCrush { f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT); }
                }
                FloorType::RaiseFloorTurbo => { f.direction = 1; f.speed = FLOORSPEED * 4; f.floordestheight = self.find_next_highest_floor(secnum, fh); }
                FloorType::RaiseFloorToNearest => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = self.find_next_highest_floor(secnum, fh); }
                FloorType::RaiseFloor24 => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(24 * FRACUNIT); }
                FloorType::RaiseFloor512 => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(512 * FRACUNIT); }
                FloorType::RaiseFloor24AndChange => {
                    f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    let fs = self.lines[line as usize].frontsector as usize;
                    self.sectors[s].floorpic = self.sectors[fs].floorpic;
                    self.sectors[s].special = self.sectors[fs].special;
                }
                FloorType::RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    f.direction = 1; f.speed = FLOORSPEED;
                    for i in 0..self.sectors[s].linecount {
                        let li = self.sec_line(s, i);
                        let l = &self.lines[li];
                        if l.flags & ML_TWOSIDED == 0 { continue; }
                        for side in 0..2 {
                            let sn = l.sidenum[side];
                            if sn < 0 { continue; }
                            let bt = self.sides[sn as usize].bottomtexture;
                            if bt >= 0 {
                                let h = self.tex.texture_height(bt as usize);
                                if h < minsize { minsize = h; }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    f.direction = -1; f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(secnum);
                    f.texture = self.sectors[s].floorpic;
                    f.newspecial = 0;
                    let base = self.sectors[s].lines;
                    let mut count = self.sectors[s].linecount;
                    let mut i = 0;
                    while i < count {
                        if base + i >= self.linebuffer.len() { break; }
                        let li = self.linebuffer[base + i] as usize;
                        let l = &self.lines[li];
                        if l.flags & ML_TWOSIDED != 0 && l.sidenum[1] != -1 {
                            let s0 = self.sides[l.sidenum[0] as usize].sector;
                            let other = if s0 == secnum { self.sides[l.sidenum[1] as usize].sector } else { s0 };
                            let o = &self.sectors[other as usize];
                            if o.floorheight == f.floordestheight {
                                f.texture = o.floorpic;
                                f.newspecial = o.special;
                                break;
                            }
                            count = o.linecount;
                        }
                        i += 1;
                    }
                }
                FloorType::DonutRaise => {}
            }
            let v = self.add_mover(MoverKind::Floor(f));
            self.sectors[s].specialdata = v;
        }
        rtn
    }

    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum: i32 = -1;
        loop {
            // find next tagged sector after secnum
            let mut found = -1;
            let mut i = (secnum + 1) as usize;
            while i < self.numsectors {
                if self.sectors[i].tag == tag { found = i as i32; break; }
                i += 1;
            }
            if found < 0 { break; }
            secnum = found;
            let mut sec = secnum as u32;
            if self.sectors[sec as usize].specialdata != NIL { continue; }
            rtn = true;
            let mut height = self.sectors[sec as usize].floorheight.wrapping_add(stairsize);
            let mut f = Self::new_floor(sec, 0);
            f.direction = 1; f.speed = speed; f.floordestheight = height; f.crush = 10;
            let v = self.add_mover(MoverKind::Floor(f));
            self.sectors[sec as usize].specialdata = v;
            let texture = self.sectors[sec as usize].floorpic;
            loop {
                let mut ok = false;
                let s = sec as usize;
                for i in 0..self.sectors[s].linecount {
                    let li = self.sec_line(s, i);
                    let l = &self.lines[li];
                    if l.flags & ML_TWOSIDED == 0 { continue; }
                    if l.frontsector != sec { continue; }
                    let tsec = l.backsector;
                    if tsec == NIL { continue; }
                    if self.sectors[tsec as usize].floorpic != texture { continue; }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec as usize].specialdata != NIL { continue; }
                    sec = tsec;
                    secnum = tsec as i32;
                    let mut f = Self::new_floor(sec, 0);
                    f.direction = 1; f.speed = speed; f.floordestheight = height; f.crush = 10;
                    let v = self.add_mover(MoverKind::Floor(f));
                    self.sectors[sec as usize].specialdata = v;
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s1 in self.tagged_sectors(tag) {
            if self.sectors[s1 as usize].specialdata != NIL { continue; }
            rtn = true;
            if self.sectors[s1 as usize].linecount == 0 { break; }
            let l0 = self.sec_line(s1 as usize, 0);
            let s2 = self.get_next_sector(l0, s1);
            if s2 == NIL { break; }
            for i in 0..self.sectors[s2 as usize].linecount {
                let li = self.sec_line(s2 as usize, i);
                let l = &self.lines[li];
                let s3 = if l.sidenum[1] == -1 { NIL } else { l.backsector };
                if s3 == s1 { continue; }
                let (dest, pic) = if s3 == NIL { (0, 22) } else { (self.sectors[s3 as usize].floorheight, self.sectors[s3 as usize].floorpic) };
                let mut f = Self::new_floor(s2, FloorType::DonutRaise as i32);
                f.direction = 1; f.speed = FLOORSPEED / 2; f.texture = pic; f.newspecial = 0; f.floordestheight = dest;
                let v = self.add_mover(MoverKind::Floor(f));
                self.sectors[s2 as usize].specialdata = v;
                let mut f = Self::new_floor(s1, FloorType::LowerFloor as i32);
                f.direction = -1; f.speed = FLOORSPEED / 2; f.floordestheight = dest;
                let v = self.add_mover(MoverKind::Floor(f));
                self.sectors[s1 as usize].specialdata = v;
                break;
            }
        }
        rtn
    }

    // ---------- ceilings ----------
    fn t_ceiling(&mut self, v: u32, mut c: Ceiling) {
        const LTF: i32 = CeilingType::LowerToFloor as i32;
        const RTH: i32 = CeilingType::RaiseToHighest as i32;
        const LAC: i32 = CeilingType::LowerAndCrush as i32;
        const CAR: i32 = CeilingType::CrushAndRaise as i32;
        const FCAR: i32 = CeilingType::FastCrushAndRaise as i32;
        const SCAR: i32 = CeilingType::SilentCrushAndRaise as i32;
        let sec = c.sector;
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.typ != SCAR { self.start_sound_sector(sec, sfx::STNMOV); }
                if res == Res::PastDest {
                    match c.typ {
                        RTH => { self.remove_active_ceiling(v); return; }
                        SCAR => { self.start_sound_sector(sec, sfx::PSTOP); c.direction = -1; }
                        FCAR | CAR => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.typ != SCAR { self.start_sound_sector(sec, sfx::STNMOV); }
                if res == Res::PastDest {
                    match c.typ {
                        SCAR => { self.start_sound_sector(sec, sfx::PSTOP); c.speed = CEILSPEED; c.direction = 1; }
                        CAR => { c.speed = CEILSPEED; c.direction = 1; }
                        FCAR => c.direction = 1,
                        LAC | LTF => { self.remove_active_ceiling(v); return; }
                        _ => {}
                    }
                } else if res == Res::Crushed {
                    match c.typ {
                        SCAR | CAR | LAC => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.put_back(v, MoverKind::Ceiling(c));
    }

    fn remove_active_ceiling(&mut self, v: u32) {
        for i in 0..30 {
            if self.activeceilings[i] == v {
                let sec = if let MoverKind::Ceiling(c) = &self.movers[v as usize].kind { c.sector } else { NIL };
                self.sectors[sec as usize].specialdata = NIL;
                self.remove_mover(v);
                self.activeceilings[i] = NIL;
                break;
            }
        }
    }

    fn ev_do_ceiling(&mut self, tag: i32, ct: CeilingType) -> bool {
        let mut rtn = false;
        match ct {
            CeilingType::FastCrushAndRaise | CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise => {
                for i in 0..30 {
                    let v = self.activeceilings[i];
                    if v == NIL { continue; }
                    if let MoverKind::Ceiling(c) = &mut self.movers[v as usize].kind {
                        if c.tag == tag && c.direction == 0 { c.direction = c.olddirection; }
                    }
                }
            }
            _ => {}
        }
        for secnum in self.tagged_sectors(tag) {
            let s = secnum as usize;
            if self.sectors[s].specialdata != NIL { continue; }
            rtn = true;
            let mut c = Ceiling { typ: ct as i32, sector: secnum, bottomheight: 0, topheight: 0, speed: 0, crush: 0, direction: 0, tag: self.sectors[s].tag, olddirection: 0 };
            let (fh, ch) = (self.sectors[s].floorheight, self.sectors[s].ceilingheight);
            match ct {
                CeilingType::FastCrushAndRaise => {
                    c.crush = 1; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; c.speed = CEILSPEED * 2;
                }
                CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::LowerAndCrush | CeilingType::LowerToFloor => {
                    if ct == CeilingType::SilentCrushAndRaise || ct == CeilingType::CrushAndRaise { c.crush = 1; c.topheight = ch; }
                    c.bottomheight = fh;
                    if ct != CeilingType::LowerToFloor { c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT); }
                    c.direction = -1; c.speed = CEILSPEED;
                }
                CeilingType::RaiseToHighest => {
                    c.topheight = self.find_highest_ceiling_surrounding(secnum); c.direction = 1; c.speed = CEILSPEED;
                }
            }
            let v = self.add_mover(MoverKind::Ceiling(c));
            self.sectors[s].specialdata = v;
            for i in 0..30 {
                if self.activeceilings[i] == NIL { self.activeceilings[i] = v; break; }
            }
        }
        rtn
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..30 {
            let v = self.activeceilings[i];
            if v == NIL { continue; }
            if let MoverKind::Ceiling(c) = &mut self.movers[v as usize].kind {
                if c.tag == tag && c.direction != 0 {
                    c.olddirection = c.direction;
                    c.direction = 0;
                    rtn = true;
                }
            }
        }
        rtn
    }

    // ---------- plats ----------
    fn t_plat(&mut self, v: u32, mut p: Plat) {
        let sec = p.sector;
        match p.status {
            0 => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                if (p.typ == PlatType::RaiseAndChange as i32 || p.typ == PlatType::RaiseToNearestAndChange as i32) && self.leveltime & 7 == 0 {
                    self.start_sound_sector(sec, sfx::STNMOV);
                }
                if res == Res::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.start_sound_sector(sec, sfx::PSTART);
                } else if res == Res::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.start_sound_sector(sec, sfx::PSTOP);
                    if p.typ != PlatType::PerpetualRaise as i32 {
                        self.put_back(v, MoverKind::Plat(p));
                        self.remove_active_plat(v);
                        return;
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, p.speed, p.low, 0, false, -1);
                if res == Res::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.start_sound_sector(sec, sfx::PSTOP);
                }
            }
            2 => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.sectors[sec as usize].floorheight == p.low { 0 } else { 1 };
                    self.start_sound_sector(sec, sfx::PSTART);
                }
            }
            _ => {}
        }
        self.put_back(v, MoverKind::Plat(p));
    }

    fn remove_active_plat(&mut self, v: u32) {
        for i in 0..30 {
            if self.activeplats[i] == v {
                let sec = if let MoverKind::Plat(p) = &self.movers[v as usize].kind { p.sector } else { NIL };
                self.sectors[sec as usize].specialdata = NIL;
                self.remove_mover(v);
                self.activeplats[i] = NIL;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn ev_do_plat(&mut self, line: u32, pt: PlatType, amount: i32) -> bool {
        let tag = self.lines[line as usize].tag;
        let mut rtn = false;
        if pt == PlatType::PerpetualRaise {
            for i in 0..30 {
                let v = self.activeplats[i];
                if v == NIL { continue; }
                if let MoverKind::Plat(p) = &mut self.movers[v as usize].kind {
                    if p.tag == tag && p.status == 3 { p.status = p.oldstatus; }
                }
            }
        }
        for secnum in self.tagged_sectors(tag) {
            let s = secnum as usize;
            if self.sectors[s].specialdata != NIL { continue; }
            rtn = true;
            let mut p = Plat { sector: secnum, speed: 0, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, typ: pt as i32 };
            let fh = self.sectors[s].floorheight;
            let front_floorpic = {
                let fs = self.sides[self.lines[line as usize].sidenum[0] as usize].sector;
                self.sectors[fs as usize].floorpic
            };
            match pt {
                PlatType::RaiseToNearestAndChange => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[s].floorpic = front_floorpic;
                    p.high = self.find_next_highest_floor(secnum, fh);
                    p.wait = 0; p.status = 0;
                    self.sectors[s].special = 0;
                    self.start_sound_sector(secnum, sfx::STNMOV);
                }
                PlatType::RaiseAndChange => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[s].floorpic = front_floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0; p.status = 0;
                    self.start_sound_sector(secnum, sfx::STNMOV);
                }
                PlatType::DownWaitUpStay | PlatType::BlazeDWUS => {
                    p.speed = if pt == PlatType::BlazeDWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(secnum);
                    if p.low > fh { p.low = fh; }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = 1;
                    self.start_sound_sector(secnum, sfx::PSTART);
                }
                PlatType::PerpetualRaise => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(secnum);
                    if p.low > fh { p.low = fh; }
                    p.high = self.find_highest_floor_surrounding(secnum);
                    if p.high < fh { p.high = fh; }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                    self.start_sound_sector(secnum, sfx::PSTART);
                }
            }
            let v = self.add_mover(MoverKind::Plat(p));
            self.sectors[s].specialdata = v;
            let mut added = false;
            for i in 0..30 {
                if self.activeplats[i] == NIL { self.activeplats[i] = v; added = true; break; }
            }
            if !added { crate::fatal("P_AddActivePlat: no more plats!"); }
        }
        rtn
    }

    fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            let v = self.activeplats[i];
            if v == NIL { continue; }
            if let MoverKind::Plat(p) = &mut self.movers[v as usize].kind {
                if p.status != 3 && p.tag == tag {
                    p.oldstatus = p.status;
                    p.status = 3;
                }
            }
        }
    }

    // ---------- lights ----------
    fn spawn_light_flash(&mut self, sec: u32) {
        self.sectors[sec as usize].special = 0;
        let maxlight = self.sectors[sec as usize].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.p_random() & 64) + 1;
        self.add_mover(MoverKind::Flash(LightFlash { sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }

    fn spawn_strobe_flash(&mut self, sec: u32, darktime: i32, in_sync: bool) {
        let maxlight = self.sectors[sec as usize].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight { minlight = 0; }
        self.sectors[sec as usize].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_mover(MoverKind::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime, brighttime: 5 }));
    }

    fn spawn_fire_flicker(&mut self, sec: u32) {
        self.sectors[sec as usize].special = 0;
        let maxlight = self.sectors[sec as usize].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.add_mover(MoverKind::Fire(FireFlicker { sector: sec, count: 4, maxlight, minlight }));
    }

    fn spawn_glowing_light(&mut self, sec: u32) {
        let maxlight = self.sectors[sec as usize].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.sectors[sec as usize].special = 0;
        self.add_mover(MoverKind::Glow(Glow { sector: sec, minlight, maxlight, direction: -1 }));
    }

    fn ev_start_light_strobing(&mut self, tag: i32) {
        for sec in self.tagged_sectors(tag) {
            if self.sectors[sec as usize].specialdata != NIL { continue; }
            self.spawn_strobe_flash(sec, 35, false);
        }
    }

    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for sec in self.tagged_sectors(tag) {
            let mut min = self.sectors[sec as usize].lightlevel;
            for i in 0..self.sectors[sec as usize].linecount {
                let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
                if o == NIL { continue; }
                if self.sectors[o as usize].lightlevel < min { min = self.sectors[o as usize].lightlevel; }
            }
            self.sectors[sec as usize].lightlevel = min;
        }
    }

    fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for sec in self.tagged_sectors(tag) {
            if bright == 0 {
                for i in 0..self.sectors[sec as usize].linecount {
                    let o = self.get_next_sector(self.sec_line(sec as usize, i), sec);
                    if o == NIL { continue; }
                    if self.sectors[o as usize].lightlevel > bright { bright = self.sectors[o as usize].lightlevel; }
                }
            }
            self.sectors[sec as usize].lightlevel = bright;
        }
    }

    // ---------- teleport ----------
    fn ev_teleport(&mut self, line: u32, side: i32, thing: u32) -> bool {
        if self.mobjs[thing as usize].flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let tag = self.lines[line as usize].tag;
        for i in 0..self.numsectors {
            if self.sectors[i].tag != tag { continue; }
            let mut dest = NIL;
            for th in self.thinkers.iter() {
                if let Thinker::Mobj(m) = *th {
                    let mo = &self.mobjs[m as usize];
                    if mo.typ != mt::MT_TELEPORT_DESTINATION { continue; }
                    if self.subsectors[mo.subsector as usize].sector as usize != i { continue; }
                    dest = m;
                    break;
                }
            }
            if dest == NIL { continue; }
            let (oldx, oldy, oldz) = { let t = &self.mobjs[thing as usize]; (t.x, t.y, t.z) };
            let (mx, my, mangle) = { let m = &self.mobjs[dest as usize]; (m.x, m.y, m.angle) };
            if !self.teleport_move(thing, mx, my) { return false; }
            let t = &mut self.mobjs[thing as usize];
            t.z = t.floorz;
            let tz = t.z;
            if t.player >= 0 {
                let p = &mut self.players[t.player as usize];
                p.viewz = tz.wrapping_add(p.viewheight);
            }
            let fog = self.spawn_mobj(oldx, oldy, oldz, mt::MT_TELEPORT_FOG);
            self.start_sound_mobj(fog, sfx::TELEPT);
            let an = (mangle >> ANGLETOFINESHIFT) as usize;
            let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), tz, mt::MT_TELEPORT_FOG);
            self.start_sound_mobj(fog, sfx::TELEPT);
            let t = &mut self.mobjs[thing as usize];
            if t.player >= 0 { t.reactiontime = 18; }
            t.angle = mangle;
            t.momx = 0; t.momy = 0; t.momz = 0;
            return true;
        }
        false
    }

    // ---------- switches ----------
    fn change_switch_texture(&mut self, line: u32, use_again: bool) {
        let li = line as usize;
        if !use_again { self.lines[li].special = 0; }
        let sd = self.lines[li].sidenum[0] as usize;
        let (top, mid, bot) = (self.sides[sd].toptexture, self.sides[sd].midtexture, self.sides[sd].bottomtexture);
        for i in 0..self.switchlist.len() {
            let sw = self.switchlist[i];
            let w = if sw == top { 0 } else if sw == mid { 1 } else if sw == bot { 2 } else { continue };
            let org = self.buttonlist[0].soundorg;
            if self.buttonlist[0].btimer != 0 && org != NIL { self.start_sound_sector(org, sfx::SWTCHN); } else { self.start_sound_global(sfx::SWTCHN); }
            let other = self.switchlist[i ^ 1];
            self.sides_version = self.sides_version.wrapping_add(1);
            match w { 0 => self.sides[sd].toptexture = other, 1 => self.sides[sd].midtexture = other, _ => self.sides[sd].bottomtexture = other }
            if use_again { self.start_button(line, w, sw, 35); }
            return;
        }
    }

    fn start_button(&mut self, line: u32, w: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line { return; }
        }
        let fs = self.lines[line as usize].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = Button { line, where_: w, btexture: texture, btimer: time, soundorg: fs };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------- line triggers ----------
    pub fn cross_special_line(&mut self, linenum: u32, side: i32, thing: u32) {
        let li = linenum as usize;
        let is_player = self.mobjs[thing as usize].player >= 0;
        let special = self.lines[li].special;
        if !is_player {
            match self.mobjs[thing as usize].typ {
                mt::MT_ROCKET | mt::MT_PLASMA_SHOT | mt::MT_BFG_SHOT | mt::MT_IMP_SHOT | mt::MT_CACODEMON_SHOT | mt::MT_BARON_SHOT => return,
                _ => {}
            }
            match special { 39 | 97 | 125 | 126 | 4 | 10 | 88 => {}, _ => return }
        }
        let tag = self.lines[li].tag;
        let once = |g: &mut Game| g.lines[li].special = 0;
        match special {
            2 => { self.ev_do_door_tag(tag, DoorType::Open); once(self); }
            3 => { self.ev_do_door_tag(tag, DoorType::Close); once(self); }
            4 => { self.ev_do_door_tag(tag, DoorType::Normal); once(self); }
            5 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloor); once(self); }
            6 => { self.ev_do_ceiling(tag, CeilingType::FastCrushAndRaise); once(self); }
            8 => { self.ev_build_stairs(tag, false); once(self); }
            10 => { self.ev_do_plat(linenum, PlatType::DownWaitUpStay, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door_tag(tag, DoorType::Close30ThenOpen); once(self); }
            17 => { self.ev_start_light_strobing(tag); once(self); }
            19 => { self.ev_do_floor(linenum, tag, FloorType::LowerFloor); once(self); }
            22 => { self.ev_do_plat(linenum, PlatType::RaiseToNearestAndChange, 0); once(self); }
            25 => { self.ev_do_ceiling(tag, CeilingType::CrushAndRaise); once(self); }
            30 => { self.ev_do_floor(linenum, tag, FloorType::RaiseToTexture); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(linenum, tag, FloorType::TurboLower); once(self); }
            37 => { self.ev_do_floor(linenum, tag, FloorType::LowerAndChange); once(self); }
            38 => { self.ev_do_floor(linenum, tag, FloorType::LowerFloorToLowest); once(self); }
            39 => { self.ev_teleport(linenum, side, thing); once(self); }
            40 => { self.ev_do_ceiling(tag, CeilingType::RaiseToHighest); self.ev_do_floor(linenum, tag, FloorType::LowerFloorToLowest); once(self); }
            44 => { self.ev_do_ceiling(tag, CeilingType::LowerAndCrush); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(linenum, PlatType::PerpetualRaise, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloorCrush); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloor24); once(self); }
            59 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloor24AndChange); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door_tag(tag, DoorType::BlazeRaise); once(self); }
            109 => { self.ev_do_door_tag(tag, DoorType::BlazeOpen); once(self); }
            100 => { self.ev_build_stairs(tag, true); once(self); }
            110 => { self.ev_do_door_tag(tag, DoorType::BlazeClose); once(self); }
            119 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloorToNearest); once(self); }
            121 => { self.ev_do_plat(linenum, PlatType::BlazeDWUS, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => if !is_player { self.ev_teleport(linenum, side, thing); once(self); },
            130 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloorTurbo); once(self); }
            141 => { self.ev_do_ceiling(tag, CeilingType::SilentCrushAndRaise); once(self); }
            72 => { self.ev_do_ceiling(tag, CeilingType::LowerAndCrush); }
            73 => { self.ev_do_ceiling(tag, CeilingType::CrushAndRaise); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door_tag(tag, DoorType::Close); }
            76 => { self.ev_do_door_tag(tag, DoorType::Close30ThenOpen); }
            77 => { self.ev_do_ceiling(tag, CeilingType::FastCrushAndRaise); }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => { self.ev_do_floor(linenum, tag, FloorType::LowerFloorToLowest); }
            83 => { self.ev_do_floor(linenum, tag, FloorType::LowerFloor); }
            84 => { self.ev_do_floor(linenum, tag, FloorType::LowerAndChange); }
            86 => { self.ev_do_door_tag(tag, DoorType::Open); }
            87 => { self.ev_do_plat(linenum, PlatType::PerpetualRaise, 0); }
            88 => { self.ev_do_plat(linenum, PlatType::DownWaitUpStay, 0); }
            89 => self.ev_stop_plat(tag),
            90 => { self.ev_do_door_tag(tag, DoorType::Normal); }
            91 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloor); }
            92 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloor24); }
            93 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloor24AndChange); }
            94 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloorCrush); }
            95 => { self.ev_do_plat(linenum, PlatType::RaiseToNearestAndChange, 0); }
            96 => { self.ev_do_floor(linenum, tag, FloorType::RaiseToTexture); }
            97 => { self.ev_teleport(linenum, side, thing); }
            98 => { self.ev_do_floor(linenum, tag, FloorType::TurboLower); }
            105 => { self.ev_do_door_tag(tag, DoorType::BlazeRaise); }
            106 => { self.ev_do_door_tag(tag, DoorType::BlazeOpen); }
            107 => { self.ev_do_door_tag(tag, DoorType::BlazeClose); }
            120 => { self.ev_do_plat(linenum, PlatType::BlazeDWUS, 0); }
            126 => if !is_player { self.ev_teleport(linenum, side, thing); },
            128 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloorToNearest); }
            129 => { self.ev_do_floor(linenum, tag, FloorType::RaiseFloorTurbo); }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: u32, line: u32, side: i32) -> bool {
        let li = line as usize;
        let special = self.lines[li].special;
        if side != 0 && special != 124 { return false; }
        if self.mobjs[thing as usize].player < 0 {
            if self.lines[li].flags & ML_SECRET != 0 { return false; }
            match special { 1 | 32 | 33 | 34 => {}, _ => return false }
        }
        let tag = self.lines[li].tag;
        macro_rules! sw { ($e:expr, $again:expr) => { if $e { self.change_switch_texture(line, $again); } } }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => { self.change_switch_texture(line, false); self.exit_level(); }
            14 => sw!(self.ev_do_plat(line, PlatType::RaiseAndChange, 32), false),
            15 => sw!(self.ev_do_plat(line, PlatType::RaiseAndChange, 24), false),
            18 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloorToNearest), false),
            20 => sw!(self.ev_do_plat(line, PlatType::RaiseToNearestAndChange, 0), false),
            21 => sw!(self.ev_do_plat(line, PlatType::DownWaitUpStay, 0), false),
            23 => sw!(self.ev_do_floor(line, tag, FloorType::LowerFloorToLowest), false),
            29 => sw!(self.ev_do_door_tag(tag, DoorType::Normal), false),
            41 => sw!(self.ev_do_ceiling(tag, CeilingType::LowerToFloor), false),
            71 => sw!(self.ev_do_floor(line, tag, FloorType::TurboLower), false),
            49 => sw!(self.ev_do_ceiling(tag, CeilingType::CrushAndRaise), false),
            50 => sw!(self.ev_do_door_tag(tag, DoorType::Close), false),
            51 => { self.change_switch_texture(line, false); self.secret_exit_level(); }
            55 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloorCrush), false),
            101 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloor), false),
            102 => sw!(self.ev_do_floor(line, tag, FloorType::LowerFloor), false),
            103 => sw!(self.ev_do_door_tag(tag, DoorType::Open), false),
            111 => sw!(self.ev_do_door_tag(tag, DoorType::BlazeRaise), false),
            112 => sw!(self.ev_do_door_tag(tag, DoorType::BlazeOpen), false),
            113 => sw!(self.ev_do_door_tag(tag, DoorType::BlazeClose), false),
            122 => sw!(self.ev_do_plat(line, PlatType::BlazeDWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloorTurbo), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, DoorType::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloor512), false),
            42 => sw!(self.ev_do_door_tag(tag, DoorType::Close), true),
            43 => sw!(self.ev_do_ceiling(tag, CeilingType::LowerToFloor), true),
            45 => sw!(self.ev_do_floor(line, tag, FloorType::LowerFloor), true),
            60 => sw!(self.ev_do_floor(line, tag, FloorType::LowerFloorToLowest), true),
            61 => sw!(self.ev_do_door_tag(tag, DoorType::Open), true),
            62 => sw!(self.ev_do_plat(line, PlatType::DownWaitUpStay, 1), true),
            63 => sw!(self.ev_do_door_tag(tag, DoorType::Normal), true),
            64 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloor), true),
            66 => sw!(self.ev_do_plat(line, PlatType::RaiseAndChange, 24), true),
            67 => sw!(self.ev_do_plat(line, PlatType::RaiseAndChange, 32), true),
            65 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloorCrush), true),
            68 => sw!(self.ev_do_plat(line, PlatType::RaiseToNearestAndChange, 0), true),
            69 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloorToNearest), true),
            70 => sw!(self.ev_do_floor(line, tag, FloorType::TurboLower), true),
            114 => sw!(self.ev_do_door_tag(tag, DoorType::BlazeRaise), true),
            115 => sw!(self.ev_do_door_tag(tag, DoorType::BlazeOpen), true),
            116 => sw!(self.ev_do_door_tag(tag, DoorType::BlazeClose), true),
            123 => sw!(self.ev_do_plat(line, PlatType::BlazeDWUS, 0), true),
            132 => sw!(self.ev_do_floor(line, tag, FloorType::RaiseFloorTurbo), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, DoorType::BlazeOpen, thing), true),
            138 => { self.ev_light_turn_on(tag, 255); self.change_switch_texture(line, true); }
            139 => { self.ev_light_turn_on(tag, 35); self.change_switch_texture(line, true); }
            _ => {}
        }
        true
    }

    pub fn shoot_special_line(&mut self, thing: u32, line: u32) {
        let li = line as usize;
        let special = self.lines[li].special;
        let is_player = thing != NIL && self.mobjs[thing as usize].player >= 0;
        if !is_player && special != 46 { return; }
        let tag = self.lines[li].tag;
        match special {
            24 => { self.ev_do_floor(line, tag, FloorType::RaiseFloor); self.change_switch_texture(line, false); }
            46 => { self.ev_do_door_tag(tag, DoorType::Open); self.change_switch_texture(line, true); }
            47 => { self.ev_do_plat(line, PlatType::RaiseToNearestAndChange, 0); self.change_switch_texture(line, false); }
            _ => {}
        }
    }

    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        let sec = self.mobj_sector(mo) as usize;
        if self.mobjs[mo as usize].z != self.sectors[sec].floorheight { return; }
        match self.sectors[sec].special {
            5 => if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, NIL, NIL, 10); },
            7 => if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, NIL, NIL, 5); },
            16 | 4 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, NIL, NIL, 20); }
                }
            }
            9 => { self.players[pn].secretcount += 1; self.sectors[sec].special = 0; }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, NIL, NIL, 20); }
                if self.players[pn].health <= 10 { self.exit_level(); }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    // ---------- per tic ----------
    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 { self.exit_level(); }
        }
        for a in 0..self.anims.len() {
            let (istex, base, num, speed) = self.anims[a];
            for i in base..base + num {
                let pic = base + ((self.leveltime / speed + i) % num);
                let t = if istex { &mut self.texturetranslation[i as usize] } else { &mut self.flattranslation[i as usize] };
                if *t != pic {
                    *t = pic;
                    self.trans_version = self.trans_version.wrapping_add(1);
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k] as usize;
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
                    let sd = self.lines[b.line as usize].sidenum[0] as usize;
                    match b.where_ {
                        0 => { self.sides_version = self.sides_version.wrapping_add(1); self.sides[sd].toptexture = b.btexture }
                        1 => { self.sides_version = self.sides_version.wrapping_add(1); self.sides[sd].midtexture = b.btexture }
                        _ => { self.sides_version = self.sides_version.wrapping_add(1); self.sides[sd].bottomtexture = b.btexture }
                    }
                    self.buttonlist[i] = Button { line: NIL, where_: 0, btexture: 0, btimer: 0, soundorg: NIL };
                    let x = if i < 15 { self.buttonlist[i + 1].btimer } else { 0 };
                    self.start_sound_xy(x, 0, sfx::SWTCHN);
                }
            }
        }
    }

    pub fn spawn_specials(&mut self) {
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        } else {
            self.level_timer = false;
        }
        for s in 0..self.numsectors {
            let sec = s as u32;
            match self.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(sec),
                2 => self.spawn_strobe_flash(sec, 15, false),
                3 => self.spawn_strobe_flash(sec, 35, false),
                4 => { self.spawn_strobe_flash(sec, 15, false); self.sectors[s].special = 4; }
                8 => self.spawn_glowing_light(sec),
                9 => self.totalsecret += 1,
                10 => {
                    let d = Door { typ: DoorType::Normal as i32, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
                    let v = self.add_mover(MoverKind::Door(d));
                    self.sectors[s].specialdata = v;
                    self.sectors[s].special = 0;
                }
                12 => self.spawn_strobe_flash(sec, 35, true),
                13 => self.spawn_strobe_flash(sec, 15, true),
                14 => {
                    let th = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    let d = Door { typ: DoorType::RaiseIn5Mins as i32, sector: sec, topheight: th, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
                    let v = self.add_mover(MoverKind::Door(d));
                    self.sectors[s].specialdata = v;
                    self.sectors[s].special = 0;
                }
                17 => self.spawn_fire_flicker(sec),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.lines.len() {
            if self.lines[i].special == 48 {
                if self.linespeciallist.len() >= 64 { crate::fatal("Too many scrolling wall linedefs! (Vanilla limit is 64)"); }
                self.linespeciallist.push(i as u32);
            }
        }
        self.activeceilings = [NIL; 30];
        self.activeplats = [NIL; 30];
        self.buttonlist = [Button { line: NIL, where_: 0, btexture: 0, btimer: 0, soundorg: NIL }; 16];
    }
}
