// Sectors and specials (chapter 08).
use crate::fixed::*;
use crate::game::*;
use crate::tables::{mt, sfx};

pub const VDOORSPEED: i32 = 3 * FRACUNIT;
pub const VDOORFAST: i32 = 8 * FRACUNIT;
pub const VDOORWAIT: i32 = 110;
pub const FLOORSPEED: i32 = FRACUNIT;
pub const CEILSPEED: i32 = FRACUNIT;
pub const PLATSPEED: i32 = FRACUNIT;
pub const PLATWAIT: i32 = 105;
pub const FASTDARK: i32 = 20;
pub const SLOWDARK: i32 = 35;
pub const GLOWSPEED: i32 = 5;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MoveRes { Ok, Crushed, PastDest }

impl Game {
    // ---------- helpers ----------
    pub fn sector_line(&self, sec: usize, i: usize) -> usize { self.lvl.linebuffer[self.lvl.sectors[sec].lines_start + i] }

    pub fn get_next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lvl.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.lvl.sectors[sec].floorheight;
        for i in 0..self.lvl.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.lvl.sectors[o].floorheight < floor {
                    floor = self.lvl.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for i in 0..self.lvl.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.lvl.sectors[o].floorheight > floor {
                    floor = self.lvl.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut limit = currentheight;
        let mut list: Vec<Fixed> = Vec::new();
        for i in 0..self.lvl.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                let fh = self.lvl.sectors[o].floorheight;
                if fh > limit {
                    if list.len() == 22 {
                        crate::fatal("Sector with more than 22 adjoining sectors");
                    }
                    list.push(fh);
                    if list.len() == 22 {
                        limit = fh;
                    }
                }
            }
        }
        if list.is_empty() {
            if self.version == Version::V12 {
                return 0;
            }
            return currentheight;
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = MAXINT;
        for i in 0..self.lvl.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.lvl.sectors[o].ceilingheight < height {
                    height = self.lvl.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for i in 0..self.lvl.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.lvl.sectors[o].ceilingheight > height {
                    height = self.lvl.sectors[o].ceilingheight;
                }
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for i in 0..self.lvl.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.lvl.sectors[o].lightlevel < min {
                    min = self.lvl.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = start + 1;
        while (i as usize) < self.lvl.numsectors {
            if self.lvl.sectors[i as usize].tag == tag {
                return i;
            }
            i += 1;
        }
        -1
    }

    fn set_light(&mut self, sec: usize, v: i32) { self.lvl.sectors[sec].lightlevel = v as i16 as i32; }

    // ---------- moving planes ----------
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> MoveRes {
        let crunch = crush != 0;
        if floor_or_ceiling == 0 {
            let cur = self.lvl.sectors[sec].floorheight;
            match direction {
                -1 => {
                    if cur.wrapping_sub(speed) < dest {
                        self.lvl.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].floorheight = cur;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        self.lvl.sectors[sec].floorheight = cur.wrapping_sub(speed);
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].floorheight = cur;
                            self.change_sector(sec, crunch);
                            return MoveRes::Crushed;
                        }
                    }
                }
                1 => {
                    if cur.wrapping_add(speed) > dest {
                        self.lvl.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].floorheight = cur;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        self.lvl.sectors[sec].floorheight = cur.wrapping_add(speed);
                        if self.change_sector(sec, crunch) {
                            if crush == 1 {
                                return MoveRes::Crushed;
                            }
                            self.lvl.sectors[sec].floorheight = cur;
                            self.change_sector(sec, crunch);
                            return MoveRes::Crushed;
                        }
                    }
                }
                _ => {}
            }
        } else {
            let cur = self.lvl.sectors[sec].ceilingheight;
            match direction {
                -1 => {
                    if cur.wrapping_sub(speed) < dest {
                        self.lvl.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].ceilingheight = cur;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        self.lvl.sectors[sec].ceilingheight = cur.wrapping_sub(speed);
                        if self.change_sector(sec, crunch) {
                            if crush == 1 {
                                return MoveRes::Crushed;
                            }
                            self.lvl.sectors[sec].ceilingheight = cur;
                            self.change_sector(sec, crunch);
                            return MoveRes::Crushed;
                        }
                    }
                }
                1 => {
                    if cur.wrapping_add(speed) > dest {
                        self.lvl.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.lvl.sectors[sec].ceilingheight = cur;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    } else {
                        self.lvl.sectors[sec].ceilingheight = cur.wrapping_add(speed);
                        self.change_sector(sec, crunch);
                    }
                }
                _ => {}
            }
        }
        MoveRes::Ok
    }

    pub fn run_mover(&mut self, id: usize) {
        let kind = self.movers[id].kind.clone();
        match kind {
            MoverKind::Door(d) => self.t_vertical_door(id, d),
            MoverKind::Floor(f) => self.t_move_floor(id, f),
            MoverKind::Ceiling(c) => self.t_move_ceiling(id, c),
            MoverKind::Plat(p) => self.t_plat_raise(id, p),
            MoverKind::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.lvl.sectors[f.sector].lightlevel == f.maxlight {
                        self.set_light(f.sector, f.minlight);
                        f.count = (self.rng.p_random() & f.mintime) + 1;
                    } else {
                        self.set_light(f.sector, f.maxlight);
                        f.count = (self.rng.p_random() & f.maxtime) + 1;
                    }
                }
                self.movers[id].kind = MoverKind::Flash(f);
            }
            MoverKind::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.lvl.sectors[f.sector].lightlevel == f.minlight {
                        self.set_light(f.sector, f.maxlight);
                        f.count = f.brighttime;
                    } else {
                        self.set_light(f.sector, f.minlight);
                        f.count = f.darktime;
                    }
                }
                self.movers[id].kind = MoverKind::Strobe(f);
            }
            MoverKind::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.rng.p_random() & 3) * 16;
                    if self.lvl.sectors[f.sector].lightlevel - amount < f.minlight {
                        self.set_light(f.sector, f.minlight);
                    } else {
                        self.set_light(f.sector, f.maxlight - amount);
                    }
                    f.count = 4;
                }
                self.movers[id].kind = MoverKind::Fire(f);
            }
            MoverKind::Glow(mut g) => {
                let s = g.sector;
                match g.direction {
                    -1 => {
                        let v = self.lvl.sectors[s].lightlevel - GLOWSPEED;
                        self.set_light(s, v);
                        if self.lvl.sectors[s].lightlevel <= g.minlight {
                            let v = self.lvl.sectors[s].lightlevel + GLOWSPEED;
                            self.set_light(s, v);
                            g.direction = 1;
                        }
                    }
                    1 => {
                        let v = self.lvl.sectors[s].lightlevel + GLOWSPEED;
                        self.set_light(s, v);
                        if self.lvl.sectors[s].lightlevel >= g.maxlight {
                            let v = self.lvl.sectors[s].lightlevel - GLOWSPEED;
                            self.set_light(s, v);
                            g.direction = -1;
                        }
                    }
                    _ => {}
                }
                self.movers[id].kind = MoverKind::Glow(g);
            }
        }
    }

    fn end_mover(&mut self, id: usize, sec: usize) {
        self.lvl.sectors[sec].specialdata = None;
        self.remove_mover(id);
    }

    // ---------- doors ----------
    fn t_vertical_door(&mut self, id: usize, mut d: Door) {
        let sec = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        5 => {
                            d.direction = -1;
                            self.sound_sector(sec, sfx::BDCLS);
                        }
                        0 => {
                            d.direction = -1;
                            self.sound_sector(sec, sfx::DORCLS);
                        }
                        1 => {
                            d.direction = 1;
                            self.sound_sector(sec, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == 4 {
                    d.direction = 1;
                    d.type_ = 0;
                    self.sound_sector(sec, sfx::DOROPN);
                }
            }
            -1 => {
                let fh = self.lvl.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, 1, d.direction);
                if res == MoveRes::PastDest {
                    match d.type_ {
                        5 | 7 => {
                            self.end_mover(id, sec);
                            self.sound_sector(sec, sfx::BDCLS);
                            return;
                        }
                        0 | 2 => {
                            self.end_mover(id, sec);
                            return;
                        }
                        1 => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    match d.type_ {
                        7 | 2 => {}
                        _ => {
                            d.direction = 1;
                            self.sound_sector(sec, sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, 1, d.direction);
                if res == MoveRes::PastDest {
                    match d.type_ {
                        5 | 0 => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        1 | 6 | 3 => {
                            self.end_mover(id, sec);
                            return;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if !self.movers[id].removed {
            // the mover might have been changed by a nested use (direct door) - keep fields set by us
            if let MoverKind::Door(cur) = &self.movers[id].kind {
                let _ = cur;
            }
            self.movers[id].kind = MoverKind::Door(d);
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
            if self.lvl.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { type_, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ch = self.lvl.sectors[sec].ceilingheight;
            match type_ {
                7 => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORFAST;
                }
                2 => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                }
                1 => {
                    d.topheight = ch;
                    d.direction = -1;
                }
                5 | 6 => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORFAST;
                }
                _ => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                }
            }
            let top = d.topheight;
            let id = self.add_mover(MoverKind::Door(d));
            self.lvl.sectors[sec].specialdata = Some(id);
            match type_ {
                7 => self.sound_sector(sec, sfx::BDCLS),
                1 | 2 => self.sound_sector(sec, sfx::DORCLS),
                5 | 6 => {
                    if top != ch {
                        self.sound_sector(sec, sfx::BDOPN)
                    }
                }
                _ => {
                    if top != ch {
                        self.sound_sector(sec, sfx::DOROPN)
                    }
                }
            }
        }
        rtn
    }

    fn has_key(&self, p: usize, card: usize, skull: usize) -> bool { self.players[p].cards[card] || self.players[p].cards[skull] }

    fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: MobjId) -> bool {
        let Some(p) = self.mobjs[thing].player else { return false };
        let special = self.lvl.lines[line].special;
        let need = match special {
            99 | 133 => Some((0, 3, "need blue key for switch")),
            134 | 135 => Some((2, 5, "need red key for switch")),
            136 | 137 => Some((1, 4, "need yellow key for switch")),
            _ => None,
        };
        if let Some((c, s, msg)) = need {
            if !self.has_key(p, c, s) {
                self.players[p].message = Some(self.text(msg));
                self.start_sound(SoundOrigin::None, sfx::OOF);
                return false;
            }
        }
        let tag = self.lvl.lines[line].tag;
        self.ev_do_door_tag(tag, type_)
    }

    fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.lvl.lines[line].special;
        let player = self.mobjs[thing].player;
        let need = match special {
            26 | 32 => Some((0, 3, "need blue key for door")),
            27 | 34 => Some((1, 4, "need yellow key for door")),
            28 | 33 => Some((2, 5, "need red key for door")),
            _ => None,
        };
        if let Some((c, s, msg)) = need {
            let Some(p) = player else { return };
            if !self.has_key(p, c, s) {
                self.players[p].message = Some(self.text(msg));
                self.start_sound(SoundOrigin::None, sfx::OOF);
                return;
            }
        }
        let sn = self.lvl.lines[line].sidenum[1];
        if sn == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.lvl.sides[sn as usize].sector;
        if let Some(md) = self.lvl.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let isplayer = player.is_some();
                let field: &mut i32 = match &mut self.movers[md].kind {
                    MoverKind::Door(d) => &mut d.direction,
                    MoverKind::Plat(p) => &mut p.wait,
                    MoverKind::Ceiling(c) => &mut c.speed,
                    MoverKind::Floor(f) => &mut f.newspecial,
                    _ => return,
                };
                if *field == -1 {
                    *field = 1;
                } else if isplayer {
                    *field = -1;
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sound_sector(sec, sfx::BDOPN),
            _ => self.sound_sector(sec, sfx::DOROPN),
        }
        let mut d = Door { type_: 0, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.type_ = 0,
            31 | 32 | 33 | 34 => {
                d.type_ = 3;
                self.lvl.lines[line].special = 0;
            }
            117 => {
                d.type_ = 5;
                d.speed = VDOORFAST;
            }
            118 => {
                d.type_ = 6;
                self.lvl.lines[line].special = 0;
                d.speed = VDOORFAST;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_mover(MoverKind::Door(d));
        self.lvl.sectors[sec].specialdata = Some(id);
    }

    // ---------- floors ----------
    fn t_move_floor(&mut self, id: usize, f: Floor) {
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.sound_sector(sec, sfx::STNMOV);
        }
        if res == MoveRes::PastDest {
            // re-read the fields: a direct door use may have changed the new special
            let f2 = match &self.movers[id].kind {
                MoverKind::Floor(x) => x.clone(),
                _ => f.clone(),
            };
            self.lvl.sectors[sec].specialdata = None;
            if f2.direction == 1 {
                if f2.type_ == 11 {
                    self.lvl.sectors[sec].special = f2.newspecial;
                    self.lvl.sectors[sec].floorpic = f2.texture;
                }
            } else if f2.direction == -1 && f2.type_ == 6 {
                self.lvl.sectors[sec].special = f2.newspecial;
                self.lvl.sectors[sec].floorpic = f2.texture;
            }
            self.remove_mover(id);
            if self.version != Version::V12 {
                self.sound_sector(sec, sfx::PSTOP);
            }
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, type_: i32) -> bool { self.ev_do_floor_impl(tag, None, type_) }

    fn ev_do_floor_impl(&mut self, tag: i32, line: Option<usize>, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.lvl.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.lvl.sectors[sec].floorheight;
            let mut f = Floor { type_, crush: 0, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match type_ {
                0 => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                }
                1 => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                }
                2 => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if self.version == Version::V12 || f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                3 | 9 => {
                    if type_ == 9 {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > self.lvl.sectors[sec].ceilingheight {
                        f.floordestheight = self.lvl.sectors[sec].ceilingheight;
                    }
                    if type_ == 9 {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                10 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(sec, fh);
                }
                4 => {
                    f.direction = 1;
                    f.floordestheight = self.find_next_highest_floor(sec, fh);
                }
                7 => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                }
                12 => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(512 * FRACUNIT);
                }
                8 => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.lvl.lines[l].frontsector;
                        self.lvl.sectors[sec].floorpic = self.lvl.sectors[fs].floorpic;
                        self.lvl.sectors[sec].special = self.lvl.sectors[fs].special;
                    }
                }
                5 => {
                    let mut minsize = MAXINT;
                    f.direction = 1;
                    for i in 0..self.lvl.sectors[sec].linecount {
                        let li = self.sector_line(sec, i);
                        let l = self.lvl.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for s in 0..2 {
                                let sn = l.sidenum[s];
                                if sn < 0 {
                                    continue;
                                }
                                let bt = self.lvl.sides[sn as usize].bottomtexture;
                                if bt >= 0 {
                                    let h = self.texture_heights[bt as usize];
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                6 => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = self.lvl.sectors[sec].floorpic;
                    let base = self.lvl.sectors[sec].lines_start;
                    let mut limit = self.lvl.sectors[sec].linecount;
                    let mut i = 0;
                    if self.version == Version::V12 {
                        for k in 0..self.lvl.sectors[sec].linecount {
                            let li = self.sector_line(sec, k);
                            let l = self.lvl.lines[li];
                            if l.flags & ML_TWOSIDED != 0 && l.sidenum[1] >= 0 {
                                let s0 = self.lvl.sides[l.sidenum[0] as usize].sector;
                                let other = if s0 == sec { self.lvl.sides[l.sidenum[1] as usize].sector } else { s0 };
                                f.texture = self.lvl.sectors[other].floorpic;
                                f.newspecial = self.lvl.sectors[other].special;
                                break;
                            }
                        }
                    }
                    while i < limit && self.version != Version::V12 {
                        if base + i >= self.lvl.linebuffer.len() {
                            break;
                        }
                        let li = self.lvl.linebuffer[base + i];
                        let l = self.lvl.lines[li];
                        if l.flags & ML_TWOSIDED != 0 && l.sidenum[1] >= 0 {
                            let s0 = self.lvl.sides[l.sidenum[0] as usize].sector;
                            let other = if s0 == sec { self.lvl.sides[l.sidenum[1] as usize].sector } else { s0 };
                            limit = self.lvl.sectors[other].linecount;
                            if self.lvl.sectors[other].floorheight == f.floordestheight {
                                f.texture = self.lvl.sectors[other].floorpic;
                                f.newspecial = self.lvl.sectors[other].special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Floor(f));
            self.lvl.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    fn ev_build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.lvl.lines[line].tag;
        let mut secnum: i32 = -1;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.lvl.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.lvl.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = Floor { type_: 0, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let id = self.add_mover(MoverKind::Floor(f));
            self.lvl.sectors[sec].specialdata = Some(id);
            let texture = self.lvl.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.lvl.sectors[sec].linecount {
                    let li = self.sector_line(sec, i);
                    let l = self.lvl.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != secnum as usize {
                        continue;
                    }
                    let Some(tsec) = l.backsector else { continue };
                    if self.lvl.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.lvl.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = Floor { type_: 0, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let id = self.add_mover(MoverKind::Floor(f));
                    self.lvl.sectors[sec].specialdata = Some(id);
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
        let tag = self.lvl.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.lvl.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            if self.lvl.sectors[s1].linecount == 0 {
                break;
            }
            let Some(s2) = self.get_next_sector(self.sector_line(s1, 0), s1) else { break };
            for i in 0..self.lvl.sectors[s2].linecount {
                let li = self.sector_line(s2, i);
                let s3 = self.lvl.lines[li].backsector;
                if s3 == Some(s1) {
                    continue;
                }
                let (h, pic) = match s3 {
                    None => (0, 22),
                    Some(s3) => (self.lvl.sectors[s3].floorheight, self.lvl.sectors[s3].floorpic),
                };
                let f = Floor { type_: 11, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: h, speed: FLOORSPEED / 2 };
                let id = self.add_mover(MoverKind::Floor(f));
                self.lvl.sectors[s2].specialdata = Some(id);
                let f = Floor { type_: 0, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: h, speed: FLOORSPEED / 2 };
                let id = self.add_mover(MoverKind::Floor(f));
                self.lvl.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---------- ceilings ----------
    fn t_move_ceiling(&mut self, id: usize, mut c: Ceiling) {
        let sec = c.sector;
        match c.direction {
            0 => return,
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != 5 {
                    self.sound_sector(sec, sfx::STNMOV);
                }
                if res == MoveRes::PastDest {
                    match c.type_ {
                        1 => {
                            self.remove_active_ceiling(id);
                            return;
                        }
                        5 => {
                            self.sound_sector(sec, sfx::PSTOP);
                            c.direction = -1;
                        }
                        3 | 4 => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != 5 {
                    self.sound_sector(sec, sfx::STNMOV);
                }
                if res == MoveRes::PastDest {
                    match c.type_ {
                        5 => {
                            self.sound_sector(sec, sfx::PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        3 => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        4 => c.direction = 1,
                        2 | 0 => {
                            self.remove_active_ceiling(id);
                            return;
                        }
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    if matches!(c.type_, 5 | 3 | 2) {
                        c.speed = CEILSPEED / 8;
                    }
                }
            }
            _ => {}
        }
        if !self.movers[id].removed {
            self.movers[id].kind = MoverKind::Ceiling(c);
        }
    }

    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] == Some(id) {
                let sec = if let MoverKind::Ceiling(c) = &self.movers[id].kind { c.sector } else { 0 };
                self.lvl.sectors[sec].specialdata = None;
                self.remove_mover(id);
                self.activeceilings[i] = None;
                break;
            }
        }
    }

    fn ev_do_ceiling(&mut self, line: usize, type_: i32) -> bool {
        let tag = self.lvl.lines[line].tag;
        if matches!(type_, 3 | 4 | 5) {
            for i in 0..MAXCEILINGS {
                if let Some(id) = self.activeceilings[i] {
                    if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
                        if c.tag == tag && c.direction == 0 {
                            c.direction = c.olddirection;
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
            if self.lvl.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = &self.lvl.sectors[sec];
            let mut c = Ceiling { type_, sector: sec, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: s.tag, olddirection: 0, listed: false };
            match type_ {
                4 => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                3 | 5 => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                }
                2 => {
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                }
                0 => {
                    c.bottomheight = s.floorheight;
                    c.direction = -1;
                }
                1 => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                }
                _ => {}
            }
            let id = self.add_mover(MoverKind::Ceiling(c));
            self.lvl.sectors[sec].specialdata = Some(id);
            for i in 0..MAXCEILINGS {
                if self.activeceilings[i].is_none() {
                    self.activeceilings[i] = Some(id);
                    if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
                        c.listed = true;
                    }
                    break;
                }
            }
        }
        rtn
    }

    fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.lvl.lines[line].tag;
        let mut rtn = false;
        for i in 0..MAXCEILINGS {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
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

    // ---------- lifts ----------
    fn t_plat_raise(&mut self, id: usize, mut p: Plat) {
        let sec = p.sector;
        match p.status {
            0 => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, 0, 1);
                if (p.type_ == 2 || p.type_ == 3) && self.leveltime & 7 == 0 {
                    self.sound_sector(sec, sfx::STNMOV);
                }
                if res == MoveRes::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.sound_sector(sec, sfx::PSTART);
                } else if res == MoveRes::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.sound_sector(sec, sfx::PSTOP);
                    let ends = if self.version == Version::V12 { matches!(p.type_, 1 | 2 | 4) } else { matches!(p.type_, 1 | 2 | 3 | 4) };
                    if ends {
                        self.remove_active_plat(id);
                        return;
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, p.speed, p.low, 0, 0, -1);
                if res == MoveRes::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.sound_sector(sec, sfx::PSTOP);
                }
            }
            2 => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.lvl.sectors[sec].floorheight == p.low { 0 } else { 1 };
                    self.sound_sector(sec, sfx::PSTART);
                }
            }
            _ => return,
        }
        if !self.movers[id].removed {
            self.movers[id].kind = MoverKind::Plat(p);
        }
    }

    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i] == Some(id) {
                let sec = if let MoverKind::Plat(p) = &self.movers[id].kind { p.sector } else { 0 };
                self.lvl.sectors[sec].specialdata = None;
                self.remove_mover(id);
                self.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    pub fn add_active_plat(&mut self, id: usize) {
        for i in 0..MAXPLATS {
            if self.activeplats[i].is_none() {
                self.activeplats[i] = Some(id);
                return;
            }
        }
        crate::fatal("P_AddActivePlat: no more plats!");
    }

    fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.lvl.lines[line].tag;
        if type_ == 0 {
            for i in 0..MAXPLATS {
                if let Some(id) = self.activeplats[i] {
                    if let MoverKind::Plat(p) = &mut self.movers[id].kind {
                        if p.tag == tag && p.status == 3 {
                            p.status = p.oldstatus;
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
            if self.lvl.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.lvl.sectors[sec].floorheight;
            let mut p = Plat { sector: sec, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, type_ };
            let front = self.lvl.sides[self.lvl.lines[line].sidenum[0] as usize].sector;
            let snd;
            match type_ {
                3 => {
                    p.speed = PLATSPEED / 2;
                    self.lvl.sectors[sec].floorpic = self.lvl.sectors[front].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = 0;
                    self.lvl.sectors[sec].special = 0;
                    snd = sfx::STNMOV;
                }
                2 => {
                    p.speed = PLATSPEED / 2;
                    self.lvl.sectors[sec].floorpic = self.lvl.sectors[front].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = 0;
                    snd = sfx::STNMOV;
                }
                1 | 4 => {
                    p.speed = if type_ == 1 { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = PLATWAIT;
                    p.status = 1;
                    snd = sfx::PSTART;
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
                    p.wait = PLATWAIT;
                    p.status = self.rng.p_random() & 1;
                    snd = sfx::PSTART;
                }
            }
            let id = self.add_mover(MoverKind::Plat(p));
            self.lvl.sectors[sec].specialdata = Some(id);
            self.sound_sector(sec, snd);
            self.add_active_plat(id);
        }
        rtn
    }

    fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.lvl.lines[line].tag;
        for i in 0..MAXPLATS {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = &mut self.movers[id].kind {
                    if p.status != 3 && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = 3;
                    }
                }
            }
        }
    }

    // ---------- lights ----------
    fn spawn_light_flash(&mut self, sec: usize) {
        self.lvl.sectors[sec].special = 0;
        let maxlight = self.lvl.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.rng.p_random() & 64) + 1;
        self.add_mover(MoverKind::Flash(LightFlash { sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }

    fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let maxlight = self.lvl.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.lvl.sectors[sec].special = 0;
        let count = if !in_sync { (self.rng.p_random() & 7) + 1 } else { 1 };
        self.add_mover(MoverKind::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime, brighttime: 5 }));
    }

    fn spawn_fire_flicker(&mut self, sec: usize) {
        self.lvl.sectors[sec].special = 0;
        let maxlight = self.lvl.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.add_mover(MoverKind::Fire(FireFlicker { sector: sec, count: 4, maxlight, minlight }));
    }

    fn spawn_glowing_light(&mut self, sec: usize) {
        let maxlight = self.lvl.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.add_mover(MoverKind::Glow(Glow { sector: sec, minlight, maxlight, direction: -1 }));
        self.lvl.sectors[sec].special = 0;
    }

    fn ev_start_light_strobing(&mut self, line: usize) {
        let tag = self.lvl.lines[line].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as usize;
            if self.lvl.sectors[sec].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(sec, SLOWDARK, false);
        }
    }

    fn ev_turn_tag_lights_off(&mut self, line: usize) {
        let tag = self.lvl.lines[line].tag;
        for s in 0..self.lvl.numsectors {
            if self.lvl.sectors[s].tag == tag {
                let mut min = self.lvl.sectors[s].lightlevel;
                for i in 0..self.lvl.sectors[s].linecount {
                    if let Some(t) = self.get_next_sector(self.sector_line(s, i), s) {
                        if self.lvl.sectors[t].lightlevel < min {
                            min = self.lvl.sectors[t].lightlevel;
                        }
                    }
                }
                self.set_light(s, min);
            }
        }
    }

    fn ev_light_turn_on(&mut self, line: usize, mut bright: i32) {
        let tag = self.lvl.lines[line].tag;
        for s in 0..self.lvl.numsectors {
            if self.lvl.sectors[s].tag == tag {
                if bright == 0 {
                    for i in 0..self.lvl.sectors[s].linecount {
                        if let Some(t) = self.get_next_sector(self.sector_line(s, i), s) {
                            if self.lvl.sectors[t].lightlevel > bright {
                                bright = self.lvl.sectors[t].lightlevel;
                            }
                        }
                    }
                }
                self.set_light(s, bright);
            }
        }
    }

    // ---------- teleport ----------
    fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lvl.lines[line].tag;
        for i in 0..self.lvl.numsectors {
            if self.lvl.sectors[i].tag != tag {
                continue;
            }
            for ti in 0..self.thinkers.len() {
                let Thinker::Mobj(m) = self.thinkers[ti] else { continue };
                if self.mobjs[m].type_ != mt::TELEPORT_DESTINATION {
                    continue;
                }
                if self.mobj_sector(m) != i {
                    continue;
                }
                let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
                let (mx, my, ma) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                if self.version != Version::Final {
                    self.mobjs[thing].z = self.mobjs[thing].floorz;
                }
                if let Some(p) = self.mobjs[thing].player {
                    self.players[p].viewz = self.mobjs[thing].z.wrapping_add(self.players[p].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let an = fine(ma);
                let tz = self.mobjs[thing].z;
                let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), tz, mt::TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                if self.mobjs[thing].player.is_some() {
                    self.mobjs[thing].reactiontime = 18;
                }
                let t = &mut self.mobjs[thing];
                t.angle = ma;
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------- switches ----------
    fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.lvl.lines[line].special = 0;
        }
        let sd = self.lvl.lines[line].sidenum[0] as usize;
        let s = self.lvl.sides[sd];
        let origin = match self.buttonlist[0].soundorg {
            Some(sec) => SoundOrigin::Sector(sec),
            None => SoundOrigin::None,
        };
        for i in 0..self.switchlist.len() {
            let tex = self.switchlist[i];
            let where_ = if tex == s.toptexture {
                0
            } else if tex == s.midtexture {
                1
            } else if tex == s.bottomtexture {
                2
            } else {
                continue;
            };
            self.start_sound(origin, sfx::SWTCHN);
            let other = self.switchlist[i ^ 1];
            match where_ {
                0 => self.lvl.sides[sd].toptexture = other,
                1 => self.lvl.sides[sd].midtexture = other,
                _ => self.lvl.sides[sd].bottomtexture = other,
            }
            if use_again {
                self.start_button(line, where_, tex, BUTTONTIME);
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
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer == 0 {
                let fs = self.lvl.lines[line].frontsector;
                self.buttonlist[i] = Button { line, where_, btexture: texture, btimer: time, soundorg: Some(fs), used: true };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------- line specials ----------
    pub fn cross_special_line(&mut self, line: usize, side: i32, thing: MobjId) {
        let special = self.lvl.lines[line].special;
        let isplayer = self.mobjs[thing].player.is_some();
        if self.version == Version::V12 {
            if special > 98 && special != 104 {
                return;
            }
        } else if !isplayer {
            let t = self.mobjs[thing].type_;
            if matches!(t, mt::ROCKET | mt::PLASMA_SHOT | mt::BFG_SHOT | mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT) {
                return;
            }
        }
        if !isplayer && !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
            return;
        }
        let tag = self.lvl.lines[line].tag;
        let mut once = |g: &mut Game| g.lvl.lines[line].special = 0;
        match special {
            2 => {
                self.ev_do_door_tag(tag, 3);
                once(self);
            }
            3 => {
                self.ev_do_door_tag(tag, 2);
                once(self);
            }
            4 => {
                self.ev_do_door_tag(tag, 0);
                once(self);
            }
            5 => {
                self.ev_do_floor_impl(tag, Some(line), 3);
                once(self);
            }
            6 => {
                self.ev_do_ceiling(line, 4);
                once(self);
            }
            8 => {
                self.ev_build_stairs(line, false);
                once(self);
            }
            10 => {
                self.ev_do_plat(line, 1, 0);
                once(self);
            }
            12 => {
                self.ev_light_turn_on(line, 0);
                once(self);
            }
            13 => {
                self.ev_light_turn_on(line, 255);
                once(self);
            }
            16 => {
                self.ev_do_door_tag(tag, 1);
                once(self);
            }
            17 => {
                self.ev_start_light_strobing(line);
                once(self);
            }
            19 => {
                self.ev_do_floor_impl(tag, Some(line), 0);
                once(self);
            }
            22 => {
                self.ev_do_plat(line, 3, 0);
                once(self);
            }
            25 => {
                self.ev_do_ceiling(line, 3);
                once(self);
            }
            30 => {
                self.ev_do_floor_impl(tag, Some(line), 5);
                once(self);
            }
            35 => {
                self.ev_light_turn_on(line, 35);
                once(self);
            }
            36 => {
                self.ev_do_floor_impl(tag, Some(line), 2);
                once(self);
            }
            37 => {
                self.ev_do_floor_impl(tag, Some(line), 6);
                once(self);
            }
            38 => {
                self.ev_do_floor_impl(tag, Some(line), 1);
                once(self);
            }
            39 => {
                self.ev_teleport(line, side, thing);
                once(self);
            }
            40 => {
                self.ev_do_ceiling(line, 1);
                self.ev_do_floor_impl(tag, Some(line), 1);
                once(self);
            }
            44 => {
                self.ev_do_ceiling(line, 2);
                once(self);
            }
            52 => self.exit_level(),
            53 => {
                self.ev_do_plat(line, 0, 0);
                once(self);
            }
            54 => {
                self.ev_stop_plat(line);
                once(self);
            }
            56 => {
                self.ev_do_floor_impl(tag, Some(line), 9);
                once(self);
            }
            57 => {
                self.ev_ceiling_crush_stop(line);
                once(self);
            }
            58 => {
                self.ev_do_floor_impl(tag, Some(line), 7);
                once(self);
            }
            59 => {
                self.ev_do_floor_impl(tag, Some(line), 8);
                once(self);
            }
            100 => {
                self.ev_build_stairs(line, true);
                once(self);
            }
            104 => {
                self.ev_turn_tag_lights_off(line);
                once(self);
            }
            108 => {
                self.ev_do_door_tag(tag, 5);
                once(self);
            }
            109 => {
                self.ev_do_door_tag(tag, 6);
                once(self);
            }
            110 => {
                self.ev_do_door_tag(tag, 7);
                once(self);
            }
            119 => {
                self.ev_do_floor_impl(tag, Some(line), 4);
                once(self);
            }
            121 => {
                self.ev_do_plat(line, 4, 0);
                once(self);
            }
            124 => self.secret_exit_level(),
            125 => {
                if !isplayer {
                    self.ev_teleport(line, side, thing);
                    once(self);
                }
            }
            126 => {
                if !isplayer {
                    self.ev_teleport(line, side, thing);
                }
            }
            130 => {
                self.ev_do_floor_impl(tag, Some(line), 10);
                once(self);
            }
            141 => {
                self.ev_do_ceiling(line, 5);
                once(self);
            }
            // repeatable
            72 => {
                self.ev_do_ceiling(line, 2);
            }
            73 => {
                self.ev_do_ceiling(line, 3);
            }
            74 => {
                self.ev_ceiling_crush_stop(line);
            }
            75 => {
                self.ev_do_door_tag(tag, 2);
            }
            76 => {
                self.ev_do_door_tag(tag, 1);
            }
            77 => {
                self.ev_do_ceiling(line, 4);
            }
            79 => self.ev_light_turn_on(line, 35),
            80 => self.ev_light_turn_on(line, 0),
            81 => self.ev_light_turn_on(line, 255),
            82 => {
                self.ev_do_floor_impl(tag, Some(line), 1);
            }
            83 => {
                self.ev_do_floor_impl(tag, Some(line), 0);
            }
            84 => {
                self.ev_do_floor_impl(tag, Some(line), 6);
            }
            86 => {
                self.ev_do_door_tag(tag, 3);
            }
            87 => {
                self.ev_do_plat(line, 0, 0);
            }
            88 => {
                self.ev_do_plat(line, 1, 0);
            }
            89 => self.ev_stop_plat(line),
            90 => {
                self.ev_do_door_tag(tag, 0);
            }
            91 => {
                self.ev_do_floor_impl(tag, Some(line), 3);
            }
            92 => {
                self.ev_do_floor_impl(tag, Some(line), 7);
            }
            93 => {
                self.ev_do_floor_impl(tag, Some(line), 8);
            }
            94 => {
                self.ev_do_floor_impl(tag, Some(line), 9);
            }
            95 => {
                self.ev_do_plat(line, 3, 0);
            }
            96 => {
                self.ev_do_floor_impl(tag, Some(line), 5);
            }
            97 => {
                self.ev_teleport(line, side, thing);
            }
            98 => {
                self.ev_do_floor_impl(tag, Some(line), 2);
            }
            105 => {
                self.ev_do_door_tag(tag, 5);
            }
            106 => {
                self.ev_do_door_tag(tag, 6);
            }
            107 => {
                self.ev_do_door_tag(tag, 7);
            }
            120 => {
                self.ev_do_plat(line, 4, 0);
            }
            128 => {
                self.ev_do_floor_impl(tag, Some(line), 4);
            }
            129 => {
                self.ev_do_floor_impl(tag, Some(line), 10);
            }
            _ => {}
        }
    }

    pub fn shoot_special_line(&mut self, thing: MobjId, line: usize) {
        let special = self.lvl.lines[line].special;
        if self.mobjs[thing].player.is_none() && special != 46 {
            return;
        }
        let tag = self.lvl.lines[line].tag;
        match special {
            24 => {
                self.ev_do_floor_impl(tag, Some(line), 3);
                self.change_switch_texture(line, false);
            }
            46 => {
                self.ev_do_door_tag(tag, 3);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, 3, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, line: usize, side: i32) -> bool {
        let special = self.lvl.lines[line].special;
        if side != 0 {
            return special == 124;
        }
        if self.mobjs[thing].player.is_none() {
            if self.lvl.lines[line].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        let tag = self.lvl.lines[line].tag;
        macro_rules! sw {
            ($cond:expr, $again:expr) => {
                if $cond {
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
            14 => sw!(self.ev_do_plat(line, 2, 32), false),
            15 => sw!(self.ev_do_plat(line, 2, 24), false),
            18 => sw!(self.ev_do_floor_impl(tag, Some(line), 4), false),
            20 => sw!(self.ev_do_plat(line, 3, 0), false),
            21 => sw!(self.ev_do_plat(line, 1, 0), false),
            23 => sw!(self.ev_do_floor_impl(tag, Some(line), 1), false),
            29 => sw!(self.ev_do_door_tag(tag, 0), false),
            41 => sw!(self.ev_do_ceiling(line, 0), false),
            71 => sw!(self.ev_do_floor_impl(tag, Some(line), 2), false),
            49 => sw!(self.ev_do_ceiling(line, 3), false),
            50 => sw!(self.ev_do_door_tag(tag, 2), false),
            51 => {
                self.change_switch_texture(line, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor_impl(tag, Some(line), 9), false),
            101 => sw!(self.ev_do_floor_impl(tag, Some(line), 3), false),
            102 => sw!(self.ev_do_floor_impl(tag, Some(line), 0), false),
            103 => sw!(self.ev_do_door_tag(tag, 3), false),
            111 => sw!(self.ev_do_door_tag(tag, 5), false),
            112 => sw!(self.ev_do_door_tag(tag, 6), false),
            113 => sw!(self.ev_do_door_tag(tag, 7), false),
            122 => sw!(self.ev_do_plat(line, 4, 0), false),
            127 => sw!(self.ev_build_stairs(line, true), false),
            131 => sw!(self.ev_do_floor_impl(tag, Some(line), 10), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, 6, thing), false),
            140 => sw!(self.ev_do_floor_impl(tag, Some(line), 12), false),
            42 => sw!(self.ev_do_door_tag(tag, 2), true),
            43 => sw!(self.ev_do_ceiling(line, 0), true),
            45 => sw!(self.ev_do_floor_impl(tag, Some(line), 0), true),
            60 => sw!(self.ev_do_floor_impl(tag, Some(line), 1), true),
            61 => sw!(self.ev_do_door_tag(tag, 3), true),
            62 => sw!(self.ev_do_plat(line, 1, 1), true),
            63 => sw!(self.ev_do_door_tag(tag, 0), true),
            64 => sw!(self.ev_do_floor_impl(tag, Some(line), 3), true),
            66 => sw!(self.ev_do_plat(line, 2, 24), true),
            67 => sw!(self.ev_do_plat(line, 2, 32), true),
            65 => sw!(self.ev_do_floor_impl(tag, Some(line), 9), true),
            68 => sw!(self.ev_do_plat(line, 3, 0), true),
            69 => sw!(self.ev_do_floor_impl(tag, Some(line), 4), true),
            70 => sw!(self.ev_do_floor_impl(tag, Some(line), 2), true),
            114 => sw!(self.ev_do_door_tag(tag, 5), true),
            115 => sw!(self.ev_do_door_tag(tag, 6), true),
            116 => sw!(self.ev_do_door_tag(tag, 7), true),
            123 => sw!(self.ev_do_plat(line, 4, 0), true),
            132 => sw!(self.ev_do_floor_impl(tag, Some(line), 10), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, 6, thing), true),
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

    /// P_PlayerInSpecialSector
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.mobj_sector(mo);
        if self.mobjs[mo].z != self.lvl.sectors[sec].floorheight {
            return;
        }
        let tick = if crate::vanilla() { self.leveltime & 31 == 0 } else { self.leveltime % 24 == 0 };
        match self.lvl.sectors[sec].special {
            5 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && tick {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && tick {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if (self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p_random() < 5) && tick {
                    self.damage_mobj(mo, None, None, 20);
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.lvl.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if tick {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            0 => {}
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    /// End of tic: level timer, animations, scrolling walls, buttons.
    pub fn update_specials(&mut self) {
        if self.levelTimer {
            self.levelTimeCount -= 1;
            if self.levelTimeCount == 0 {
                self.exit_level();
            }
        }
        for a in self.anims.iter() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((self.leveltime / a.speed + i) % a.numpics);
                if a.istexture {
                    if (i as usize) < self.texturetranslation.len() {
                        self.texturetranslation[i as usize] = pic;
                    }
                } else if i >= 0 && (i as usize) < self.flattranslation.len() {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.lvl.lines[li].special == 48 {
                let sd = self.lvl.lines[li].sidenum[0] as usize;
                self.lvl.sides[sd].textureoffset = self.lvl.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sd = self.lvl.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.lvl.sides[sd].toptexture = b.btexture,
                        1 => self.lvl.sides[sd].midtexture = b.btexture,
                        _ => self.lvl.sides[sd].bottomtexture = b.btexture,
                    }
                    self.start_sound(SoundOrigin::Button(i), sfx::SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    /// P_SpawnSpecials
    pub fn spawn_specials(&mut self) {
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.levelTimer = true;
            self.levelTimeCount = self.timelimit * 60 * 35;
        } else {
            self.levelTimer = false;
        }
        for s in 0..self.lvl.numsectors {
            match self.lvl.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, FASTDARK, false),
                3 => self.spawn_strobe_flash(s, SLOWDARK, false),
                4 => {
                    self.spawn_strobe_flash(s, FASTDARK, false);
                    self.lvl.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => {
                    let d = Door { type_: 0, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
                    let id = self.add_mover(MoverKind::Door(d));
                    self.lvl.sectors[s].specialdata = Some(id);
                    self.lvl.sectors[s].special = 0;
                }
                12 => self.spawn_strobe_flash(s, SLOWDARK, true),
                13 => self.spawn_strobe_flash(s, FASTDARK, true),
                14 => {
                    let top = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    let d = Door { type_: 4, sector: s, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
                    let id = self.add_mover(MoverKind::Door(d));
                    self.lvl.sectors[s].specialdata = Some(id);
                    self.lvl.sectors[s].special = 0;
                }
                17 => {
                    if self.version != Version::V12 {
                        self.spawn_fire_flicker(s)
                    }
                }
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.lvl.lines.len() {
            if self.lvl.lines[i].special == 48 {
                if self.linespeciallist.len() >= if self.version == Version::V12 { 66 } else { 64 } {
                    crate::fatal("Too many scrolling wall linedefs!");
                }
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        self.buttonlist = [Button::default(); MAXBUTTONS];
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        if self.is_commercial() && self.wad.check_num("MAP31").is_none() {
            self.secretexit = false;
        } else {
            self.secretexit = true;
        }
        self.gameaction = GameAction::Completed;
    }
}
