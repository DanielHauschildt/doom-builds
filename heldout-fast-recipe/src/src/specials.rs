// Sectors, movers, line specials, switches, teleports and animations (chapter 08).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::sound::Origin;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorType {
    LowerFloor = 0,
    LowerFloorToLowest = 1,
    TurboLower = 2,
    RaiseFloor = 3,
    RaiseFloorToNearest = 4,
    RaiseToTexture = 5,
    LowerAndChange = 6,
    RaiseFloor24 = 7,
    RaiseFloor24AndChange = 8,
    RaiseFloorCrush = 9,
    RaiseFloorTurbo = 10,
    DonutRaise = 11,
    RaiseFloor512 = 12,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorType {
    Normal = 0,
    Close30ThenOpen = 1,
    Close = 2,
    Open = 3,
    RaiseIn5Mins = 4,
    BlazeRaise = 5,
    BlazeOpen = 6,
    BlazeClose = 7,
}

const CEIL_LOWER_TO_FLOOR: i32 = 0;
const CEIL_RAISE_TO_HIGHEST: i32 = 1;
const CEIL_LOWER_AND_CRUSH: i32 = 2;
const CEIL_CRUSH_AND_RAISE: i32 = 3;
const CEIL_FAST_CRUSH_AND_RAISE: i32 = 4;
const CEIL_SILENT_CRUSH_AND_RAISE: i32 = 5;

const PLAT_PERPETUAL_RAISE: i32 = 0;
const PLAT_DOWN_WAIT_UP_STAY: i32 = 1;
const PLAT_RAISE_AND_CHANGE: i32 = 2;
const PLAT_RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
const PLAT_BLAZE_DWUS: i32 = 4;

const PS_UP: i32 = 0;
const PS_DOWN: i32 = 1;
const PS_WAITING: i32 = 2;
const PS_IN_STASIS: i32 = 3;

const VDOORSPEED: Fixed = FRACUNIT * 2;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;
const BUTTONTIME: i32 = 35;

#[derive(PartialEq, Eq)]
enum MoveRes {
    Ok,
    Crushed,
    PastDest,
}

pub fn init_picanims(g: &mut G) {
    g.anims.clear();
    for &(istexture, start, end, speed) in ANIMS.iter() {
        let (picnum, basepic);
        if istexture {
            let s = crate::wad::name8(start);
            if g.check_texture_num(&s) == -1 {
                continue;
            }
            picnum = g.texture_num_for_name(&crate::wad::name8(end));
            basepic = g.texture_num_for_name(&s);
        } else {
            if g.wad.check_num(start).is_none() {
                continue;
            }
            picnum = g.flat_num_for_name(end);
            basepic = g.flat_num_for_name(start);
        }
        let numpics = picnum - basepic + 1;
        if numpics < 2 {
            crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end));
        }
        g.anims.push(Anim { istexture, picnum, basepic, numpics, speed });
    }
}

pub fn init_switchlist(g: &mut G) {
    let episode = match g.gamemode {
        GameMode::Shareware => 1,
        GameMode::Registered | GameMode::Retail => 2,
        GameMode::Commercial => 3,
    };
    g.switchlist.clear();
    for &(off, on, ep) in SWITCHES.iter() {
        if ep <= episode {
            let a = g.texture_num_for_name(&crate::wad::name8(off));
            let b = g.texture_num_for_name(&crate::wad::name8(on));
            g.switchlist.push(a);
            g.switchlist.push(b);
        }
    }
}

impl G {
    // ---------------- neighbor helpers ----------------
    #[inline]
    fn sector_line(&self, sec: u32, i: usize) -> u32 {
        self.linebuffer[self.sectors[sec as usize].lines as usize + i]
    }

    fn get_next_sector(&self, li: u32, sec: u32) -> u32 {
        let l = &self.lines[li as usize];
        if l.flags & ML_TWOSIDED == 0 {
            return NONE;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        l.frontsector
    }

    fn neighbors(&self, sec: u32) -> impl Iterator<Item = u32> + '_ {
        let s = &self.sectors[sec as usize];
        let start = s.lines as usize;
        let n = s.linecount as usize;
        self.linebuffer[start..start + n].iter().map(move |&li| self.get_next_sector(li, sec)).filter(|&o| o != NONE)
    }

    pub fn find_lowest_floor_surrounding(&self, sec: u32) -> Fixed {
        let mut floor = self.sectors[sec as usize].floorheight;
        for o in self.neighbors(sec) {
            let h = self.sectors[o as usize].floorheight;
            if h < floor {
                floor = h;
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: u32) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for o in self.neighbors(sec) {
            let h = self.sectors[o as usize].floorheight;
            if h > floor {
                floor = h;
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: u32, current: Fixed) -> Fixed {
        let mut limit = current;
        let mut count = 0;
        let mut min = i32::MAX;
        for o in self.neighbors(sec) {
            let h = self.sectors[o as usize].floorheight;
            if h > limit {
                count += 1;
                if count == 23 {
                    crate::fatal("P_FindNextHighestFloor: overflow");
                }
                if count == 22 {
                    limit = h;
                }
                if h < min {
                    min = h;
                }
            }
        }
        if count == 0 {
            current
        } else {
            min
        }
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: u32) -> Fixed {
        let mut height = i32::MAX;
        for o in self.neighbors(sec) {
            let h = self.sectors[o as usize].ceilingheight;
            if h < height {
                height = h;
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: u32) -> Fixed {
        let mut height = 0;
        for o in self.neighbors(sec) {
            let h = self.sectors[o as usize].ceilingheight;
            if h > height {
                height = h;
            }
        }
        height
    }

    fn find_min_surrounding_light(&self, sec: u32, max: i32) -> i32 {
        let mut min = max;
        for o in self.neighbors(sec) {
            let l = self.sectors[o as usize].lightlevel as i32;
            if l < min {
                min = l;
            }
        }
        min
    }

    fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = (start + 1) as usize;
        while i < self.numsectors {
            if self.sectors[i].tag as i32 == tag {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    fn new_mover(&mut self, kind: MoverKind, sec: u32) -> u32 {
        let id = self.movers.len() as u32;
        let mut m = Mover::new(kind, sec);
        m.thinker = self.add_thinker(Thinker::Mover(id));
        self.movers.push(m);
        id
    }

    fn end_mover(&mut self, id: u32) {
        let m = &mut self.movers[id as usize];
        m.removed = true;
        let th = m.thinker;
        let sec = m.sector;
        self.sectors[sec as usize].specialdata = NONE;
        self.remove_thinker(th);
    }

    // ---------------- plane movement ----------------
    fn move_plane(&mut self, sec: u32, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveRes {
        let crunch = crush != 0;
        let s = sec as usize;
        if !ceiling {
            let last = self.sectors[s].floorheight;
            match direction {
                -1 => {
                    if last.wrapping_sub(speed) < dest {
                        self.sectors[s].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.sectors[s].floorheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    }
                    self.sectors[s].floorheight = last.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        self.sectors[s].floorheight = last;
                        self.change_sector(sec, crunch);
                        return MoveRes::Crushed;
                    }
                }
                1 => {
                    if last.wrapping_add(speed) > dest {
                        self.sectors[s].floorheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.sectors[s].floorheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    }
                    self.sectors[s].floorheight = last.wrapping_add(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveRes::Crushed;
                        }
                        self.sectors[s].floorheight = last;
                        self.change_sector(sec, crunch);
                        return MoveRes::Crushed;
                    }
                }
                _ => {}
            }
        } else {
            let last = self.sectors[s].ceilingheight;
            match direction {
                -1 => {
                    if last.wrapping_sub(speed) < dest {
                        self.sectors[s].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.sectors[s].ceilingheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    }
                    self.sectors[s].ceilingheight = last.wrapping_sub(speed);
                    if self.change_sector(sec, crunch) {
                        if crush == 1 {
                            return MoveRes::Crushed;
                        }
                        self.sectors[s].ceilingheight = last;
                        self.change_sector(sec, crunch);
                        return MoveRes::Crushed;
                    }
                }
                1 => {
                    if last.wrapping_add(speed) > dest {
                        self.sectors[s].ceilingheight = dest;
                        if self.change_sector(sec, crunch) {
                            self.sectors[s].ceilingheight = last;
                            self.change_sector(sec, crunch);
                        }
                        return MoveRes::PastDest;
                    }
                    self.sectors[s].ceilingheight = last.wrapping_add(speed);
                    self.change_sector(sec, crunch);
                }
                _ => {}
            }
        }
        MoveRes::Ok
    }

    fn sec_sound(&mut self, sec: u32, sfx: i32) {
        self.start_sound(Origin::Sector(sec), sfx);
    }

    // ---------------- mover turns ----------------
    pub fn mover_think(&mut self, id: u32) {
        match self.movers[id as usize].kind {
            MoverKind::Door => self.door_think(id),
            MoverKind::Floor => self.floor_think(id),
            MoverKind::Ceiling => self.ceiling_think(id),
            MoverKind::Plat => self.plat_think(id),
            MoverKind::LightFlash => {
                let m = &mut self.movers[id as usize];
                m.count -= 1;
                if m.count != 0 {
                    return;
                }
                let sec = m.sector as usize;
                if self.sectors[sec].lightlevel as i32 == m.maxlight {
                    self.sectors[sec].lightlevel = m.minlight as i16;
                    let r = self.rng.p_random();
                    let m = &mut self.movers[id as usize];
                    m.count = (r & m.mintime) + 1;
                } else {
                    self.sectors[sec].lightlevel = m.maxlight as i16;
                    let r = self.rng.p_random();
                    let m = &mut self.movers[id as usize];
                    m.count = (r & m.maxtime) + 1;
                }
            }
            MoverKind::Strobe => {
                let m = &mut self.movers[id as usize];
                m.count -= 1;
                if m.count != 0 {
                    return;
                }
                let sec = m.sector as usize;
                if self.sectors[sec].lightlevel as i32 == m.minlight {
                    self.sectors[sec].lightlevel = m.maxlight as i16;
                    m.count = m.brighttime;
                } else {
                    self.sectors[sec].lightlevel = m.minlight as i16;
                    m.count = m.darktime;
                }
            }
            MoverKind::Glow => {
                let m = &mut self.movers[id as usize];
                let sec = m.sector as usize;
                let l = &mut self.sectors[sec].lightlevel;
                match m.direction {
                    -1 => {
                        *l = l.wrapping_sub(8);
                        if (*l as i32) <= m.minlight {
                            *l = l.wrapping_add(8);
                            m.direction = 1;
                        }
                    }
                    1 => {
                        *l = l.wrapping_add(8);
                        if (*l as i32) >= m.maxlight {
                            *l = l.wrapping_sub(8);
                            m.direction = -1;
                        }
                    }
                    _ => {}
                }
            }
            MoverKind::FireFlicker => {
                let m = &mut self.movers[id as usize];
                m.count -= 1;
                if m.count != 0 {
                    return;
                }
                let amount = (self.rng.p_random() & 3) * 16;
                let m = &mut self.movers[id as usize];
                let sec = m.sector as usize;
                let l = self.sectors[sec].lightlevel as i32;
                if l - amount < m.minlight {
                    self.sectors[sec].lightlevel = m.minlight as i16;
                } else {
                    self.sectors[sec].lightlevel = (m.maxlight - amount) as i16;
                }
                m.count = 4;
            }
        }
    }

    fn door_think(&mut self, id: u32) {
        let d = self.movers[id as usize].clone();
        let sec = d.sector;
        match d.direction {
            0 => {
                self.movers[id as usize].topcountdown -= 1;
                if self.movers[id as usize].topcountdown == 0 {
                    match d.type_ {
                        5 => {
                            self.movers[id as usize].direction = -1;
                            self.sec_sound(sec, SFX_BDCLS);
                        }
                        0 => {
                            self.movers[id as usize].direction = -1;
                            self.sec_sound(sec, SFX_DORCLS);
                        }
                        1 => {
                            self.movers[id as usize].direction = 1;
                            self.sec_sound(sec, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                self.movers[id as usize].topcountdown -= 1;
                if self.movers[id as usize].topcountdown == 0 && d.type_ == 4 {
                    self.movers[id as usize].direction = 1;
                    self.movers[id as usize].type_ = 0;
                    self.sec_sound(sec, SFX_DOROPN);
                }
            }
            -1 => {
                let floor = self.sectors[sec as usize].floorheight;
                let res = self.move_plane(sec, d.speed, floor, 0, true, -1);
                if res == MoveRes::PastDest {
                    match d.type_ {
                        5 | 7 => {
                            self.end_mover(id);
                            self.sec_sound(sec, SFX_BDCLS);
                        }
                        0 | 2 => self.end_mover(id),
                        1 => {
                            self.movers[id as usize].direction = 0;
                            self.movers[id as usize].topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    match d.type_ {
                        7 | 2 => {}
                        _ => {
                            self.movers[id as usize].direction = 1;
                            self.sec_sound(sec, SFX_DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, true, 1);
                if res == MoveRes::PastDest {
                    match d.type_ {
                        0 | 5 => {
                            let m = &mut self.movers[id as usize];
                            m.direction = 0;
                            m.topcountdown = m.topwait;
                        }
                        1 | 6 | 3 => self.end_mover(id),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn floor_think(&mut self, id: u32) {
        let f = self.movers[id as usize].clone();
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(sec, SFX_STNMOV);
        }
        if res == MoveRes::PastDest {
            self.sectors[sec as usize].specialdata = NONE;
            let f = self.movers[id as usize].clone();
            if (f.direction == 1 && f.type_ == FloorType::DonutRaise as i32)
                || (f.direction == -1 && f.type_ == FloorType::LowerAndChange as i32)
            {
                self.sectors[sec as usize].special = f.newspecial as i16;
                self.sectors[sec as usize].floorpic = f.texture;
            }
            self.end_mover(id);
            self.sec_sound(sec, SFX_PSTOP);
        }
    }

    fn remove_active_ceiling(&mut self, id: u32) {
        for i in 0..30 {
            if self.activeceilings[i] == id {
                self.end_mover(id);
                self.activeceilings[i] = NONE;
                break;
            }
        }
    }

    fn ceiling_think(&mut self, id: u32) {
        let c = self.movers[id as usize].clone();
        let sec = c.sector;
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sec_sound(sec, SFX_STNMOV);
                }
                if res == MoveRes::PastDest {
                    match c.type_ {
                        CEIL_RAISE_TO_HIGHEST => self.remove_active_ceiling(id),
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sec_sound(sec, SFX_PSTOP);
                            self.movers[id as usize].direction = -1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => self.movers[id as usize].direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE {
                    self.sec_sound(sec, SFX_STNMOV);
                }
                if res == MoveRes::PastDest {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE => {
                            self.sec_sound(sec, SFX_PSTOP);
                            self.movers[id as usize].speed = CEILSPEED;
                            self.movers[id as usize].direction = 1;
                        }
                        CEIL_CRUSH_AND_RAISE => {
                            self.movers[id as usize].speed = CEILSPEED;
                            self.movers[id as usize].direction = 1;
                        }
                        CEIL_FAST_CRUSH_AND_RAISE => self.movers[id as usize].direction = 1,
                        CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => self.remove_active_ceiling(id),
                        _ => {}
                    }
                } else if res == MoveRes::Crushed {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH => {
                            self.movers[id as usize].speed = CEILSPEED / 8;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_plat(&mut self, id: u32) {
        for i in 0..30 {
            if self.activeplats[i] == id {
                self.end_mover(id);
                self.activeplats[i] = NONE;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn plat_think(&mut self, id: u32) {
        let p = self.movers[id as usize].clone();
        let sec = p.sector;
        match p.status {
            PS_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                if (p.type_ == PLAT_RAISE_AND_CHANGE || p.type_ == PLAT_RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.sec_sound(sec, SFX_STNMOV);
                }
                if res == MoveRes::Crushed && p.crush == 0 {
                    let m = &mut self.movers[id as usize];
                    m.count = m.wait;
                    m.status = PS_DOWN;
                    self.sec_sound(sec, SFX_PSTART);
                } else if res == MoveRes::PastDest {
                    let m = &mut self.movers[id as usize];
                    m.count = m.wait;
                    m.status = PS_WAITING;
                    self.sec_sound(sec, SFX_PSTOP);
                    match p.type_ {
                        PLAT_BLAZE_DWUS | PLAT_DOWN_WAIT_UP_STAY | PLAT_RAISE_AND_CHANGE | PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
                            self.remove_active_plat(id)
                        }
                        _ => {}
                    }
                }
            }
            PS_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, false, -1);
                if res == MoveRes::PastDest {
                    let m = &mut self.movers[id as usize];
                    m.count = m.wait;
                    m.status = PS_WAITING;
                    self.sec_sound(sec, SFX_PSTOP);
                }
            }
            PS_WAITING => {
                let m = &mut self.movers[id as usize];
                m.count -= 1;
                if m.count == 0 {
                    if self.sectors[sec as usize].floorheight == m.low {
                        m.status = PS_UP;
                    } else {
                        m.status = PS_DOWN;
                    }
                    self.sec_sound(sec, SFX_PSTART);
                }
            }
            _ => {}
        }
    }

    // ---------------- starting movers ----------------
    pub fn ev_do_door(&mut self, _line: u32, tag: i32, ty: DoorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as u32;
            if self.sectors[sec as usize].specialdata != NONE {
                continue;
            }
            rtn = true;
            let id = self.new_mover(MoverKind::Door, sec);
            self.sectors[sec as usize].specialdata = id;
            let lowest = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
            let ceil = self.sectors[sec as usize].ceilingheight;
            let m = &mut self.movers[id as usize];
            m.type_ = ty as i32;
            m.topwait = VDOORWAIT;
            m.speed = VDOORSPEED;
            match ty {
                DoorType::BlazeClose => {
                    m.topheight = lowest;
                    m.direction = -1;
                    m.speed = VDOORSPEED * 4;
                    self.sec_sound(sec, SFX_BDCLS);
                }
                DoorType::Close => {
                    m.topheight = lowest;
                    m.direction = -1;
                    self.sec_sound(sec, SFX_DORCLS);
                }
                DoorType::Close30ThenOpen => {
                    m.topheight = ceil;
                    m.direction = -1;
                    self.sec_sound(sec, SFX_DORCLS);
                }
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    m.direction = 1;
                    m.topheight = lowest;
                    m.speed = VDOORSPEED * 4;
                    if lowest != ceil {
                        self.sec_sound(sec, SFX_BDOPN);
                    }
                }
                DoorType::Normal | DoorType::Open => {
                    m.direction = 1;
                    m.topheight = lowest;
                    if lowest != ceil {
                        self.sec_sound(sec, SFX_DOROPN);
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    fn has_key(&self, pl: usize, a: usize, b: usize) -> bool {
        self.players[pl].cards[a] || self.players[pl].cards[b]
    }

    fn key_fail(&mut self, pl: usize, msg: &str) {
        let t = self.text(msg);
        self.players[pl].message = Some(t);
        self.start_sound(Origin::None, SFX_OOF);
    }

    fn ev_do_locked_door(&mut self, line: u32, ty: DoorType, thing: u32) -> bool {
        let p = self.mobjs[thing as usize].player;
        if p < 0 {
            return false;
        }
        let pl = p as usize;
        match self.lines[line as usize].special {
            99 | 133 => {
                if !self.has_key(pl, 0, 3) {
                    self.key_fail(pl, "PD_BLUEO");
                    return false;
                }
            }
            134 | 135 => {
                if !self.has_key(pl, 2, 5) {
                    self.key_fail(pl, "PD_REDO");
                    return false;
                }
            }
            136 | 137 => {
                if !self.has_key(pl, 1, 4) {
                    self.key_fail(pl, "PD_YELLOWO");
                    return false;
                }
            }
            _ => {}
        }
        let tag = self.lines[line as usize].tag as i32;
        self.ev_do_door(line, tag, ty)
    }

    fn ev_vertical_door(&mut self, line: u32, thing: u32) {
        let special = self.lines[line as usize].special;
        let p = self.mobjs[thing as usize].player;
        match special {
            26 | 32 => {
                if p < 0 {
                    return;
                }
                if !self.has_key(p as usize, 0, 3) {
                    self.key_fail(p as usize, "PD_BLUEK");
                    return;
                }
            }
            27 | 34 => {
                if p < 0 {
                    return;
                }
                if !self.has_key(p as usize, 1, 4) {
                    self.key_fail(p as usize, "PD_YELLOWK");
                    return;
                }
            }
            28 | 33 => {
                if p < 0 {
                    return;
                }
                if !self.has_key(p as usize, 2, 5) {
                    self.key_fail(p as usize, "PD_REDK");
                    return;
                }
            }
            _ => {}
        }
        let side1 = self.lines[line as usize].sidenum[1];
        if side1 == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.sides[side1 as usize].sector;
        let sd = self.sectors[sec as usize].specialdata;
        if sd != NONE {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let m = &mut self.movers[sd as usize];
                let field: &mut i32 = match m.kind {
                    MoverKind::Door => &mut m.direction,
                    MoverKind::Plat => &mut m.wait,
                    MoverKind::Ceiling => &mut m.speed,
                    MoverKind::Floor => &mut m.newspecial,
                    _ => &mut m.direction,
                };
                if *field == -1 {
                    *field = 1;
                } else {
                    if p < 0 {
                        return;
                    }
                    *field = -1;
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sec_sound(sec, SFX_BDOPN),
            _ => self.sec_sound(sec, SFX_DOROPN),
        }
        let id = self.new_mover(MoverKind::Door, sec);
        self.sectors[sec as usize].specialdata = id;
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let m = &mut self.movers[id as usize];
        m.direction = 1;
        m.speed = VDOORSPEED;
        m.topwait = VDOORWAIT;
        match special {
            1 | 26 | 27 | 28 => m.type_ = DoorType::Normal as i32,
            31 | 32 | 33 | 34 => {
                m.type_ = DoorType::Open as i32;
                self.lines[line as usize].special = 0;
            }
            117 => {
                m.type_ = DoorType::BlazeRaise as i32;
                m.speed = VDOORSPEED * 4;
            }
            118 => {
                m.type_ = DoorType::BlazeOpen as i32;
                self.lines[line as usize].special = 0;
                m.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        let m = &mut self.movers[id as usize];
        m.topheight = top;
    }

    pub fn ev_do_floor(&mut self, line: u32, tag: i32, ty: FloorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as u32;
            if self.sectors[sec as usize].specialdata != NONE {
                continue;
            }
            rtn = true;
            let id = self.new_mover(MoverKind::Floor, sec);
            self.sectors[sec as usize].specialdata = id;
            self.movers[id as usize].type_ = ty as i32;
            let fh = self.sectors[sec as usize].floorheight;
            let (dir, speed, dest): (i32, Fixed, Fixed);
            let mut crush = 0;
            match ty {
                FloorType::LowerFloor => {
                    dir = -1;
                    speed = FLOORSPEED;
                    dest = self.find_highest_floor_surrounding(sec);
                }
                FloorType::LowerFloorToLowest => {
                    dir = -1;
                    speed = FLOORSPEED;
                    dest = self.find_lowest_floor_surrounding(sec);
                }
                FloorType::TurboLower => {
                    dir = -1;
                    speed = FLOORSPEED * 4;
                    let mut d = self.find_highest_floor_surrounding(sec);
                    if d != fh {
                        d = d.wrapping_add(8 * FRACUNIT);
                    }
                    dest = d;
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if ty == FloorType::RaiseFloorCrush {
                        crush = 1;
                    }
                    dir = 1;
                    speed = FLOORSPEED;
                    let mut d = self.find_lowest_ceiling_surrounding(sec);
                    let ch = self.sectors[sec as usize].ceilingheight;
                    if d > ch {
                        d = ch;
                    }
                    if ty == FloorType::RaiseFloorCrush {
                        d = d.wrapping_sub(8 * FRACUNIT);
                    }
                    dest = d;
                }
                FloorType::RaiseFloorTurbo => {
                    dir = 1;
                    speed = FLOORSPEED * 4;
                    dest = self.find_next_highest_floor(sec, fh);
                }
                FloorType::RaiseFloorToNearest => {
                    dir = 1;
                    speed = FLOORSPEED;
                    dest = self.find_next_highest_floor(sec, fh);
                }
                FloorType::RaiseFloor24 => {
                    dir = 1;
                    speed = FLOORSPEED;
                    dest = fh.wrapping_add(24 * FRACUNIT);
                }
                FloorType::RaiseFloor512 => {
                    dir = 1;
                    speed = FLOORSPEED;
                    dest = fh.wrapping_add(512 * FRACUNIT);
                }
                FloorType::RaiseFloor24AndChange => {
                    dir = 1;
                    speed = FLOORSPEED;
                    dest = fh.wrapping_add(24 * FRACUNIT);
                    let fs = self.lines[line as usize].frontsector as usize;
                    self.sectors[sec as usize].floorpic = self.sectors[fs].floorpic;
                    self.sectors[sec as usize].special = self.sectors[fs].special;
                }
                FloorType::RaiseToTexture => {
                    dir = 1;
                    speed = FLOORSPEED;
                    let mut minsize = i32::MAX;
                    let n = self.sectors[sec as usize].linecount as usize;
                    for i in 0..n {
                        let li = self.sector_line(sec, i) as usize;
                        if self.lines[li].flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for s in 0..2 {
                            let sn = self.lines[li].sidenum[s];
                            if sn < 0 {
                                continue;
                            }
                            let bt = self.sides[sn as usize].bottomtexture;
                            if bt >= 0 {
                                let h = self.textures[bt as usize].height << FRACBITS;
                                if h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                    dest = fh.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    dir = -1;
                    speed = FLOORSPEED;
                    dest = self.find_lowest_floor_surrounding(sec);
                    self.movers[id as usize].texture = self.sectors[sec as usize].floorpic;
                    let base = self.sectors[sec as usize].lines as usize;
                    let mut cur = sec;
                    let mut i = 0usize;
                    while i < self.sectors[cur as usize].linecount as usize {
                        if base + i >= self.linebuffer.len() {
                            break;
                        }
                        let li = self.linebuffer[base + i] as usize;
                        if self.lines[li].flags & ML_TWOSIDED != 0 {
                            let s0 = self.sides[self.lines[li].sidenum[0] as usize].sector;
                            let other = if s0 == sec {
                                let sn = self.lines[li].sidenum[1];
                                if sn < 0 {
                                    self.numsectors as u32 // fake sector
                                } else {
                                    self.sides[sn as usize].sector
                                }
                            } else {
                                s0
                            };
                            cur = other;
                            if self.sectors[other as usize].floorheight == dest {
                                self.movers[id as usize].texture = self.sectors[other as usize].floorpic;
                                self.movers[id as usize].newspecial = self.sectors[other as usize].special as i32;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {
                    dir = 0;
                    speed = 0;
                    dest = fh;
                }
            }
            let m = &mut self.movers[id as usize];
            m.direction = dir;
            m.speed = speed;
            m.floordestheight = dest;
            m.crush = crush;
        }
        rtn
    }

    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as u32;
            if self.sectors[sec as usize].specialdata != NONE {
                continue;
            }
            rtn = true;
            let mut height = self.sectors[sec as usize].floorheight.wrapping_add(stairsize);
            self.start_stair(sec, speed, height);
            let texture = self.sectors[sec as usize].floorpic;
            loop {
                let mut ok = false;
                let n = self.sectors[sec as usize].linecount as usize;
                for i in 0..n {
                    let li = self.sector_line(sec, i) as usize;
                    if self.lines[li].flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if self.lines[li].frontsector != sec {
                        continue;
                    }
                    let tsec = self.lines[li].backsector;
                    if tsec == NONE {
                        continue;
                    }
                    if self.sectors[tsec as usize].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec as usize].specialdata != NONE {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    self.start_stair(sec, speed, height);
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

    fn start_stair(&mut self, sec: u32, speed: Fixed, dest: Fixed) {
        let id = self.new_mover(MoverKind::Floor, sec);
        self.sectors[sec as usize].specialdata = id;
        let m = &mut self.movers[id as usize];
        m.type_ = 0;
        m.direction = 1;
        m.speed = speed;
        m.floordestheight = dest;
        m.crush = 10;
    }

    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as u32;
            if self.sectors[s1 as usize].specialdata != NONE {
                continue;
            }
            rtn = true;
            if self.sectors[s1 as usize].linecount == 0 {
                break;
            }
            let l0 = self.sector_line(s1, 0);
            let s2 = self.get_next_sector(l0, s1);
            if s2 == NONE {
                break;
            }
            let n = self.sectors[s2 as usize].linecount as usize;
            for i in 0..n {
                let li = self.sector_line(s2, i) as usize;
                let bs = self.lines[li].backsector;
                if bs == s1 {
                    continue;
                }
                let (dest, pic) = if bs == NONE { (0, 22) } else { (self.sectors[bs as usize].floorheight, self.sectors[bs as usize].floorpic) };
                let id = self.new_mover(MoverKind::Floor, s2);
                self.sectors[s2 as usize].specialdata = id;
                {
                    let m = &mut self.movers[id as usize];
                    m.type_ = FloorType::DonutRaise as i32;
                    m.crush = 0;
                    m.direction = 1;
                    m.speed = FLOORSPEED / 2;
                    m.texture = pic;
                    m.newspecial = 0;
                    m.floordestheight = dest;
                }
                let id = self.new_mover(MoverKind::Floor, s1);
                self.sectors[s1 as usize].specialdata = id;
                {
                    let m = &mut self.movers[id as usize];
                    m.type_ = FloorType::LowerFloor as i32;
                    m.crush = 0;
                    m.direction = -1;
                    m.speed = FLOORSPEED / 2;
                    m.floordestheight = dest;
                }
                break;
            }
        }
        rtn
    }

    fn ev_do_ceiling(&mut self, tag: i32, ty: i32) -> bool {
        let mut rtn = false;
        if matches!(ty, CEIL_FAST_CRUSH_AND_RAISE | CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE) {
            for i in 0..30 {
                let c = self.activeceilings[i];
                if c != NONE && self.movers[c as usize].tag == tag && self.movers[c as usize].direction == 0 {
                    let m = &mut self.movers[c as usize];
                    m.direction = m.olddirection;
                }
            }
        }
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as u32;
            if self.sectors[sec as usize].specialdata != NONE {
                continue;
            }
            rtn = true;
            let id = self.new_mover(MoverKind::Ceiling, sec);
            self.sectors[sec as usize].specialdata = id;
            let fh = self.sectors[sec as usize].floorheight;
            let ch = self.sectors[sec as usize].ceilingheight;
            let highest = self.find_highest_ceiling_surrounding(sec);
            let stag = self.sectors[sec as usize].tag as i32;
            let m = &mut self.movers[id as usize];
            m.crush = 0;
            match ty {
                CEIL_FAST_CRUSH_AND_RAISE => {
                    m.crush = 1;
                    m.topheight = ch;
                    m.bottomheight = fh.wrapping_add(8 * FRACUNIT);
                    m.direction = -1;
                    m.speed = CEILSPEED * 2;
                }
                CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                    if ty == CEIL_SILENT_CRUSH_AND_RAISE || ty == CEIL_CRUSH_AND_RAISE {
                        m.crush = 1;
                        m.topheight = ch;
                    }
                    m.bottomheight = fh;
                    if ty != CEIL_LOWER_TO_FLOOR {
                        m.bottomheight = m.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    m.direction = -1;
                    m.speed = CEILSPEED;
                }
                CEIL_RAISE_TO_HIGHEST => {
                    m.topheight = highest;
                    m.direction = 1;
                    m.speed = CEILSPEED;
                }
                _ => {}
            }
            m.tag = stag;
            m.type_ = ty;
            for i in 0..30 {
                if self.activeceilings[i] == NONE {
                    self.activeceilings[i] = id;
                    break;
                }
            }
        }
        rtn
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..30 {
            let c = self.activeceilings[i];
            if c != NONE && self.movers[c as usize].tag == tag && self.movers[c as usize].direction != 0 {
                let m = &mut self.movers[c as usize];
                m.olddirection = m.direction;
                m.direction = 0;
                rtn = true;
            }
        }
        rtn
    }

    fn ev_do_plat(&mut self, line: u32, tag: i32, ty: i32, amount: i32) -> bool {
        let mut rtn = false;
        if ty == PLAT_PERPETUAL_RAISE {
            for i in 0..30 {
                let p = self.activeplats[i];
                if p != NONE && self.movers[p as usize].tag == tag && self.movers[p as usize].status == PS_IN_STASIS {
                    let m = &mut self.movers[p as usize];
                    m.status = m.oldstatus;
                }
            }
        }
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let sec = secnum as u32;
            if self.sectors[sec as usize].specialdata != NONE {
                continue;
            }
            rtn = true;
            let id = self.new_mover(MoverKind::Plat, sec);
            self.sectors[sec as usize].specialdata = id;
            {
                let m = &mut self.movers[id as usize];
                m.type_ = ty;
                m.crush = 0;
                m.tag = tag;
            }
            let fh = self.sectors[sec as usize].floorheight;
            match ty {
                PLAT_RAISE_TO_NEAREST_AND_CHANGE | PLAT_RAISE_AND_CHANGE => {
                    let fs = self.sides[self.lines[line as usize].sidenum[0] as usize].sector;
                    self.sectors[sec as usize].floorpic = self.sectors[fs as usize].floorpic;
                    let high = if ty == PLAT_RAISE_TO_NEAREST_AND_CHANGE {
                        self.find_next_highest_floor(sec, fh)
                    } else {
                        fh.wrapping_add(amount * FRACUNIT)
                    };
                    if ty == PLAT_RAISE_TO_NEAREST_AND_CHANGE {
                        self.sectors[sec as usize].special = 0;
                    }
                    let m = &mut self.movers[id as usize];
                    m.speed = PLATSPEED / 2;
                    m.high = high;
                    m.wait = 0;
                    m.status = PS_UP;
                    self.sec_sound(sec, SFX_STNMOV);
                }
                PLAT_DOWN_WAIT_UP_STAY | PLAT_BLAZE_DWUS => {
                    let mut low = self.find_lowest_floor_surrounding(sec);
                    if low > fh {
                        low = fh;
                    }
                    let m = &mut self.movers[id as usize];
                    m.speed = if ty == PLAT_BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    m.low = low;
                    m.high = fh;
                    m.wait = 35 * PLATWAIT;
                    m.status = PS_DOWN;
                    self.sec_sound(sec, SFX_PSTART);
                }
                PLAT_PERPETUAL_RAISE => {
                    let mut low = self.find_lowest_floor_surrounding(sec);
                    if low > fh {
                        low = fh;
                    }
                    let mut high = self.find_highest_floor_surrounding(sec);
                    if high < fh {
                        high = fh;
                    }
                    let r = self.rng.p_random() & 1;
                    let m = &mut self.movers[id as usize];
                    m.speed = PLATSPEED;
                    m.low = low;
                    m.high = high;
                    m.wait = 35 * PLATWAIT;
                    m.status = r;
                    self.sec_sound(sec, SFX_PSTART);
                }
                _ => {}
            }
            let mut added = false;
            for i in 0..30 {
                if self.activeplats[i] == NONE {
                    self.activeplats[i] = id;
                    added = true;
                    break;
                }
            }
            if !added {
                crate::fatal("P_AddActivePlat: no more plats!");
            }
        }
        rtn
    }

    fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            let p = self.activeplats[i];
            if p != NONE && self.movers[p as usize].status != PS_IN_STASIS && self.movers[p as usize].tag == tag {
                let m = &mut self.movers[p as usize];
                m.oldstatus = m.status;
                m.status = PS_IN_STASIS;
            }
        }
    }

    // ---------------- lights ----------------
    fn spawn_light_flash(&mut self, sec: u32) {
        self.sectors[sec as usize].special = 0;
        let id = self.new_mover(MoverKind::LightFlash, sec);
        let max = self.sectors[sec as usize].lightlevel as i32;
        let min = self.find_min_surrounding_light(sec, max);
        let r = self.rng.p_random();
        let m = &mut self.movers[id as usize];
        m.maxlight = max;
        m.minlight = min;
        m.maxtime = 64;
        m.mintime = 7;
        m.count = (r & m.maxtime) + 1;
    }

    fn spawn_strobe_flash(&mut self, sec: u32, darktime: i32, in_sync: bool) {
        let id = self.new_mover(MoverKind::Strobe, sec);
        let max = self.sectors[sec as usize].lightlevel as i32;
        let mut min = self.find_min_surrounding_light(sec, max);
        if min == max {
            min = 0;
        }
        self.sectors[sec as usize].special = 0;
        let count = if !in_sync { (self.rng.p_random() & 7) + 1 } else { 1 };
        let m = &mut self.movers[id as usize];
        m.darktime = darktime;
        m.brighttime = 5;
        m.maxlight = max;
        m.minlight = min;
        m.count = count;
    }

    fn spawn_glowing_light(&mut self, sec: u32) {
        let id = self.new_mover(MoverKind::Glow, sec);
        let max = self.sectors[sec as usize].lightlevel as i32;
        let min = self.find_min_surrounding_light(sec, max);
        let m = &mut self.movers[id as usize];
        m.minlight = min;
        m.maxlight = max;
        m.direction = -1;
        self.sectors[sec as usize].special = 0;
    }

    fn spawn_fire_flicker(&mut self, sec: u32) {
        self.sectors[sec as usize].special = 0;
        let id = self.new_mover(MoverKind::FireFlicker, sec);
        let max = self.sectors[sec as usize].lightlevel as i32;
        let min = self.find_min_surrounding_light(sec, max) + 16;
        let m = &mut self.movers[id as usize];
        m.maxlight = max;
        m.minlight = min;
        m.count = 4;
    }

    fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            if self.sectors[secnum as usize].specialdata != NONE {
                continue;
            }
            self.spawn_strobe_flash(secnum as u32, 35, false);
        }
    }

    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for i in 0..self.numsectors {
            if self.sectors[i].tag as i32 == tag {
                let mut min = self.sectors[i].lightlevel as i32;
                for o in self.neighbors(i as u32) {
                    let l = self.sectors[o as usize].lightlevel as i32;
                    if l < min {
                        min = l;
                    }
                }
                self.sectors[i].lightlevel = min as i16;
            }
        }
    }

    fn ev_light_turn_on(&mut self, tag: i32, bright: i32) {
        let mut bright = bright;
        for i in 0..self.numsectors {
            if self.sectors[i].tag as i32 == tag {
                if bright == 0 {
                    for o in self.neighbors(i as u32) {
                        let l = self.sectors[o as usize].lightlevel as i32;
                        if l > bright {
                            bright = l;
                        }
                    }
                }
                self.sectors[i].lightlevel = bright as i16;
            }
        }
    }

    // ---------------- teleport ----------------
    fn ev_teleport(&mut self, line: u32, side: i32, thing: u32) -> bool {
        if self.mobjs[thing as usize].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lines[line as usize].tag;
        for i in 0..self.numsectors {
            if self.sectors[i].tag != tag {
                continue;
            }
            for ti in 0..self.thinkers.len() {
                let m = match self.thinkers[ti] {
                    Thinker::Mobj(m) => m,
                    _ => continue,
                };
                if self.mobjs[m as usize].type_ != MT_TELEPORT_DESTINATION {
                    continue;
                }
                let msec = self.subsectors[self.mobjs[m as usize].subsector as usize].sector;
                if msec as usize != i {
                    continue;
                }
                let (oldx, oldy, oldz) = {
                    let t = &self.mobjs[thing as usize];
                    (t.x, t.y, t.z)
                };
                let (mx, my, mang) = {
                    let d = &self.mobjs[m as usize];
                    (d.x, d.y, d.angle)
                };
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                let tz = self.mobjs[thing as usize].floorz;
                self.mobjs[thing as usize].z = tz;
                let pl = self.mobjs[thing as usize].player;
                if pl >= 0 {
                    let p = &mut self.players[pl as usize];
                    p.viewz = tz.wrapping_add(p.viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TELEPORT_FOG);
                self.start_sound(Origin::Mobj(fog), SFX_TELEPT);
                let an = (mang >> ANGLETOFINESHIFT) as usize;
                let fog = self.spawn_mobj(
                    mx.wrapping_add(20 * finecosine(an)),
                    my.wrapping_add(20 * finesine(an)),
                    tz,
                    MT_TELEPORT_FOG,
                );
                self.start_sound(Origin::Mobj(fog), SFX_TELEPT);
                let t = &mut self.mobjs[thing as usize];
                if pl >= 0 {
                    t.reactiontime = 18;
                }
                t.angle = mang;
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------------- switches ----------------
    fn change_switch_texture(&mut self, line: u32, use_again: bool) {
        if !use_again {
            self.lines[line as usize].special = 0;
        }
        let sn = self.lines[line as usize].sidenum[0] as usize;
        let (top, mid, bot) = {
            let s = &self.sides[sn];
            (s.toptexture as i32, s.midtexture as i32, s.bottomtexture as i32)
        };
        let sound = SFX_SWTCHN;
        for i in 0..self.switchlist.len() {
            let sw = self.switchlist[i];
            let where_ = if sw == top {
                0
            } else if sw == mid {
                1
            } else if sw == bot {
                2
            } else {
                continue;
            };
            let org = if self.buttonlist[0].used { Origin::Sector(self.buttonlist[0].soundorg) } else { Origin::None };
            self.start_sound(org, sound);
            let other = self.switchlist[i ^ 1] as i16;
            match where_ {
                0 => self.sides[sn].toptexture = other,
                1 => self.sides[sn].midtexture = other,
                _ => self.sides[sn].bottomtexture = other,
            }
            if use_again {
                self.start_button(line, where_, sw, BUTTONTIME);
            }
            return;
        }
    }

    fn start_button(&mut self, line: u32, where_: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line {
                return;
            }
        }
        let fs = self.lines[line as usize].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                b.line = line;
                b.where_ = where_;
                b.btexture = texture;
                b.btimer = time;
                b.soundorg = fs;
                b.used = true;
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------------- line specials ----------------
    pub fn cross_special_line(&mut self, li: u32, side: i32, thing: u32) {
        let (isplayer, ty) = {
            let t = &self.mobjs[thing as usize];
            (t.player >= 0, t.type_)
        };
        let special = self.lines[li as usize].special;
        if !isplayer {
            if matches!(ty, MT_ROCKET | MT_PLASMA_SHOT | MT_BFG_SHOT | MT_IMP_SHOT | MT_CACODEMON_SHOT | MT_BARON_SHOT) {
                return;
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let tag = self.lines[li as usize].tag as i32;
        let mut once = true;
        use DoorType as D;
        use FloorType as F;
        match special {
            2 => {
                self.ev_do_door(li, tag, D::Open);
            }
            3 => {
                self.ev_do_door(li, tag, D::Close);
            }
            4 => {
                self.ev_do_door(li, tag, D::Normal);
            }
            5 => {
                self.ev_do_floor(li, tag, F::RaiseFloor);
            }
            6 => {
                self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE);
            }
            8 => {
                self.ev_build_stairs(tag, false);
            }
            10 => {
                self.ev_do_plat(li, tag, PLAT_DOWN_WAIT_UP_STAY, 0);
            }
            12 => self.ev_light_turn_on(tag, 0),
            13 => self.ev_light_turn_on(tag, 255),
            16 => {
                self.ev_do_door(li, tag, D::Close30ThenOpen);
            }
            17 => self.ev_start_light_strobing(tag),
            19 => {
                self.ev_do_floor(li, tag, F::LowerFloor);
            }
            22 => {
                self.ev_do_plat(li, tag, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
            }
            25 => {
                self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE);
            }
            30 => {
                self.ev_do_floor(li, tag, F::RaiseToTexture);
            }
            35 => self.ev_light_turn_on(tag, 35),
            36 => {
                self.ev_do_floor(li, tag, F::TurboLower);
            }
            37 => {
                self.ev_do_floor(li, tag, F::LowerAndChange);
            }
            38 => {
                self.ev_do_floor(li, tag, F::LowerFloorToLowest);
            }
            39 => {
                self.ev_teleport(li, side, thing);
            }
            40 => {
                self.ev_do_ceiling(tag, CEIL_RAISE_TO_HIGHEST);
                self.ev_do_floor(li, tag, F::LowerFloorToLowest);
            }
            44 => {
                self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH);
            }
            52 => {
                self.exit_level();
                once = false;
            }
            53 => {
                self.ev_do_plat(li, tag, PLAT_PERPETUAL_RAISE, 0);
            }
            54 => self.ev_stop_plat(tag),
            56 => {
                self.ev_do_floor(li, tag, F::RaiseFloorCrush);
            }
            57 => {
                self.ev_ceiling_crush_stop(tag);
            }
            58 => {
                self.ev_do_floor(li, tag, F::RaiseFloor24);
            }
            59 => {
                self.ev_do_floor(li, tag, F::RaiseFloor24AndChange);
            }
            104 => self.ev_turn_tag_lights_off(tag),
            108 => {
                self.ev_do_door(li, tag, D::BlazeRaise);
            }
            109 => {
                self.ev_do_door(li, tag, D::BlazeOpen);
            }
            100 => {
                self.ev_build_stairs(tag, true);
            }
            110 => {
                self.ev_do_door(li, tag, D::BlazeClose);
            }
            119 => {
                self.ev_do_floor(li, tag, F::RaiseFloorToNearest);
            }
            121 => {
                self.ev_do_plat(li, tag, PLAT_BLAZE_DWUS, 0);
            }
            124 => {
                self.secret_exit_level();
                once = false;
            }
            125 => {
                once = false;
                if !isplayer {
                    self.ev_teleport(li, side, thing);
                    self.lines[li as usize].special = 0;
                }
            }
            130 => {
                self.ev_do_floor(li, tag, F::RaiseFloorTurbo);
            }
            141 => {
                self.ev_do_ceiling(tag, CEIL_SILENT_CRUSH_AND_RAISE);
            }
            _ => {
                once = false;
                match special {
                    72 => {
                        self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH);
                    }
                    73 => {
                        self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE);
                    }
                    74 => {
                        self.ev_ceiling_crush_stop(tag);
                    }
                    75 => {
                        self.ev_do_door(li, tag, D::Close);
                    }
                    76 => {
                        self.ev_do_door(li, tag, D::Close30ThenOpen);
                    }
                    77 => {
                        self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE);
                    }
                    79 => self.ev_light_turn_on(tag, 35),
                    80 => self.ev_light_turn_on(tag, 0),
                    81 => self.ev_light_turn_on(tag, 255),
                    82 => {
                        self.ev_do_floor(li, tag, F::LowerFloorToLowest);
                    }
                    83 => {
                        self.ev_do_floor(li, tag, F::LowerFloor);
                    }
                    84 => {
                        self.ev_do_floor(li, tag, F::LowerAndChange);
                    }
                    86 => {
                        self.ev_do_door(li, tag, D::Open);
                    }
                    87 => {
                        self.ev_do_plat(li, tag, PLAT_PERPETUAL_RAISE, 0);
                    }
                    88 => {
                        self.ev_do_plat(li, tag, PLAT_DOWN_WAIT_UP_STAY, 0);
                    }
                    89 => self.ev_stop_plat(tag),
                    90 => {
                        self.ev_do_door(li, tag, D::Normal);
                    }
                    91 => {
                        self.ev_do_floor(li, tag, F::RaiseFloor);
                    }
                    92 => {
                        self.ev_do_floor(li, tag, F::RaiseFloor24);
                    }
                    93 => {
                        self.ev_do_floor(li, tag, F::RaiseFloor24AndChange);
                    }
                    94 => {
                        self.ev_do_floor(li, tag, F::RaiseFloorCrush);
                    }
                    95 => {
                        self.ev_do_plat(li, tag, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                    }
                    96 => {
                        self.ev_do_floor(li, tag, F::RaiseToTexture);
                    }
                    97 => {
                        self.ev_teleport(li, side, thing);
                    }
                    98 => {
                        self.ev_do_floor(li, tag, F::TurboLower);
                    }
                    105 => {
                        self.ev_do_door(li, tag, D::BlazeRaise);
                    }
                    106 => {
                        self.ev_do_door(li, tag, D::BlazeOpen);
                    }
                    107 => {
                        self.ev_do_door(li, tag, D::BlazeClose);
                    }
                    120 => {
                        self.ev_do_plat(li, tag, PLAT_BLAZE_DWUS, 0);
                    }
                    126 => {
                        if !isplayer {
                            self.ev_teleport(li, side, thing);
                        }
                    }
                    128 => {
                        self.ev_do_floor(li, tag, F::RaiseFloorToNearest);
                    }
                    129 => {
                        self.ev_do_floor(li, tag, F::RaiseFloorTurbo);
                    }
                    _ => {}
                }
            }
        }
        if once {
            self.lines[li as usize].special = 0;
        }
    }

    pub fn shoot_special_line(&mut self, thing: u32, li: u32) {
        let special = self.lines[li as usize].special;
        let isplayer = thing != NONE && self.mobjs[thing as usize].player >= 0;
        if !isplayer && special != 46 {
            return;
        }
        let tag = self.lines[li as usize].tag as i32;
        match special {
            24 => {
                self.ev_do_floor(li, tag, FloorType::RaiseFloor);
                self.change_switch_texture(li, false);
            }
            46 => {
                self.ev_do_door(li, tag, DoorType::Open);
                self.change_switch_texture(li, true);
            }
            47 => {
                self.ev_do_plat(li, tag, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                self.change_switch_texture(li, false);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: u32, li: u32, side: i32) -> bool {
        let special = self.lines[li as usize].special;
        if side != 0 {
            return special == 124;
        }
        if self.mobjs[thing as usize].player < 0 {
            if self.lines[li as usize].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        let tag = self.lines[li as usize].tag as i32;
        use DoorType as D;
        use FloorType as F;
        // switch once (false) / again (true)
        macro_rules! sw {
            ($e:expr, $again:expr) => {
                if $e {
                    self.change_switch_texture(li, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => {
                self.change_switch_texture(li, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(li, tag, PLAT_RAISE_AND_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(li, tag, PLAT_RAISE_AND_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(li, tag, F::RaiseFloorToNearest), false),
            20 => sw!(self.ev_do_plat(li, tag, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(li, tag, PLAT_DOWN_WAIT_UP_STAY, 0), false),
            23 => sw!(self.ev_do_floor(li, tag, F::LowerFloorToLowest), false),
            29 => sw!(self.ev_do_door(li, tag, D::Normal), false),
            41 => sw!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR), false),
            71 => sw!(self.ev_do_floor(li, tag, F::TurboLower), false),
            49 => sw!(self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE), false),
            50 => sw!(self.ev_do_door(li, tag, D::Close), false),
            51 => {
                self.change_switch_texture(li, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(li, tag, F::RaiseFloorCrush), false),
            101 => sw!(self.ev_do_floor(li, tag, F::RaiseFloor), false),
            102 => sw!(self.ev_do_floor(li, tag, F::LowerFloor), false),
            103 => sw!(self.ev_do_door(li, tag, D::Open), false),
            111 => sw!(self.ev_do_door(li, tag, D::BlazeRaise), false),
            112 => sw!(self.ev_do_door(li, tag, D::BlazeOpen), false),
            113 => sw!(self.ev_do_door(li, tag, D::BlazeClose), false),
            122 => sw!(self.ev_do_plat(li, tag, PLAT_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(li, tag, F::RaiseFloorTurbo), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor(li, tag, F::RaiseFloor512), false),
            42 => sw!(self.ev_do_door(li, tag, D::Close), true),
            43 => sw!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR), true),
            45 => sw!(self.ev_do_floor(li, tag, F::LowerFloor), true),
            60 => sw!(self.ev_do_floor(li, tag, F::LowerFloorToLowest), true),
            61 => sw!(self.ev_do_door(li, tag, D::Open), true),
            62 => sw!(self.ev_do_plat(li, tag, PLAT_DOWN_WAIT_UP_STAY, 1), true),
            63 => sw!(self.ev_do_door(li, tag, D::Normal), true),
            64 => sw!(self.ev_do_floor(li, tag, F::RaiseFloor), true),
            66 => sw!(self.ev_do_plat(li, tag, PLAT_RAISE_AND_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(li, tag, PLAT_RAISE_AND_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(li, tag, F::RaiseFloorCrush), true),
            68 => sw!(self.ev_do_plat(li, tag, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(li, tag, F::RaiseFloorToNearest), true),
            70 => sw!(self.ev_do_floor(li, tag, F::TurboLower), true),
            114 => sw!(self.ev_do_door(li, tag, D::BlazeRaise), true),
            115 => sw!(self.ev_do_door(li, tag, D::BlazeOpen), true),
            116 => sw!(self.ev_do_door(li, tag, D::BlazeClose), true),
            123 => sw!(self.ev_do_plat(li, tag, PLAT_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(li, tag, F::RaiseFloorTurbo), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), true),
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(li, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(li, true);
            }
            _ => {}
        }
        true
    }

    // ---------------- sector specials ----------------
    pub fn player_in_special_sector(&mut self, pl: usize) {
        let mo = self.players[pl].mo;
        let sec = self.subsectors[self.mobjs[mo as usize].subsector as usize].sector as usize;
        if self.mobjs[mo as usize].z != self.sectors[sec].floorheight {
            return;
        }
        let lt = self.leveltime;
        match self.sectors[sec].special {
            5 => {
                if self.players[pl].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, NONE, NONE, 10);
                }
            }
            7 => {
                if self.players[pl].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, NONE, NONE, 5);
                }
            }
            16 | 4 => {
                if (self.players[pl].powers[PW_IRONFEET] == 0 || self.rng.p_random() < 5) && lt & 0x1f == 0 {
                    self.damage_mobj(mo, NONE, NONE, 20);
                }
            }
            9 => {
                self.players[pl].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[pl].cheats &= !CF_GODMODE;
                if lt & 0x1f == 0 {
                    self.damage_mobj(mo, NONE, NONE, 20);
                }
                if self.players[pl].health <= 10 {
                    self.exit_level();
                }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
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
        for a in self.anims.iter() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k] as usize;
            if self.lines[li].special == 48 {
                let sn = self.lines[li].sidenum[0] as usize;
                self.sides[sn].textureoffset = self.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..self.buttonlist.len() {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sn = self.lines[b.line as usize].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.sides[sn].toptexture = b.btexture as i16,
                        1 => self.sides[sn].midtexture = b.btexture as i16,
                        _ => self.sides[sn].bottomtexture = b.btexture as i16,
                    }
                    self.start_sound(Origin::Switch(i as u32), SFX_SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.deathmatch != 0 {
            if let Some(v) = self.parm_value("-timer") {
                let t: i32 = v.parse().unwrap_or(0);
                if t > 0 {
                    self.level_timer = true;
                    self.level_time_count = t * 60 * 35;
                }
            }
            if self.check_parm("-avg") != 0 {
                self.level_timer = true;
                self.level_time_count = 20 * 60 * 35;
            }
        }
        for s in 0..self.numsectors {
            let sec = s as u32;
            match self.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(sec),
                2 => self.spawn_strobe_flash(sec, 15, false),
                3 => self.spawn_strobe_flash(sec, 35, false),
                4 => {
                    self.spawn_strobe_flash(sec, 15, false);
                    self.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(sec),
                9 => self.totalsecret += 1,
                10 => {
                    let id = self.new_mover(MoverKind::Door, sec);
                    self.sectors[s].specialdata = id;
                    self.sectors[s].special = 0;
                    let m = &mut self.movers[id as usize];
                    m.direction = 0;
                    m.type_ = DoorType::Normal as i32;
                    m.speed = VDOORSPEED;
                    m.topcountdown = 30 * 35;
                }
                12 => self.spawn_strobe_flash(sec, 35, true),
                13 => self.spawn_strobe_flash(sec, 15, true),
                14 => {
                    let id = self.new_mover(MoverKind::Door, sec);
                    self.sectors[s].specialdata = id;
                    self.sectors[s].special = 0;
                    let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    let m = &mut self.movers[id as usize];
                    m.direction = 2;
                    m.type_ = DoorType::RaiseIn5Mins as i32;
                    m.speed = VDOORSPEED;
                    m.topheight = top;
                    m.topwait = VDOORWAIT;
                    m.topcountdown = 5 * 60 * 35;
                }
                17 => self.spawn_fire_flicker(sec),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.lines.len() {
            if self.lines[i].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    crate::fatal("Too many scrolling wall linedefs");
                }
                self.linespeciallist.push(i as u32);
            }
        }
        self.activeceilings = [NONE; 30];
        self.activeplats = [NONE; 30];
        self.buttonlist = [Button::default(); 16];
    }
}
