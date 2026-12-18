//! Sector and line specials, movers (chapter 08).
use crate::fixed::*;
use crate::game::level::*;
use crate::game::types::*;
use crate::game::{Game, Thinker};
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorType { LowerFloor = 0, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture, LowerAndChange,
    RaiseFloor24, RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorType { Normal = 0, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CeilingType { LowerToFloor = 0, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlatType { PerpetualRaise = 0, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS }

impl FloorType { pub fn from(i: i32) -> FloorType { use FloorType::*; [LowerFloor, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture, LowerAndChange, RaiseFloor24, RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512][i.clamp(0, 12) as usize] } }
impl DoorType { pub fn from(i: i32) -> DoorType { use DoorType::*; [Normal, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose][i.clamp(0, 7) as usize] } }
impl CeilingType { pub fn from(i: i32) -> CeilingType { use CeilingType::*; [LowerToFloor, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise][i.clamp(0, 5) as usize] } }
impl PlatType { pub fn from(i: i32) -> PlatType { use PlatType::*; [PerpetualRaise, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS][i.clamp(0, 4) as usize] } }

#[derive(Clone, Debug)]
pub struct Ceiling { pub typ: CeilingType, pub sector: usize, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32, pub paused: bool }
#[derive(Clone, Debug)]
pub struct Door { pub typ: DoorType, pub sector: usize, pub topheight: Fixed, pub speed: Fixed, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }
#[derive(Clone, Debug)]
pub struct Floor { pub typ: FloorType, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub texture: i32, pub floordestheight: Fixed, pub speed: Fixed }
#[derive(Clone, Debug)]
pub struct Plat { pub sector: usize, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub typ: PlatType, pub paused: bool }
#[derive(Clone, Debug)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Debug)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Debug)]
pub struct Fire { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone, Debug)]
pub enum Mover { None, Ceiling(Ceiling), Door(Door), Floor(Floor), Plat(Plat), Flash(LightFlash), Strobe(Strobe), Glow(Glow), Fire(Fire) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveResult { Ok, Crushed, PastDest }

#[derive(Clone, Copy, Default, Debug)]
pub struct Button { pub line: usize, pub where_: i32, pub btexture: i32, pub btimer: i32, pub sector: Option<usize> }

/// Per-level special state that isn't in the map.
#[derive(Clone, Default)]
pub struct SpecState {
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttons: [Button; 16],
    pub linespecials: Vec<usize>,
}

/// Animated textures/flats (08 §11.1), built at startup.
#[derive(Clone, Debug)]
pub struct Anim { pub istexture: bool, pub basepic: i32, pub numpics: i32, pub speed: i32 }

const FLOORSPEED: Fixed = FRACUNIT;
const VDOORSPEED: Fixed = FRACUNIT * 2;
const VDOORWAIT: i32 = 150;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;

impl Game {
    // ---- helpers (08 §0.2) ----
    fn next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.map().lines[li];
        if l.flags & ML_TWOSIDED == 0 { return None; }
        if l.frontsector == sec { l.backsector } else { Some(l.frontsector) }
    }
    fn sec_lines(&self, sec: usize) -> Vec<usize> {
        let s = &self.map().sectors[sec];
        self.map().sector_lines[s.lines_start..s.lines_start + s.linecount].to_vec()
    }
    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.map().sectors[sec].floorheight;
        for li in self.sec_lines(sec) { if let Some(o) = self.next_sector(li, sec) { floor = floor.min(self.map().sectors[o].floorheight); } }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for li in self.sec_lines(sec) { if let Some(o) = self.next_sector(li, sec) { floor = floor.max(self.map().sectors[o].floorheight); } }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut height = current;
        let mut noted: Vec<Fixed> = Vec::new();
        for li in self.sec_lines(sec) {
            if let Some(o) = self.next_sector(li, sec) {
                let f = self.map().sectors[o].floorheight;
                if f > height {
                    if noted.len() == 22 { crate::fatal("Sector with more than 22 adjoining sectors"); }
                    noted.push(f);
                    if noted.len() == 22 { height = f; }
                }
            }
        }
        noted.iter().copied().min().unwrap_or(current)
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = i32::MAX;
        for li in self.sec_lines(sec) { if let Some(o) = self.next_sector(li, sec) { h = h.min(self.map().sectors[o].ceilingheight); } }
        h
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for li in self.sec_lines(sec) { if let Some(o) = self.next_sector(li, sec) { h = h.max(self.map().sectors[o].ceilingheight); } }
        h
    }
    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for li in self.sec_lines(sec) { if let Some(o) = self.next_sector(li, sec) { min = min.min(self.map().sectors[o].lightlevel as i32); } }
        min
    }
    fn tagged_sectors(&self, tag: i16) -> Vec<usize> {
        (0..self.map().numsectors()).filter(|&i| self.map().sectors[i].tag == tag).collect()
    }

    pub fn add_mover(&mut self, m: Mover) -> usize {
        let l = self.lvl_mut();
        let idx = l.movers.len();
        l.movers.push(m);
        l.thinkers.push(Thinker::Mover(idx));
        idx
    }
    fn remove_mover(&mut self, idx: usize) {
        let l = self.lvl_mut();
        l.movers[idx] = Mover::None;
        for t in l.thinkers.iter_mut() { if let Thinker::Mover(i) = t { if *i == idx { *t = Thinker::Removed; break; } } }
    }

    // ---- moving a plane (08 §5.1) ----
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        let get = |g: &Game| if ceiling { g.map().sectors[sec].ceilingheight } else { g.map().sectors[sec].floorheight };
        let set = |g: &mut Game, v: Fixed| if ceiling { g.map_mut().sectors[sec].ceilingheight = v } else { g.map_mut().sectors[sec].floorheight = v };
        let cur = get(self);
        if !ceiling {
            if direction == -1 {
                if cur.wrapping_sub(speed) < dest {
                    set(self, dest);
                    if self.change_sector(sec, crunch) { set(self, cur); self.change_sector(sec, crunch); }
                    return MoveResult::PastDest;
                }
                set(self, cur.wrapping_sub(speed));
                if self.change_sector(sec, crunch) { set(self, cur); self.change_sector(sec, crunch); return MoveResult::Crushed; }
            } else if direction == 1 {
                if cur.wrapping_add(speed) > dest {
                    set(self, dest);
                    if self.change_sector(sec, crunch) { set(self, cur); self.change_sector(sec, crunch); }
                    return MoveResult::PastDest;
                }
                set(self, cur.wrapping_add(speed));
                if self.change_sector(sec, crunch) {
                    if crush == 1 { return MoveResult::Crushed; }
                    set(self, cur); self.change_sector(sec, crunch);
                    return MoveResult::Crushed;
                }
            }
        } else if direction == -1 {
            if cur.wrapping_sub(speed) < dest {
                set(self, dest);
                if self.change_sector(sec, crunch) { set(self, cur); self.change_sector(sec, crunch); }
                return MoveResult::PastDest;
            }
            set(self, cur.wrapping_sub(speed));
            if self.change_sector(sec, crunch) {
                if crush == 1 { return MoveResult::Crushed; }
                set(self, cur); self.change_sector(sec, crunch);
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if cur.wrapping_add(speed) > dest {
                set(self, dest);
                if self.change_sector(sec, crunch) { set(self, cur); self.change_sector(sec, crunch); }
                return MoveResult::PastDest;
            }
            set(self, cur.wrapping_add(speed));
            self.change_sector(sec, crunch);
        }
        MoveResult::Ok
    }

    /// A mover's turn.
    pub fn run_mover(&mut self, idx: usize) {
        let m = self.lvl().movers[idx].clone();
        match m {
            Mover::None => {}
            Mover::Door(d) => self.t_door(idx, d),
            Mover::Floor(f) => self.t_floor(idx, f),
            Mover::Ceiling(c) => { if !c.paused { self.t_ceiling(idx, c) } }
            Mover::Plat(p) => { if !p.paused { self.t_plat(idx, p) } }
            Mover::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let ll = self.map().sectors[f.sector].lightlevel as i32;
                    if ll == f.maxlight { self.map_mut().sectors[f.sector].lightlevel = f.minlight as i16; f.count = (self.rng.p() & f.mintime) + 1; }
                    else { self.map_mut().sectors[f.sector].lightlevel = f.maxlight as i16; f.count = (self.rng.p() & f.maxtime) + 1; }
                }
                self.lvl_mut().movers[idx] = Mover::Flash(f);
            }
            Mover::Strobe(mut s) => {
                s.count -= 1;
                if s.count == 0 {
                    let ll = self.map().sectors[s.sector].lightlevel as i32;
                    if ll == s.minlight { self.map_mut().sectors[s.sector].lightlevel = s.maxlight as i16; s.count = s.brighttime; }
                    else { self.map_mut().sectors[s.sector].lightlevel = s.minlight as i16; s.count = s.darktime; }
                }
                self.lvl_mut().movers[idx] = Mover::Strobe(s);
            }
            Mover::Glow(mut g) => {
                let sec = g.sector;
                let mut ll = self.map().sectors[sec].lightlevel as i32;
                if g.direction == -1 {
                    ll -= 8; if ll <= g.minlight { ll += 8; g.direction = 1; }
                } else if g.direction == 1 {
                    ll += 8; if ll >= g.maxlight { ll -= 8; g.direction = -1; }
                }
                self.map_mut().sectors[sec].lightlevel = ll as i16;
                self.lvl_mut().movers[idx] = Mover::Glow(g);
            }
            Mover::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.rng.p() & 3) * 16;
                    let ll = self.map().sectors[f.sector].lightlevel as i32;
                    let nl = if ll - amount < f.minlight { f.minlight } else { f.maxlight - amount };
                    self.map_mut().sectors[f.sector].lightlevel = nl as i16;
                    f.count = 4;
                }
                self.lvl_mut().movers[idx] = Mover::Fire(f);
            }
        }
    }

    // ---- doors (08 §5) ----
    fn t_door(&mut self, idx: usize, mut d: Door) {
        use DoorType::*;
        let sec = d.sector;
        let mut ended = false;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        BlazeRaise => { d.direction = -1; self.start_sector_sound(sec, SFX_BDCLS); }
                        Normal => { d.direction = -1; self.start_sector_sound(sec, SFX_DORCLS); }
                        Close30ThenOpen => { d.direction = 1; self.start_sector_sound(sec, SFX_DOROPN); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.typ == RaiseIn5Mins {
                    d.direction = 1; d.typ = Normal; self.start_sector_sound(sec, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.map().sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.typ {
                        BlazeRaise | BlazeClose => { ended = true; self.start_sector_sound(sec, SFX_BDCLS); }
                        Normal | Close => { ended = true; }
                        Close30ThenOpen => { d.direction = 0; d.topcountdown = 35 * 30; }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.typ { BlazeClose | Close => {}, _ => { d.direction = 1; self.start_sector_sound(sec, SFX_DOROPN); } }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, true, d.direction);
                if res == MoveResult::PastDest {
                    match d.typ {
                        BlazeRaise | Normal => { d.direction = 0; d.topcountdown = d.topwait; }
                        Close30ThenOpen | BlazeOpen | Open => { ended = true; }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if ended {
            self.map_mut().sectors[sec].specialdata = None;
            self.remove_mover(idx);
        } else if matches!(self.lvl().movers[idx], Mover::Door(_)) {
            self.lvl_mut().movers[idx] = Mover::Door(d);
        }
    }

    pub fn ev_do_door_tag(&mut self, tag: i16, typ: DoorType) -> bool {
        use DoorType::*;
        let mut rtn = false;
        for sec in self.tagged_sectors(tag) {
            if self.map().sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut d = Door { typ, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ch = self.map().sectors[sec].ceilingheight;
            match typ {
                BlazeClose => { d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT); d.direction = -1; d.speed = VDOORSPEED * 4; self.start_sector_sound(sec, SFX_BDCLS); }
                Close => { d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT); d.direction = -1; self.start_sector_sound(sec, SFX_DORCLS); }
                Close30ThenOpen => { d.topheight = ch; d.direction = -1; self.start_sector_sound(sec, SFX_DORCLS); }
                BlazeRaise | BlazeOpen => {
                    d.direction = 1; d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT); d.speed = VDOORSPEED * 4;
                    if d.topheight != ch { self.start_sector_sound(sec, SFX_BDOPN); }
                }
                Normal | Open => {
                    d.direction = 1; d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ch { self.start_sector_sound(sec, SFX_DOROPN); }
                }
                RaiseIn5Mins => {}
            }
            let idx = self.add_mover(Mover::Door(d));
            self.map_mut().sectors[sec].specialdata = Some(idx);
        }
        rtn
    }

    fn ev_do_locked_door(&mut self, li: usize, typ: DoorType, thing: MobjId) -> bool {
        let Some(p) = self.mo(thing).player else { return false };
        let special = self.map().lines[li].special;
        let (ok, msg) = match special {
            99 | 133 => (self.players[p].cards[0] || self.players[p].cards[3], "PD_BLUEO"),
            134 | 135 => (self.players[p].cards[2] || self.players[p].cards[5], "PD_REDO"),
            136 | 137 => (self.players[p].cards[1] || self.players[p].cards[4], "PD_YELLOWO"),
            _ => (true, ""),
        };
        if !ok {
            self.players[p].message = Some(self.info.by_patch(msg));
            self.start_sound(None, SFX_OOF);
            return false;
        }
        let tag = self.map().lines[li].tag;
        self.ev_do_door_tag(tag, typ)
    }

    fn ev_vertical_door(&mut self, li: usize, thing: MobjId) {
        let player = self.mo(thing).player;
        let special = self.map().lines[li].special;
        let need = match special { 26 | 32 => Some((0, 3, "PD_BLUEK")), 27 | 34 => Some((1, 4, "PD_YELLOWK")), 28 | 33 => Some((2, 5, "PD_REDK")), _ => None };
        if let Some((a, b, msg)) = need {
            let Some(p) = player else { return };
            if !self.players[p].cards[a] && !self.players[p].cards[b] {
                self.players[p].message = Some(self.info.by_patch(msg));
                self.start_sound(None, SFX_OOF);
                return;
            }
        }
        let s1 = self.map().lines[li].sidenum[1];
        if s1 == -1 { crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef"); }
        let sec = self.map().sides[s1 as usize].sector;
        if let Some(sd) = self.map().sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // the mover's "direction" field, whatever kind it is (08 §5.4)
                let isplayer = player.is_some();
                let l = self.lvl_mut();
                let field: Option<&mut i32> = match &mut l.movers[sd] {
                    Mover::Door(d) => Some(&mut d.direction),
                    Mover::Plat(p) => Some(&mut p.wait),
                    Mover::Ceiling(c) => Some(&mut c.speed),
                    Mover::Floor(f) => Some(&mut f.newspecial),
                    _ => None,
                };
                if let Some(f) = field {
                    if *f == -1 { *f = 1; } else if isplayer { *f = -1; }
                }
                return;
            }
        }
        if special == 117 || special == 118 { self.start_sector_sound(sec, SFX_BDOPN); } else { self.start_sector_sound(sec, SFX_DOROPN); }
        let mut d = Door { typ: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.typ = DoorType::Normal,
            31 | 32 | 33 | 34 => { d.typ = DoorType::Open; self.map_mut().lines[li].special = 0; }
            117 => { d.typ = DoorType::BlazeRaise; d.speed = VDOORSPEED * 4; }
            118 => { d.typ = DoorType::BlazeOpen; self.map_mut().lines[li].special = 0; d.speed = VDOORSPEED * 4; }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let idx = self.add_mover(Mover::Door(d));
        self.map_mut().sectors[sec].specialdata = Some(idx);
    }

    // ---- floors (08 §6) ----
    fn t_floor(&mut self, idx: usize, f: Floor) {
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.lvl().leveltime & 7 == 0 { self.start_sector_sound(sec, SFX_STNMOV); }
        if res == MoveResult::PastDest {
            self.map_mut().sectors[sec].specialdata = None;
            let f2 = if let Mover::Floor(x) = &self.lvl().movers[idx] { x.clone() } else { f.clone() };
            if (f2.direction == 1 && f2.typ == FloorType::DonutRaise) || (f2.direction == -1 && f2.typ == FloorType::LowerAndChange) {
                let s = &mut self.map_mut().sectors[sec];
                s.special = f2.newspecial as i16; s.floorpic = f2.texture;
            }
            self.remove_mover(idx);
            self.start_sector_sound(sec, SFX_PSTOP);
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i16, typ: FloorType) -> bool { self.ev_do_floor(tag, typ, None) }

    pub fn ev_do_floor(&mut self, tag: i16, typ: FloorType, line: Option<usize>) -> bool {
        use FloorType::*;
        let mut rtn = false;
        for secnum in self.tagged_sectors(tag) {
            if self.map().sectors[secnum].specialdata.is_some() { continue; }
            rtn = true;
            let (fh, ch) = { let s = &self.map().sectors[secnum]; (s.floorheight, s.ceilingheight) };
            let mut f = Floor { typ, crush: 0, sector: secnum, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match typ {
                LowerFloor => { f.direction = -1; f.floordestheight = self.find_highest_floor_surrounding(secnum); }
                LowerFloorToLowest => { f.direction = -1; f.floordestheight = self.find_lowest_floor_surrounding(secnum); }
                TurboLower => {
                    f.direction = -1; f.speed = FLOORSPEED * 4; f.floordestheight = self.find_highest_floor_surrounding(secnum);
                    if f.floordestheight != fh { f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT); }
                }
                RaiseFloorCrush | RaiseFloor => {
                    if typ == RaiseFloorCrush { f.crush = 1; }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(secnum);
                    if f.floordestheight > ch { f.floordestheight = ch; }
                    if typ == RaiseFloorCrush { f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT); }
                }
                RaiseFloorTurbo => { f.direction = 1; f.speed = FLOORSPEED * 4; f.floordestheight = self.find_next_highest_floor(secnum, fh); }
                RaiseFloorToNearest => { f.direction = 1; f.floordestheight = self.find_next_highest_floor(secnum, fh); }
                RaiseFloor24 => { f.direction = 1; f.floordestheight = fh.wrapping_add(24 * FRACUNIT); }
                RaiseFloor512 => { f.direction = 1; f.floordestheight = fh.wrapping_add(512 * FRACUNIT); }
                RaiseFloor24AndChange => {
                    f.direction = 1; f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(li) = line {
                        let fs = self.map().lines[li].frontsector;
                        let (pic, sp) = { let s = &self.map().sectors[fs]; (s.floorpic, s.special) };
                        let s = &mut self.map_mut().sectors[secnum]; s.floorpic = pic; s.special = sp;
                    }
                }
                RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    for li in self.sec_lines(secnum) {
                        let l = &self.map().lines[li];
                        if l.flags & ML_TWOSIDED == 0 { continue; }
                        for s in [l.sidenum[0], l.sidenum[1]] {
                            if s < 0 { continue; }
                            let bt = self.map().sides[s as usize].bottomtexture;
                            let th = self.assets.textures.get(bt as usize).map(|t| t.height << FRACBITS).unwrap_or(0);
                            if th < minsize { minsize = th; }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(secnum);
                    f.texture = self.map().sectors[secnum].floorpic;
                    let mut count = self.map().sectors[secnum].linecount;
                    let start = self.map().sectors[secnum].lines_start;
                    let mut i = 0;
                    while i < count {
                        let Some(&li) = self.map().sector_lines.get(start + i) else { break };
                        let l = &self.map().lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            let s0 = self.map().sides[l.sidenum[0] as usize].sector;
                            let other = if s0 == secnum { l.sidenum[1] } else { l.sidenum[0] };
                            if other >= 0 {
                                let os = self.map().sides[other as usize].sector;
                                count = self.map().sectors[os].linecount;
                                if self.map().sectors[os].floorheight == f.floordestheight {
                                    f.texture = self.map().sectors[os].floorpic;
                                    f.newspecial = self.map().sectors[os].special as i32;
                                    break;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                DonutRaise => {}
            }
            let idx = self.add_mover(Mover::Floor(f));
            self.map_mut().sectors[secnum].specialdata = Some(idx);
        }
        rtn
    }

    fn ev_build_stairs(&mut self, tag: i16, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        let ns = self.map().numsectors();
        let mut secnum: i32 = -1;
        loop {
            // P_FindSectorFromLineTag from secnum
            let mut found = None;
            for i in (secnum + 1) as usize..ns { if self.map().sectors[i].tag == tag { found = Some(i); break; } }
            let Some(s) = found else { break };
            secnum = s as i32;
            if self.map().sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let mut sec = s;
            let mut height = self.map().sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { typ: FloorType::LowerFloor, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let idx = self.add_mover(Mover::Floor(f));
            self.map_mut().sectors[sec].specialdata = Some(idx);
            let texture = self.map().sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for li in self.sec_lines(sec) {
                    let l = &self.map().lines[li];
                    if l.flags & ML_TWOSIDED == 0 { continue; }
                    if l.frontsector != secnum as usize { continue; }
                    let Some(tsec) = l.backsector else { continue };
                    if self.map().sectors[tsec].floorpic != texture { continue; }
                    height = height.wrapping_add(stairsize);
                    if self.map().sectors[tsec].specialdata.is_some() { continue; }
                    sec = tsec; secnum = tsec as i32;
                    let f = Floor { typ: FloorType::LowerFloor, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let idx = self.add_mover(Mover::Floor(f));
                    self.map_mut().sectors[sec].specialdata = Some(idx);
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    fn ev_do_donut(&mut self, tag: i16) -> bool {
        let mut rtn = false;
        for s1 in self.tagged_sectors(tag) {
            if self.map().sectors[s1].specialdata.is_some() { continue; }
            rtn = true;
            let lines1 = self.sec_lines(s1);
            let Some(&first) = lines1.first() else { break };
            let Some(s2) = self.next_sector(first, s1) else { break };
            for li in self.sec_lines(s2) {
                let back = self.map().lines[li].backsector;
                if back == Some(s1) { continue; }
                let (goal, pic) = match back { Some(s3) => (self.map().sectors[s3].floorheight, self.map().sectors[s3].floorpic), None => (0, 22) };
                let f = Floor { typ: FloorType::DonutRaise, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: goal, speed: FLOORSPEED / 2 };
                let idx = self.add_mover(Mover::Floor(f));
                self.map_mut().sectors[s2].specialdata = Some(idx);
                let f = Floor { typ: FloorType::LowerFloor, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: goal, speed: FLOORSPEED / 2 };
                let idx = self.add_mover(Mover::Floor(f));
                self.map_mut().sectors[s1].specialdata = Some(idx);
                break;
            }
        }
        rtn
    }

    // ---- ceilings (08 §7) ----
    fn remove_active_ceiling(&mut self, idx: usize) {
        let l = self.lvl_mut();
        for i in 0..30 {
            if l.spec.activeceilings[i] == Some(idx) {
                if let Mover::Ceiling(c) = &l.movers[idx] { let s = c.sector; l.map.sectors[s].specialdata = None; }
                l.spec.activeceilings[i] = None;
                self.remove_mover(idx);
                return;
            }
        }
    }

    fn t_ceiling(&mut self, idx: usize, mut c: Ceiling) {
        use CeilingType::*;
        let sec = c.sector;
        let lt7 = self.lvl().leveltime & 7 == 0;
        let mut remove = false;
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, true, 1);
                if lt7 && c.typ != SilentCrushAndRaise { self.start_sector_sound(sec, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.typ {
                        RaiseToHighest => remove = true,
                        SilentCrushAndRaise => { self.start_sector_sound(sec, SFX_PSTOP); c.direction = -1; }
                        FastCrushAndRaise | CrushAndRaise => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, true, -1);
                if lt7 && c.typ != SilentCrushAndRaise { self.start_sector_sound(sec, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.typ {
                        SilentCrushAndRaise => { self.start_sector_sound(sec, SFX_PSTOP); c.speed = CEILSPEED; c.direction = 1; }
                        CrushAndRaise => { c.speed = CEILSPEED; c.direction = 1; }
                        FastCrushAndRaise => c.direction = 1,
                        LowerAndCrush | LowerToFloor => remove = true,
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.typ { SilentCrushAndRaise | CrushAndRaise | LowerAndCrush => c.speed = CEILSPEED / 8, _ => {} }
                }
            }
            _ => {}
        }
        if matches!(self.lvl().movers[idx], Mover::Ceiling(_)) { self.lvl_mut().movers[idx] = Mover::Ceiling(c); }
        if remove { self.remove_active_ceiling(idx); }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i16) {
        let l = self.lvl_mut();
        for i in 0..30 {
            if let Some(idx) = l.spec.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut l.movers[idx] {
                    if c.tag == tag as i32 && c.direction == 0 { c.direction = c.olddirection; c.paused = false; }
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i16) -> bool {
        let mut rtn = false;
        let l = self.lvl_mut();
        for i in 0..30 {
            if let Some(idx) = l.spec.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut l.movers[idx] {
                    if c.tag == tag as i32 && c.direction != 0 { c.olddirection = c.direction; c.paused = true; c.direction = 0; rtn = true; }
                }
            }
        }
        rtn
    }

    fn ev_do_ceiling(&mut self, tag: i16, typ: CeilingType) -> bool {
        use CeilingType::*;
        if matches!(typ, FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise) { self.activate_in_stasis_ceiling(tag); }
        let mut rtn = false;
        for sec in self.tagged_sectors(tag) {
            if self.map().sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let (fh, ch, stag) = { let s = &self.map().sectors[sec]; (s.floorheight, s.ceilingheight, s.tag) };
            let mut c = Ceiling { typ, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: stag as i32, olddirection: 0, paused: false };
            match typ {
                FastCrushAndRaise => { c.crush = 1; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; c.speed = CEILSPEED * 2; }
                SilentCrushAndRaise | CrushAndRaise => { c.crush = 1; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; }
                LowerAndCrush => { c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; }
                LowerToFloor => { c.bottomheight = fh; c.direction = -1; }
                RaiseToHighest => { c.topheight = self.find_highest_ceiling_surrounding(sec); c.direction = 1; }
            }
            let idx = self.add_mover(Mover::Ceiling(c));
            self.map_mut().sectors[sec].specialdata = Some(idx);
            let l = self.lvl_mut();
            if let Some(slot) = l.spec.activeceilings.iter().position(|x| x.is_none()) { l.spec.activeceilings[slot] = Some(idx); }
        }
        rtn
    }

    // ---- lifts (08 §8) ----
    fn remove_active_plat(&mut self, idx: usize) {
        let l = self.lvl_mut();
        for i in 0..30 {
            if l.spec.activeplats[i] == Some(idx) {
                if let Mover::Plat(p) = &l.movers[idx] { let s = p.sector; l.map.sectors[s].specialdata = None; }
                l.spec.activeplats[i] = None;
                self.remove_mover(idx);
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn t_plat(&mut self, idx: usize, mut p: Plat) {
        let sec = p.sector;
        let mut remove = false;
        match p.status {
            0 => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                if matches!(p.typ, PlatType::RaiseAndChange | PlatType::RaiseToNearestAndChange) && self.lvl().leveltime & 7 == 0 {
                    self.start_sector_sound(sec, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait; p.status = 1; self.start_sector_sound(sec, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait; p.status = 2; self.start_sector_sound(sec, SFX_PSTOP);
                    if p.typ != PlatType::PerpetualRaise { remove = true; }
                }
            }
            1 => {
                let res = self.move_plane(sec, p.speed, p.low, 0, false, -1);
                if res == MoveResult::PastDest { p.count = p.wait; p.status = 2; self.start_sector_sound(sec, SFX_PSTOP); }
            }
            2 => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.map().sectors[sec].floorheight == p.low { 0 } else { 1 };
                    self.start_sector_sound(sec, SFX_PSTART);
                }
            }
            _ => {}
        }
        if matches!(self.lvl().movers[idx], Mover::Plat(_)) { self.lvl_mut().movers[idx] = Mover::Plat(p); }
        if remove { self.remove_active_plat(idx); }
    }

    fn activate_in_stasis_plat(&mut self, tag: i16) {
        let l = self.lvl_mut();
        for i in 0..30 {
            if let Some(idx) = l.spec.activeplats[i] {
                if let Mover::Plat(p) = &mut l.movers[idx] {
                    if p.tag == tag as i32 && p.status == 3 { p.status = p.oldstatus; p.paused = false; }
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, tag: i16) {
        let l = self.lvl_mut();
        for i in 0..30 {
            if let Some(idx) = l.spec.activeplats[i] {
                if let Mover::Plat(p) = &mut l.movers[idx] {
                    if p.status != 3 && p.tag == tag as i32 { p.oldstatus = p.status; p.status = 3; p.paused = true; }
                }
            }
        }
    }

    fn ev_do_plat(&mut self, li: usize, typ: PlatType, amount: i32) -> bool {
        use PlatType::*;
        let tag = self.map().lines[li].tag;
        if typ == PerpetualRaise { self.activate_in_stasis_plat(tag); }
        let mut rtn = false;
        for sec in self.tagged_sectors(tag) {
            if self.map().sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let fh = self.map().sectors[sec].floorheight;
            let mut p = Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag: tag as i32, typ, paused: false };
            let frontpic = { let fs = self.map().sides[self.map().lines[li].sidenum[0] as usize].sector; self.map().sectors[fs].floorpic };
            match typ {
                RaiseToNearestAndChange => {
                    p.speed = PLATSPEED / 2; self.map_mut().sectors[sec].floorpic = frontpic;
                    p.high = self.find_next_highest_floor(sec, fh); p.wait = 0; p.status = 0;
                    self.map_mut().sectors[sec].special = 0;
                    self.start_sector_sound(sec, SFX_STNMOV);
                }
                RaiseAndChange => {
                    p.speed = PLATSPEED / 2; self.map_mut().sectors[sec].floorpic = frontpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT); p.wait = 0; p.status = 0;
                    self.start_sector_sound(sec, SFX_STNMOV);
                }
                DownWaitUpStay | BlazeDWUS => {
                    p.speed = if typ == BlazeDWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec); if p.low > fh { p.low = fh; }
                    p.high = fh; p.wait = 35 * 3; p.status = 1;
                    self.start_sector_sound(sec, SFX_PSTART);
                }
                PerpetualRaise => {
                    p.low = self.find_lowest_floor_surrounding(sec); if p.low > fh { p.low = fh; }
                    p.high = self.find_highest_floor_surrounding(sec); if p.high < fh { p.high = fh; }
                    p.wait = 35 * 3; p.status = self.rng.p() & 1;
                    self.start_sector_sound(sec, SFX_PSTART);
                }
            }
            let idx = self.add_mover(Mover::Plat(p));
            self.map_mut().sectors[sec].specialdata = Some(idx);
            let l = self.lvl_mut();
            match l.spec.activeplats.iter().position(|x| x.is_none()) {
                Some(slot) => l.spec.activeplats[slot] = Some(idx),
                None => crate::fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    // ---- lights (08 §4) ----
    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.map_mut().sectors[sec].special = 0;
        let maxlight = self.map().sectors[sec].lightlevel as i32;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.rng.p() & 64) + 1;
        self.add_mover(Mover::Flash(LightFlash { sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }
    pub fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, insync: bool) {
        let maxlight = self.map().sectors[sec].lightlevel as i32;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight { minlight = 0; }
        self.map_mut().sectors[sec].special = 0;
        let count = if !insync { (self.rng.p() & 7) + 1 } else { 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime, brighttime: 5 }));
    }
    fn spawn_glowing_light(&mut self, sec: usize) {
        let maxlight = self.map().sectors[sec].lightlevel as i32;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.add_mover(Mover::Glow(Glow { sector: sec, minlight, maxlight, direction: -1 }));
        self.map_mut().sectors[sec].special = 0;
    }
    fn spawn_fire_flicker(&mut self, sec: usize) {
        self.map_mut().sectors[sec].special = 0;
        let maxlight = self.map().sectors[sec].lightlevel as i32;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.add_mover(Mover::Fire(Fire { sector: sec, count: 4, maxlight, minlight }));
    }
    fn ev_light_turn_on(&mut self, tag: i16, mut bright: i32) {
        for sec in self.tagged_sectors(tag) {
            if bright == 0 {
                for li in self.sec_lines(sec) {
                    if let Some(t) = self.next_sector(li, sec) { let l = self.map().sectors[t].lightlevel as i32; if l > bright { bright = l; } }
                }
            }
            self.map_mut().sectors[sec].lightlevel = bright as i16;
        }
    }
    fn ev_turn_tag_lights_off(&mut self, tag: i16) {
        for sec in self.tagged_sectors(tag) {
            let mut min = self.map().sectors[sec].lightlevel as i32;
            for li in self.sec_lines(sec) {
                if let Some(t) = self.next_sector(li, sec) { let l = self.map().sectors[t].lightlevel as i32; if l < min { min = l; } }
            }
            self.map_mut().sectors[sec].lightlevel = min as i16;
        }
    }

    // ---- teleport (08 §9) ----
    fn ev_teleport(&mut self, li: usize, side: i32, thing: MobjId) -> bool {
        if self.mo(thing).flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let tag = self.map().lines[li].tag;
        for i in 0..self.map().numsectors() {
            if self.map().sectors[i].tag != tag { continue; }
            let ths: Vec<MobjId> = self.lvl().thinkers.iter().filter_map(|t| if let Thinker::Mobj(m) = t { Some(*m) } else { None }).collect();
            for m in ths {
                let (removed, typ, ss) = { let o = self.mo(m); (o.removed, o.typ, o.subsector) };
                if removed || typ != MT_TELEPORT_DESTINATION { continue; }
                if self.map().subsectors[ss].sector != i { continue; }
                let (oldx, oldy, oldz) = { let o = self.mo(thing); (o.x, o.y, o.z) };
                let (mx, my, ma) = { let o = self.mo(m); (o.x, o.y, o.angle) };
                if !self.teleport_move(thing, mx, my) { return false; }
                let fz = self.mo(thing).floorz;
                self.mo_mut(thing).z = fz;
                if let Some(p) = self.mo(thing).player { self.players[p].viewz = fz.wrapping_add(self.players[p].viewheight); }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TELEPORT_FOG);
                self.start_sound(Some(fog), SFX_TELEPT);
                let an = fine(ma);
                let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), fz, MT_TELEPORT_FOG);
                self.start_sound(Some(fog), SFX_TELEPT);
                let isp = self.mo(thing).player.is_some();
                let o = self.mo_mut(thing);
                if isp { o.reactiontime = 18; }
                o.angle = ma; o.momx = 0; o.momy = 0; o.momz = 0;
                return true;
            }
        }
        false
    }

    // ---- switches (08 §10) ----
    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again { self.map_mut().lines[li].special = 0; }
        let s0 = self.map().lines[li].sidenum[0] as usize;
        let (top, mid, bot) = { let s = &self.map().sides[s0]; (s.toptexture, s.midtexture, s.bottomtexture) };
        let list = self.switchlist.clone();
        for i in 0..list.len() {
            let w = if list[i] == top { 0 } else if list[i] == mid { 1 } else if list[i] == bot { 2 } else { continue };
            // sound from the sector of the first button place
            match self.lvl().spec.buttons[0].sector {
                Some(sec) if self.lvl().spec.buttons[0].btimer != 0 => self.start_sector_sound(sec, SFX_SWTCHN),
                _ => self.start_sound(None, SFX_SWTCHN),
            }
            let other = list[i ^ 1];
            let s = &mut self.map_mut().sides[s0];
            match w { 0 => s.toptexture = other, 1 => s.midtexture = other, _ => s.bottomtexture = other }
            if use_again { self.start_button(li, w, list[i], 35); }
            return;
        }
    }

    fn start_button(&mut self, li: usize, w: i32, texture: i32, time: i32) {
        let front = self.map().lines[li].frontsector;
        let l = self.lvl_mut();
        for b in l.spec.buttons.iter() { if b.btimer != 0 && b.line == li { return; } }
        for b in l.spec.buttons.iter_mut() {
            if b.btimer == 0 { *b = Button { line: li, where_: w, btexture: texture, btimer: time, sector: Some(front) }; return; }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---- line specials (08 §1-§2) ----
    pub fn cross_special_line(&mut self, li: usize, side: i32, thing: MobjId) {
        use CeilingType as C; use DoorType as D; use FloorType as F; use PlatType as P;
        let isplayer = self.mo(thing).player.is_some();
        let special = self.map().lines[li].special;
        let tag = self.map().lines[li].tag;
        if !isplayer {
            let typ = self.mo(thing).typ;
            if matches!(typ, MT_ROCKET | MT_PLASMA_SHOT | MT_BFG_SHOT | MT_IMP_SHOT | MT_CACODEMON_SHOT | MT_BARON_SHOT) { return; }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) { return; }
        }
        let once = |g: &mut Game| g.map_mut().lines[li].special = 0;
        match special {
            2 => { self.ev_do_door_tag(tag, D::Open); once(self); }
            3 => { self.ev_do_door_tag(tag, D::Close); once(self); }
            4 => { self.ev_do_door_tag(tag, D::Normal); once(self); }
            5 => { self.ev_do_floor(tag, F::RaiseFloor, Some(li)); once(self); }
            6 => { self.ev_do_ceiling(tag, C::FastCrushAndRaise); once(self); }
            8 => { self.ev_build_stairs(tag, false); once(self); }
            10 => { self.ev_do_plat(li, P::DownWaitUpStay, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door_tag(tag, D::Close30ThenOpen); once(self); }
            17 => {
                for sec in self.tagged_sectors(tag) { if self.map().sectors[sec].specialdata.is_none() { self.spawn_strobe_flash(sec, 35, false); } }
                once(self);
            }
            19 => { self.ev_do_floor(tag, F::LowerFloor, Some(li)); once(self); }
            22 => { self.ev_do_plat(li, P::RaiseToNearestAndChange, 0); once(self); }
            25 => { self.ev_do_ceiling(tag, C::CrushAndRaise); once(self); }
            30 => { self.ev_do_floor(tag, F::RaiseToTexture, Some(li)); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(tag, F::TurboLower, Some(li)); once(self); }
            37 => { self.ev_do_floor(tag, F::LowerAndChange, Some(li)); once(self); }
            38 => { self.ev_do_floor(tag, F::LowerFloorToLowest, Some(li)); once(self); }
            39 => { self.ev_teleport(li, side, thing); once(self); }
            40 => { self.ev_do_ceiling(tag, C::RaiseToHighest); self.ev_do_floor(tag, F::LowerFloorToLowest, Some(li)); once(self); }
            44 => { self.ev_do_ceiling(tag, C::LowerAndCrush); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(li, P::PerpetualRaise, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(tag, F::RaiseFloorCrush, Some(li)); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(tag, F::RaiseFloor24, Some(li)); once(self); }
            59 => { self.ev_do_floor(tag, F::RaiseFloor24AndChange, Some(li)); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door_tag(tag, D::BlazeRaise); once(self); }
            109 => { self.ev_do_door_tag(tag, D::BlazeOpen); once(self); }
            100 => { self.ev_build_stairs(tag, true); once(self); }
            110 => { self.ev_do_door_tag(tag, D::BlazeClose); once(self); }
            119 => { self.ev_do_floor(tag, F::RaiseFloorToNearest, Some(li)); once(self); }
            121 => { self.ev_do_plat(li, P::BlazeDWUS, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => if !isplayer { self.ev_teleport(li, side, thing); once(self); },
            130 => { self.ev_do_floor(tag, F::RaiseFloorTurbo, Some(li)); once(self); }
            141 => { self.ev_do_ceiling(tag, C::SilentCrushAndRaise); once(self); }
            72 => { self.ev_do_ceiling(tag, C::LowerAndCrush); }
            73 => { self.ev_do_ceiling(tag, C::CrushAndRaise); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door_tag(tag, D::Close); }
            76 => { self.ev_do_door_tag(tag, D::Close30ThenOpen); }
            77 => { self.ev_do_ceiling(tag, C::FastCrushAndRaise); }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => { self.ev_do_floor(tag, F::LowerFloorToLowest, Some(li)); }
            83 => { self.ev_do_floor(tag, F::LowerFloor, Some(li)); }
            84 => { self.ev_do_floor(tag, F::LowerAndChange, Some(li)); }
            86 => { self.ev_do_door_tag(tag, D::Open); }
            87 => { self.ev_do_plat(li, P::PerpetualRaise, 0); }
            88 => { self.ev_do_plat(li, P::DownWaitUpStay, 0); }
            89 => self.ev_stop_plat(tag),
            90 => { self.ev_do_door_tag(tag, D::Normal); }
            91 => { self.ev_do_floor(tag, F::RaiseFloor, Some(li)); }
            92 => { self.ev_do_floor(tag, F::RaiseFloor24, Some(li)); }
            93 => { self.ev_do_floor(tag, F::RaiseFloor24AndChange, Some(li)); }
            94 => { self.ev_do_floor(tag, F::RaiseFloorCrush, Some(li)); }
            95 => { self.ev_do_plat(li, P::RaiseToNearestAndChange, 0); }
            96 => { self.ev_do_floor(tag, F::RaiseToTexture, Some(li)); }
            97 => { self.ev_teleport(li, side, thing); }
            98 => { self.ev_do_floor(tag, F::TurboLower, Some(li)); }
            105 => { self.ev_do_door_tag(tag, D::BlazeRaise); }
            106 => { self.ev_do_door_tag(tag, D::BlazeOpen); }
            107 => { self.ev_do_door_tag(tag, D::BlazeClose); }
            120 => { self.ev_do_plat(li, P::BlazeDWUS, 0); }
            126 => if !isplayer { self.ev_teleport(li, side, thing); },
            128 => { self.ev_do_floor(tag, F::RaiseFloorToNearest, Some(li)); }
            129 => { self.ev_do_floor(tag, F::RaiseFloorTurbo, Some(li)); }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, li: usize, side: i32) -> bool {
        use CeilingType as C; use DoorType as D; use FloorType as F; use PlatType as P;
        let special = self.map().lines[li].special;
        let tag = self.map().lines[li].tag;
        if side != 0 { return special == 124; }
        if self.mo(thing).player.is_none() {
            if self.map().lines[li].flags & ML_SECRET != 0 { return false; }
            if !matches!(special, 1 | 32 | 33 | 34) { return false; }
        }
        macro_rules! sw { ($e:expr, $again:expr) => { if $e { self.change_switch_texture(li, $again); } } }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => { self.change_switch_texture(li, false); self.exit_level(); }
            14 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 32), false),
            15 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 24), false),
            18 => sw!(self.ev_do_floor(tag, F::RaiseFloorToNearest, Some(li)), false),
            20 => sw!(self.ev_do_plat(li, P::RaiseToNearestAndChange, 0), false),
            21 => sw!(self.ev_do_plat(li, P::DownWaitUpStay, 0), false),
            23 => sw!(self.ev_do_floor(tag, F::LowerFloorToLowest, Some(li)), false),
            29 => sw!(self.ev_do_door_tag(tag, D::Normal), false),
            41 => sw!(self.ev_do_ceiling(tag, C::LowerToFloor), false),
            71 => sw!(self.ev_do_floor(tag, F::TurboLower, Some(li)), false),
            49 => sw!(self.ev_do_ceiling(tag, C::CrushAndRaise), false),
            50 => sw!(self.ev_do_door_tag(tag, D::Close), false),
            51 => { self.change_switch_texture(li, false); self.secret_exit_level(); }
            55 => sw!(self.ev_do_floor(tag, F::RaiseFloorCrush, Some(li)), false),
            101 => sw!(self.ev_do_floor(tag, F::RaiseFloor, Some(li)), false),
            102 => sw!(self.ev_do_floor(tag, F::LowerFloor, Some(li)), false),
            103 => sw!(self.ev_do_door_tag(tag, D::Open), false),
            111 => sw!(self.ev_do_door_tag(tag, D::BlazeRaise), false),
            112 => sw!(self.ev_do_door_tag(tag, D::BlazeOpen), false),
            113 => sw!(self.ev_do_door_tag(tag, D::BlazeClose), false),
            122 => sw!(self.ev_do_plat(li, P::BlazeDWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(tag, F::RaiseFloorTurbo, Some(li)), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor(tag, F::RaiseFloor512, Some(li)), false),
            42 => sw!(self.ev_do_door_tag(tag, D::Close), true),
            43 => sw!(self.ev_do_ceiling(tag, C::LowerToFloor), true),
            45 => sw!(self.ev_do_floor(tag, F::LowerFloor, Some(li)), true),
            60 => sw!(self.ev_do_floor(tag, F::LowerFloorToLowest, Some(li)), true),
            61 => sw!(self.ev_do_door_tag(tag, D::Open), true),
            62 => sw!(self.ev_do_plat(li, P::DownWaitUpStay, 1), true),
            63 => sw!(self.ev_do_door_tag(tag, D::Normal), true),
            64 => sw!(self.ev_do_floor(tag, F::RaiseFloor, Some(li)), true),
            66 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 24), true),
            67 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 32), true),
            65 => sw!(self.ev_do_floor(tag, F::RaiseFloorCrush, Some(li)), true),
            68 => sw!(self.ev_do_plat(li, P::RaiseToNearestAndChange, 0), true),
            69 => sw!(self.ev_do_floor(tag, F::RaiseFloorToNearest, Some(li)), true),
            70 => sw!(self.ev_do_floor(tag, F::TurboLower, Some(li)), true),
            114 => sw!(self.ev_do_door_tag(tag, D::BlazeRaise), true),
            115 => sw!(self.ev_do_door_tag(tag, D::BlazeOpen), true),
            116 => sw!(self.ev_do_door_tag(tag, D::BlazeClose), true),
            123 => sw!(self.ev_do_plat(li, P::BlazeDWUS, 0), true),
            132 => sw!(self.ev_do_floor(tag, F::RaiseFloorTurbo, Some(li)), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), true),
            138 => { self.ev_light_turn_on(tag, 255); self.change_switch_texture(li, true); }
            139 => { self.ev_light_turn_on(tag, 35); self.change_switch_texture(li, true); }
            _ => {}
        }
        true
    }

    pub fn shoot_special_line(&mut self, thing: MobjId, li: usize) {
        let special = self.map().lines[li].special;
        let tag = self.map().lines[li].tag;
        if self.mo(thing).player.is_none() && special != 46 { return; }
        match special {
            24 => { self.ev_do_floor(tag, FloorType::RaiseFloor, Some(li)); self.change_switch_texture(li, false); }
            46 => { self.ev_do_door_tag(tag, DoorType::Open); self.change_switch_texture(li, true); }
            47 => { self.ev_do_plat(li, PlatType::RaiseToNearestAndChange, 0); self.change_switch_texture(li, false); }
            _ => {}
        }
    }

    // ---- sector specials (08 §3) ----
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let (z, ss) = { let m = self.mo(mo); (m.z, m.subsector) };
        let sec = self.map().subsectors[ss].sector;
        if z != self.map().sectors[sec].floorheight { return; }
        let lt = self.lvl().leveltime;
        match self.map().sectors[sec].special {
            5 => if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 10); },
            7 => if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 5); },
            16 | 4 => {
                if self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p() < 5 {
                    if lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                }
            }
            9 => { self.players[p].secretcount += 1; self.map_mut().sectors[sec].special = 0; }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if lt & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                if self.players[p].health <= 10 { self.exit_level(); }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    /// Start of a level (08 §12).
    pub fn spawn_specials(&mut self) {
        let l = self.lvl_mut();
        l.level_timer = false;
        if self.opts.timelimit != 0 && self.deathmatch != 0 {
            let t = self.opts.timelimit * 60 * 35;
            let l = self.lvl_mut(); l.level_timer = true; l.level_time_count = t;
        }
        for sec in 0..self.map().numsectors() {
            match self.map().sectors[sec].special {
                0 => {}
                1 => self.spawn_light_flash(sec),
                2 => self.spawn_strobe_flash(sec, 15, false),
                3 => self.spawn_strobe_flash(sec, 35, false),
                4 => { self.spawn_strobe_flash(sec, 15, false); self.map_mut().sectors[sec].special = 4; }
                8 => self.spawn_glowing_light(sec),
                9 => self.lvl_mut().totalsecret += 1,
                10 => {
                    let d = Door { typ: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
                    let idx = self.add_mover(Mover::Door(d));
                    let s = &mut self.map_mut().sectors[sec]; s.specialdata = Some(idx); s.special = 0;
                }
                12 => self.spawn_strobe_flash(sec, 35, true),
                13 => self.spawn_strobe_flash(sec, 15, true),
                14 => {
                    let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    let d = Door { typ: DoorType::RaiseIn5Mins, sector: sec, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
                    let idx = self.add_mover(Mover::Door(d));
                    let s = &mut self.map_mut().sectors[sec]; s.specialdata = Some(idx); s.special = 0;
                }
                17 => self.spawn_fire_flicker(sec),
                _ => {}
            }
        }
        let ls: Vec<usize> = (0..self.map().lines.len()).filter(|&i| self.map().lines[i].special == 48).collect();
        if ls.len() > 64 { crate::fatal("Too many scrolling wall linedefs"); }
        let l = self.lvl_mut();
        l.spec.linespecials = ls;
        l.spec.activeceilings = [None; 30];
        l.spec.activeplats = [None; 30];
        l.spec.buttons = Default::default();
    }

    /// End of each level tic: timer, animations, scrolling walls, buttons (08 §1 step 3).
    pub fn update_specials(&mut self) {
        if self.lvl().level_timer {
            self.lvl_mut().level_time_count -= 1;
            if self.lvl().level_time_count == 0 { self.exit_level(); }
        }
        let lt = self.lvl().leveltime;
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                let tr = if a.istexture { &mut self.texturetranslation } else { &mut self.flattranslation };
                if i >= 0 && (i as usize) < tr.len() { tr[i as usize] = pic; }
            }
        }
        let l = self.lvl_mut();
        for k in 0..l.spec.linespecials.len() {
            let li = l.spec.linespecials[k];
            if l.map.lines[li].special == 48 {
                let s = l.map.lines[li].sidenum[0] as usize;
                l.map.sides[s].textureoffset = l.map.sides[s].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            let b = self.lvl().spec.buttons[i];
            if b.btimer != 0 {
                let t = b.btimer - 1;
                self.lvl_mut().spec.buttons[i].btimer = t;
                if t == 0 {
                    let s0 = self.map().lines[b.line].sidenum[0] as usize;
                    let s = &mut self.map_mut().sides[s0];
                    match b.where_ { 0 => s.toptexture = b.btexture, 1 => s.midtexture = b.btexture, _ => s.bottomtexture = b.btexture }
                    let x = if i < 15 { self.lvl().spec.buttons[i + 1].btimer } else { 0 };
                    self.start_point_sound(crate::sound::other_origin(i as u32), x, 0, SFX_SWTCHN);
                    self.lvl_mut().spec.buttons[i] = Button::default();
                }
            }
        }
    }
}

impl Game {
    /// Program start: switch list (08 §10) and animation cycles (08 §11.1).
    pub fn init_picture_specials(&mut self) {
        let episode = match self.edition { crate::game::Edition::Shareware => 1, crate::game::Edition::Commercial => 3, _ => 2 };
        let mut list = Vec::new();
        for (off, on, game) in SWITCHES.iter() {
            if *game > episode { continue; }
            let a = self.assets.check_texture(off.as_bytes()).unwrap_or_else(|| crate::fatal(&format!("R_TextureNumForName: {} not found", off)));
            let b = self.assets.check_texture(on.as_bytes()).unwrap_or_else(|| crate::fatal(&format!("R_TextureNumForName: {} not found", on)));
            list.push(a); list.push(b);
        }
        self.switchlist = list;
        let mut anims = Vec::new();
        for (istex, last, first, speed) in ANIMDEFS.iter() {
            let (f, l) = if *istex {
                let Some(f) = self.assets.check_texture(first.as_bytes()) else { continue };
                let l = self.assets.check_texture(last.as_bytes()).unwrap_or_else(|| crate::fatal(&format!("R_TextureNumForName: {} not found", last)));
                (f, l)
            } else {
                if self.wad.check(first).is_none() { continue; }
                (self.assets.flat_num_w(&self.wad, first.as_bytes()), self.assets.flat_num_w(&self.wad, last.as_bytes()))
            };
            let n = l - f + 1;
            if n < 2 { crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last)); }
            anims.push(Anim { istexture: *istex, basepic: f, numpics: n, speed: *speed });
        }
        self.anims = anims;
        self.texturetranslation = (0..self.assets.textures.len() as i32 + 1).collect();
        self.flattranslation = (0..self.assets.numflats() as i32 + 2).collect();
    }
}
