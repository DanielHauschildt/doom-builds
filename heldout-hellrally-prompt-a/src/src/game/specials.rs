//! Moving sectors, lights, switches, line triggers and animations
//! (the P_Doors / P_Floor / P_Plats / P_Ceilng / P_Lights / P_Switch / P_Spec family).

use super::level::*;
use super::world::*;
use crate::assets::Assets;
use crate::fixed::*;

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;
pub const BUTTONTIME: i32 = 35;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorKind {
    Normal,
    Close30ThenOpen,
    Close,
    Open,
    RaiseIn5Mins,
    BlazeRaise,
    BlazeOpen,
    BlazeClose,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorKind {
    LowerFloor,
    LowerFloorToLowest,
    TurboLower,
    RaiseFloor,
    RaiseFloorToNearest,
    RaiseToTexture,
    LowerAndChange,
    RaiseFloor24,
    RaiseFloor24AndChange,
    RaiseFloorCrush,
    RaiseFloorTurbo,
    DonutRaise,
    RaiseFloor512,
    Stairs,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlatKind {
    PerpetualRaise,
    DownWaitUpStay,
    RaiseAndChange,
    RaiseToNearestAndChange,
    BlazeDWUS,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlatStatus {
    Up,
    Down,
    Waiting,
    InStasis,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CeilingKind {
    LowerToFloor,
    RaiseToHighest,
    LowerAndCrush,
    CrushAndRaise,
    FastCrushAndRaise,
    SilentCrushAndRaise,
}

#[derive(Clone, Debug)]
pub enum Thinker {
    Door { kind: DoorKind, sector: usize, topheight: Fixed, speed: Fixed, direction: i32, topwait: i32, topcountdown: i32 },
    Floor { kind: FloorKind, crush: bool, sector: usize, direction: i32, newspecial: i32, texture: usize, dest: Fixed, speed: Fixed },
    Plat { kind: PlatKind, sector: usize, speed: Fixed, low: Fixed, high: Fixed, wait: i32, count: i32, status: PlatStatus, oldstatus: PlatStatus, crush: bool, tag: i32 },
    Ceiling { kind: CeilingKind, sector: usize, bottom: Fixed, top: Fixed, speed: Fixed, crush: bool, direction: i32, tag: i32, olddirection: i32 },
    Flash { sector: usize, count: i32, maxlight: i32, minlight: i32, maxtime: i32, mintime: i32 },
    Strobe { sector: usize, count: i32, minlight: i32, maxlight: i32, darktime: i32, brighttime: i32 },
    Glow { sector: usize, minlight: i32, maxlight: i32, direction: i32 },
    Fire { sector: usize, count: i32, maxlight: i32, minlight: i32 },
}

#[derive(Clone, Debug)]
pub struct Button {
    pub line: usize,
    pub part: u8, // 0 top 1 mid 2 bottom
    pub texture: usize,
    pub timer: i32,
}

#[derive(Clone, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub basepic: usize,
    pub numpics: usize,
    pub speed: i32,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum MoveRes {
    Ok,
    Crushed,
    PastDest,
}

const ANIMDEFS: &[(bool, &str, &str)] = &[
    (false, "NUKAGE3", "NUKAGE1"),
    (false, "FWATER4", "FWATER1"),
    (false, "SWATER4", "SWATER1"),
    (false, "LAVA4", "LAVA1"),
    (false, "BLOOD3", "BLOOD1"),
    (false, "RROCK08", "RROCK05"),
    (false, "SLIME04", "SLIME01"),
    (false, "SLIME08", "SLIME05"),
    (false, "SLIME12", "SLIME09"),
    (true, "BLODGR4", "BLODGR1"),
    (true, "SLADRIP3", "SLADRIP1"),
    (true, "BLODRIP4", "BLODRIP1"),
    (true, "FIREWALL", "FIREWALA"),
    (true, "GSTFONT3", "GSTFONT1"),
    (true, "FIRELAVA", "FIRELAV3"),
    (true, "FIREMAG3", "FIREMAG1"),
    (true, "FIREBLU2", "FIREBLU1"),
    (true, "ROCKRED3", "ROCKRED1"),
    (true, "BFALL4", "BFALL1"),
    (true, "SFALL4", "SFALL1"),
    (true, "WFALL4", "WFALL1"),
    (true, "DBRAIN4", "DBRAIN1"),
];

impl World {
    /// Set up animations, switch list, sector specials and scrollers (P_InitPicAnims, P_InitSwitchList, P_SpawnSpecials).
    pub fn init_specials(&mut self, assets: &Assets) {
        self.texture_anim = (0..assets.textures.len()).collect();
        self.flat_anim = (0..assets.flats.len().max(1)).collect();
        self.anims.clear();
        for &(istex, end, start) in ANIMDEFS {
            let (s, e) = if istex {
                match (assets.texture_index.get(start), assets.texture_index.get(end)) {
                    (Some(&s), Some(&e)) => (s, e),
                    _ => continue,
                }
            } else {
                match (assets.flat_index.get(start), assets.flat_index.get(end)) {
                    (Some(&s), Some(&e)) => (s, e),
                    _ => continue,
                }
            };
            if e <= s {
                continue;
            }
            self.anims.push(Anim { istexture: istex, basepic: s, numpics: e - s + 1, speed: 8 });
        }
        self.switch_list.clear();
        for (i, t) in assets.textures.iter().enumerate() {
            if let Some(rest) = t.name.strip_prefix("SW1") {
                if let Some(&j) = assets.texture_index.get(&format!("SW2{}", rest)) {
                    self.switch_list.push((i, j));
                }
            }
        }
        self.texture_heights = assets.textures.iter().map(|t| t.height << FRACBITS).collect();
        for s in 0..self.level.sectors.len() {
            match self.level.sectors[s].special {
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe(s, 15, false),
                3 => self.spawn_strobe(s, 35, false),
                4 => {
                    self.spawn_strobe(s, 15, false);
                    self.level.sectors[s].special = 4;
                }
                8 => self.spawn_glow(s),
                9 => {}
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe(s, 35, true),
                13 => self.spawn_strobe(s, 15, true),
                14 => self.spawn_door_raise_in_5(s),
                17 => self.spawn_fire_flicker(s),
                _ => {}
            }
        }
        self.scrollers = (0..self.level.lines.len()).filter(|&i| self.level.lines[i].special == 48).collect();
    }

    fn add_thinker(&mut self, t: Thinker) -> usize {
        if let Some(i) = self.thinkers.iter().position(|x| x.is_none()) {
            self.thinkers[i] = Some(t);
            i
        } else {
            self.thinkers.push(Some(t));
            self.thinkers.len() - 1
        }
    }

    fn remove_thinker(&mut self, i: usize, sector: usize) {
        self.thinkers[i] = None;
        if self.level.sectors[sector].specialdata == Some(i) {
            self.level.sectors[sector].specialdata = None;
        }
    }

    // ------------------------------------------------------------ helpers

    pub fn tagged_sectors(&self, tag: i32) -> Vec<usize> {
        (0..self.level.sectors.len()).filter(|&s| self.level.sectors[s].tag == tag).collect()
    }

    fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            l.backsector
        } else {
            Some(l.frontsector)
        }
    }

    fn neighbors(&self, sec: usize) -> Vec<usize> {
        self.level.sectors[sec].lines.iter().filter_map(|&l| self.next_sector(l, sec)).collect()
    }

    pub fn lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut f = self.level.sectors[sec].floorheight;
        for o in self.neighbors(sec) {
            f = f.min(self.level.sectors[o].floorheight);
        }
        f
    }
    pub fn highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut f = -500 * FRACUNIT;
        for o in self.neighbors(sec) {
            f = f.max(self.level.sectors[o].floorheight);
        }
        f
    }
    pub fn next_highest_floor(&self, sec: usize, cur: Fixed) -> Fixed {
        let mut best: Option<Fixed> = None;
        for o in self.neighbors(sec) {
            let h = self.level.sectors[o].floorheight;
            if h > cur {
                best = Some(best.map_or(h, |b: Fixed| b.min(h)));
            }
        }
        best.unwrap_or(cur)
    }
    pub fn lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut c = i32::MAX;
        for o in self.neighbors(sec) {
            c = c.min(self.level.sectors[o].ceilingheight);
        }
        c
    }
    fn highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut c = 0;
        for o in self.neighbors(sec) {
            c = c.max(self.level.sectors[o].ceilingheight);
        }
        c
    }
    fn min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut m = max;
        for o in self.neighbors(sec) {
            m = m.min(self.level.sectors[o].lightlevel);
        }
        m
    }

    // ------------------------------------------------------------ plane mover

    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: bool, ceiling: bool, direction: i32) -> MoveRes {
        if !ceiling {
            let floor = self.level.sectors[sec].floorheight;
            if direction == -1 {
                if floor - speed < dest {
                    self.level.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crush) {
                        self.level.sectors[sec].floorheight = floor;
                        self.change_sector(sec, crush);
                    }
                    return MoveRes::PastDest;
                }
                self.level.sectors[sec].floorheight = floor - speed;
                if self.change_sector(sec, crush) {
                    self.level.sectors[sec].floorheight = floor;
                    self.change_sector(sec, crush);
                    return MoveRes::Crushed;
                }
            } else {
                if floor + speed > dest {
                    self.level.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crush) {
                        self.level.sectors[sec].floorheight = floor;
                        self.change_sector(sec, crush);
                    }
                    return MoveRes::PastDest;
                }
                self.level.sectors[sec].floorheight = floor + speed;
                if self.change_sector(sec, crush) {
                    if crush {
                        return MoveRes::Crushed;
                    }
                    self.level.sectors[sec].floorheight = floor;
                    self.change_sector(sec, crush);
                    return MoveRes::Crushed;
                }
            }
        } else {
            let ceil = self.level.sectors[sec].ceilingheight;
            if direction == -1 {
                if ceil - speed < dest {
                    self.level.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crush) {
                        self.level.sectors[sec].ceilingheight = ceil;
                        self.change_sector(sec, crush);
                    }
                    return MoveRes::PastDest;
                }
                self.level.sectors[sec].ceilingheight = ceil - speed;
                if self.change_sector(sec, crush) {
                    if crush {
                        return MoveRes::Crushed;
                    }
                    self.level.sectors[sec].ceilingheight = ceil;
                    self.change_sector(sec, crush);
                    return MoveRes::Crushed;
                }
            } else {
                if ceil + speed > dest {
                    self.level.sectors[sec].ceilingheight = dest;
                    self.change_sector(sec, crush);
                    return MoveRes::PastDest;
                }
                self.level.sectors[sec].ceilingheight = ceil + speed;
                self.change_sector(sec, crush);
            }
        }
        MoveRes::Ok
    }

    fn sector_sound(&mut self, sec: usize, sfx: &str) {
        let (x, y) = self.level.sectors[sec].soundorg;
        self.sound_at(sfx, x, y);
    }

    // ------------------------------------------------------------ thinkers

    pub fn run_thinkers(&mut self) {
        for i in 0..self.thinkers.len() {
            let t = match &self.thinkers[i] {
                Some(t) => t.clone(),
                None => continue,
            };
            match t {
                Thinker::Door { .. } => self.t_door(i, t),
                Thinker::Floor { .. } => self.t_floor(i, t),
                Thinker::Plat { .. } => self.t_plat(i, t),
                Thinker::Ceiling { .. } => self.t_ceiling(i, t),
                Thinker::Flash { sector, mut count, maxlight, minlight, maxtime, mintime } => {
                    count -= 1;
                    if count <= 0 {
                        if self.level.sectors[sector].lightlevel == maxlight {
                            self.level.sectors[sector].lightlevel = minlight;
                            count = (self.rng.p() & mintime) + 1;
                        } else {
                            self.level.sectors[sector].lightlevel = maxlight;
                            count = (self.rng.p() & maxtime) + 1;
                        }
                    }
                    self.thinkers[i] = Some(Thinker::Flash { sector, count, maxlight, minlight, maxtime, mintime });
                }
                Thinker::Strobe { sector, mut count, minlight, maxlight, darktime, brighttime } => {
                    count -= 1;
                    if count <= 0 {
                        if self.level.sectors[sector].lightlevel == minlight {
                            self.level.sectors[sector].lightlevel = maxlight;
                            count = brighttime;
                        } else {
                            self.level.sectors[sector].lightlevel = minlight;
                            count = darktime;
                        }
                    }
                    self.thinkers[i] = Some(Thinker::Strobe { sector, count, minlight, maxlight, darktime, brighttime });
                }
                Thinker::Glow { sector, minlight, maxlight, mut direction } => {
                    let l = &mut self.level.sectors[sector].lightlevel;
                    if direction == -1 {
                        *l -= 8;
                        if *l <= minlight {
                            *l += 8;
                            direction = 1;
                        }
                    } else {
                        *l += 8;
                        if *l >= maxlight {
                            *l -= 8;
                            direction = -1;
                        }
                    }
                    self.thinkers[i] = Some(Thinker::Glow { sector, minlight, maxlight, direction });
                }
                Thinker::Fire { sector, mut count, maxlight, minlight } => {
                    count -= 1;
                    if count <= 0 {
                        let amount = (self.rng.p() & 3) * 16;
                        let l = &mut self.level.sectors[sector].lightlevel;
                        if maxlight - amount < minlight {
                            *l = minlight;
                        } else {
                            *l = maxlight - amount;
                        }
                        count = 4;
                    }
                    self.thinkers[i] = Some(Thinker::Fire { sector, count, maxlight, minlight });
                }
            }
        }
    }

    fn t_door(&mut self, i: usize, t: Thinker) {
        if let Thinker::Door { mut kind, sector, topheight, speed, mut direction, topwait, mut topcountdown } = t {
            let mut remove = false;
            match direction {
                0 => {
                    topcountdown -= 1;
                    if topcountdown <= 0 {
                        match kind {
                            DoorKind::BlazeRaise => {
                                direction = -1;
                                self.sector_sound(sector, "bdcls");
                            }
                            DoorKind::Normal => {
                                direction = -1;
                                self.sector_sound(sector, "dorcls");
                            }
                            DoorKind::Close30ThenOpen => {
                                direction = 1;
                                self.sector_sound(sector, "doropn");
                            }
                            _ => {}
                        }
                    }
                }
                2 => {
                    topcountdown -= 1;
                    if topcountdown <= 0 {
                        direction = 1;
                        kind = DoorKind::Normal;
                        self.sector_sound(sector, "doropn");
                    }
                }
                -1 => {
                    let floor = self.level.sectors[sector].floorheight;
                    let res = self.move_plane(sector, speed, floor, false, true, -1);
                    if res == MoveRes::PastDest {
                        match kind {
                            DoorKind::BlazeRaise | DoorKind::BlazeClose => {
                                remove = true;
                                self.sector_sound(sector, "bdcls");
                            }
                            DoorKind::Normal | DoorKind::Close => remove = true,
                            DoorKind::Close30ThenOpen => {
                                direction = 0;
                                topcountdown = 35 * 30;
                            }
                            _ => {}
                        }
                    } else if res == MoveRes::Crushed {
                        match kind {
                            DoorKind::BlazeClose | DoorKind::Close => {}
                            _ => {
                                direction = 1;
                                self.sector_sound(sector, "doropn");
                            }
                        }
                    }
                }
                _ => {
                    let res = self.move_plane(sector, speed, topheight, false, true, 1);
                    if res == MoveRes::PastDest {
                        match kind {
                            DoorKind::BlazeRaise | DoorKind::Normal => {
                                direction = 0;
                                topcountdown = topwait;
                            }
                            DoorKind::Close30ThenOpen | DoorKind::BlazeOpen | DoorKind::Open => remove = true,
                            _ => {}
                        }
                    }
                }
            }
            if remove {
                self.remove_thinker(i, sector);
            } else {
                self.thinkers[i] = Some(Thinker::Door { kind, sector, topheight, speed, direction, topwait, topcountdown });
            }
        }
    }

    fn t_floor(&mut self, i: usize, t: Thinker) {
        if let Thinker::Floor { kind, crush, sector, direction, newspecial, texture, dest, speed } = t {
            let res = self.move_plane(sector, speed, dest, crush, false, direction);
            if self.leveltime & 7 == 0 {
                self.sector_sound(sector, "stnmov");
            }
            if res == MoveRes::PastDest {
                if direction == 1 && kind == FloorKind::DonutRaise || direction == -1 && kind == FloorKind::LowerAndChange {
                    self.level.sectors[sector].special = newspecial;
                    self.level.sectors[sector].floorpic = texture;
                }
                self.remove_thinker(i, sector);
                self.sector_sound(sector, "pstop");
            }
        }
    }

    fn t_plat(&mut self, i: usize, t: Thinker) {
        if let Thinker::Plat { kind, sector, speed, low, high, wait, mut count, mut status, oldstatus, crush, tag } = t {
            let mut remove = false;
            match status {
                PlatStatus::Up => {
                    let res = self.move_plane(sector, speed, high, crush, false, 1);
                    if matches!(kind, PlatKind::RaiseAndChange | PlatKind::RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                        self.sector_sound(sector, "stnmov");
                    }
                    if res == MoveRes::Crushed && !crush {
                        count = wait;
                        status = PlatStatus::Down;
                        self.sector_sound(sector, "pstart");
                    } else if res == MoveRes::PastDest {
                        count = wait;
                        status = PlatStatus::Waiting;
                        self.sector_sound(sector, "pstop");
                        match kind {
                            PlatKind::BlazeDWUS | PlatKind::DownWaitUpStay | PlatKind::RaiseAndChange | PlatKind::RaiseToNearestAndChange => remove = true,
                            _ => {}
                        }
                    }
                }
                PlatStatus::Down => {
                    let res = self.move_plane(sector, speed, low, false, false, -1);
                    if res == MoveRes::PastDest {
                        count = wait;
                        status = PlatStatus::Waiting;
                        self.sector_sound(sector, "pstop");
                    }
                }
                PlatStatus::Waiting => {
                    count -= 1;
                    if count <= 0 {
                        status = if self.level.sectors[sector].floorheight == low { PlatStatus::Up } else { PlatStatus::Down };
                        self.sector_sound(sector, "pstart");
                    }
                }
                PlatStatus::InStasis => {}
            }
            if remove {
                self.remove_thinker(i, sector);
            } else {
                self.thinkers[i] = Some(Thinker::Plat { kind, sector, speed, low, high, wait, count, status, oldstatus, crush, tag });
            }
        }
    }

    fn t_ceiling(&mut self, i: usize, t: Thinker) {
        if let Thinker::Ceiling { kind, sector, bottom, top, mut speed, crush, mut direction, tag, olddirection } = t {
            let mut remove = false;
            match direction {
                0 => {}
                1 => {
                    let res = self.move_plane(sector, speed, top, false, true, 1);
                    if self.leveltime & 7 == 0 && kind != CeilingKind::SilentCrushAndRaise {
                        self.sector_sound(sector, "stnmov");
                    }
                    if res == MoveRes::PastDest {
                        match kind {
                            CeilingKind::RaiseToHighest => remove = true,
                            CeilingKind::SilentCrushAndRaise => {
                                self.sector_sound(sector, "pstop");
                                direction = -1;
                            }
                            CeilingKind::FastCrushAndRaise | CeilingKind::CrushAndRaise => direction = -1,
                            _ => {}
                        }
                    }
                }
                _ => {
                    let res = self.move_plane(sector, speed, bottom, crush, true, -1);
                    if self.leveltime & 7 == 0 && kind != CeilingKind::SilentCrushAndRaise {
                        self.sector_sound(sector, "stnmov");
                    }
                    if res == MoveRes::PastDest {
                        match kind {
                            CeilingKind::SilentCrushAndRaise => {
                                self.sector_sound(sector, "pstop");
                                speed = CEILSPEED;
                                direction = 1;
                            }
                            CeilingKind::CrushAndRaise => {
                                speed = CEILSPEED;
                                direction = 1;
                            }
                            CeilingKind::FastCrushAndRaise => direction = 1,
                            CeilingKind::LowerAndCrush | CeilingKind::LowerToFloor => remove = true,
                            _ => {}
                        }
                    } else if res == MoveRes::Crushed {
                        if matches!(kind, CeilingKind::SilentCrushAndRaise | CeilingKind::CrushAndRaise | CeilingKind::LowerAndCrush) {
                            speed = CEILSPEED / 8;
                        }
                    }
                }
            }
            if remove {
                self.remove_thinker(i, sector);
            } else {
                self.thinkers[i] = Some(Thinker::Ceiling { kind, sector, bottom, top, speed, crush, direction, tag, olddirection });
            }
        }
    }

    // ------------------------------------------------------------ spawners

    fn spawn_light_flash(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let maxlight = self.level.sectors[s].lightlevel;
        let minlight = self.min_surrounding_light(s, maxlight);
        let count = (self.rng.p() & 64) + 1;
        self.add_thinker(Thinker::Flash { sector: s, count, maxlight, minlight, maxtime: 64, mintime: 7 });
    }
    fn spawn_strobe(&mut self, s: usize, dark: i32, sync: bool) {
        let maxlight = self.level.sectors[s].lightlevel;
        let mut minlight = self.min_surrounding_light(s, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[s].special = 0;
        let count = if sync { 1 } else { (self.rng.p() & 7) + 1 };
        self.add_thinker(Thinker::Strobe { sector: s, count, minlight, maxlight, darktime: dark, brighttime: 5 });
    }
    fn spawn_glow(&mut self, s: usize) {
        let maxlight = self.level.sectors[s].lightlevel;
        let minlight = self.min_surrounding_light(s, maxlight);
        self.level.sectors[s].special = 0;
        self.add_thinker(Thinker::Glow { sector: s, minlight, maxlight, direction: -1 });
    }
    fn spawn_fire_flicker(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let maxlight = self.level.sectors[s].lightlevel;
        let minlight = self.min_surrounding_light(s, maxlight) + 16;
        self.add_thinker(Thinker::Fire { sector: s, count: 4, maxlight, minlight });
    }
    fn spawn_door_close_in_30(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let t = self.add_thinker(Thinker::Door { kind: DoorKind::Normal, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 });
        self.level.sectors[s].specialdata = Some(t);
    }
    fn spawn_door_raise_in_5(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let top = self.lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
        let t = self.add_thinker(Thinker::Door { kind: DoorKind::RaiseIn5Mins, sector: s, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 });
        self.level.sectors[s].specialdata = Some(t);
    }

    // ------------------------------------------------------------ EV_ functions

    pub fn ev_do_door(&mut self, tag: i32, kind: DoorKind) -> bool {
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let ceil = self.level.sectors[s].ceilingheight;
            let lowest = self.lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
            let (topheight, direction, speed, snd) = match kind {
                DoorKind::BlazeClose => (lowest, -1, VDOORSPEED * 4, Some("bdcls")),
                DoorKind::Close => (lowest, -1, VDOORSPEED, Some("dorcls")),
                DoorKind::Close30ThenOpen => (ceil, -1, VDOORSPEED, Some("dorcls")),
                DoorKind::BlazeRaise | DoorKind::BlazeOpen => (lowest, 1, VDOORSPEED * 4, if lowest != ceil { Some("bdopn") } else { None }),
                _ => (lowest, 1, VDOORSPEED, if lowest != ceil { Some("doropn") } else { None }),
            };
            if let Some(sn) = snd {
                self.sector_sound(s, sn);
            }
            let t = self.add_thinker(Thinker::Door { kind, sector: s, topheight, speed, direction, topwait: VDOORWAIT, topcountdown: 0 });
            self.level.sectors[s].specialdata = Some(t);
        }
        rtn
    }

    pub fn ev_vertical_door(&mut self, line: usize, _mo: usize) {
        let l = &self.level.lines[line];
        let special = l.special;
        if l.sidenum[1] < 0 {
            return;
        }
        let sec = self.level.sides[l.sidenum[1] as usize].sector;
        if let Some(ti) = self.level.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                if let Some(Thinker::Door { direction, .. }) = self.thinkers[ti].as_mut() {
                    if *direction == -1 {
                        *direction = 1;
                    } else {
                        *direction = -1;
                    }
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sector_sound(sec, "bdopn"),
            _ => self.sector_sound(sec, "doropn"),
        }
        let (kind, speed) = match special {
            1 | 26 | 27 | 28 => (DoorKind::Normal, VDOORSPEED),
            31 | 32 | 33 | 34 => {
                self.level.lines[line].special = 0;
                (DoorKind::Open, VDOORSPEED)
            }
            117 => (DoorKind::BlazeRaise, VDOORSPEED * 4),
            118 => {
                self.level.lines[line].special = 0;
                (DoorKind::BlazeOpen, VDOORSPEED * 4)
            }
            _ => (DoorKind::Normal, VDOORSPEED),
        };
        let top = self.lowest_ceiling_surrounding(sec) - 4 * FRACUNIT;
        let t = self.add_thinker(Thinker::Door { kind, sector: sec, topheight: top, speed, direction: 1, topwait: VDOORWAIT, topcountdown: 0 });
        self.level.sectors[sec].specialdata = Some(t);
    }

    pub fn ev_do_floor(&mut self, line: usize, kind: FloorKind) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let floor = self.level.sectors[s].floorheight;
            let ceil = self.level.sectors[s].ceilingheight;
            let mut texture = self.level.sectors[s].floorpic;
            let mut newspecial = 0;
            let mut crush = false;
            let (direction, speed, dest) = match kind {
                FloorKind::LowerFloor => (-1, FLOORSPEED, self.highest_floor_surrounding(s)),
                FloorKind::LowerFloorToLowest => (-1, FLOORSPEED, self.lowest_floor_surrounding(s)),
                FloorKind::TurboLower => {
                    let mut d = self.highest_floor_surrounding(s);
                    if d != floor {
                        d += 8 * FRACUNIT;
                    }
                    (-1, FLOORSPEED * 4, d)
                }
                FloorKind::RaiseFloorCrush => {
                    crush = true;
                    let d = self.lowest_ceiling_surrounding(s).min(ceil) - 8 * FRACUNIT;
                    (1, FLOORSPEED, d)
                }
                FloorKind::RaiseFloor => (1, FLOORSPEED, self.lowest_ceiling_surrounding(s).min(ceil)),
                FloorKind::RaiseFloorTurbo => (1, FLOORSPEED * 4, self.next_highest_floor(s, floor)),
                FloorKind::RaiseFloorToNearest => (1, FLOORSPEED, self.next_highest_floor(s, floor)),
                FloorKind::RaiseFloor24 => (1, FLOORSPEED, floor + 24 * FRACUNIT),
                FloorKind::RaiseFloor512 => (1, FLOORSPEED, floor + 512 * FRACUNIT),
                FloorKind::RaiseFloor24AndChange => {
                    let fs = self.level.lines[line].frontsector;
                    self.level.sectors[s].floorpic = self.level.sectors[fs].floorpic;
                    self.level.sectors[s].special = self.level.sectors[fs].special;
                    (1, FLOORSPEED, floor + 24 * FRACUNIT)
                }
                FloorKind::RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    for &li in &self.level.sectors[s].lines.clone() {
                        let l = &self.level.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                if l.sidenum[side] >= 0 {
                                    let bt = self.level.sides[l.sidenum[side] as usize].bottomtexture;
                                    if bt > 0 {
                                        minsize = minsize.min(self.texture_heights.get(bt).copied().unwrap_or(i32::MAX));
                                    }
                                }
                            }
                        }
                    }
                    if minsize == i32::MAX {
                        minsize = 0;
                    }
                    (1, FLOORSPEED, floor + minsize)
                }
                FloorKind::LowerAndChange => {
                    let d = self.lowest_floor_surrounding(s);
                    newspecial = self.level.sectors[s].special;
                    for o in self.neighbors(s) {
                        if self.level.sectors[o].floorheight == d {
                            texture = self.level.sectors[o].floorpic;
                            newspecial = self.level.sectors[o].special;
                            break;
                        }
                    }
                    (-1, FLOORSPEED, d)
                }
                _ => (1, FLOORSPEED, floor),
            };
            let t = self.add_thinker(Thinker::Floor { kind, crush, sector: s, direction, newspecial, texture, dest, speed });
            self.level.sectors[s].specialdata = Some(t);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.level.lines[line].tag;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        for s0 in self.tagged_sectors(tag) {
            if self.level.sectors[s0].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut sec = s0;
            let mut height = self.level.sectors[sec].floorheight + stairsize;
            let t = self.add_thinker(Thinker::Floor { kind: FloorKind::Stairs, crush: false, sector: sec, direction: 1, newspecial: 0, texture: 0, dest: height, speed });
            self.level.sectors[sec].specialdata = Some(t);
            let texture = self.level.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for &li in &self.level.sectors[sec].lines.clone() {
                    let l = &self.level.lines[li];
                    if l.flags & ML_TWOSIDED == 0 || l.frontsector != sec {
                        continue;
                    }
                    let tsec = match l.backsector {
                        Some(b) => b,
                        None => continue,
                    };
                    if self.level.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height += stairsize;
                    if self.level.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    let t = self.add_thinker(Thinker::Floor { kind: FloorKind::Stairs, crush: false, sector: sec, direction: 1, newspecial: 0, texture: 0, dest: height, speed });
                    self.level.sectors[sec].specialdata = Some(t);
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

    pub fn ev_do_donut(&mut self, line: usize) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for s1 in self.tagged_sectors(tag) {
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let l0 = match self.level.sectors[s1].lines.first() {
                Some(&l) => l,
                None => continue,
            };
            let s2 = match self.next_sector(l0, s1) {
                Some(s) => s,
                None => continue,
            };
            for &li in &self.level.sectors[s2].lines.clone() {
                let l = &self.level.lines[li];
                if l.flags & ML_TWOSIDED == 0 {
                    continue;
                }
                let s3 = match l.backsector {
                    Some(b) => b,
                    None => continue,
                };
                if s3 == s1 {
                    continue;
                }
                let dest = self.level.sectors[s3].floorheight;
                let tex = self.level.sectors[s3].floorpic;
                let t = self.add_thinker(Thinker::Floor { kind: FloorKind::DonutRaise, crush: false, sector: s2, direction: 1, newspecial: 0, texture: tex, dest, speed: FLOORSPEED / 2 });
                self.level.sectors[s2].specialdata = Some(t);
                let t = self.add_thinker(Thinker::Floor { kind: FloorKind::LowerFloor, crush: false, sector: s1, direction: -1, newspecial: 0, texture: 0, dest, speed: FLOORSPEED / 2 });
                self.level.sectors[s1].specialdata = Some(t);
                break;
            }
        }
        rtn
    }

    fn activate_in_stasis(&mut self, tag: i32) {
        for t in self.thinkers.iter_mut().flatten() {
            if let Thinker::Plat { tag: pt, status, oldstatus, .. } = t {
                if *pt == tag && *status == PlatStatus::InStasis {
                    *status = *oldstatus;
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for t in self.thinkers.iter_mut().flatten() {
            if let Thinker::Plat { tag: pt, status, oldstatus, .. } = t {
                if *pt == tag && *status != PlatStatus::InStasis {
                    *oldstatus = *status;
                    *status = PlatStatus::InStasis;
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, line: usize, kind: PlatKind, amount: i32) -> bool {
        let tag = self.level.lines[line].tag;
        if kind == PlatKind::PerpetualRaise {
            self.activate_in_stasis(tag);
        }
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let floor = self.level.sectors[s].floorheight;
            let fs = self.level.lines[line].frontsector;
            let (speed, low, high, wait, status) = match kind {
                PlatKind::RaiseToNearestAndChange => {
                    self.level.sectors[s].floorpic = self.level.sectors[fs].floorpic;
                    self.level.sectors[s].special = 0;
                    self.sector_sound(s, "stnmov");
                    (PLATSPEED / 2, floor, self.next_highest_floor(s, floor), 0, PlatStatus::Up)
                }
                PlatKind::RaiseAndChange => {
                    self.level.sectors[s].floorpic = self.level.sectors[fs].floorpic;
                    self.sector_sound(s, "stnmov");
                    (PLATSPEED / 2, floor, floor + amount * FRACUNIT, 0, PlatStatus::Up)
                }
                PlatKind::DownWaitUpStay | PlatKind::BlazeDWUS => {
                    let low = self.lowest_floor_surrounding(s).min(floor);
                    self.sector_sound(s, "pstart");
                    (if kind == PlatKind::BlazeDWUS { PLATSPEED * 8 } else { PLATSPEED * 4 }, low, floor, 35 * PLATWAIT, PlatStatus::Down)
                }
                PlatKind::PerpetualRaise => {
                    let low = self.lowest_floor_surrounding(s).min(floor);
                    let high = self.highest_floor_surrounding(s).max(floor);
                    let st = if self.rng.p() & 1 != 0 { PlatStatus::Down } else { PlatStatus::Up };
                    self.sector_sound(s, "pstart");
                    (PLATSPEED, low, high, 35 * PLATWAIT, st)
                }
            };
            let t = self.add_thinker(Thinker::Plat { kind, sector: s, speed, low, high, wait, count: 0, status, oldstatus: status, crush: false, tag });
            self.level.sectors[s].specialdata = Some(t);
        }
        rtn
    }

    pub fn ev_do_ceiling(&mut self, line: usize, kind: CeilingKind) -> bool {
        let tag = self.level.lines[line].tag;
        if matches!(kind, CeilingKind::FastCrushAndRaise | CeilingKind::SilentCrushAndRaise | CeilingKind::CrushAndRaise) {
            for t in self.thinkers.iter_mut().flatten() {
                if let Thinker::Ceiling { tag: ct, direction, olddirection, .. } = t {
                    if *ct == tag && *direction == 0 {
                        *direction = *olddirection;
                    }
                }
            }
        }
        let mut rtn = false;
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let floor = self.level.sectors[s].floorheight;
            let ceil = self.level.sectors[s].ceilingheight;
            let (bottom, top, direction, speed, crush) = match kind {
                CeilingKind::FastCrushAndRaise => (floor + 8 * FRACUNIT, ceil, -1, CEILSPEED * 2, true),
                CeilingKind::SilentCrushAndRaise | CeilingKind::CrushAndRaise => (floor + 8 * FRACUNIT, ceil, -1, CEILSPEED, true),
                CeilingKind::LowerAndCrush => (floor + 8 * FRACUNIT, ceil, -1, CEILSPEED, false),
                CeilingKind::LowerToFloor => (floor, ceil, -1, CEILSPEED, false),
                CeilingKind::RaiseToHighest => (floor, self.highest_ceiling_surrounding(s), 1, CEILSPEED, false),
            };
            let t = self.add_thinker(Thinker::Ceiling { kind, sector: s, bottom, top, speed, crush, direction, tag, olddirection: direction });
            self.level.sectors[s].specialdata = Some(t);
        }
        rtn
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) {
        for t in self.thinkers.iter_mut().flatten() {
            if let Thinker::Ceiling { tag: ct, direction, olddirection, .. } = t {
                if *ct == tag && *direction != 0 {
                    *olddirection = *direction;
                    *direction = 0;
                }
            }
        }
    }

    fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for s in self.tagged_sectors(tag) {
            if bright == 0 {
                for o in self.neighbors(s) {
                    bright = bright.max(self.level.sectors[o].lightlevel);
                }
            }
            self.level.sectors[s].lightlevel = bright;
        }
    }
    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for s in self.tagged_sectors(tag) {
            let mut min = self.level.sectors[s].lightlevel;
            for o in self.neighbors(s) {
                min = min.min(self.level.sectors[o].lightlevel);
            }
            self.level.sectors[s].lightlevel = min;
        }
    }
    fn ev_start_light_strobing(&mut self, tag: i32) {
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe(s, 35, false);
        }
    }

    pub fn ev_teleport(&mut self, line: usize, side: usize, id: usize) -> bool {
        if side == 1 {
            return false;
        }
        let tag = self.level.lines[line].tag;
        let tele_kind = self.info.mobj("TELEPORTMAN");
        for s in self.tagged_sectors(tag) {
            let dest = self.mobjs.iter().enumerate().find_map(|(i, m)| {
                m.as_ref().filter(|m| m.kind == tele_kind && self.level.subsectors[m.subsector].sector == s).map(|_| i)
            });
            if let Some(d) = dest {
                let (dx, dy, dang) = (self.m(d).x, self.m(d).y, self.m(d).angle);
                let (ox, oy, oz) = (self.m(id).x, self.m(id).y, self.m(id).z);
                self.mm(id).flags |= crate::info::MF_TELEPORT;
                let ok = self.try_move(id, dx, dy);
                self.mm(id).flags &= !crate::info::MF_TELEPORT;
                if !ok {
                    return false;
                }
                let fz = self.m(id).floorz;
                self.mm(id).z = fz;
                let tf = self.info.mobj("TFOG");
                let f1 = self.spawn(ox, oy, oz, tf, Role::Effect);
                self.sound_mobj("telept", f1);
                let (fx, fy) = (dx + 20 * fine_cosine(dang), dy + 20 * fine_sine(dang));
                let f2 = self.spawn(fx, fy, fz, tf, Role::Effect);
                self.sound_mobj("telept", f2);
                // Karts keep their speed but turn to the destination angle.
                let m = self.mm(id);
                let speed = dist(m.momx, m.momy);
                let old = m.angle;
                m.angle = dang;
                m.momx = fixed_mul(speed, fine_cosine(dang));
                m.momy = fixed_mul(speed, fine_sine(dang));
                m.momz = 0;
                self.teleported.push((id, dang.wrapping_sub(old)));
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------ line activation

    pub fn cross_special_line(&mut self, line: usize, side: usize, id: usize) {
        let special = self.level.lines[line].special;
        let role = self.m(id).role;
        if role != Role::Kart {
            // Missiles and others trigger nothing; other things only teleports.
            if self.m(id).flags & crate::info::MF_MISSILE != 0 || !matches!(special, 39 | 97 | 125 | 126) {
                return;
            }
        }
        let tag = self.level.lines[line].tag;
        let once = |w: &mut World| w.level.lines[line].special = 0;
        match special {
            2 => { self.ev_do_door(tag, DoorKind::Open); once(self); }
            3 => { self.ev_do_door(tag, DoorKind::Close); once(self); }
            4 => { self.ev_do_door(tag, DoorKind::Normal); once(self); }
            5 => { self.ev_do_floor(line, FloorKind::RaiseFloor); once(self); }
            6 => { self.ev_do_ceiling(line, CeilingKind::FastCrushAndRaise); once(self); }
            8 => { self.ev_build_stairs(line, false); once(self); }
            10 => { self.ev_do_plat(line, PlatKind::DownWaitUpStay, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door(tag, DoorKind::Close30ThenOpen); once(self); }
            17 => { self.ev_start_light_strobing(tag); once(self); }
            19 => { self.ev_do_floor(line, FloorKind::LowerFloor); once(self); }
            22 => { self.ev_do_plat(line, PlatKind::RaiseToNearestAndChange, 0); once(self); }
            25 => { self.ev_do_ceiling(line, CeilingKind::CrushAndRaise); once(self); }
            30 => { self.ev_do_floor(line, FloorKind::RaiseToTexture); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(line, FloorKind::TurboLower); once(self); }
            37 => { self.ev_do_floor(line, FloorKind::LowerAndChange); once(self); }
            38 => { self.ev_do_floor(line, FloorKind::LowerFloorToLowest); once(self); }
            39 => { if self.ev_teleport(line, side, id) { once(self); } }
            40 => { self.ev_do_ceiling(line, CeilingKind::RaiseToHighest); self.ev_do_floor(line, FloorKind::LowerFloorToLowest); once(self); }
            44 => { self.ev_do_ceiling(line, CeilingKind::LowerAndCrush); once(self); }
            52 | 124 => self.exits_hit.push((id, special)),
            53 => { self.ev_do_plat(line, PlatKind::PerpetualRaise, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(line, FloorKind::RaiseFloorCrush); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(line, FloorKind::RaiseFloor24); once(self); }
            59 => { self.ev_do_floor(line, FloorKind::RaiseFloor24AndChange); once(self); }
            100 => { self.ev_build_stairs(line, true); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door(tag, DoorKind::BlazeRaise); once(self); }
            109 => { self.ev_do_door(tag, DoorKind::BlazeOpen); once(self); }
            110 => { self.ev_do_door(tag, DoorKind::BlazeClose); once(self); }
            119 => { self.ev_do_floor(line, FloorKind::RaiseFloorToNearest); once(self); }
            121 => { self.ev_do_plat(line, PlatKind::BlazeDWUS, 0); once(self); }
            125 => { if role != Role::Kart && self.ev_teleport(line, side, id) { once(self); } }
            130 => { self.ev_do_floor(line, FloorKind::RaiseFloorTurbo); once(self); }
            141 => { self.ev_do_ceiling(line, CeilingKind::SilentCrushAndRaise); once(self); }
            // retriggerable
            72 => { self.ev_do_ceiling(line, CeilingKind::LowerAndCrush); }
            73 => { self.ev_do_ceiling(line, CeilingKind::CrushAndRaise); }
            74 => self.ev_ceiling_crush_stop(tag),
            75 => { self.ev_do_door(tag, DoorKind::Close); }
            76 => { self.ev_do_door(tag, DoorKind::Close30ThenOpen); }
            77 => { self.ev_do_ceiling(line, CeilingKind::FastCrushAndRaise); }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => { self.ev_do_floor(line, FloorKind::LowerFloorToLowest); }
            83 => { self.ev_do_floor(line, FloorKind::LowerFloor); }
            84 => { self.ev_do_floor(line, FloorKind::LowerAndChange); }
            86 => { self.ev_do_door(tag, DoorKind::Open); }
            87 => { self.ev_do_plat(line, PlatKind::PerpetualRaise, 0); }
            88 => { self.ev_do_plat(line, PlatKind::DownWaitUpStay, 0); }
            89 => self.ev_stop_plat(tag),
            90 => { self.ev_do_door(tag, DoorKind::Normal); }
            91 => { self.ev_do_floor(line, FloorKind::RaiseFloor); }
            92 => { self.ev_do_floor(line, FloorKind::RaiseFloor24); }
            93 => { self.ev_do_floor(line, FloorKind::RaiseFloor24AndChange); }
            94 => { self.ev_do_floor(line, FloorKind::RaiseFloorCrush); }
            95 => { self.ev_do_plat(line, PlatKind::RaiseToNearestAndChange, 0); }
            96 => { self.ev_do_floor(line, FloorKind::RaiseToTexture); }
            97 => { self.ev_teleport(line, side, id); }
            98 => { self.ev_do_floor(line, FloorKind::TurboLower); }
            105 => { self.ev_do_door(tag, DoorKind::BlazeRaise); }
            106 => { self.ev_do_door(tag, DoorKind::BlazeOpen); }
            107 => { self.ev_do_door(tag, DoorKind::BlazeClose); }
            120 => { self.ev_do_plat(line, PlatKind::BlazeDWUS, 0); }
            126 => { if role != Role::Kart { self.ev_teleport(line, side, id); } }
            128 => { self.ev_do_floor(line, FloorKind::RaiseFloorToNearest); }
            129 => { self.ev_do_floor(line, FloorKind::RaiseFloorTurbo); }
            _ => {}
        }
    }

    /// P_UseSpecialLine. Returns true if the line was a usable special.
    pub fn use_special_line(&mut self, id: usize, line: usize, side: usize) -> bool {
        let special = self.level.lines[line].special;
        if side == 1 && special != 0 {
            return false; // only the front side is usable (except sliding door 124 not in v1.9)
        }
        let tag = self.level.lines[line].tag;
        let sw = |w: &mut World, ok: bool, again: bool| {
            if ok {
                w.change_switch_texture(line, again);
            }
        };
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, id),
            7 => { let r = self.ev_build_stairs(line, false); sw(self, r, false); }
            9 => { let r = self.ev_do_donut(line); sw(self, r, false); }
            11 | 51 => { self.exits_hit.push((id, special)); }
            14 => { let r = self.ev_do_plat(line, PlatKind::RaiseAndChange, 32); sw(self, r, false); }
            15 => { let r = self.ev_do_plat(line, PlatKind::RaiseAndChange, 24); sw(self, r, false); }
            18 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloorToNearest); sw(self, r, false); }
            20 => { let r = self.ev_do_plat(line, PlatKind::RaiseToNearestAndChange, 0); sw(self, r, false); }
            21 => { let r = self.ev_do_plat(line, PlatKind::DownWaitUpStay, 0); sw(self, r, false); }
            23 => { let r = self.ev_do_floor(line, FloorKind::LowerFloorToLowest); sw(self, r, false); }
            29 => { let r = self.ev_do_door(tag, DoorKind::Normal); sw(self, r, false); }
            41 => { let r = self.ev_do_ceiling(line, CeilingKind::LowerToFloor); sw(self, r, false); }
            71 => { let r = self.ev_do_floor(line, FloorKind::TurboLower); sw(self, r, false); }
            49 => { let r = self.ev_do_ceiling(line, CeilingKind::CrushAndRaise); sw(self, r, false); }
            50 => { let r = self.ev_do_door(tag, DoorKind::Close); sw(self, r, false); }
            55 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloorCrush); sw(self, r, false); }
            101 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloor); sw(self, r, false); }
            102 => { let r = self.ev_do_floor(line, FloorKind::LowerFloor); sw(self, r, false); }
            103 => { let r = self.ev_do_door(tag, DoorKind::Open); sw(self, r, false); }
            111 => { let r = self.ev_do_door(tag, DoorKind::BlazeRaise); sw(self, r, false); }
            112 => { let r = self.ev_do_door(tag, DoorKind::BlazeOpen); sw(self, r, false); }
            113 => { let r = self.ev_do_door(tag, DoorKind::BlazeClose); sw(self, r, false); }
            122 => { let r = self.ev_do_plat(line, PlatKind::BlazeDWUS, 0); sw(self, r, false); }
            127 => { let r = self.ev_build_stairs(line, true); sw(self, r, false); }
            131 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloorTurbo); sw(self, r, false); }
            133 | 135 | 137 => { let r = self.ev_do_door(tag, DoorKind::BlazeOpen); sw(self, r, false); }
            140 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloor512); sw(self, r, false); }
            // buttons
            42 => { let r = self.ev_do_door(tag, DoorKind::Close); sw(self, r, true); }
            43 => { let r = self.ev_do_ceiling(line, CeilingKind::LowerToFloor); sw(self, r, true); }
            45 => { let r = self.ev_do_floor(line, FloorKind::LowerFloor); sw(self, r, true); }
            60 => { let r = self.ev_do_floor(line, FloorKind::LowerFloorToLowest); sw(self, r, true); }
            61 => { let r = self.ev_do_door(tag, DoorKind::Open); sw(self, r, true); }
            62 => { let r = self.ev_do_plat(line, PlatKind::DownWaitUpStay, 1); sw(self, r, true); }
            63 => { let r = self.ev_do_door(tag, DoorKind::Normal); sw(self, r, true); }
            64 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloor); sw(self, r, true); }
            65 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloorCrush); sw(self, r, true); }
            66 => { let r = self.ev_do_plat(line, PlatKind::RaiseAndChange, 24); sw(self, r, true); }
            67 => { let r = self.ev_do_plat(line, PlatKind::RaiseAndChange, 32); sw(self, r, true); }
            68 => { let r = self.ev_do_plat(line, PlatKind::RaiseToNearestAndChange, 0); sw(self, r, true); }
            69 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloorToNearest); sw(self, r, true); }
            70 => { let r = self.ev_do_floor(line, FloorKind::TurboLower); sw(self, r, true); }
            114 => { let r = self.ev_do_door(tag, DoorKind::BlazeRaise); sw(self, r, true); }
            115 => { let r = self.ev_do_door(tag, DoorKind::BlazeOpen); sw(self, r, true); }
            116 => { let r = self.ev_do_door(tag, DoorKind::BlazeClose); sw(self, r, true); }
            123 => { let r = self.ev_do_plat(line, PlatKind::BlazeDWUS, 0); sw(self, r, true); }
            132 => { let r = self.ev_do_floor(line, FloorKind::RaiseFloorTurbo); sw(self, r, true); }
            99 | 134 | 136 => { let r = self.ev_do_door(tag, DoorKind::BlazeOpen); sw(self, r, true); }
            138 => { self.ev_light_turn_on(tag, 255); sw(self, true, true); }
            139 => { self.ev_light_turn_on(tag, 35); sw(self, true, true); }
            _ => return false,
        }
        true
    }

    /// P_ShootSpecialLine (impact triggers).
    pub fn shoot_special_line(&mut self, _id: usize, line: usize) {
        match self.level.lines[line].special {
            24 => {
                self.ev_do_floor(line, FloorKind::RaiseFloor);
                self.change_switch_texture(line, false);
            }
            46 => {
                let tag = self.level.lines[line].tag;
                self.ev_do_door(tag, DoorKind::Open);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, PlatKind::RaiseToNearestAndChange, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.level.lines[line].special = 0;
        }
        let sn = self.level.lines[line].sidenum[0];
        if sn < 0 {
            return;
        }
        let sn = sn as usize;
        let special = self.level.lines[line].special;
        let snd = if special == 11 { "swtchx" } else { "swtchn" };
        let side = self.level.sides[sn].clone();
        for &(a, b) in &self.switch_list.clone() {
            for part in 0..3u8 {
                let cur = match part {
                    0 => side.toptexture,
                    1 => side.midtexture,
                    _ => side.bottomtexture,
                };
                let newt = if cur == a {
                    b
                } else if cur == b {
                    a
                } else {
                    continue;
                };
                let s = &mut self.level.sides[sn];
                match part {
                    0 => s.toptexture = newt,
                    1 => s.midtexture = newt,
                    _ => s.bottomtexture = newt,
                }
                let (lx, ly) = {
                    let l = &self.level.lines[line];
                    ((l.v1.0 >> 1) + (l.v2.0 >> 1), (l.v1.1 >> 1) + (l.v2.1 >> 1))
                };
                self.sound_at(snd, lx, ly);
                if use_again {
                    self.buttons.push(Button { line, part, texture: cur, timer: BUTTONTIME });
                }
                return;
            }
        }
    }

    /// P_UpdateSpecials: animations, scrollers, buttons.
    pub fn update_specials(&mut self) {
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((self.leveltime / a.speed) as usize + i) % a.numpics;
                if a.istexture {
                    self.texture_anim[i] = pic;
                } else {
                    self.flat_anim[i] = pic;
                }
            }
        }
        for &li in &self.scrollers {
            let sn = self.level.lines[li].sidenum[0];
            if sn >= 0 {
                self.level.sides[sn as usize].textureoffset += FRACUNIT;
            }
        }
        let mut i = 0;
        while i < self.buttons.len() {
            self.buttons[i].timer -= 1;
            if self.buttons[i].timer <= 0 {
                let b = self.buttons.remove(i);
                let sn = self.level.lines[b.line].sidenum[0];
                if sn >= 0 {
                    let s = &mut self.level.sides[sn as usize];
                    match b.part {
                        0 => s.toptexture = b.texture,
                        1 => s.midtexture = b.texture,
                        _ => s.bottomtexture = b.texture,
                    }
                }
                let l = &self.level.lines[b.line];
                let (lx, ly) = ((l.v1.0 >> 1) + (l.v2.0 >> 1), (l.v1.1 >> 1) + (l.v2.1 >> 1));
                self.sound_at("swtchn", lx, ly);
            } else {
                i += 1;
            }
        }
    }
}
