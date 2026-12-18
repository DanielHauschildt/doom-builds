//! Doors, floors, ceilings, lifts and lights (chapter 08 §4-§8).
use super::*;
use crate::tables::*;

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;
pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum DoorType { Normal = 0, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum FloorType {
    LowerFloor = 0, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture, LowerAndChange,
    RaiseFloor24, RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum CeilingType { LowerToFloor = 0, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum PlatType { PerpetualRaise = 0, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS }

impl DoorType { pub fn from(i: i32) -> Self { use DoorType::*; [Normal, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose][(i as usize).min(7)] } }
impl FloorType { pub fn from(i: i32) -> Self { use FloorType::*; [LowerFloor, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture, LowerAndChange, RaiseFloor24, RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512][(i as usize).min(12)] } }
impl CeilingType { pub fn from(i: i32) -> Self { use CeilingType::*; [LowerToFloor, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise][(i as usize).min(5)] } }
impl PlatType { pub fn from(i: i32) -> Self { use PlatType::*; [PerpetualRaise, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS][(i as usize).min(4)] } }

#[derive(Clone, Debug)]
pub enum MoverKind {
    Ceiling { type_: CeilingType, sector: usize, bottomheight: Fixed, topheight: Fixed, speed: Fixed, crush: i32, direction: i32, tag: i32, olddirection: i32 },
    Door { type_: DoorType, sector: usize, topheight: Fixed, speed: Fixed, direction: i32, topwait: i32, topcountdown: i32 },
    Floor { type_: FloorType, crush: i32, sector: usize, direction: i32, newspecial: i32, texture: i32, floordestheight: Fixed, speed: Fixed },
    Plat { sector: usize, speed: Fixed, low: Fixed, high: Fixed, wait: i32, count: i32, status: i32, oldstatus: i32, crush: i32, tag: i32, type_: PlatType },
    Flash { sector: usize, count: i32, maxlight: i32, minlight: i32, maxtime: i32, mintime: i32 },
    Strobe { sector: usize, count: i32, minlight: i32, maxlight: i32, darktime: i32, brighttime: i32 },
    Fire { sector: usize, count: i32, maxlight: i32, minlight: i32 },
    Glow { sector: usize, minlight: i32, maxlight: i32, direction: i32 },
}

#[derive(Clone, Debug)]
pub struct Mover {
    pub thinker: usize,
    pub kind: MoverKind,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum MoveResult { Ok, Crushed, PastDest }

impl Game {
    pub fn add_mover(&mut self, kind: MoverKind) -> usize {
        let idx = self.movers.len();
        let t = self.add_thinker(Thinker::Mover(idx));
        self.movers.push(Mover { thinker: t, kind });
        idx
    }

    fn remove_mover(&mut self, m: usize) {
        let t = self.movers[m].thinker;
        self.thinkers[t] = Thinker::Removed;
    }

    // ---- neighbors (§0.2) ----
    pub fn get_next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.lev.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            l.backsector
        } else {
            Some(l.frontsector)
        }
    }

    fn sec_lines(&self, sec: usize) -> Vec<usize> {
        let s = &self.lev.sectors[sec];
        self.lev.sector_lines[s.lines_start..s.lines_start + s.linecount].to_vec()
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.lev.sectors[sec].floorheight;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lev.sectors[o].floorheight < floor {
                    floor = self.lev.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lev.sectors[o].floorheight > floor {
                    floor = self.lev.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut height = current;
        let mut list: Vec<Fixed> = Vec::new();
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                let fh = self.lev.sectors[o].floorheight;
                if fh > height {
                    if list.len() == 21 {
                        height = fh;
                    } else if list.len() == 22 {
                        crate::fatal("Sector with more than 22 adjoining sectors.");
                    }
                    list.push(fh);
                }
            }
        }
        if list.is_empty() {
            return current;
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = i32::MAX;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lev.sectors[o].ceilingheight < h {
                    h = self.lev.sectors[o].ceilingheight;
                }
            }
        }
        h
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                if self.lev.sectors[o].ceilingheight > h {
                    h = self.lev.sectors[o].ceilingheight;
                }
            }
        }
        h
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for l in self.sec_lines(sec) {
            if let Some(o) = self.get_next_sector(l, sec) {
                let ll = self.lev.sectors[o].lightlevel as i32;
                if ll < min {
                    min = ll;
                }
            }
        }
        min
    }

    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1) as usize..self.lev.numsectors {
            if self.lev.sectors[i].tag as i32 == tag {
                return i as i32;
            }
        }
        -1
    }

    fn sector_sound(&mut self, sec: usize, sfx: i32) {
        self.start_sound(sound::Origin::Sector(sec), sfx);
    }

    // ---- §5.1 ----
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        macro_rules! h {
            () => {
                if ceiling { self.lev.sectors[sec].ceilingheight } else { self.lev.sectors[sec].floorheight }
            };
        }
        macro_rules! set {
            ($v:expr) => {{
                let v = $v;
                if ceiling { self.lev.sectors[sec].ceilingheight = v } else { self.lev.sectors[sec].floorheight = v }
            }};
        }
        let last = h!();
        if direction == -1 {
            if last.wrapping_sub(speed) < dest {
                set!(dest);
                if self.change_sector(sec, crunch) {
                    set!(last);
                    self.change_sector(sec, crunch);
                }
                return MoveResult::PastDest;
            }
            set!(last.wrapping_sub(speed));
            if self.change_sector(sec, crunch) {
                if ceiling && crush == 1 {
                    return MoveResult::Crushed;
                }
                set!(last);
                self.change_sector(sec, crunch);
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if last.wrapping_add(speed) > dest {
                set!(dest);
                if self.change_sector(sec, crunch) {
                    set!(last);
                    self.change_sector(sec, crunch);
                }
                return MoveResult::PastDest;
            }
            set!(last.wrapping_add(speed));
            let flag = self.change_sector(sec, crunch);
            if flag && !ceiling {
                if crush == 1 {
                    return MoveResult::Crushed;
                }
                set!(last);
                self.change_sector(sec, crunch);
                return MoveResult::Crushed;
            }
        }
        MoveResult::Ok
    }

    pub fn run_mover(&mut self, m: usize) {
        let kind = self.movers[m].kind.clone();
        match kind {
            MoverKind::Door { .. } => self.t_door(m),
            MoverKind::Floor { .. } => self.t_floor(m),
            MoverKind::Ceiling { .. } => self.t_ceiling(m),
            MoverKind::Plat { .. } => self.t_plat(m),
            MoverKind::Flash { sector, mut count, maxlight, minlight, maxtime, mintime } => {
                count -= 1;
                if count == 0 {
                    if self.lev.sectors[sector].lightlevel as i32 == maxlight {
                        self.lev.sectors[sector].lightlevel = minlight as i16;
                        count = (self.rng.p_random() & mintime) + 1;
                    } else {
                        self.lev.sectors[sector].lightlevel = maxlight as i16;
                        count = (self.rng.p_random() & maxtime) + 1;
                    }
                }
                if let MoverKind::Flash { count: c, .. } = &mut self.movers[m].kind {
                    *c = count;
                }
            }
            MoverKind::Strobe { sector, mut count, minlight, maxlight, darktime, brighttime } => {
                count -= 1;
                if count == 0 {
                    if self.lev.sectors[sector].lightlevel as i32 == minlight {
                        self.lev.sectors[sector].lightlevel = maxlight as i16;
                        count = brighttime;
                    } else {
                        self.lev.sectors[sector].lightlevel = minlight as i16;
                        count = darktime;
                    }
                }
                if let MoverKind::Strobe { count: c, .. } = &mut self.movers[m].kind {
                    *c = count;
                }
            }
            MoverKind::Fire { sector, mut count, maxlight, minlight } => {
                count -= 1;
                if count == 0 {
                    let amount = (self.rng.p_random() & 3) * 16;
                    let ll = self.lev.sectors[sector].lightlevel as i32;
                    self.lev.sectors[sector].lightlevel = if ll - amount < minlight { minlight } else { maxlight - amount } as i16;
                    count = 4;
                }
                if let MoverKind::Fire { count: c, .. } = &mut self.movers[m].kind {
                    *c = count;
                }
            }
            MoverKind::Glow { sector, minlight, maxlight, mut direction } => {
                let mut ll = self.lev.sectors[sector].lightlevel as i32;
                if direction == -1 {
                    ll -= 8;
                    if ll <= minlight {
                        ll += 8;
                        direction = 1;
                    }
                } else if direction == 1 {
                    ll += 8;
                    if ll >= maxlight {
                        ll -= 8;
                        direction = -1;
                    }
                }
                self.lev.sectors[sector].lightlevel = ll as i16;
                if let MoverKind::Glow { direction: d, .. } = &mut self.movers[m].kind {
                    *d = direction;
                }
            }
        }
    }

    // ---- doors ----
    fn t_door(&mut self, m: usize) {
        let MoverKind::Door { type_, sector, topheight, speed, direction, topwait, topcountdown } = self.movers[m].kind.clone() else { return };
        let (mut dir, mut tc, mut ty) = (direction, topcountdown, type_);
        use DoorType::*;
        match direction {
            0 => {
                tc -= 1;
                if tc == 0 {
                    match type_ {
                        BlazeRaise => {
                            dir = -1;
                            self.sector_sound(sector, SFX_BDCLS);
                        }
                        Normal => {
                            dir = -1;
                            self.sector_sound(sector, SFX_DORCLS);
                        }
                        Close30ThenOpen => {
                            dir = 1;
                            self.sector_sound(sector, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                tc -= 1;
                if tc == 0 && type_ == RaiseIn5Mins {
                    dir = 1;
                    ty = Normal;
                    self.sector_sound(sector, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.lev.sectors[sector].floorheight;
                let res = self.move_plane(sector, speed, fh, 0, true, -1);
                if res == MoveResult::PastDest {
                    match type_ {
                        BlazeRaise | BlazeClose => {
                            self.lev.sectors[sector].specialdata = None;
                            self.remove_mover(m);
                            self.sector_sound(sector, SFX_BDCLS);
                        }
                        Normal | Close => {
                            self.lev.sectors[sector].specialdata = None;
                            self.remove_mover(m);
                        }
                        Close30ThenOpen => {
                            dir = 0;
                            tc = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match type_ {
                        BlazeClose | Close => {}
                        _ => {
                            dir = 1;
                            self.sector_sound(sector, SFX_DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sector, speed, topheight, 0, true, 1);
                if res == MoveResult::PastDest {
                    match type_ {
                        BlazeRaise | Normal => {
                            dir = 0;
                            tc = topwait;
                        }
                        Close30ThenOpen | BlazeOpen | Open => {
                            self.lev.sectors[sector].specialdata = None;
                            self.remove_mover(m);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if let MoverKind::Door { direction: d, topcountdown: c, type_: t, .. } = &mut self.movers[m].kind {
            *d = dir;
            *c = tc;
            *t = ty;
        }
    }

    pub fn ev_do_locked_door(&mut self, line: usize, type_: DoorType, thing: usize) -> bool {
        let Some(p) = self.mobjs[thing].player else { return false };
        let special = self.lev.lines[line].special;
        let (a, b, msg) = match special {
            99 | 133 => (0, 3, "PD_BLUEO"),
            134 | 135 => (2, 5, "PD_REDO"),
            136 | 137 => (1, 4, "PD_YELLOWO"),
            _ => return self.ev_do_door(Some(line), self.lev.lines[line].tag as i32, type_),
        };
        if !self.players[p].cards[a] && !self.players[p].cards[b] {
            self.players[p].message = Some(self.info.text(msg).to_string());
            self.start_sound(sound::Origin::None, SFX_OOF);
            return false;
        }
        self.ev_do_door(Some(line), self.lev.lines[line].tag as i32, type_)
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, type_: DoorType) -> bool {
        self.ev_do_door(None, tag, type_)
    }

    pub fn ev_do_door(&mut self, _line: Option<usize>, tag: i32, type_: DoorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.lev.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let d = self.add_mover(MoverKind::Door { type_, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 });
            self.lev.sectors[sec].specialdata = Some(d);
            let ceil = self.lev.sectors[sec].ceilingheight;
            let (mut top, mut dir, mut speed) = (0, 0, VDOORSPEED);
            use DoorType::*;
            match type_ {
                BlazeClose => {
                    top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    dir = -1;
                    speed = VDOORSPEED * 4;
                    self.sector_sound(sec, SFX_BDCLS);
                }
                Close => {
                    top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    dir = -1;
                    self.sector_sound(sec, SFX_DORCLS);
                }
                Close30ThenOpen => {
                    top = ceil;
                    dir = -1;
                    self.sector_sound(sec, SFX_DORCLS);
                }
                BlazeRaise | BlazeOpen => {
                    dir = 1;
                    top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    speed = VDOORSPEED * 4;
                    if top != ceil {
                        self.sector_sound(sec, SFX_BDOPN);
                    }
                }
                Normal | Open => {
                    dir = 1;
                    top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if top != ceil {
                        self.sector_sound(sec, SFX_DOROPN);
                    }
                }
                _ => {}
            }
            if let MoverKind::Door { topheight, direction, speed: s, .. } = &mut self.movers[d].kind {
                *topheight = top;
                *direction = dir;
                *s = speed;
            }
        }
        rtn
    }

    pub fn ev_vertical_door(&mut self, line: usize, thing: usize) {
        let player = self.mobjs[thing].player;
        let special = self.lev.lines[line].special;
        let keyneed = match special {
            26 | 32 => Some((0, 3, "PD_BLUEK")),
            27 | 34 => Some((1, 4, "PD_YELLOWK")),
            28 | 33 => Some((2, 5, "PD_REDK")),
            _ => None,
        };
        if let Some((a, b, msg)) = keyneed {
            let Some(p) = player else { return };
            if !self.players[p].cards[a] && !self.players[p].cards[b] {
                self.players[p].message = Some(self.info.text(msg).to_string());
                self.start_sound(sound::Origin::None, SFX_OOF);
                return;
            }
        }
        if self.lev.lines[line].sidenum[1] == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.lev.sides[self.lev.lines[line].sidenum[1] as usize].sector;
        if let Some(sd) = self.lev.sectors[sec].specialdata {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    let cur = self.door_direction_slot(sd);
                    if cur == -1 {
                        self.set_door_direction_slot(sd, 1);
                    } else {
                        if player.is_none() {
                            return;
                        }
                        self.set_door_direction_slot(sd, -1);
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.sector_sound(sec, SFX_BDOPN),
            _ => self.sector_sound(sec, SFX_DOROPN),
        }
        let (type_, speed) = match special {
            31..=34 => {
                self.lev.lines[line].special = 0;
                (DoorType::Open, VDOORSPEED)
            }
            117 => (DoorType::BlazeRaise, VDOORSPEED * 4),
            118 => {
                self.lev.lines[line].special = 0;
                (DoorType::BlazeOpen, VDOORSPEED * 4)
            }
            _ => (DoorType::Normal, VDOORSPEED),
        };
        let d = self.add_mover(MoverKind::Door { type_, sector: sec, topheight: 0, speed, direction: 1, topwait: VDOORWAIT, topcountdown: 0 });
        self.lev.sectors[sec].specialdata = Some(d);
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        if let MoverKind::Door { topheight, .. } = &mut self.movers[d].kind {
            *topheight = top;
        }
    }

    /// The value at the place of a door's direction (§5.4 mistake).
    fn door_direction_slot(&self, m: usize) -> i32 {
        match &self.movers[m].kind {
            MoverKind::Door { direction, .. } => *direction,
            MoverKind::Plat { wait, .. } => *wait,
            MoverKind::Ceiling { speed, .. } => *speed,
            MoverKind::Floor { newspecial, .. } => *newspecial,
            _ => 0,
        }
    }
    fn set_door_direction_slot(&mut self, m: usize, v: i32) {
        match &mut self.movers[m].kind {
            MoverKind::Door { direction, .. } => *direction = v,
            MoverKind::Plat { wait, .. } => *wait = v,
            MoverKind::Ceiling { speed, .. } => *speed = v,
            MoverKind::Floor { newspecial, .. } => *newspecial = v,
            _ => {}
        }
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = self.add_mover(MoverKind::Door { type_: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 });
        self.lev.sectors[sec].specialdata = Some(d);
        self.lev.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let d = self.add_mover(MoverKind::Door { type_: DoorType::RaiseIn5Mins, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 });
        self.lev.sectors[sec].specialdata = Some(d);
        self.lev.sectors[sec].special = 0;
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        if let MoverKind::Door { topheight, .. } = &mut self.movers[d].kind {
            *topheight = top;
        }
    }

    // ---- floors ----
    fn t_floor(&mut self, m: usize) {
        let MoverKind::Floor { type_, crush, sector, direction, newspecial, texture, floordestheight, speed } = self.movers[m].kind.clone() else { return };
        let res = self.move_plane(sector, speed, floordestheight, crush, false, direction);
        if self.leveltime & 7 == 0 {
            self.sector_sound(sector, SFX_STNMOV);
        }
        if res == MoveResult::PastDest {
            self.lev.sectors[sector].specialdata = None;
            if (direction == 1 && type_ == FloorType::DonutRaise) || (direction == -1 && type_ == FloorType::LowerAndChange) {
                self.lev.sectors[sector].special = newspecial as i16;
                self.lev.sectors[sector].floorpic = texture as i16;
            }
            self.remove_mover(m);
            self.sector_sound(sector, SFX_PSTOP);
        }
    }

    fn line_side_sector(&self, sec: usize, i: usize, side: usize) -> Option<usize> {
        let li = *self.lev.sector_lines.get(self.lev.sectors[sec].lines_start + i)?;
        let sn = self.lev.lines[li].sidenum[side];
        if sn < 0 {
            return None;
        }
        Some(self.lev.sides[sn as usize].sector)
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, type_: FloorType) -> bool {
        self.ev_do_floor(None, tag, type_)
    }

    pub fn ev_do_floor(&mut self, line: Option<usize>, tag: i32, type_: FloorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        use FloorType::*;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.lev.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let f = self.add_mover(MoverKind::Floor { type_, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED });
            self.lev.sectors[sec].specialdata = Some(f);
            let fh = self.lev.sectors[sec].floorheight;
            let (mut dir, mut speed, mut dest, mut crush, mut tex, mut nspec) = (0, FLOORSPEED, 0, 0, 0, 0);
            match type_ {
                LowerFloor => {
                    dir = -1;
                    dest = self.find_highest_floor_surrounding(sec);
                }
                LowerFloorToLowest => {
                    dir = -1;
                    dest = self.find_lowest_floor_surrounding(sec);
                }
                TurboLower => {
                    dir = -1;
                    speed = FLOORSPEED * 4;
                    dest = self.find_highest_floor_surrounding(sec);
                    if dest != fh {
                        dest = dest.wrapping_add(8 * FRACUNIT);
                    }
                }
                RaiseFloorCrush | RaiseFloor => {
                    if type_ == RaiseFloorCrush {
                        crush = 1;
                    }
                    dir = 1;
                    dest = self.find_lowest_ceiling_surrounding(sec);
                    if dest > self.lev.sectors[sec].ceilingheight {
                        dest = self.lev.sectors[sec].ceilingheight;
                    }
                    if type_ == RaiseFloorCrush {
                        dest = dest.wrapping_sub(8 * FRACUNIT);
                    }
                }
                RaiseFloorTurbo => {
                    dir = 1;
                    speed = FLOORSPEED * 4;
                    dest = self.find_next_highest_floor(sec, fh);
                }
                RaiseFloorToNearest => {
                    dir = 1;
                    dest = self.find_next_highest_floor(sec, fh);
                }
                RaiseFloor24 => {
                    dir = 1;
                    dest = fh.wrapping_add(24 * FRACUNIT);
                }
                RaiseFloor512 => {
                    dir = 1;
                    dest = fh.wrapping_add(512 * FRACUNIT);
                }
                RaiseFloor24AndChange => {
                    dir = 1;
                    dest = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.lev.lines[l].frontsector;
                        self.lev.sectors[sec].floorpic = self.lev.sectors[fs].floorpic;
                        self.lev.sectors[sec].special = self.lev.sectors[fs].special;
                    }
                }
                RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    dir = 1;
                    let n = self.lev.sectors[sec].linecount;
                    for i in 0..n {
                        let li = self.lev.sector_lines[self.lev.sectors[sec].lines_start + i];
                        if self.lev.lines[li].flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for s in 0..2 {
                            let sn = self.lev.lines[li].sidenum[s];
                            if sn < 0 {
                                continue;
                            }
                            let bt = self.lev.sides[sn as usize].bottomtexture;
                            if bt >= 0 {
                                let h = (self.res.textures[bt as usize].height as i32) << FRACBITS;
                                if h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                    dest = fh.wrapping_add(minsize);
                }
                LowerAndChange => {
                    dir = -1;
                    dest = self.find_lowest_floor_surrounding(sec);
                    tex = self.lev.sectors[sec].floorpic as i32;
                    let mut count = self.lev.sectors[sec].linecount;
                    let base = self.lev.sectors[sec].lines_start;
                    let mut i = 0;
                    while i < count {
                        let Some(&li) = self.lev.sector_lines.get(base + i) else { break };
                        let l = self.lev.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            let front = self.lev.sides[l.sidenum[0] as usize].sector;
                            let other = if front == sec {
                                if l.sidenum[1] < 0 { None } else { Some(self.lev.sides[l.sidenum[1] as usize].sector) }
                            } else {
                                Some(front)
                            };
                            if let Some(o) = other {
                                count = self.lev.sectors[o].linecount;
                                if self.lev.sectors[o].floorheight == dest {
                                    tex = self.lev.sectors[o].floorpic as i32;
                                    nspec = self.lev.sectors[o].special as i32;
                                    break;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                DonutRaise => {}
            }
            if let MoverKind::Floor { direction, speed: s, floordestheight, crush: c, texture, newspecial, .. } = &mut self.movers[f].kind {
                *direction = dir;
                *s = speed;
                *floordestheight = dest;
                *c = crush;
                *texture = tex;
                *newspecial = nspec;
            }
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.lev.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.lev.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = self.add_mover(MoverKind::Floor { type_: FloorType::LowerFloor, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed });
            self.lev.sectors[sec].specialdata = Some(f);
            let texture = self.lev.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for li in self.sec_lines(sec) {
                    let l = self.lev.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != sec {
                        continue;
                    }
                    let Some(tsec) = l.backsector else { continue };
                    if self.lev.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.lev.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = self.add_mover(MoverKind::Floor { type_: FloorType::LowerFloor, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed });
                    self.lev.sectors[sec].specialdata = Some(f);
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
            if self.lev.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let first = self.lev.sector_lines[self.lev.sectors[s1].lines_start];
            let Some(s2) = self.get_next_sector(first, s1) else { break };
            for li in self.sec_lines(s2) {
                let l = self.lev.lines[li];
                if l.backsector == Some(s1) {
                    continue;
                }
                let (h, pic) = match l.backsector {
                    None => (0, 22),
                    Some(s3) => (self.lev.sectors[s3].floorheight, self.lev.sectors[s3].floorpic as i32),
                };
                let f = self.add_mover(MoverKind::Floor { type_: FloorType::DonutRaise, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: h, speed: FLOORSPEED / 2 });
                self.lev.sectors[s2].specialdata = Some(f);
                let f = self.add_mover(MoverKind::Floor { type_: FloorType::LowerFloor, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: h, speed: FLOORSPEED / 2 });
                self.lev.sectors[s1].specialdata = Some(f);
                break;
            }
        }
        rtn
    }

    // ---- ceilings ----
    fn t_ceiling(&mut self, m: usize) {
        let MoverKind::Ceiling { type_, sector, bottomheight, topheight, speed, crush, direction, .. } = self.movers[m].kind.clone() else { return };
        use CeilingType::*;
        let (mut dir, mut spd) = (direction, speed);
        match direction {
            1 => {
                let res = self.move_plane(sector, speed, topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && type_ != SilentCrushAndRaise {
                    self.sector_sound(sector, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match type_ {
                        RaiseToHighest => self.remove_active_ceiling(m),
                        SilentCrushAndRaise => {
                            self.sector_sound(sector, SFX_PSTOP);
                            dir = -1;
                        }
                        FastCrushAndRaise | CrushAndRaise => dir = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sector, speed, bottomheight, crush, true, -1);
                if self.leveltime & 7 == 0 && type_ != SilentCrushAndRaise {
                    self.sector_sound(sector, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match type_ {
                        SilentCrushAndRaise => {
                            self.sector_sound(sector, SFX_PSTOP);
                            spd = CEILSPEED;
                            dir = 1;
                        }
                        CrushAndRaise => {
                            spd = CEILSPEED;
                            dir = 1;
                        }
                        FastCrushAndRaise => dir = 1,
                        LowerAndCrush | LowerToFloor => self.remove_active_ceiling(m),
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match type_ {
                        SilentCrushAndRaise | CrushAndRaise | LowerAndCrush => spd = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if let MoverKind::Ceiling { direction: d, speed: s, .. } = &mut self.movers[m].kind {
            *d = dir;
            *s = spd;
        }
    }

    fn remove_active_ceiling(&mut self, m: usize) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] == Some(m) {
                if let MoverKind::Ceiling { sector, .. } = self.movers[m].kind {
                    self.lev.sectors[sector].specialdata = None;
                }
                self.remove_mover(m);
                self.activeceilings[i] = None;
                break;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..MAXCEILINGS {
            if let Some(c) = self.activeceilings[i] {
                if let MoverKind::Ceiling { tag: t, direction, olddirection, .. } = &mut self.movers[c].kind {
                    if *t == tag && *direction == 0 {
                        *direction = *olddirection;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..MAXCEILINGS {
            if let Some(c) = self.activeceilings[i] {
                if let MoverKind::Ceiling { tag: t, direction, olddirection, .. } = &mut self.movers[c].kind {
                    if *t == tag && *direction != 0 {
                        *olddirection = *direction;
                        *direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    pub fn ev_do_ceiling(&mut self, tag: i32, type_: CeilingType) -> bool {
        use CeilingType::*;
        if matches!(type_, FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise) {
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
            if self.lev.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let c = self.add_mover(MoverKind::Ceiling { type_, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: 0, olddirection: 0 });
            self.lev.sectors[sec].specialdata = Some(c);
            let s = &self.lev.sectors[sec];
            let (fh, ch) = (s.floorheight, s.ceilingheight);
            let (mut crush, mut top, mut bottom, mut dir, mut speed) = (0, 0, 0, 0, CEILSPEED);
            match type_ {
                FastCrushAndRaise => {
                    crush = 1;
                    top = ch;
                    bottom = fh.wrapping_add(8 * FRACUNIT);
                    dir = -1;
                    speed = CEILSPEED * 2;
                }
                SilentCrushAndRaise | CrushAndRaise | LowerAndCrush | LowerToFloor => {
                    if matches!(type_, SilentCrushAndRaise | CrushAndRaise) {
                        crush = 1;
                        top = ch;
                    }
                    bottom = fh;
                    if type_ != LowerToFloor {
                        bottom = bottom.wrapping_add(8 * FRACUNIT);
                    }
                    dir = -1;
                }
                RaiseToHighest => {
                    top = self.find_highest_ceiling_surrounding(sec);
                    dir = 1;
                }
            }
            let stag = self.lev.sectors[sec].tag as i32;
            if let MoverKind::Ceiling { bottomheight, topheight, speed: sp, crush: cr, direction, tag: tg, .. } = &mut self.movers[c].kind {
                *bottomheight = bottom;
                *topheight = top;
                *sp = speed;
                *cr = crush;
                *direction = dir;
                *tg = stag;
            }
            for i in 0..MAXCEILINGS {
                if self.activeceilings[i].is_none() {
                    self.activeceilings[i] = Some(c);
                    break;
                }
            }
        }
        rtn
    }

    // ---- plats ----
    fn t_plat(&mut self, m: usize) {
        let MoverKind::Plat { sector, speed, low, high, wait, mut count, mut status, crush, type_, .. } = self.movers[m].kind.clone() else { return };
        use PlatType::*;
        match status {
            0 => {
                let res = self.move_plane(sector, speed, high, crush, false, 1);
                if (type_ == RaiseAndChange || type_ == RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                    self.sector_sound(sector, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && crush == 0 {
                    count = wait;
                    status = 1;
                    self.sector_sound(sector, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    count = wait;
                    status = 2;
                    self.sector_sound(sector, SFX_PSTOP);
                    if type_ != PerpetualRaise {
                        self.set_plat(m, count, status);
                        self.remove_active_plat(m);
                        return;
                    }
                }
            }
            1 => {
                let res = self.move_plane(sector, speed, low, 0, false, -1);
                if res == MoveResult::PastDest {
                    count = wait;
                    status = 2;
                    self.sector_sound(sector, SFX_PSTOP);
                }
            }
            2 => {
                count -= 1;
                if count == 0 {
                    status = if self.lev.sectors[sector].floorheight == low { 0 } else { 1 };
                    self.sector_sound(sector, SFX_PSTART);
                }
            }
            _ => {}
        }
        self.set_plat(m, count, status);
    }

    fn set_plat(&mut self, m: usize, c: i32, s: i32) {
        if let MoverKind::Plat { count, status, .. } = &mut self.movers[m].kind {
            *count = c;
            *status = s;
        }
    }

    fn remove_active_plat(&mut self, m: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i] == Some(m) {
                if let MoverKind::Plat { sector, .. } = self.movers[m].kind {
                    self.lev.sectors[sector].specialdata = None;
                }
                self.remove_mover(m);
                self.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..MAXPLATS {
            if let Some(p) = self.activeplats[i] {
                if let MoverKind::Plat { tag: t, status, oldstatus, .. } = &mut self.movers[p].kind {
                    if *status != 3 && *t == tag {
                        *oldstatus = *status;
                        *status = 3;
                    }
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, line: usize, type_: PlatType, amount: i32) -> bool {
        use PlatType::*;
        let tag = self.lev.lines[line].tag as i32;
        if type_ == PerpetualRaise {
            for i in 0..MAXPLATS {
                if let Some(p) = self.activeplats[i] {
                    if let MoverKind::Plat { tag: t, status, oldstatus, .. } = &mut self.movers[p].kind {
                        if *t == tag && *status == 3 {
                            *status = *oldstatus;
                        }
                    }
                }
            }
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.lev.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let p = self.add_mover(MoverKind::Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, type_ });
            self.lev.sectors[sec].specialdata = Some(p);
            let fh = self.lev.sectors[sec].floorheight;
            let (mut speed, mut low, mut high, mut wait, mut status) = (PLATSPEED, 0, 0, 0, 0);
            match type_ {
                RaiseToNearestAndChange => {
                    speed = PLATSPEED / 2;
                    let fs = self.lev.sides[self.lev.lines[line].sidenum[0] as usize].sector;
                    self.lev.sectors[sec].floorpic = self.lev.sectors[fs].floorpic;
                    high = self.find_next_highest_floor(sec, fh);
                    self.lev.sectors[sec].special = 0;
                    self.sector_sound(sec, SFX_STNMOV);
                }
                RaiseAndChange => {
                    speed = PLATSPEED / 2;
                    let fs = self.lev.sides[self.lev.lines[line].sidenum[0] as usize].sector;
                    self.lev.sectors[sec].floorpic = self.lev.sectors[fs].floorpic;
                    high = fh.wrapping_add(amount * FRACUNIT);
                    self.sector_sound(sec, SFX_STNMOV);
                }
                DownWaitUpStay | BlazeDWUS => {
                    speed = if type_ == BlazeDWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    low = self.find_lowest_floor_surrounding(sec);
                    if low > fh {
                        low = fh;
                    }
                    high = fh;
                    wait = 35 * PLATWAIT;
                    status = 1;
                    self.sector_sound(sec, SFX_PSTART);
                }
                PerpetualRaise => {
                    low = self.find_lowest_floor_surrounding(sec);
                    if low > fh {
                        low = fh;
                    }
                    high = self.find_highest_floor_surrounding(sec);
                    if high < fh {
                        high = fh;
                    }
                    wait = 35 * PLATWAIT;
                    status = self.rng.p_random() & 1;
                    self.sector_sound(sec, SFX_PSTART);
                }
            }
            if let MoverKind::Plat { speed: s, low: l, high: h, wait: w, status: st, .. } = &mut self.movers[p].kind {
                *s = speed;
                *l = low;
                *h = high;
                *w = wait;
                *st = status;
            }
            let mut placed = false;
            for i in 0..MAXPLATS {
                if self.activeplats[i].is_none() {
                    self.activeplats[i] = Some(p);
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

    // ---- lights ----
    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.lev.sectors[sec].special = 0;
        let max = self.lev.sectors[sec].lightlevel as i32;
        let m = self.add_mover(MoverKind::Flash { sector: sec, count: 0, maxlight: max, minlight: 0, maxtime: 64, mintime: 7 });
        let min = self.find_min_surrounding_light(sec, max);
        let count = (self.rng.p_random() & 64) + 1;
        if let MoverKind::Flash { minlight, count: c, .. } = &mut self.movers[m].kind {
            *minlight = min;
            *c = count;
        }
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let max = self.lev.sectors[sec].lightlevel as i32;
        let m = self.add_mover(MoverKind::Strobe { sector: sec, count: 0, minlight: 0, maxlight: max, darktime, brighttime: 5 });
        let mut min = self.find_min_surrounding_light(sec, max);
        if min == max {
            min = 0;
        }
        self.lev.sectors[sec].special = 0;
        let count = if !in_sync { (self.rng.p_random() & 7) + 1 } else { 1 };
        if let MoverKind::Strobe { minlight, count: c, .. } = &mut self.movers[m].kind {
            *minlight = min;
            *c = count;
        }
    }

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.lev.sectors[sec].special = 0;
        let max = self.lev.sectors[sec].lightlevel as i32;
        let min = self.find_min_surrounding_light(sec, max) + 16;
        self.add_mover(MoverKind::Fire { sector: sec, count: 4, maxlight: max, minlight: min });
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let max = self.lev.sectors[sec].lightlevel as i32;
        let min = self.find_min_surrounding_light(sec, max);
        self.add_mover(MoverKind::Glow { sector: sec, minlight: min, maxlight: max, direction: -1 });
        self.lev.sectors[sec].special = 0;
    }

    pub fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            if self.lev.sectors[secnum as usize].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(secnum as usize, 35, false);
        }
    }

    pub fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for s in 0..self.lev.numsectors {
            if self.lev.sectors[s].tag as i32 == tag {
                let mut min = self.lev.sectors[s].lightlevel;
                for l in self.sec_lines(s) {
                    if let Some(t) = self.get_next_sector(l, s) {
                        if self.lev.sectors[t].lightlevel < min {
                            min = self.lev.sectors[t].lightlevel;
                        }
                    }
                }
                self.lev.sectors[s].lightlevel = min;
            }
        }
    }

    pub fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for s in 0..self.lev.numsectors {
            if self.lev.sectors[s].tag as i32 == tag {
                if bright == 0 {
                    for l in self.sec_lines(s) {
                        if let Some(t) = self.get_next_sector(l, s) {
                            let ll = self.lev.sectors[t].lightlevel as i32;
                            if ll > bright {
                                bright = ll;
                            }
                        }
                    }
                }
                self.lev.sectors[s].lightlevel = bright as i16;
            }
        }
    }
}
