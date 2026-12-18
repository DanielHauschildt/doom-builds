//! Doors, floors, stairs, ceilings, lifts and lights (chapter 08 §0, §4-§8).
use super::*;
use crate::sound::*;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATSPEED: Fixed = FRACUNIT;

// door types
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30_OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE_IN5: i32 = 4;
pub const DOOR_BLAZE_RAISE: i32 = 5;
pub const DOOR_BLAZE_OPEN: i32 = 6;
pub const DOOR_BLAZE_CLOSE: i32 = 7;
// floor types
pub const FL_LOWER: i32 = 0;
pub const FL_LOWER_LOWEST: i32 = 1;
pub const FL_TURBO_LOWER: i32 = 2;
pub const FL_RAISE: i32 = 3;
pub const FL_RAISE_NEAREST: i32 = 4;
pub const FL_RAISE_TEXTURE: i32 = 5;
pub const FL_LOWER_CHANGE: i32 = 6;
pub const FL_RAISE24: i32 = 7;
pub const FL_RAISE24_CHANGE: i32 = 8;
pub const FL_RAISE_CRUSH: i32 = 9;
pub const FL_RAISE_TURBO: i32 = 10;
pub const FL_DONUT_RAISE: i32 = 11;
pub const FL_RAISE512: i32 = 12;
// ceiling types
pub const CL_LOWER_FLOOR: i32 = 0;
pub const CL_RAISE_HIGHEST: i32 = 1;
pub const CL_LOWER_CRUSH: i32 = 2;
pub const CL_CRUSH_RAISE: i32 = 3;
pub const CL_FAST_CRUSH: i32 = 4;
pub const CL_SILENT_CRUSH: i32 = 5;
// plat types
pub const PL_PERPETUAL: i32 = 0;
pub const PL_DWUS: i32 = 1;
pub const PL_RAISE_CHANGE: i32 = 2;
pub const PL_RAISE_NEAREST_CHANGE: i32 = 3;
pub const PL_BLAZE_DWUS: i32 = 4;
// plat status
pub const PS_UP: i32 = 0;
pub const PS_DOWN: i32 = 1;
pub const PS_WAITING: i32 = 2;
pub const PS_STASIS: i32 = 3;

impl Game {
    // ------------------------------------------------------------ helpers (§0.2)

    /// getNextSector
    pub fn next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }

    fn sec_lines(&self, sec: usize) -> std::ops::Range<usize> {
        let s = &self.sectors[sec];
        s.line_start..s.line_start + s.linecount
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.sectors[sec].floorheight;
        for i in self.sec_lines(sec) {
            if let Some(o) = self.next_sector(self.linebuffer[i], sec) {
                if self.sectors[o].floorheight < floor {
                    floor = self.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for i in self.sec_lines(sec) {
            if let Some(o) = self.next_sector(self.linebuffer[i], sec) {
                if self.sectors[o].floorheight > floor {
                    floor = self.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut height = current;
        let mut list: Vec<Fixed> = Vec::new();
        for i in self.sec_lines(sec) {
            if let Some(o) = self.next_sector(self.linebuffer[i], sec) {
                let fh = self.sectors[o].floorheight;
                if fh > height {
                    if list.len() == 21 {
                        height = fh;
                    } else if list.len() == 22 {
                        fatal("Sector with more than 22 adjoining sectors. Vanilla will crash here");
                    }
                    list.push(fh);
                }
            }
        }
        if list.is_empty() {
            return if self.version == Version::V12 { 0 } else { current };
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = MAXINT;
        for i in self.sec_lines(sec) {
            if let Some(o) = self.next_sector(self.linebuffer[i], sec) {
                if self.sectors[o].ceilingheight < height {
                    height = self.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for i in self.sec_lines(sec) {
            if let Some(o) = self.next_sector(self.linebuffer[i], sec) {
                if self.sectors[o].ceilingheight > height {
                    height = self.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for i in self.sec_lines(sec) {
            if let Some(o) = self.next_sector(self.linebuffer[i], sec) {
                if self.sectors[o].lightlevel < min {
                    min = self.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    /// P_FindSectorFromLineTag
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.numsectors {
            if self.sectors[i].tag == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    fn add_thinker(&mut self, kind: ThinkerKind, idx: usize) -> ThinkerRef {
        let r = ThinkerRef { kind, idx: idx as u32 };
        self.thinkers.push(r);
        r
    }

    // ------------------------------------------------------------ §5.1

    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        macro_rules! h {
            () => {
                if ceiling {
                    self.sectors[sec].ceilingheight
                } else {
                    self.sectors[sec].floorheight
                }
            };
        }
        macro_rules! set {
            ($v:expr) => {
                if ceiling {
                    self.sectors[sec].ceilingheight = $v
                } else {
                    self.sectors[sec].floorheight = $v
                }
            };
        }
        let lastpos = h!();
        if direction == -1 {
            if lastpos.wrapping_sub(speed) < dest {
                set!(dest);
                if self.change_sector(sec, crunch) {
                    set!(lastpos);
                    self.change_sector(sec, crunch);
                }
                return MoveResult::PastDest;
            }
            set!(lastpos.wrapping_sub(speed));
            if self.change_sector(sec, crunch) {
                if ceiling && crush == 1 {
                    return MoveResult::Crushed;
                }
                set!(lastpos);
                self.change_sector(sec, crunch);
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if lastpos.wrapping_add(speed) > dest {
                set!(dest);
                if self.change_sector(sec, crunch) {
                    set!(lastpos);
                    self.change_sector(sec, crunch);
                }
                return MoveResult::PastDest;
            }
            set!(lastpos.wrapping_add(speed));
            let flag = self.change_sector(sec, crunch);
            if flag && !ceiling {
                if crush == 1 {
                    return MoveResult::Crushed;
                }
                set!(lastpos);
                self.change_sector(sec, crunch);
                return MoveResult::Crushed;
            }
        }
        MoveResult::Ok
    }

    // ------------------------------------------------------------ doors §5

    pub fn t_door(&mut self, i: usize) {
        let d = self.doors[i].clone();
        let sec = d.sector;
        match d.direction {
            0 => {
                self.doors[i].topcountdown -= 1;
                if self.doors[i].topcountdown == 0 {
                    match d.type_ {
                        DOOR_BLAZE_RAISE => {
                            self.doors[i].direction = -1;
                            self.start_sound_sector(sec, SFX_BDCLS);
                        }
                        DOOR_NORMAL => {
                            self.doors[i].direction = -1;
                            self.start_sound_sector(sec, SFX_DORCLS);
                        }
                        DOOR_CLOSE30_OPEN => {
                            self.doors[i].direction = 1;
                            self.start_sound_sector(sec, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                self.doors[i].topcountdown -= 1;
                if self.doors[i].topcountdown == 0 && d.type_ == DOOR_RAISE_IN5 {
                    self.doors[i].direction = 1;
                    self.doors[i].type_ = DOOR_NORMAL;
                    self.start_sound_sector(sec, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, true, -1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE => {
                            self.sectors[sec].specialdata = None;
                            self.doors[i].removed = true;
                            self.start_sound_sector(sec, SFX_BDCLS);
                        }
                        DOOR_NORMAL | DOOR_CLOSE => {
                            self.sectors[sec].specialdata = None;
                            self.doors[i].removed = true;
                        }
                        DOOR_CLOSE30_OPEN => {
                            self.doors[i].direction = 0;
                            self.doors[i].topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                        _ => {
                            self.doors[i].direction = 1;
                            self.start_sound_sector(sec, SFX_DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, true, 1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => {
                            self.doors[i].direction = 0;
                            self.doors[i].topcountdown = d.topwait;
                        }
                        DOOR_CLOSE30_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => {
                            self.sectors[sec].specialdata = None;
                            self.doors[i].removed = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn new_door(&mut self, sec: usize, d: Door) -> usize {
        let idx = self.doors.len();
        self.doors.push(Door { sector: sec, ..d });
        let r = self.add_thinker(ThinkerKind::Door, idx);
        self.sectors[sec].specialdata = Some(r);
        idx
    }

    /// EV_DoDoor
    pub fn ev_do_door(&mut self, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { type_, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            let ch = self.sectors[sec].ceilingheight;
            let mut snd = None;
            match type_ {
                DOOR_BLAZE_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    snd = Some(SFX_BDCLS);
                }
                DOOR_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    snd = Some(SFX_DORCLS);
                }
                DOOR_CLOSE30_OPEN => {
                    d.topheight = ch;
                    d.direction = -1;
                    snd = Some(SFX_DORCLS);
                }
                DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ch {
                        snd = Some(SFX_BDOPN);
                    }
                }
                DOOR_NORMAL | DOOR_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ch {
                        snd = Some(SFX_DOROPN);
                    }
                }
                _ => {}
            }
            self.new_door(sec, d);
            if let Some(s) = snd {
                self.start_sound_sector(sec, s);
            }
        }
        rtn
    }

    /// for the boss rules
    pub fn ev_do_door_tag(&mut self, tag: i32, type_: i32) {
        self.ev_do_door(tag, type_);
    }

    fn has_key(&self, pn: usize, color: usize) -> bool {
        // color: 0 blue, 1 yellow, 2 red
        let p = &self.players[pn];
        p.cards[color] || p.cards[color + 3]
    }

    /// EV_DoLockedDoor
    pub fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: MobjId) -> bool {
        let pn = match self.mobjs[thing as usize].player {
            Some(p) => p,
            None => return false,
        };
        let (color, msg) = match self.lines[line].special {
            99 | 133 => (0, "need blue key for switch"),
            134 | 135 => (2, "need red key for switch"),
            136 | 137 => (1, "need yellow key for switch"),
            _ => (9, ""),
        };
        if color != 9 && !self.has_key(pn, color) {
            self.players[pn].message = Some(self.text(msg));
            self.start_sound_none(SFX_OOF);
            return false;
        }
        let tag = self.lines[line].tag;
        self.ev_do_door(tag, type_)
    }

    /// EV_VerticalDoor (§5.4)
    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let player = self.mobjs[thing as usize].player;
        let special = self.lines[line].special;
        let key = match special {
            26 | 32 => Some((0, "need blue key for door")),
            27 | 34 => Some((1, "need yellow key for door")),
            28 | 33 => Some((2, "need red key for door")),
            _ => None,
        };
        if let Some((color, msg)) = key {
            let pn = match player {
                Some(p) => p,
                None => return,
            };
            if !self.has_key(pn, color) {
                self.players[pn].message = Some(self.text(msg));
                self.start_sound_none(SFX_OOF);
                return;
            }
        }
        if self.lines[line].sidenum[1] == -1 {
            fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.sides[self.lines[line].sidenum[1] as usize].sector;
        if let Some(sd) = self.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // the attached mover's field at the place of a door's direction
                let is_player = player.is_some();
                let upd = |v: i32| -> Option<i32> {
                    if v == -1 {
                        Some(1)
                    } else if is_player {
                        Some(-1)
                    } else {
                        None
                    }
                };
                let i = sd.idx as usize;
                match sd.kind {
                    ThinkerKind::Door => {
                        if let Some(v) = upd(self.doors[i].direction) {
                            self.doors[i].direction = v;
                        }
                    }
                    ThinkerKind::Plat => {
                        if let Some(v) = upd(self.plats[i].wait) {
                            self.plats[i].wait = v;
                        }
                    }
                    ThinkerKind::Ceiling => {
                        if let Some(v) = upd(self.ceilings[i].speed) {
                            self.ceilings[i].speed = v;
                        }
                    }
                    ThinkerKind::Floor => {
                        if let Some(v) = upd(self.floors[i].newspecial) {
                            self.floors[i].newspecial = v;
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
        match special {
            117 | 118 => self.start_sound_sector(sec, SFX_BDOPN),
            _ => self.start_sound_sector(sec, SFX_DOROPN),
        }
        let mut d = Door { direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DOOR_NORMAL,
            31..=34 => {
                d.type_ = DOOR_OPEN;
                self.lines[line].special = 0;
            }
            117 => {
                d.type_ = DOOR_BLAZE_RAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = DOOR_BLAZE_OPEN;
                self.lines[line].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        self.new_door(sec, d);
    }

    pub fn spawn_door_close_in30(&mut self, sec: usize) {
        self.new_door(sec, Door { direction: 0, type_: DOOR_NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() });
        self.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in5(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        self.new_door(
            sec,
            Door { direction: 2, type_: DOOR_RAISE_IN5, speed: VDOORSPEED, topheight: top, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35, ..Default::default() },
        );
        self.sectors[sec].special = 0;
    }

    // ------------------------------------------------------------ floors §6

    pub fn t_floor(&mut self, i: usize) {
        let f = self.floors[i].clone();
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.start_sound_sector(f.sector, SFX_STNMOV);
        }
        if res == MoveResult::PastDest {
            let s = f.sector;
            self.sectors[s].specialdata = None;
            if f.direction == 1 {
                if f.type_ == FL_DONUT_RAISE {
                    self.sectors[s].special = f.newspecial;
                    self.sectors[s].floorpic = f.texture;
                }
            } else if f.direction == -1 && f.type_ == FL_LOWER_CHANGE {
                self.sectors[s].special = f.newspecial;
                self.sectors[s].floorpic = f.texture;
            }
            self.floors[i].removed = true;
            self.start_sound_sector(s, SFX_PSTOP);
        }
    }

    fn new_floor(&mut self, f: FloorMove) -> usize {
        let idx = self.floors.len();
        let sec = f.sector;
        self.floors.push(f);
        let r = self.add_thinker(ThinkerKind::Floor, idx);
        self.sectors[sec].specialdata = Some(r);
        idx
    }

    /// EV_DoFloor
    pub fn ev_do_floor(&mut self, line: Option<usize>, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut f = FloorMove { type_, sector: sec, ..Default::default() };
            let fh = self.sectors[sec].floorheight;
            match type_ {
                FL_LOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                }
                FL_LOWER_LOWEST => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                }
                FL_TURBO_LOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FL_RAISE_CRUSH | FL_RAISE => {
                    if type_ == FL_RAISE_CRUSH {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > self.sectors[sec].ceilingheight {
                        f.floordestheight = self.sectors[sec].ceilingheight;
                    }
                    if type_ == FL_RAISE_CRUSH {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                FL_RAISE_TURBO => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(sec, fh);
                }
                FL_RAISE_NEAREST => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_next_highest_floor(sec, fh);
                }
                FL_RAISE24 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                }
                FL_RAISE512 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = fh.wrapping_add(512 * FRACUNIT);
                }
                FL_RAISE24_CHANGE => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.lines[l].frontsector;
                        self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                        self.sectors[sec].special = self.sectors[fs].special;
                    }
                }
                FL_RAISE_TEXTURE => {
                    let mut minsize = MAXINT;
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    for i in self.sec_lines(sec) {
                        let li = self.linebuffer[i];
                        if self.lines[li].flags & ML_TWOSIDED != 0 {
                            for s in 0..2 {
                                let sn = self.lines[li].sidenum[s];
                                if sn < 0 {
                                    continue;
                                }
                                let bt = self.sides[sn as usize].bottomtexture;
                                if bt >= 0 {
                                    let h = (self.res.textures[bt as usize].height as i32) << FRACBITS;
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FL_LOWER_CHANGE => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = self.sectors[sec].floorpic;
                    // the original's loop, with its mistake (§6.2)
                    let base = self.sectors[sec].line_start;
                    let mut count = self.sectors[sec].linecount;
                    let mut i = 0;
                    while i < count {
                        let k = base + i;
                        if k >= self.linebuffer.len() {
                            break;
                        }
                        let li = self.linebuffer[k];
                        if self.lines[li].flags & ML_TWOSIDED != 0 {
                            let s0 = self.lines[li].sidenum[0];
                            let s1 = self.lines[li].sidenum[1];
                            let other = if self.sides[s0 as usize].sector == sec {
                                if s1 < 0 {
                                    i += 1;
                                    continue;
                                }
                                self.sides[s1 as usize].sector
                            } else {
                                self.sides[s0 as usize].sector
                            };
                            count = self.sectors[other].linecount;
                            if self.sectors[other].floorheight == f.floordestheight {
                                f.texture = self.sectors[other].floorpic;
                                f.newspecial = self.sectors[other].special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            self.new_floor(f);
        }
        rtn
    }

    /// EV_BuildStairs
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
            if self.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.sectors[sec].floorheight.wrapping_add(stairsize);
            self.new_floor(FloorMove { sector: sec, direction: 1, speed, floordestheight: height, crush: 10, ..Default::default() });
            let texture = self.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in self.sec_lines(sec) {
                    let li = self.linebuffer[i];
                    let l = &self.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != sec {
                        continue;
                    }
                    let tsec = match l.backsector {
                        Some(b) => b,
                        None => continue,
                    };
                    if self.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    self.new_floor(FloorMove { sector: sec, direction: 1, speed, floordestheight: height, crush: 10, ..Default::default() });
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

    /// EV_DoDonut
    pub fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let first = self.linebuffer[self.sectors[s1].line_start];
            let s2 = match self.next_sector(first, s1) {
                Some(s) => s,
                None => break,
            };
            for i in self.sec_lines(s2) {
                let li = self.linebuffer[i];
                let s3 = self.lines[li].backsector;
                if s3 == Some(s1) {
                    continue;
                }
                let (h, pic) = match s3 {
                    Some(s3) => (self.sectors[s3].floorheight, self.sectors[s3].floorpic),
                    None => (0, 22),
                };
                self.new_floor(FloorMove {
                    type_: FL_DONUT_RAISE,
                    sector: s2,
                    direction: 1,
                    speed: FLOORSPEED / 2,
                    texture: pic,
                    newspecial: 0,
                    floordestheight: h,
                    ..Default::default()
                });
                self.new_floor(FloorMove { type_: FL_LOWER, sector: s1, direction: -1, speed: FLOORSPEED / 2, floordestheight: h, ..Default::default() });
                break;
            }
        }
        rtn
    }

    // ------------------------------------------------------------ ceilings §7

    pub fn t_ceiling(&mut self, i: usize) {
        let c = self.ceilings[i].clone();
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.type_ != CL_SILENT_CRUSH {
                    self.start_sound_sector(c.sector, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CL_RAISE_HIGHEST => self.remove_active_ceiling(i),
                        CL_SILENT_CRUSH => {
                            self.start_sound_sector(c.sector, SFX_PSTOP);
                            self.ceilings[i].direction = -1;
                        }
                        CL_FAST_CRUSH | CL_CRUSH_RAISE => self.ceilings[i].direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.type_ != CL_SILENT_CRUSH {
                    self.start_sound_sector(c.sector, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CL_SILENT_CRUSH | CL_CRUSH_RAISE => {
                            if c.type_ == CL_SILENT_CRUSH {
                                self.start_sound_sector(c.sector, SFX_PSTOP);
                            }
                            self.ceilings[i].speed = CEILSPEED;
                            self.ceilings[i].direction = 1;
                        }
                        CL_FAST_CRUSH => self.ceilings[i].direction = 1,
                        CL_LOWER_CRUSH | CL_LOWER_FLOOR => self.remove_active_ceiling(i),
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.type_ {
                        CL_SILENT_CRUSH | CL_CRUSH_RAISE | CL_LOWER_CRUSH => self.ceilings[i].speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_ceiling(&mut self, i: usize) {
        for k in 0..30 {
            if self.activeceilings[k] == Some(i as u32) {
                let s = self.ceilings[i].sector;
                self.sectors[s].specialdata = None;
                self.ceilings[i].removed = true;
                self.activeceilings[k] = None;
                break;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for k in 0..30 {
            if let Some(i) = self.activeceilings[k] {
                let c = &mut self.ceilings[i as usize];
                if c.tag == tag && c.direction == 0 {
                    c.direction = c.olddirection;
                    c.in_stasis = false;
                }
            }
        }
    }

    /// EV_CeilingCrushStop
    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for k in 0..30 {
            if let Some(i) = self.activeceilings[k] {
                let c = &mut self.ceilings[i as usize];
                if c.tag == tag && c.direction != 0 {
                    c.olddirection = c.direction;
                    c.in_stasis = true;
                    c.direction = 0;
                    rtn = true;
                }
            }
        }
        rtn
    }

    /// EV_DoCeiling
    pub fn ev_do_ceiling(&mut self, tag: i32, type_: i32) -> bool {
        if matches!(type_, CL_FAST_CRUSH | CL_SILENT_CRUSH | CL_CRUSH_RAISE) {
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
            if self.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = &self.sectors[sec];
            let mut c = Ceiling { sector: sec, type_, tag: s.tag, ..Default::default() };
            match type_ {
                CL_FAST_CRUSH => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CL_SILENT_CRUSH | CL_CRUSH_RAISE | CL_LOWER_CRUSH | CL_LOWER_FLOOR => {
                    if type_ == CL_SILENT_CRUSH || type_ == CL_CRUSH_RAISE {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if type_ != CL_LOWER_FLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                CL_RAISE_HIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            let idx = self.ceilings.len();
            self.ceilings.push(c);
            let r = self.add_thinker(ThinkerKind::Ceiling, idx);
            self.sectors[sec].specialdata = Some(r);
            for k in 0..30 {
                if self.activeceilings[k].is_none() {
                    self.activeceilings[k] = Some(idx as u32);
                    break;
                }
            }
        }
        rtn
    }

    // ------------------------------------------------------------ lifts §8

    pub fn t_plat(&mut self, i: usize) {
        let p = self.plats[i].clone();
        match p.status {
            PS_UP => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if (p.type_ == PL_RAISE_CHANGE || p.type_ == PL_RAISE_NEAREST_CHANGE) && self.leveltime & 7 == 0 {
                    self.start_sound_sector(p.sector, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    self.plats[i].count = p.wait;
                    self.plats[i].status = PS_DOWN;
                    self.start_sound_sector(p.sector, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    self.plats[i].count = p.wait;
                    self.plats[i].status = PS_WAITING;
                    self.start_sound_sector(p.sector, SFX_PSTOP);
                    match p.type_ {
                        PL_BLAZE_DWUS | PL_DWUS | PL_RAISE_CHANGE | PL_RAISE_NEAREST_CHANGE => self.remove_active_plat(i),
                        _ => {}
                    }
                }
            }
            PS_DOWN => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, false, -1);
                if res == MoveResult::PastDest {
                    self.plats[i].count = p.wait;
                    self.plats[i].status = PS_WAITING;
                    self.start_sound_sector(p.sector, SFX_PSTOP);
                }
            }
            PS_WAITING => {
                self.plats[i].count -= 1;
                if self.plats[i].count == 0 {
                    self.plats[i].status = if self.sectors[p.sector].floorheight == p.low { PS_UP } else { PS_DOWN };
                    self.start_sound_sector(p.sector, SFX_PSTART);
                }
            }
            _ => {}
        }
    }

    fn remove_active_plat(&mut self, i: usize) {
        for k in 0..30 {
            if self.activeplats[k] == Some(i as u32) {
                let s = self.plats[i].sector;
                self.sectors[s].specialdata = None;
                self.plats[i].removed = true;
                self.activeplats[k] = None;
                return;
            }
        }
        fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for k in 0..30 {
            if let Some(i) = self.activeplats[k] {
                let p = &mut self.plats[i as usize];
                if p.tag == tag && p.status == PS_STASIS {
                    p.status = p.oldstatus;
                    p.in_stasis = false;
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for k in 0..30 {
            if let Some(i) = self.activeplats[k] {
                let p = &mut self.plats[i as usize];
                if p.status != PS_STASIS && p.tag == tag {
                    p.oldstatus = p.status;
                    p.status = PS_STASIS;
                    p.in_stasis = true;
                }
            }
        }
    }

    /// EV_DoPlat
    pub fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.lines[line].tag;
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
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut p = Plat { type_, sector: sec, tag, ..Default::default() };
            let fh = self.sectors[sec].floorheight;
            let frontpic = self.sectors[self.sides[self.lines[line].sidenum[0] as usize].sector].floorpic;
            let snd;
            match type_ {
                PL_RAISE_NEAREST_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = frontpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PS_UP;
                    self.sectors[sec].special = 0;
                    snd = SFX_STNMOV;
                }
                PL_RAISE_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.sectors[sec].floorpic = frontpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PS_UP;
                    snd = SFX_STNMOV;
                }
                PL_DWUS | PL_BLAZE_DWUS => {
                    p.speed = if type_ == PL_DWUS { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * 3;
                    p.status = PS_DOWN;
                    snd = SFX_PSTART;
                }
                _ => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < fh {
                        p.high = fh;
                    }
                    p.wait = 35 * 3;
                    p.status = self.p_random() & 1;
                    snd = SFX_PSTART;
                }
            }
            let idx = self.plats.len();
            self.plats.push(p);
            let r = self.add_thinker(ThinkerKind::Plat, idx);
            self.sectors[sec].specialdata = Some(r);
            self.start_sound_sector(sec, snd);
            let mut added = false;
            for k in 0..30 {
                if self.activeplats[k].is_none() {
                    self.activeplats[k] = Some(idx as u32);
                    added = true;
                    break;
                }
            }
            if !added {
                fatal("P_AddActivePlat: no more plats!");
            }
        }
        rtn
    }

    // ------------------------------------------------------------ lights §4

    fn new_light(&mut self, kind: ThinkerKind, l: Light) {
        let idx = self.lights.len();
        self.lights.push(l);
        self.add_thinker(kind, idx);
    }

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let ll = self.sectors[sec].lightlevel;
        let min = self.find_min_surrounding_light(sec, ll) + 16;
        self.new_light(ThinkerKind::Fire, Light { sector: sec, maxlight: ll, minlight: min, count: 4, ..Default::default() });
    }

    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let ll = self.sectors[sec].lightlevel;
        let min = self.find_min_surrounding_light(sec, ll);
        let count = (self.p_random() & 64) + 1;
        self.new_light(ThinkerKind::Flash, Light { sector: sec, maxlight: ll, minlight: min, maxtime: 64, mintime: 7, count, ..Default::default() });
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let ll = self.sectors[sec].lightlevel;
        let mut min = self.find_min_surrounding_light(sec, ll);
        if min == ll {
            min = 0;
        }
        self.sectors[sec].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.new_light(ThinkerKind::Strobe, Light { sector: sec, darktime, brighttime: 5, maxlight: ll, minlight: min, count, ..Default::default() });
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let ll = self.sectors[sec].lightlevel;
        let min = self.find_min_surrounding_light(sec, ll);
        self.new_light(ThinkerKind::Glow, Light { sector: sec, maxlight: ll, minlight: min, direction: -1, ..Default::default() });
        self.sectors[sec].special = 0;
    }

    pub fn t_light(&mut self, kind: ThinkerKind, i: usize) {
        let l = self.lights[i].clone();
        let s = l.sector;
        let ll = self.sectors[s].lightlevel;
        let set = |g: &mut Game, v: i32| g.sectors[s].lightlevel = v as i16 as i32;
        match kind {
            ThinkerKind::Fire => {
                self.lights[i].count -= 1;
                if self.lights[i].count != 0 {
                    return;
                }
                let amount = (self.p_random() & 3) * 16;
                if ll - amount < l.minlight {
                    set(self, l.minlight);
                } else {
                    set(self, l.maxlight - amount);
                }
                self.lights[i].count = 4;
            }
            ThinkerKind::Flash => {
                self.lights[i].count -= 1;
                if self.lights[i].count != 0 {
                    return;
                }
                if ll == l.maxlight {
                    set(self, l.minlight);
                    self.lights[i].count = (self.p_random() & l.mintime) + 1;
                } else {
                    set(self, l.maxlight);
                    self.lights[i].count = (self.p_random() & l.maxtime) + 1;
                }
            }
            ThinkerKind::Strobe => {
                self.lights[i].count -= 1;
                if self.lights[i].count != 0 {
                    return;
                }
                if ll == l.minlight {
                    set(self, l.maxlight);
                    self.lights[i].count = l.brighttime;
                } else {
                    set(self, l.minlight);
                    self.lights[i].count = l.darktime;
                }
            }
            ThinkerKind::Glow => {
                if l.direction == -1 {
                    let mut v = ll - 8;
                    if v <= l.minlight {
                        v += 8;
                        self.lights[i].direction = 1;
                    }
                    set(self, v);
                } else if l.direction == 1 {
                    let mut v = ll + 8;
                    if v >= l.maxlight {
                        v -= 8;
                        self.lights[i].direction = -1;
                    }
                    set(self, v);
                }
            }
            _ => {}
        }
    }

    /// EV_StartLightStrobing
    pub fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(sec, 35, false);
        }
    }

    /// EV_TurnTagLightsOff
    pub fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for j in 0..self.numsectors {
            if self.sectors[j].tag == tag {
                let mut min = self.sectors[j].lightlevel;
                for i in self.sec_lines(j) {
                    if let Some(t) = self.next_sector(self.linebuffer[i], j) {
                        if self.sectors[t].lightlevel < min {
                            min = self.sectors[t].lightlevel;
                        }
                    }
                }
                self.sectors[j].lightlevel = min;
            }
        }
    }

    /// EV_LightTurnOn
    pub fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for j in 0..self.numsectors {
            if self.sectors[j].tag == tag {
                if bright == 0 {
                    for i in self.sec_lines(j) {
                        if let Some(t) = self.next_sector(self.linebuffer[i], j) {
                            if self.sectors[t].lightlevel > bright {
                                bright = self.sectors[t].lightlevel;
                            }
                        }
                    }
                }
                self.sectors[j].lightlevel = bright;
            }
        }
    }
}
