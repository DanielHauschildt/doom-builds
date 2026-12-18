// Sectors and specials (chapter 08).
use crate::defs::*;
use crate::game::{AnimDef, Game, SoundOrigin};
use crate::maputl::point_on_line_side;
use crate::math::*;
use crate::tables::{mt, sfx, ANIMS, SWITCHES};

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;

// floor types
pub const FL_LOWER: i32 = 0;
pub const FL_LOWERTOLOWEST: i32 = 1;
pub const FL_TURBOLOWER: i32 = 2;
pub const FL_RAISE: i32 = 3;
pub const FL_RAISETONEAREST: i32 = 4;
pub const FL_RAISETOTEXTURE: i32 = 5;
pub const FL_LOWERANDCHANGE: i32 = 6;
pub const FL_RAISE24: i32 = 7;
pub const FL_RAISE24ANDCHANGE: i32 = 8;
pub const FL_RAISECRUSH: i32 = 9;
pub const FL_RAISETURBO: i32 = 10;
pub const FL_DONUTRAISE: i32 = 11;
pub const FL_RAISE512: i32 = 12;
// door types
pub const DR_NORMAL: i32 = 0;
pub const DR_CLOSE30: i32 = 1;
pub const DR_CLOSE: i32 = 2;
pub const DR_OPEN: i32 = 3;
pub const DR_RAISEIN5: i32 = 4;
pub const DR_BLAZERAISE: i32 = 5;
pub const DR_BLAZEOPEN: i32 = 6;
pub const DR_BLAZECLOSE: i32 = 7;
// ceiling types
pub const CL_LOWERTOFLOOR: i32 = 0;
pub const CL_RAISETOHIGHEST: i32 = 1;
pub const CL_LOWERANDCRUSH: i32 = 2;
pub const CL_CRUSHANDRAISE: i32 = 3;
pub const CL_FASTCRUSH: i32 = 4;
pub const CL_SILENTCRUSH: i32 = 5;
// plat types
pub const PL_PERPETUAL: i32 = 0;
pub const PL_DWUS: i32 = 1;
pub const PL_RAISEANDCHANGE: i32 = 2;
pub const PL_RAISETONEARESTANDCHANGE: i32 = 3;
pub const PL_BLAZEDWUS: i32 = 4;

impl Game {
    // ---------------- helpers ----------------
    fn sec_line(&self, sec: usize, i: usize) -> usize {
        self.level.sector_lines[self.level.sectors[sec].lines_start + i]
    }
    /// get_next_sector: neighbor across a line, if two-sided flag set
    pub fn get_next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }
    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.level.sectors[sec].floorheight;
        for i in 0..self.level.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sec_line(sec, i), sec) {
                if self.level.sectors[o].floorheight < floor {
                    floor = self.level.sectors[o].floorheight;
                }
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for i in 0..self.level.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sec_line(sec, i), sec) {
                if self.level.sectors[o].floorheight > floor {
                    floor = self.level.sectors[o].floorheight;
                }
            }
        }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut height = currentheight;
        let mut list: Vec<Fixed> = Vec::new();
        for i in 0..self.level.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sec_line(sec, i), sec) {
                if self.level.sectors[o].floorheight > height {
                    list.push(self.level.sectors[o].floorheight);
                    if list.len() == 22 {
                        height = self.level.sectors[o].floorheight;
                    } else if list.len() > 22 {
                        crate::fatal("Sector with more than 22 adjoining sectors");
                    }
                }
            }
        }
        if list.is_empty() {
            return if self.version == GameVersion::V1_2 { 0 } else { currentheight };
        }
        *list.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for i in 0..self.level.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sec_line(sec, i), sec) {
                if self.level.sectors[o].ceilingheight < height {
                    height = self.level.sectors[o].ceilingheight;
                }
            }
        }
        height
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for i in 0..self.level.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sec_line(sec, i), sec) {
                if self.level.sectors[o].ceilingheight > height {
                    height = self.level.sectors[o].ceilingheight;
                }
            }
        }
        height
    }
    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for i in 0..self.level.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sec_line(sec, i), sec) {
                if self.level.sectors[o].lightlevel < min {
                    min = self.level.sectors[o].lightlevel;
                }
            }
        }
        min
    }
    /// next sector index with the tag after start
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = start + 1;
        while (i as usize) < self.level.numsectors {
            if self.level.sectors[i as usize].tag == tag {
                return i;
            }
            i += 1;
        }
        -1
    }
    fn set_light(&mut self, sec: usize, v: i32) {
        self.level.sectors[sec].lightlevel = v as i16 as i32;
    }

    // ---------------- move plane ----------------
    /// floorOrCeiling: 0 floor, 1 ceiling
    pub fn move_plane(&mut self, sector: usize, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> MoveResult {
        let crush_b = crush != 0;
        if floor_or_ceiling == 0 {
            match direction {
                -1 => {
                    let fh = self.level.sectors[sector].floorheight;
                    if fh.wrapping_sub(speed) < dest {
                        let last = fh;
                        self.level.sectors[sector].floorheight = dest;
                        if self.change_sector(sector, crush_b) {
                            self.level.sectors[sector].floorheight = last;
                            self.change_sector(sector, crush_b);
                        }
                        return MoveResult::PastDest;
                    } else {
                        let last = fh;
                        self.level.sectors[sector].floorheight = fh.wrapping_sub(speed);
                        if self.change_sector(sector, crush_b) {
                            self.level.sectors[sector].floorheight = last;
                            self.change_sector(sector, crush_b);
                            return MoveResult::Crushed;
                        }
                    }
                }
                1 => {
                    let fh = self.level.sectors[sector].floorheight;
                    if fh.wrapping_add(speed) > dest {
                        let last = fh;
                        self.level.sectors[sector].floorheight = dest;
                        if self.change_sector(sector, crush_b) {
                            self.level.sectors[sector].floorheight = last;
                            self.change_sector(sector, crush_b);
                        }
                        return MoveResult::PastDest;
                    } else {
                        let last = fh;
                        self.level.sectors[sector].floorheight = fh.wrapping_add(speed);
                        if self.change_sector(sector, crush_b) {
                            if crush == 1 {
                                return MoveResult::Crushed;
                            }
                            self.level.sectors[sector].floorheight = last;
                            self.change_sector(sector, crush_b);
                            return MoveResult::Crushed;
                        }
                    }
                }
                _ => {}
            }
        } else {
            match direction {
                -1 => {
                    let ch = self.level.sectors[sector].ceilingheight;
                    if ch.wrapping_sub(speed) < dest {
                        let last = ch;
                        self.level.sectors[sector].ceilingheight = dest;
                        if self.change_sector(sector, crush_b) {
                            self.level.sectors[sector].ceilingheight = last;
                            self.change_sector(sector, crush_b);
                        }
                        return MoveResult::PastDest;
                    } else {
                        let last = ch;
                        self.level.sectors[sector].ceilingheight = ch.wrapping_sub(speed);
                        if self.change_sector(sector, crush_b) {
                            if crush == 1 {
                                return MoveResult::Crushed;
                            }
                            self.level.sectors[sector].ceilingheight = last;
                            self.change_sector(sector, crush_b);
                            return MoveResult::Crushed;
                        }
                    }
                }
                1 => {
                    let ch = self.level.sectors[sector].ceilingheight;
                    if ch.wrapping_add(speed) > dest {
                        let last = ch;
                        self.level.sectors[sector].ceilingheight = dest;
                        if self.change_sector(sector, crush_b) {
                            self.level.sectors[sector].ceilingheight = last;
                            self.change_sector(sector, crush_b);
                        }
                        return MoveResult::PastDest;
                    } else {
                        self.level.sectors[sector].ceilingheight = ch.wrapping_add(speed);
                        self.change_sector(sector, crush_b);
                    }
                }
                _ => {}
            }
        }
        MoveResult::Ok
    }

    // ---------------- thinkers ----------------
    pub fn run_mover(&mut self, id: u32) {
        let m = self.movers[id as usize].clone();
        match m {
            Mover::Door(d) => self.t_vertical_door(id, d),
            Mover::Floor(f) => self.t_move_floor(id, f),
            Mover::Ceiling(c) => self.t_move_ceiling(id, c),
            Mover::Plat(p) => self.t_plat_raise(id, p),
            Mover::Fire(f) => self.t_fire_flicker(id, f),
            Mover::Flash(f) => self.t_light_flash(id, f),
            Mover::Strobe(s) => self.t_strobe_flash(id, s),
            Mover::Glow(g) => self.t_glow(id, g),
            Mover::Removed => {}
        }
    }

    fn end_mover(&mut self, id: u32, sector: usize) {
        self.level.sectors[sector].specialdata = None;
        self.remove_mover(id);
    }

    fn t_vertical_door(&mut self, id: u32, mut d: Door) {
        let sec = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DR_BLAZERAISE => {
                            d.direction = -1;
                            self.start_sound(SoundOrigin::Sector(sec), sfx::BDCLS);
                        }
                        DR_NORMAL => {
                            d.direction = -1;
                            self.start_sound(SoundOrigin::Sector(sec), sfx::DORCLS);
                        }
                        DR_CLOSE30 => {
                            d.direction = 1;
                            self.start_sound(SoundOrigin::Sector(sec), sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DR_RAISEIN5 {
                    d.direction = 1;
                    d.type_ = DR_NORMAL;
                    self.start_sound(SoundOrigin::Sector(sec), sfx::DOROPN);
                }
            }
            -1 => {
                let fh = self.level.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DR_BLAZERAISE | DR_BLAZECLOSE => {
                            self.end_mover(id, sec);
                            self.start_sound(SoundOrigin::Sector(sec), sfx::BDCLS);
                            return;
                        }
                        DR_NORMAL | DR_CLOSE => {
                            self.end_mover(id, sec);
                            return;
                        }
                        DR_CLOSE30 => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DR_BLAZECLOSE | DR_CLOSE => {}
                        _ => {
                            d.direction = 1;
                            self.start_sound(SoundOrigin::Sector(sec), sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DR_BLAZERAISE | DR_NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DR_CLOSE30 | DR_BLAZEOPEN | DR_OPEN => {
                            self.end_mover(id, sec);
                            return;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if let Mover::Door(_) = self.movers[id as usize] {
            self.movers[id as usize] = Mover::Door(d);
        }
    }

    fn t_move_floor(&mut self, id: u32, f: Floor) {
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.start_sound(SoundOrigin::Sector(sec), sfx::STNMOV);
        }
        if res == MoveResult::PastDest {
            self.level.sectors[sec].specialdata = None;
            if f.direction == 1 && f.type_ == FL_DONUTRAISE {
                self.level.sectors[sec].special = f.newspecial;
                self.level.sectors[sec].floorpic = f.texture;
            } else if f.direction == -1 && f.type_ == FL_LOWERANDCHANGE {
                self.level.sectors[sec].special = f.newspecial;
                self.level.sectors[sec].floorpic = f.texture;
            }
            self.remove_mover(id);
            if self.version != GameVersion::V1_2 {
                self.start_sound(SoundOrigin::Sector(sec), sfx::PSTOP);
            }
        }
    }

    fn t_move_ceiling(&mut self, id: u32, mut c: Ceiling) {
        let sec = c.sector;
        match c.direction {
            0 => {}
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != CL_SILENTCRUSH {
                    self.start_sound(SoundOrigin::Sector(sec), sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CL_RAISETOHIGHEST => {
                            self.remove_active_ceiling(id, &c);
                            return;
                        }
                        CL_SILENTCRUSH => {
                            self.start_sound(SoundOrigin::Sector(sec), sfx::PSTOP);
                            c.direction = -1;
                        }
                        CL_FASTCRUSH | CL_CRUSHANDRAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != CL_SILENTCRUSH {
                    self.start_sound(SoundOrigin::Sector(sec), sfx::STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CL_SILENTCRUSH => {
                            self.start_sound(SoundOrigin::Sector(sec), sfx::PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CL_CRUSHANDRAISE => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CL_FASTCRUSH => c.direction = 1,
                        CL_LOWERANDCRUSH | CL_LOWERTOFLOOR => {
                            self.remove_active_ceiling(id, &c);
                            return;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.type_ {
                        CL_SILENTCRUSH | CL_CRUSHANDRAISE | CL_LOWERANDCRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.movers[id as usize] = Mover::Ceiling(c);
    }

    fn remove_active_ceiling(&mut self, id: u32, c: &Ceiling) {
        for i in 0..30 {
            if self.activeceilings[i] == Some(id) {
                self.level.sectors[c.sector].specialdata = None;
                self.remove_mover(id);
                self.activeceilings[i] = None;
                return;
            }
        }
        // not listed: it stays and arrives again every tic
        self.movers[id as usize] = Mover::Ceiling(c.clone());
    }

    fn t_plat_raise(&mut self, id: u32, mut p: Plat) {
        let sec = p.sector;
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, 0, 1);
                if (p.type_ == PL_RAISEANDCHANGE || p.type_ == PL_RAISETONEARESTANDCHANGE) && self.leveltime & 7 == 0 {
                    self.start_sound(SoundOrigin::Sector(sec), sfx::STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.start_sound(SoundOrigin::Sector(sec), sfx::PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.start_sound(SoundOrigin::Sector(sec), sfx::PSTOP);
                    match p.type_ {
                        PL_BLAZEDWUS | PL_DWUS | PL_RAISEANDCHANGE | PL_RAISETONEARESTANDCHANGE => {
                            if !(self.version == GameVersion::V1_2 && p.type_ == PL_RAISETONEARESTANDCHANGE) {
                                self.remove_active_plat(id, sec);
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, 0, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.start_sound(SoundOrigin::Sector(sec), sfx::PSTOP);
                }
            }
            PLAT_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    if self.level.sectors[sec].floorheight == p.low {
                        p.status = PLAT_UP;
                    } else {
                        p.status = PLAT_DOWN;
                    }
                    self.start_sound(SoundOrigin::Sector(sec), sfx::PSTART);
                }
            }
            _ => {}
        }
        self.movers[id as usize] = Mover::Plat(p);
    }

    fn remove_active_plat(&mut self, id: u32, sec: usize) {
        for i in 0..30 {
            if self.activeplats[i] == Some(id) {
                self.level.sectors[sec].specialdata = None;
                self.remove_mover(id);
                self.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn add_active_plat(&mut self, id: u32) {
        for i in 0..30 {
            if self.activeplats[i].is_none() {
                self.activeplats[i] = Some(id);
                return;
            }
        }
        crate::fatal("P_AddActivePlat: no more plats!");
    }

    fn t_fire_flicker(&mut self, id: u32, mut f: FireFlicker) {
        f.count -= 1;
        if f.count == 0 {
            let amount = (self.p_random() & 3) * 16;
            let cur = self.level.sectors[f.sector].lightlevel;
            if cur - amount < f.minlight {
                self.set_light(f.sector, f.minlight);
            } else {
                self.set_light(f.sector, f.maxlight - amount);
            }
            f.count = 4;
        }
        self.movers[id as usize] = Mover::Fire(f);
    }

    fn t_light_flash(&mut self, id: u32, mut f: LightFlash) {
        f.count -= 1;
        if f.count == 0 {
            if self.level.sectors[f.sector].lightlevel == f.maxlight {
                self.set_light(f.sector, f.minlight);
                f.count = (self.p_random() & f.mintime) + 1;
            } else {
                self.set_light(f.sector, f.maxlight);
                f.count = (self.p_random() & f.maxtime) + 1;
            }
        }
        self.movers[id as usize] = Mover::Flash(f);
    }

    fn t_strobe_flash(&mut self, id: u32, mut s: Strobe) {
        s.count -= 1;
        if s.count == 0 {
            if self.level.sectors[s.sector].lightlevel == s.minlight {
                self.set_light(s.sector, s.maxlight);
                s.count = s.brighttime;
            } else {
                self.set_light(s.sector, s.minlight);
                s.count = s.darktime;
            }
        }
        self.movers[id as usize] = Mover::Strobe(s);
    }

    fn t_glow(&mut self, id: u32, mut g: Glow) {
        let sec = g.sector;
        let cur = self.level.sectors[sec].lightlevel;
        match g.direction {
            -1 => {
                let v = cur - 8;
                if v <= g.minlight {
                    self.set_light(sec, v + 8);
                    g.direction = 1;
                } else {
                    self.set_light(sec, v);
                }
            }
            1 => {
                let v = cur + 8;
                if v >= g.maxlight {
                    self.set_light(sec, v - 8);
                    g.direction = -1;
                } else {
                    self.set_light(sec, v);
                }
            }
            _ => {}
        }
        self.movers[id as usize] = Mover::Glow(g);
    }

    // ---------------- lights spawned ----------------
    fn spawn_fire_flicker(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.add_mover(Mover::Fire(FireFlicker { sector: sec, count: 4, maxlight, minlight }));
    }
    fn spawn_light_flash(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.p_random() & 64) + 1;
        self.add_mover(Mover::Flash(LightFlash { sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }
    pub fn spawn_strobe_flash(&mut self, sec: usize, fastorslow: i32, insync: bool) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        let count = if !insync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime: fastorslow, brighttime: 5 }));
    }
    fn spawn_glowing_light(&mut self, sec: usize) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.level.sectors[sec].special = 0;
        self.add_mover(Mover::Glow(Glow { sector: sec, minlight, maxlight, direction: -1 }));
    }

    fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(s, 35, false);
        }
    }
    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for j in 0..self.level.numsectors {
            if self.level.sectors[j].tag == tag {
                let mut min = self.level.sectors[j].lightlevel;
                for i in 0..self.level.sectors[j].linecount {
                    if let Some(o) = self.get_next_sector(self.sec_line(j, i), j) {
                        if self.level.sectors[o].lightlevel < min {
                            min = self.level.sectors[o].lightlevel;
                        }
                    }
                }
                self.set_light(j, min);
            }
        }
    }
    fn ev_light_turn_on(&mut self, tag: i32, bright: i32) {
        let mut bright = bright;
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag == tag {
                if bright == 0 {
                    for j in 0..self.level.sectors[i].linecount {
                        if let Some(o) = self.get_next_sector(self.sec_line(i, j), i) {
                            if self.level.sectors[o].lightlevel > bright {
                                bright = self.level.sectors[o].lightlevel;
                            }
                        }
                    }
                }
                self.set_light(i, bright);
            }
        }
    }

    // ---------------- doors ----------------
    pub fn ev_do_door(&mut self, _line: Option<usize>, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { type_, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            match type_ {
                DR_BLAZECLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                }
                DR_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                }
                DR_CLOSE30 => {
                    d.topheight = self.level.sectors[sec].ceilingheight;
                    d.direction = -1;
                }
                DR_BLAZERAISE | DR_BLAZEOPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                }
                DR_NORMAL | DR_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Door(d.clone()));
            self.level.sectors[sec].specialdata = Some(id);
            match type_ {
                DR_BLAZECLOSE => self.start_sound(SoundOrigin::Sector(sec), sfx::BDCLS),
                DR_CLOSE | DR_CLOSE30 => self.start_sound(SoundOrigin::Sector(sec), sfx::DORCLS),
                DR_BLAZERAISE | DR_BLAZEOPEN => {
                    if d.topheight != self.level.sectors[sec].ceilingheight {
                        self.start_sound(SoundOrigin::Sector(sec), sfx::BDOPN);
                    }
                }
                DR_NORMAL | DR_OPEN => {
                    if d.topheight != self.level.sectors[sec].ceilingheight {
                        self.start_sound(SoundOrigin::Sector(sec), sfx::DOROPN);
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    fn has_key(&self, pn: usize, a: usize, b: usize) -> bool {
        self.players[pn].cards[a] || self.players[pn].cards[b]
    }

    fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: MobjId) -> bool {
        let pn = match self.mobjs[thing as usize].player {
            Some(p) => p,
            None => return false,
        };
        let special = self.level.lines[line].special;
        let need = match special {
            99 | 133 => Some((0, 3, "need blue key for switch")),
            134 | 135 => Some((2, 5, "need red key for switch")),
            136 | 137 => Some((1, 4, "need yellow key for switch")),
            _ => None,
        };
        if let Some((a, b, msg)) = need {
            if !self.has_key(pn, a, b) {
                self.players[pn].message = Some(self.text(msg));
                self.start_sound(SoundOrigin::None, sfx::OOF);
                return false;
            }
        }
        let tag = self.level.lines[line].tag;
        self.ev_do_door(Some(line), tag, type_)
    }

    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.level.lines[line].special;
        let player = self.mobjs[thing as usize].player;
        let need = match special {
            26 | 32 => Some((0, 3, "need blue key for door")),
            27 | 34 => Some((1, 4, "need yellow key for door")),
            28 | 33 => Some((2, 5, "need red key for door")),
            _ => None,
        };
        if let Some((a, b, msg)) = need {
            let pn = match player {
                Some(p) => p,
                None => return,
            };
            if !self.has_key(pn, a, b) {
                self.players[pn].message = Some(self.text(msg));
                self.start_sound(SoundOrigin::None, sfx::OOF);
                return;
            }
        }
        let l = self.level.lines[line];
        if l.sidenum[1] == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.level.sides[l.sidenum[1] as usize].sector;
        if let Some(sd) = self.level.sectors[sec].specialdata {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    match &mut self.movers[sd as usize] {
                        Mover::Door(d) => {
                            if d.direction == -1 {
                                d.direction = 1;
                            } else {
                                if player.is_none() {
                                    return;
                                }
                                d.direction = -1;
                            }
                        }
                        Mover::Plat(p) => {
                            if p.wait == -1 {
                                p.wait = 1;
                            } else if player.is_some() {
                                p.wait = -1;
                            }
                        }
                        Mover::Ceiling(c) => {
                            if c.speed == -1 {
                                c.speed = 1;
                            } else if player.is_some() {
                                c.speed = -1;
                            }
                        }
                        Mover::Floor(f) => {
                            if f.newspecial == -1 {
                                f.newspecial = 1;
                            } else if player.is_some() {
                                f.newspecial = -1;
                            }
                        }
                        _ => {}
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.start_sound(SoundOrigin::Sector(sec), sfx::BDOPN),
            _ => self.start_sound(SoundOrigin::Sector(sec), sfx::DOROPN),
        }
        let mut d = Door { type_: DR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DR_NORMAL,
            31 | 32 | 33 | 34 => {
                d.type_ = DR_OPEN;
                self.level.lines[line].special = 0;
            }
            117 => {
                d.type_ = DR_BLAZERAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = DR_BLAZEOPEN;
                self.level.lines[line].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_mover(Mover::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
    }

    fn spawn_door_close_in30(&mut self, sec: usize) {
        let d = Door { type_: DR_NORMAL, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        let id = self.add_mover(Mover::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }
    fn spawn_door_raise_in5(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door { type_: DR_RAISEIN5, sector: sec, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let id = self.add_mover(Mover::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }

    // ---------------- floors ----------------
    pub fn ev_do_floor(&mut self, line: Option<usize>, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.level.sectors[sec].clone();
            let mut f = Floor { type_, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match type_ {
                FL_LOWER => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                }
                FL_LOWERTOLOWEST => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                }
                FL_TURBOLOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if self.version == GameVersion::V1_2 || f.floordestheight != s.floorheight {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FL_RAISECRUSH | FL_RAISE => {
                    if type_ == FL_RAISECRUSH {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > s.ceilingheight {
                        f.floordestheight = s.ceilingheight;
                    }
                    if type_ == FL_RAISECRUSH {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                FL_RAISETURBO | FL_RAISETONEAREST => {
                    f.direction = 1;
                    if type_ == FL_RAISETURBO {
                        f.speed = FLOORSPEED * 4;
                    }
                    f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
                }
                FL_RAISE24 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                }
                FL_RAISE512 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(512 * FRACUNIT);
                }
                FL_RAISE24ANDCHANGE => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.level.lines[l].frontsector;
                        self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                        self.level.sectors[sec].special = self.level.sectors[fs].special;
                    }
                }
                FL_RAISETOTEXTURE => {
                    let mut minsize: i32 = i32::MAX;
                    f.direction = 1;
                    for i in 0..s.linecount {
                        let li = self.sec_line(sec, i);
                        let l = self.level.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                let sn = l.sidenum[side];
                                if sn < 0 {
                                    continue;
                                }
                                let bt = self.level.sides[sn as usize].bottomtexture;
                                let h = self.gfx.textures[bt.max(0) as usize].height << FRACBITS;
                                if h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                    f.floordestheight = s.floorheight.wrapping_add(minsize);
                }
                FL_LOWERANDCHANGE => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = s.floorpic;
                    f.newspecial = 0;
                    if self.version == GameVersion::V1_2 {
                        // takes from the neighbor at the first two-sided line
                        for i in 0..s.linecount {
                            let li = self.sec_line(sec, i);
                            let l = self.level.lines[li];
                            if l.flags & ML_TWOSIDED != 0 {
                                let other = if self.level.sides[l.sidenum[0] as usize].sector == sec { l.sidenum[1] } else { l.sidenum[0] };
                                if other >= 0 {
                                    let os = self.level.sides[other as usize].sector;
                                    f.texture = self.level.sectors[os].floorpic;
                                    f.newspecial = self.level.sectors[os].special;
                                }
                                break;
                            }
                        }
                    } else {
                        // the line count can switch to that of the sector looked at (rule 32)
                        let mut count = s.linecount;
                        let mut i = 0usize;
                        while i < count {
                            let li = self.level.sector_line(sec, i);
                            if li == usize::MAX {
                                break;
                            }
                            let l = self.level.lines[li];
                            if l.flags & ML_TWOSIDED != 0 {
                                let s0 = self.level.sides[l.sidenum[0] as usize].sector;
                                let other = if s0 == sec { l.sidenum[1] } else { l.sidenum[0] };
                                if other >= 0 {
                                    let os = self.level.sides[other as usize].sector;
                                    if self.level.sectors[os].floorheight == f.floordestheight {
                                        f.texture = self.level.sectors[os].floorpic;
                                        f.newspecial = self.level.sectors[os].special;
                                        break;
                                    }
                                    count = self.level.sectors[os].linecount;
                                }
                            }
                            i += 1;
                        }
                    }
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Floor(f));
            self.level.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    fn ev_build_stairs(&mut self, tag: i32, fast: bool) -> bool {
        let (speed, stairsize) = if fast { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { type_: FL_LOWER, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let id = self.add_mover(Mover::Floor(f));
            self.level.sectors[sec].specialdata = Some(id);
            let texture = self.level.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.level.sectors[sec].linecount {
                    let li = self.sec_line(sec, i);
                    let l = self.level.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    let tsec = self.level.sides[l.sidenum[0] as usize].sector;
                    if sec != tsec {
                        continue;
                    }
                    if l.sidenum[1] < 0 {
                        continue;
                    }
                    let nsec = self.level.sides[l.sidenum[1] as usize].sector;
                    if self.level.sectors[nsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.level.sectors[nsec].specialdata.is_some() {
                        continue;
                    }
                    sec = nsec;
                    secnum = nsec as i32;
                    let f = Floor { type_: FL_LOWER, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let id = self.add_mover(Mover::Floor(f));
                    self.level.sectors[sec].specialdata = Some(id);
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
        let tag = self.level.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let l0 = self.sec_line(s1, 0);
            let s2 = match self.get_next_sector(l0, s1) {
                Some(s) => s,
                None => break,
            };
            for i in 0..self.level.sectors[s2].linecount {
                let li = self.sec_line(s2, i);
                let l = self.level.lines[li];
                if l.backsector == Some(s1) {
                    continue;
                }
                let (dest, pic) = match l.backsector {
                    Some(s3) => (self.level.sectors[s3].floorheight, self.level.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = Floor { type_: FL_DONUTRAISE, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: dest, speed: FLOORSPEED / 2 };
                let id = self.add_mover(Mover::Floor(f));
                self.level.sectors[s2].specialdata = Some(id);
                let f = Floor { type_: FL_LOWER, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: dest, speed: FLOORSPEED / 2 };
                let id = self.add_mover(Mover::Floor(f));
                self.level.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---------------- ceilings ----------------
    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut self.movers[id as usize] {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let Mover::Ceiling(c) = &mut self.movers[id as usize] {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    pub fn ev_do_ceiling(&mut self, line: usize, type_: i32) -> bool {
        let tag = self.level.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        match type_ {
            CL_FASTCRUSH | CL_SILENTCRUSH | CL_CRUSHANDRAISE => self.activate_in_stasis_ceiling(tag),
            _ => {}
        }
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.level.sectors[sec].clone();
            let mut c = Ceiling { type_, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: s.tag, olddirection: 0, listed: false };
            match type_ {
                CL_FASTCRUSH => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CL_SILENTCRUSH | CL_CRUSHANDRAISE | CL_LOWERANDCRUSH | CL_LOWERTOFLOOR => {
                    if type_ == CL_SILENTCRUSH || type_ == CL_CRUSHANDRAISE {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if type_ != CL_LOWERTOFLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                CL_RAISETOHIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Ceiling(c));
            self.level.sectors[sec].specialdata = Some(id);
            for i in 0..30 {
                if self.activeceilings[i].is_none() {
                    self.activeceilings[i] = Some(id);
                    break;
                }
            }
        }
        rtn
    }

    // ---------------- plats ----------------
    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let Mover::Plat(p) = &mut self.movers[id as usize] {
                    if p.tag == tag && p.status == PLAT_INSTASIS {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let Mover::Plat(p) = &mut self.movers[id as usize] {
                    if p.status != PLAT_INSTASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PLAT_INSTASIS;
                    }
                }
            }
        }
    }

    fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.level.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        if type_ == PL_PERPETUAL {
            self.activate_in_stasis_plat(tag);
        }
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.level.sectors[sec].floorheight;
            let mut p = Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, type_ };
            let fs = self.level.lines[line].frontsector;
            match type_ {
                PL_RAISETONEARESTANDCHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.level.sectors[sec].special = 0;
                }
                PL_RAISEANDCHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PLAT_UP;
                }
                PL_DWUS | PL_BLAZEDWUS => {
                    p.speed = if type_ == PL_DWUS { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PLAT_DOWN;
                }
                PL_PERPETUAL => {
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
                }
                _ => {}
            }
            let snd = match type_ {
                PL_RAISETONEARESTANDCHANGE | PL_RAISEANDCHANGE => sfx::STNMOV,
                _ => sfx::PSTART,
            };
            let id = self.add_mover(Mover::Plat(p));
            self.level.sectors[sec].specialdata = Some(id);
            self.start_sound(SoundOrigin::Sector(sec), snd);
            self.add_active_plat(id);
        }
        rtn
    }

    // ---------------- teleport ----------------
    fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing as usize].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.level.lines[line].tag;
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag != tag {
                continue;
            }
            for ti in 0..self.thinkers.len() {
                let m = match self.thinkers[ti] {
                    Thinker::Mobj(m) => m,
                    _ => continue,
                };
                if self.mobjs[m as usize].removed || self.mobjs[m as usize].type_ != mt::MT_TELEPORT_DESTINATION {
                    continue;
                }
                if self.mobjs[m as usize].sector != i {
                    continue;
                }
                let (oldx, oldy, oldz) = {
                    let t = &self.mobjs[thing as usize];
                    (t.x, t.y, t.z)
                };
                let (dx, dy, dangle) = {
                    let d = &self.mobjs[m as usize];
                    (d.x, d.y, d.angle)
                };
                if !self.teleport_move(thing, dx, dy) {
                    return false;
                }
                if self.version != GameVersion::Final {
                    let t = &mut self.mobjs[thing as usize];
                    t.z = t.floorz;
                }
                if let Some(pn) = self.mobjs[thing as usize].player {
                    let z = self.mobjs[thing as usize].z;
                    self.players[pn].viewz = z.wrapping_add(self.players[pn].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, mt::MT_TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let an = fine(dangle);
                let tz = self.mobjs[thing as usize].z;
                let fog = self.spawn_mobj(dx.wrapping_add(20 * finecosine(an)), dy.wrapping_add(20 * finesine(an)), tz, mt::MT_TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let t = &mut self.mobjs[thing as usize];
                if t.player.is_some() {
                    t.reactiontime = 18;
                }
                t.angle = dangle;
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------------- crossing, using, shooting ----------------
    pub fn cross_special_line(&mut self, linenum: usize, side: i32, thing: MobjId) {
        let line = linenum;
        let (tplayer, ttype) = (self.mobjs[thing as usize].player, self.mobjs[thing as usize].type_);
        let special = self.level.lines[line].special;
        if self.version == GameVersion::V1_2 && special > 98 && special != 104 {
            return;
        }
        if tplayer.is_none() {
            if self.version != GameVersion::V1_2 {
                match ttype {
                    mt::MT_ROCKET | mt::MT_PLASMA_SHOT | mt::MT_BFG_SHOT | mt::MT_IMP_SHOT | mt::MT_CACODEMON_SHOT | mt::MT_BARON_SHOT => return,
                    _ => {}
                }
            }
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let tag = self.level.lines[line].tag;
        let once = |g: &mut Game| g.level.lines[line].special = 0;
        match special {
            2 => {
                self.ev_do_door(Some(line), tag, DR_OPEN);
                once(self);
            }
            3 => {
                self.ev_do_door(Some(line), tag, DR_CLOSE);
                once(self);
            }
            4 => {
                self.ev_do_door(Some(line), tag, DR_NORMAL);
                once(self);
            }
            5 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE);
                once(self);
            }
            6 => {
                self.ev_do_ceiling(line, CL_FASTCRUSH);
                once(self);
            }
            8 => {
                self.ev_build_stairs(tag, false);
                once(self);
            }
            10 => {
                self.ev_do_plat(line, PL_DWUS, 0);
                once(self);
            }
            12 => {
                self.ev_light_turn_on(tag, 0);
                once(self);
            }
            13 => {
                self.ev_light_turn_on(tag, 255);
                once(self);
            }
            16 => {
                self.ev_do_door(Some(line), tag, DR_CLOSE30);
                once(self);
            }
            17 => {
                self.ev_start_light_strobing(tag);
                once(self);
            }
            19 => {
                self.ev_do_floor(Some(line), tag, FL_LOWER);
                once(self);
            }
            22 => {
                self.ev_do_plat(line, PL_RAISETONEARESTANDCHANGE, 0);
                once(self);
            }
            25 => {
                self.ev_do_ceiling(line, CL_CRUSHANDRAISE);
                once(self);
            }
            30 => {
                self.ev_do_floor(Some(line), tag, FL_RAISETOTEXTURE);
                once(self);
            }
            35 => {
                self.ev_light_turn_on(tag, 35);
                once(self);
            }
            36 => {
                self.ev_do_floor(Some(line), tag, FL_TURBOLOWER);
                once(self);
            }
            37 => {
                self.ev_do_floor(Some(line), tag, FL_LOWERANDCHANGE);
                once(self);
            }
            38 => {
                self.ev_do_floor(Some(line), tag, FL_LOWERTOLOWEST);
                once(self);
            }
            39 => {
                self.ev_teleport(line, side, thing);
                once(self);
            }
            40 => {
                self.ev_do_ceiling(line, CL_RAISETOHIGHEST);
                self.ev_do_floor(Some(line), tag, FL_LOWERTOLOWEST);
                once(self);
            }
            44 => {
                self.ev_do_ceiling(line, CL_LOWERANDCRUSH);
                once(self);
            }
            52 => self.exit_level(),
            53 => {
                self.ev_do_plat(line, PL_PERPETUAL, 0);
                once(self);
            }
            54 => {
                self.ev_stop_plat(tag);
                once(self);
            }
            56 => {
                self.ev_do_floor(Some(line), tag, FL_RAISECRUSH);
                once(self);
            }
            57 => {
                self.ev_ceiling_crush_stop(tag);
                once(self);
            }
            58 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE24);
                once(self);
            }
            59 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE24ANDCHANGE);
                once(self);
            }
            104 => {
                self.ev_turn_tag_lights_off(tag);
                once(self);
            }
            108 => {
                self.ev_do_door(Some(line), tag, DR_BLAZERAISE);
                once(self);
            }
            109 => {
                self.ev_do_door(Some(line), tag, DR_BLAZEOPEN);
                once(self);
            }
            100 => {
                self.ev_build_stairs(tag, true);
                once(self);
            }
            110 => {
                self.ev_do_door(Some(line), tag, DR_BLAZECLOSE);
                once(self);
            }
            119 => {
                self.ev_do_floor(Some(line), tag, FL_RAISETONEAREST);
                once(self);
            }
            121 => {
                self.ev_do_plat(line, PL_BLAZEDWUS, 0);
                once(self);
            }
            124 => self.secret_exit_level(),
            125 => {
                if tplayer.is_none() {
                    self.ev_teleport(line, side, thing);
                    once(self);
                }
            }
            130 => {
                self.ev_do_floor(Some(line), tag, FL_RAISETURBO);
                once(self);
            }
            141 => {
                self.ev_do_ceiling(line, CL_SILENTCRUSH);
                once(self);
            }
            // repeatable
            72 => {
                self.ev_do_ceiling(line, CL_LOWERANDCRUSH);
            }
            73 => {
                self.ev_do_ceiling(line, CL_CRUSHANDRAISE);
            }
            74 => {
                self.ev_ceiling_crush_stop(tag);
            }
            75 => {
                self.ev_do_door(Some(line), tag, DR_CLOSE);
            }
            76 => {
                self.ev_do_door(Some(line), tag, DR_CLOSE30);
            }
            77 => {
                self.ev_do_ceiling(line, CL_FASTCRUSH);
            }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => {
                self.ev_do_floor(Some(line), tag, FL_LOWERTOLOWEST);
            }
            83 => {
                self.ev_do_floor(Some(line), tag, FL_LOWER);
            }
            84 => {
                self.ev_do_floor(Some(line), tag, FL_LOWERANDCHANGE);
            }
            86 => {
                self.ev_do_door(Some(line), tag, DR_OPEN);
            }
            87 => {
                self.ev_do_plat(line, PL_PERPETUAL, 0);
            }
            88 => {
                self.ev_do_plat(line, PL_DWUS, 0);
            }
            89 => self.ev_stop_plat(tag),
            90 => {
                self.ev_do_door(Some(line), tag, DR_NORMAL);
            }
            91 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE);
            }
            92 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE24);
            }
            93 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE24ANDCHANGE);
            }
            94 => {
                self.ev_do_floor(Some(line), tag, FL_RAISECRUSH);
            }
            95 => {
                self.ev_do_plat(line, PL_RAISETONEARESTANDCHANGE, 0);
            }
            96 => {
                self.ev_do_floor(Some(line), tag, FL_RAISETOTEXTURE);
            }
            97 => {
                self.ev_teleport(line, side, thing);
            }
            98 => {
                self.ev_do_floor(Some(line), tag, FL_TURBOLOWER);
            }
            105 => {
                self.ev_do_door(Some(line), tag, DR_BLAZERAISE);
            }
            106 => {
                self.ev_do_door(Some(line), tag, DR_BLAZEOPEN);
            }
            107 => {
                self.ev_do_door(Some(line), tag, DR_BLAZECLOSE);
            }
            120 => {
                self.ev_do_plat(line, PL_BLAZEDWUS, 0);
            }
            126 => {
                if tplayer.is_none() {
                    self.ev_teleport(line, side, thing);
                }
            }
            128 => {
                self.ev_do_floor(Some(line), tag, FL_RAISETONEAREST);
            }
            129 => {
                self.ev_do_floor(Some(line), tag, FL_RAISETURBO);
            }
            _ => {}
        }
    }

    pub fn shoot_special_line(&mut self, thing: MobjId, line: usize) {
        let special = self.level.lines[line].special;
        if self.mobjs[thing as usize].player.is_none() && special != 46 {
            return;
        }
        let tag = self.level.lines[line].tag;
        match special {
            24 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE);
                self.change_switch_texture(line, false);
            }
            46 => {
                self.ev_do_door(Some(line), tag, DR_OPEN);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, PL_RAISETONEARESTANDCHANGE, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, line: usize, side: i32) -> bool {
        let special = self.level.lines[line].special;
        if side != 0 {
            if special == 124 {
                return true;
            }
            return false;
        }
        if self.mobjs[thing as usize].player.is_none() {
            if self.level.lines[line].flags & ML_SECRET != 0 {
                return false;
            }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
            }
        }
        let tag = self.level.lines[line].tag;
        macro_rules! sw {
            ($e:expr, $rep:expr) => {
                if $e {
                    self.change_switch_texture(line, $rep);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(line), false),
            11 => {
                self.change_switch_texture(line, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(line, PL_RAISEANDCHANGE, 32), false),
            15 => sw!(self.ev_do_plat(line, PL_RAISEANDCHANGE, 24), false),
            18 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISETONEAREST), false),
            20 => sw!(self.ev_do_plat(line, PL_RAISETONEARESTANDCHANGE, 0), false),
            21 => sw!(self.ev_do_plat(line, PL_DWUS, 0), false),
            23 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWERTOLOWEST), false),
            29 => sw!(self.ev_do_door(Some(line), tag, DR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(line, CL_LOWERTOFLOOR), false),
            71 => sw!(self.ev_do_floor(Some(line), tag, FL_TURBOLOWER), false),
            49 => sw!(self.ev_do_ceiling(line, CL_CRUSHANDRAISE), false),
            50 => sw!(self.ev_do_door(Some(line), tag, DR_CLOSE), false),
            51 => {
                self.change_switch_texture(line, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISECRUSH), false),
            101 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE), false),
            102 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWER), false),
            103 => sw!(self.ev_do_door(Some(line), tag, DR_OPEN), false),
            111 => sw!(self.ev_do_door(Some(line), tag, DR_BLAZERAISE), false),
            112 => sw!(self.ev_do_door(Some(line), tag, DR_BLAZEOPEN), false),
            113 => sw!(self.ev_do_door(Some(line), tag, DR_BLAZECLOSE), false),
            122 => sw!(self.ev_do_plat(line, PL_BLAZEDWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISETURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, DR_BLAZEOPEN, thing), false),
            140 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE512), false),
            // repeatable
            42 => sw!(self.ev_do_door(Some(line), tag, DR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(line, CL_LOWERTOFLOOR), true),
            45 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWER), true),
            60 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWERTOLOWEST), true),
            61 => sw!(self.ev_do_door(Some(line), tag, DR_OPEN), true),
            62 => sw!(self.ev_do_plat(line, PL_DWUS, 1), true),
            63 => sw!(self.ev_do_door(Some(line), tag, DR_NORMAL), true),
            64 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE), true),
            66 => sw!(self.ev_do_plat(line, PL_RAISEANDCHANGE, 24), true),
            67 => sw!(self.ev_do_plat(line, PL_RAISEANDCHANGE, 32), true),
            65 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISECRUSH), true),
            68 => sw!(self.ev_do_plat(line, PL_RAISETONEARESTANDCHANGE, 0), true),
            69 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISETONEAREST), true),
            70 => sw!(self.ev_do_floor(Some(line), tag, FL_TURBOLOWER), true),
            114 => sw!(self.ev_do_door(Some(line), tag, DR_BLAZERAISE), true),
            115 => sw!(self.ev_do_door(Some(line), tag, DR_BLAZEOPEN), true),
            116 => sw!(self.ev_do_door(Some(line), tag, DR_BLAZECLOSE), true),
            123 => sw!(self.ev_do_plat(line, PL_BLAZEDWUS, 0), true),
            132 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISETURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, DR_BLAZEOPEN, thing), true),
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(line, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(line, true);
            }
            _ => {}
        }
        true
    }

    // ---------------- switches ----------------
    pub fn init_switch_list(&mut self) {
        let episode = match self.mode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        self.switchlist.clear();
        for (off, on, game) in SWITCHES.iter() {
            if *game <= episode {
                let a = self.gfx.texture_num(off.as_bytes());
                let b = self.gfx.texture_num(on.as_bytes());
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.numswitches = self.switchlist.len() / 2;
    }

    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.level.lines[line].special = 0;
        }
        let sn = self.level.lines[line].sidenum[0] as usize;
        let side = self.level.sides[sn];
        let texs = [side.toptexture, side.midtexture, side.bottomtexture];
        for i in 0..self.numswitches * 2 {
            for (w, &t) in texs.iter().enumerate() {
                if self.switchlist[i] == t {
                    // sound from the sector stored in the first button place
                    let org = match (self.buttonlist[0].used, self.buttonlist[0].soundorg) {
                        (true, Some(sec)) => SoundOrigin::Sector(sec),
                        _ => SoundOrigin::None,
                    };
                    self.start_sound(org, sfx::SWTCHN);
                    let newt = self.switchlist[i ^ 1];
                    match w {
                        0 => self.level.sides[sn].toptexture = newt,
                        1 => self.level.sides[sn].midtexture = newt,
                        _ => self.level.sides[sn].bottomtexture = newt,
                    }
                    if use_again {
                        let where_ = match w {
                            0 => 0,
                            1 => 1,
                            _ => 2,
                        };
                        self.start_button(line, where_, self.switchlist[i], 35);
                    }
                    return;
                }
            }
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for i in 0..16 {
            if self.buttonlist[i].used && self.buttonlist[i].line == line {
                return;
            }
        }
        for i in 0..16 {
            if !self.buttonlist[i].used {
                let fs = self.level.lines[line].frontsector;
                self.buttonlist[i] = Button { line, where_, btexture: texture, btimer: time, soundorg: Some(fs), used: true };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------------- per-tic ----------------
    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.mobjs[mo as usize].sector;
        if self.mobjs[mo as usize].z != self.level.sectors[sec].floorheight {
            return;
        }
        let special = self.level.sectors[sec].special;
        match special {
            5 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if self.leveltime & 0x1f == 0 {
                        self.damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.level.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[pn].health <= 10 {
                    self.exit_level();
                }
            }
            0 => {}
            _ => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }

    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        let lt = self.leveltime;
        for a in self.anims.clone() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture {
                    if (i as usize) < self.texturetranslation.len() {
                        self.texturetranslation[i as usize] = pic;
                    }
                } else if i >= 0 && (i as usize) < self.flattranslation.len() {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for &l in self.linespeciallist.clone().iter() {
            if self.level.lines[l].special == 48 {
                let sn = self.level.lines[l].sidenum[0] as usize;
                self.level.sides[sn].textureoffset = self.level.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].used && self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sn = self.level.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.level.sides[sn].toptexture = b.btexture,
                        1 => self.level.sides[sn].midtexture = b.btexture,
                        _ => self.level.sides[sn].bottomtexture = b.btexture,
                    }
                    self.start_sound(SoundOrigin::Button(i), sfx::SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for (istex, first, last, speed) in ANIMS.iter() {
            let (pic, base);
            if *istex {
                if self.gfx.check_texture(first.as_bytes()).is_none() {
                    continue;
                }
                pic = self.gfx.texture_num(last.as_bytes());
                base = self.gfx.texture_num(first.as_bytes());
            } else {
                if self.wad.check(first).is_none() {
                    continue;
                }
                pic = self.gfx.flat_num(&self.wad, last);
                base = self.gfx.flat_num(&self.wad, first);
            }
            let numpics = pic - base + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(AnimDef { istexture: *istex, picnum: pic, basepic: base, numpics, speed: *speed });
        }
        self.texturetranslation = (0..self.gfx.textures.len() as i32 + 1).collect();
        self.flattranslation = (0..self.gfx.numflats as i32 + 1).collect();
    }

    pub fn spawn_specials(&mut self) {
        // level timer
        self.level_timer = false;
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        }
        for i in 0..self.level.numsectors {
            let special = self.level.sectors[i].special;
            if special == 0 {
                continue;
            }
            match special {
                1 => self.spawn_light_flash(i),
                2 => self.spawn_strobe_flash(i, 15, false),
                3 => self.spawn_strobe_flash(i, 35, false),
                4 => {
                    self.spawn_strobe_flash(i, 15, false);
                    self.level.sectors[i].special = 4;
                }
                8 => self.spawn_glowing_light(i),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in30(i),
                12 => self.spawn_strobe_flash(i, 35, true),
                13 => self.spawn_strobe_flash(i, 15, true),
                14 => self.spawn_door_raise_in5(i),
                17 => {
                    if self.version != GameVersion::V1_2 {
                        self.spawn_fire_flicker(i);
                    }
                }
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.level.lines.len() {
            if self.level.lines[i].special == 48 {
                let limit = if self.version == GameVersion::V1_2 { 66 } else { 64 };
                if self.linespeciallist.len() >= limit {
                    crate::fatal("Too many scrolling wall linedefs! (Vanilla limit is 64)");
                }
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    pub fn side_of_line(&self, line: usize, x: Fixed, y: Fixed) -> i32 {
        point_on_line_side(&self.level, x, y, line)
    }
}
