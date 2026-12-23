//! Sector and line specials (chapter 08).
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorType {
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
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CeilingType {
    LowerToFloor,
    RaiseToHighest,
    LowerAndCrush,
    CrushAndRaise,
    FastCrushAndRaise,
    SilentCrushAndRaise,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlatType {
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
#[derive(Clone, Copy, PartialEq, Eq)]
enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

#[derive(Clone, Debug)]
pub enum SpecThinker {
    Floor { typ: FloorType, crush: bool, sector: usize, direction: i32, newspecial: i32, texture: usize, dest: Fixed, speed: Fixed },
    Ceiling { typ: CeilingType, sector: usize, bottom: Fixed, top: Fixed, speed: Fixed, crush: bool, direction: i32, tag: i32, olddirection: i32 },
    Plat { typ: PlatType, sector: usize, speed: Fixed, low: Fixed, high: Fixed, wait: i32, count: i32, status: PlatStatus, oldstatus: PlatStatus, crush: bool, tag: i32 },
    FireFlicker { sector: usize, count: i32, maxlight: i32, minlight: i32 },
    LightFlash { sector: usize, count: i32, maxlight: i32, minlight: i32, maxtime: i32, mintime: i32 },
    Strobe { sector: usize, count: i32, minlight: i32, maxlight: i32, darktime: i32, brighttime: i32 },
    Glow { sector: usize, minlight: i32, maxlight: i32, direction: i32 },
}

#[derive(Clone, Copy, Default)]
pub struct Button {
    pub line: usize,
    pub where_: u8,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: Option<usize>, // sector
}

#[derive(Clone)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(Default)]
pub struct SpecState {
    pub activeplats: Vec<Option<usize>>,
    pub activeceilings: Vec<Option<usize>>,
    pub buttons: Vec<Button>,
    pub switchlist: Vec<i32>,
    pub anims: Vec<Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<usize>,
    pub linespecials: Vec<usize>,
}

const MAXPLATS: usize = 30;
const MAXCEILINGS: usize = 30;
const MAXBUTTONS: usize = 16;
const BUTTONTIME: i32 = 35;

const SWITCHES: &[(&str, &str, i32)] = &[
    ("SW1BRCOM", "SW2BRCOM", 1),
    ("SW1BRN1", "SW2BRN1", 1),
    ("SW1BRN2", "SW2BRN2", 1),
    ("SW1BRNGN", "SW2BRNGN", 1),
    ("SW1BROWN", "SW2BROWN", 1),
    ("SW1COMM", "SW2COMM", 1),
    ("SW1COMP", "SW2COMP", 1),
    ("SW1DIRT", "SW2DIRT", 1),
    ("SW1EXIT", "SW2EXIT", 1),
    ("SW1GRAY", "SW2GRAY", 1),
    ("SW1GRAY1", "SW2GRAY1", 1),
    ("SW1METAL", "SW2METAL", 1),
    ("SW1PIPE", "SW2PIPE", 1),
    ("SW1SLAD", "SW2SLAD", 1),
    ("SW1STARG", "SW2STARG", 1),
    ("SW1STON1", "SW2STON1", 1),
    ("SW1STON2", "SW2STON2", 1),
    ("SW1STONE", "SW2STONE", 1),
    ("SW1STRTN", "SW2STRTN", 1),
    ("SW1BLUE", "SW2BLUE", 2),
    ("SW1CMT", "SW2CMT", 2),
    ("SW1GARG", "SW2GARG", 2),
    ("SW1GSTON", "SW2GSTON", 2),
    ("SW1HOT", "SW2HOT", 2),
    ("SW1LION", "SW2LION", 2),
    ("SW1SATYR", "SW2SATYR", 2),
    ("SW1SKIN", "SW2SKIN", 2),
    ("SW1VINE", "SW2VINE", 2),
    ("SW1WOOD", "SW2WOOD", 2),
    ("SW1PANEL", "SW2PANEL", 3),
    ("SW1ROCK", "SW2ROCK", 3),
    ("SW1MET2", "SW2MET2", 3),
    ("SW1WDMET", "SW2WDMET", 3),
    ("SW1BRIK", "SW2BRIK", 3),
    ("SW1MOD1", "SW2MOD1", 3),
    ("SW1ZIM", "SW2ZIM", 3),
    ("SW1STON6", "SW2STON6", 3),
    ("SW1TEK", "SW2TEK", 3),
    ("SW1MARB", "SW2MARB", 3),
    ("SW1SKULL", "SW2SKULL", 3),
];

const ANIMDEFS: &[(bool, &str, &str, i32)] = &[
    (false, "NUKAGE3", "NUKAGE1", 8),
    (false, "FWATER4", "FWATER1", 8),
    (false, "SWATER4", "SWATER1", 8),
    (false, "LAVA4", "LAVA1", 8),
    (false, "BLOOD3", "BLOOD1", 8),
    (false, "RROCK08", "RROCK05", 8),
    (false, "SLIME04", "SLIME01", 8),
    (false, "SLIME08", "SLIME05", 8),
    (false, "SLIME12", "SLIME09", 8),
    (true, "BLODGR4", "BLODGR1", 8),
    (true, "SLADRIP3", "SLADRIP1", 8),
    (true, "BLODRIP4", "BLODRIP1", 8),
    (true, "FIREWALL", "FIREWALA", 8),
    (true, "GSTFONT3", "GSTFONT1", 8),
    (true, "FIRELAVA", "FIRELAV3", 8),
    (true, "FIREMAG3", "FIREMAG1", 8),
    (true, "FIREBLU2", "FIREBLU1", 8),
    (true, "ROCKRED3", "ROCKRED1", 8),
    (true, "BFALL4", "BFALL1", 8),
    (true, "SFALL4", "SFALL1", 8),
    (true, "WFALL4", "WFALL1", 8),
    (true, "DBRAIN4", "DBRAIN1", 8),
];

impl SpecState {
    /// P_InitPicAnims and P_InitSwitchList
    pub fn init(&mut self, assets: &Assets, commercial: bool) {
        self.anims.clear();
        for &(istex, end, start, speed) in ANIMDEFS {
            let (s, e) = if istex {
                match (assets.texture_map.get(start), assets.texture_map.get(end)) {
                    (Some(&s), Some(&e)) => (s as i32, e as i32),
                    _ => continue,
                }
            } else {
                match (assets.flat_map.get(start), assets.flat_map.get(end)) {
                    (Some(&s), Some(&e)) => (s as i32, e as i32),
                    _ => continue,
                }
            };
            let numpics = e - s + 1;
            if numpics < 2 {
                continue;
            }
            self.anims.push(Anim { istexture: istex, picnum: e, basepic: s, numpics, speed });
        }
        let episode = if commercial { 3 } else { 2 };
        self.switchlist.clear();
        for &(a, b, ep) in SWITCHES {
            if ep <= episode {
                self.switchlist.push(assets.texture_num(a));
                self.switchlist.push(assets.texture_num(b));
            }
        }
        self.texturetranslation = (0..assets.textures.len() as i32 + 1).collect();
        self.flattranslation = (0..assets.flats.len() + 1).collect();
    }
}

impl Game {
    // ---------------- helpers ----------------
    pub fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == Some(sec) { l.backsector } else { l.frontsector }
    }
    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.level.sectors[sec].floorheight;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                floor = floor.min(self.level.sectors[o].floorheight);
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                floor = floor.max(self.level.sectors[o].floorheight);
            }
        }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut list = Vec::new();
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                if self.level.sectors[o].floorheight > current {
                    list.push(self.level.sectors[o].floorheight);
                }
            }
        }
        list.into_iter().min().unwrap_or(current)
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = MAXINT;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                h = h.min(self.level.sectors[o].ceilingheight);
            }
        }
        h
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                h = h.max(self.level.sectors[o].ceilingheight);
            }
        }
        h
    }
    fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                min = min.min(self.level.sectors[o].lightlevel);
            }
        }
        min
    }
    fn sectors_with_tag(&self, tag: i32) -> Vec<usize> {
        (0..self.level.sectors.len()).filter(|&i| self.level.sectors[i].tag == tag).collect()
    }

    fn spec_mut(&mut self, id: usize) -> &mut SpecThinker {
        match &mut self.thinkers[id] {
            Some(Thinker::Spec(s)) => s,
            _ => panic!("not a special"),
        }
    }
    fn remove_spec(&mut self, id: usize, sector: usize) {
        self.level.sectors[sector].specialdata = None;
        self.thinkers[id] = None;
    }

    // ---------------- planes ----------------
    fn move_plane(&mut self, sector: usize, speed: Fixed, dest: Fixed, crush: bool, ceiling: bool, direction: i32) -> MoveResult {
        macro_rules! h {
            () => {
                if ceiling { self.level.sectors[sector].ceilingheight } else { self.level.sectors[sector].floorheight }
            };
        }
        macro_rules! set {
            ($v:expr) => {{
                let v = $v;
                if ceiling {
                    self.level.sectors[sector].ceilingheight = v
                } else {
                    self.level.sectors[sector].floorheight = v
                }
            }};
        }
        let cur = h!();
        if direction == -1 {
            if cur - speed < dest {
                set!(dest);
                if self.change_sector(sector, crush) {
                    set!(cur);
                    self.change_sector(sector, crush);
                }
                return MoveResult::PastDest;
            }
            set!(cur - speed);
            if self.change_sector(sector, crush) {
                if ceiling && crush {
                    return MoveResult::Crushed;
                }
                set!(cur);
                self.change_sector(sector, crush);
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if cur + speed > dest {
                set!(dest);
                if self.change_sector(sector, crush) {
                    set!(cur);
                    self.change_sector(sector, crush);
                }
                return MoveResult::PastDest;
            }
            set!(cur + speed);
            let flag = self.change_sector(sector, crush);
            if flag && !ceiling {
                if crush {
                    return MoveResult::Crushed;
                }
                set!(cur);
                self.change_sector(sector, crush);
                return MoveResult::Crushed;
            }
        }
        MoveResult::Ok
    }

    pub fn spec_thinker(&mut self, id: usize) {
        let Some(Thinker::Spec(th)) = &self.thinkers[id] else { return };
        match th.clone() {
            SpecThinker::Floor { typ, crush, sector, direction, newspecial, texture, dest, speed } => {
                let res = self.move_plane(sector, speed, dest, crush, false, direction);
                if self.leveltime & 7 == 0 {
                    self.sector_sound(sector, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    if (direction == 1 && typ == FloorType::DonutRaise) || (direction == -1 && typ == FloorType::LowerAndChange) {
                        self.level.sectors[sector].special = newspecial;
                        self.level.sectors[sector].floorpic = texture;
                    }
                    self.remove_spec(id, sector);
                    self.sector_sound(sector, SFX_PSTOP);
                }
            }
            SpecThinker::Ceiling { typ, sector, bottom, top, speed, crush, direction, .. } => match direction {
                1 => {
                    let res = self.move_plane(sector, speed, top, false, true, 1);
                    if self.leveltime & 7 == 0 && typ != CeilingType::SilentCrushAndRaise {
                        self.sector_sound(sector, SFX_STNMOV);
                    }
                    if res == MoveResult::PastDest {
                        match typ {
                            CeilingType::RaiseToHighest => self.remove_active_ceiling(id),
                            CeilingType::SilentCrushAndRaise | CeilingType::FastCrushAndRaise | CeilingType::CrushAndRaise => {
                                if typ == CeilingType::SilentCrushAndRaise {
                                    self.sector_sound(sector, SFX_PSTOP);
                                }
                                if let SpecThinker::Ceiling { direction, .. } = self.spec_mut(id) {
                                    *direction = -1;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                -1 => {
                    let res = self.move_plane(sector, speed, bottom, crush, true, -1);
                    if self.leveltime & 7 == 0 && typ != CeilingType::SilentCrushAndRaise {
                        self.sector_sound(sector, SFX_STNMOV);
                    }
                    if res == MoveResult::PastDest {
                        match typ {
                            CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::FastCrushAndRaise => {
                                if typ == CeilingType::SilentCrushAndRaise {
                                    self.sector_sound(sector, SFX_PSTOP);
                                }
                                if let SpecThinker::Ceiling { direction, speed, .. } = self.spec_mut(id) {
                                    if typ != CeilingType::FastCrushAndRaise {
                                        *speed = FRACUNIT;
                                    }
                                    *direction = 1;
                                }
                            }
                            CeilingType::LowerAndCrush | CeilingType::LowerToFloor => self.remove_active_ceiling(id),
                            _ => {}
                        }
                    } else if res == MoveResult::Crushed {
                        if matches!(typ, CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::LowerAndCrush) {
                            if let SpecThinker::Ceiling { speed, .. } = self.spec_mut(id) {
                                *speed = FRACUNIT / 8;
                            }
                        }
                    }
                }
                _ => {}
            },
            SpecThinker::Plat { typ, sector, speed, low, high, wait, count, status, crush, .. } => match status {
                PlatStatus::Up => {
                    let res = self.move_plane(sector, speed, high, crush, false, 1);
                    if (typ == PlatType::RaiseAndChange || typ == PlatType::RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                        self.sector_sound(sector, SFX_STNMOV);
                    }
                    if res == MoveResult::Crushed && !crush {
                        if let SpecThinker::Plat { count, status, .. } = self.spec_mut(id) {
                            *count = wait;
                            *status = PlatStatus::Down;
                        }
                        self.sector_sound(sector, SFX_PSTART);
                    } else if res == MoveResult::PastDest {
                        if let SpecThinker::Plat { count, status, .. } = self.spec_mut(id) {
                            *count = wait;
                            *status = PlatStatus::Waiting;
                        }
                        self.sector_sound(sector, SFX_PSTOP);
                        if typ != PlatType::PerpetualRaise {
                            self.remove_active_plat(id);
                        }
                    }
                }
                PlatStatus::Down => {
                    let res = self.move_plane(sector, speed, low, false, false, -1);
                    if res == MoveResult::PastDest {
                        if let SpecThinker::Plat { count, status, .. } = self.spec_mut(id) {
                            *count = wait;
                            *status = PlatStatus::Waiting;
                        }
                        self.sector_sound(sector, SFX_PSTOP);
                    }
                }
                PlatStatus::Waiting => {
                    let c = count - 1;
                    let fh = self.level.sectors[sector].floorheight;
                    if let SpecThinker::Plat { count, status, .. } = self.spec_mut(id) {
                        *count = c;
                        if c == 0 {
                            *status = if fh == low { PlatStatus::Up } else { PlatStatus::Down };
                        }
                    }
                    if c == 0 {
                        self.sector_sound(sector, SFX_PSTART);
                    }
                }
                PlatStatus::InStasis => {}
            },
            SpecThinker::FireFlicker { sector, count, maxlight, minlight } => {
                let c = count - 1;
                if c != 0 {
                    if let SpecThinker::FireFlicker { count, .. } = self.spec_mut(id) {
                        *count = c;
                    }
                    return;
                }
                let amount = (self.rng.p_random() & 3) * 16;
                let s = &mut self.level.sectors[sector];
                if s.lightlevel - amount < minlight {
                    s.lightlevel = minlight;
                } else {
                    s.lightlevel = maxlight - amount;
                }
                if let SpecThinker::FireFlicker { count, .. } = self.spec_mut(id) {
                    *count = 4;
                }
            }
            SpecThinker::LightFlash { sector, count, maxlight, minlight, maxtime, mintime } => {
                let c = count - 1;
                if c != 0 {
                    if let SpecThinker::LightFlash { count, .. } = self.spec_mut(id) {
                        *count = c;
                    }
                    return;
                }
                let nc;
                if self.level.sectors[sector].lightlevel == maxlight {
                    self.level.sectors[sector].lightlevel = minlight;
                    nc = (self.rng.p_random() & mintime) + 1;
                } else {
                    self.level.sectors[sector].lightlevel = maxlight;
                    nc = (self.rng.p_random() & maxtime) + 1;
                }
                if let SpecThinker::LightFlash { count, .. } = self.spec_mut(id) {
                    *count = nc;
                }
            }
            SpecThinker::Strobe { sector, count, minlight, maxlight, darktime, brighttime } => {
                let c = count - 1;
                if c != 0 {
                    if let SpecThinker::Strobe { count, .. } = self.spec_mut(id) {
                        *count = c;
                    }
                    return;
                }
                let nc;
                if self.level.sectors[sector].lightlevel == minlight {
                    self.level.sectors[sector].lightlevel = maxlight;
                    nc = brighttime;
                } else {
                    self.level.sectors[sector].lightlevel = minlight;
                    nc = darktime;
                }
                if let SpecThinker::Strobe { count, .. } = self.spec_mut(id) {
                    *count = nc;
                }
            }
            SpecThinker::Glow { sector, minlight, maxlight, direction } => {
                let s = &mut self.level.sectors[sector];
                let mut d = direction;
                if d == -1 {
                    s.lightlevel -= 8;
                    if s.lightlevel <= minlight {
                        s.lightlevel += 8;
                        d = 1;
                    }
                } else if d == 1 {
                    s.lightlevel += 8;
                    if s.lightlevel >= maxlight {
                        s.lightlevel -= 8;
                        d = -1;
                    }
                }
                if let SpecThinker::Glow { direction, .. } = self.spec_mut(id) {
                    *direction = d;
                }
            }
        }
    }

    // ---------------- floors ----------------
    fn new_floor(&mut self, sec: usize, th: SpecThinker) -> usize {
        let id = self.add_thinker(Thinker::Spec(th));
        self.level.sectors[sec].specialdata = Some(id);
        id
    }

    pub fn ev_do_floor(&mut self, line: usize, ft: FloorType) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for sec in self.sectors_with_tag(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.level.sectors[sec].floorheight;
            let mut direction = 1;
            let mut speed = FRACUNIT;
            let mut crush = false;
            let mut newspecial = 0;
            let mut texture = 0;
            let dest;
            match ft {
                FloorType::LowerFloor => {
                    direction = -1;
                    dest = self.find_highest_floor_surrounding(sec);
                }
                FloorType::LowerFloorToLowest => {
                    direction = -1;
                    dest = self.find_lowest_floor_surrounding(sec);
                }
                FloorType::TurboLower => {
                    direction = -1;
                    speed = FRACUNIT * 4;
                    let mut d = self.find_highest_floor_surrounding(sec);
                    if d != fh {
                        d += 8 * FRACUNIT;
                    }
                    dest = d;
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    crush = ft == FloorType::RaiseFloorCrush;
                    let mut d = self.find_lowest_ceiling_surrounding(sec);
                    if d > self.level.sectors[sec].ceilingheight {
                        d = self.level.sectors[sec].ceilingheight;
                    }
                    if crush {
                        d -= 8 * FRACUNIT;
                    }
                    dest = d;
                }
                FloorType::RaiseFloorTurbo => {
                    speed = FRACUNIT * 4;
                    dest = self.find_next_highest_floor(sec, fh);
                }
                FloorType::RaiseFloorToNearest => dest = self.find_next_highest_floor(sec, fh),
                FloorType::RaiseFloor24 => dest = fh + 24 * FRACUNIT,
                FloorType::RaiseFloor512 => dest = fh + 512 * FRACUNIT,
                FloorType::RaiseFloor24AndChange => {
                    dest = fh + 24 * FRACUNIT;
                    if let Some(fs) = self.level.lines[line].frontsector {
                        self.level.sectors[sec].floorpic = self.level.sectors[fs].floorpic;
                        self.level.sectors[sec].special = self.level.sectors[fs].special;
                    }
                }
                FloorType::RaiseToTexture => {
                    let mut minsize = MAXINT;
                    for &l in &self.level.sectors[sec].lines.clone() {
                        if self.level.lines[l].flags & ML_TWOSIDED != 0 {
                            for s in 0..2 {
                                if let Some(side) = self.level.side_of_line(l, s) {
                                    let tex = side.bottomtexture.max(0) as usize;
                                    if let Some(t) = self.assets.textures.get(tex) {
                                        if (t.height << FRACBITS) < minsize {
                                            minsize = t.height << FRACBITS;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    dest = fh.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    direction = -1;
                    let d = self.find_lowest_floor_surrounding(sec);
                    dest = d;
                    texture = self.level.sectors[sec].floorpic;
                    for &l in &self.level.sectors[sec].lines.clone() {
                        if self.level.lines[l].flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        let s0 = self.level.side_of_line(l, 0).map(|s| s.sector);
                        let other = if s0 == Some(sec) { self.level.side_of_line(l, 1).map(|s| s.sector) } else { s0 };
                        if let Some(o) = other {
                            if self.level.sectors[o].floorheight == d {
                                texture = self.level.sectors[o].floorpic;
                                newspecial = self.level.sectors[o].special;
                                break;
                            }
                        }
                    }
                }
                FloorType::DonutRaise => dest = fh,
            }
            self.new_floor(sec, SpecThinker::Floor { typ: ft, crush, sector: sec, direction, newspecial, texture, dest, speed });
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        let (speed, stairsize) = if turbo { (FRACUNIT * 4, 16 * FRACUNIT) } else { (FRACUNIT / 4, 8 * FRACUNIT) };
        let mut secnum: i32 = -1;
        loop {
            secnum = match (secnum + 1..self.level.sectors.len() as i32).find(|&i| self.level.sectors[i as usize].tag == tag) {
                Some(s) => s,
                None => break,
            };
            let mut sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[sec].floorheight + stairsize;
            self.new_floor(sec, SpecThinker::Floor { typ: FloorType::LowerFloor, crush: false, sector: sec, direction: 1, newspecial: 0, texture: 0, dest: height, speed });
            let texture = self.level.sectors[sec].floorpic;
            let mut cur = sec;
            loop {
                let mut ok = false;
                for &l in &self.level.sectors[cur].lines.clone() {
                    let ln = &self.level.lines[l];
                    if ln.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if ln.frontsector != Some(cur) {
                        continue;
                    }
                    let Some(tsec) = ln.backsector else { continue };
                    if self.level.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height += stairsize;
                    if self.level.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    cur = tsec;
                    self.new_floor(sec, SpecThinker::Floor { typ: FloorType::LowerFloor, crush: false, sector: sec, direction: 1, newspecial: 0, texture: 0, dest: height, speed });
                    ok = true;
                    break;
                }
                if !ok {
                    break;
                }
            }
            // note: the original continues the tag search from the last stair sector
            secnum = cur as i32;
        }
        rtn
    }

    pub fn ev_do_donut(&mut self, line: usize) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for s1 in self.sectors_with_tag(tag) {
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let Some(&l0) = self.level.sectors[s1].lines.first() else { continue };
            let Some(s2) = self.next_sector(l0, s1) else { continue };
            for &l in &self.level.sectors[s2].lines.clone() {
                let ln = &self.level.lines[l];
                if ln.backsector == Some(s1) {
                    continue;
                }
                let Some(s3) = ln.backsector else { continue };
                let (pic, fh) = (self.level.sectors[s3].floorpic, self.level.sectors[s3].floorheight);
                self.new_floor(s2, SpecThinker::Floor { typ: FloorType::DonutRaise, crush: false, sector: s2, direction: 1, newspecial: 0, texture: pic, dest: fh, speed: FRACUNIT / 2 });
                self.new_floor(s1, SpecThinker::Floor { typ: FloorType::LowerFloor, crush: false, sector: s1, direction: -1, newspecial: 0, texture: 0, dest: fh, speed: FRACUNIT / 2 });
                break;
            }
        }
        rtn
    }

    // ---------------- ceilings ----------------
    pub fn ev_do_ceiling(&mut self, line: usize, ct: CeilingType) -> bool {
        let tag = self.level.lines[line].tag;
        if matches!(ct, CeilingType::FastCrushAndRaise | CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise) {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut rtn = false;
        for sec in self.sectors_with_tag(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = &self.level.sectors[sec];
            let (mut top, mut bottom, mut direction, mut speed, mut crush) = (0, 0, 0, FRACUNIT, false);
            match ct {
                CeilingType::FastCrushAndRaise => {
                    crush = true;
                    top = s.ceilingheight;
                    bottom = s.floorheight + 8 * FRACUNIT;
                    direction = -1;
                    speed = FRACUNIT * 2;
                }
                CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::LowerAndCrush | CeilingType::LowerToFloor => {
                    if matches!(ct, CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise) {
                        crush = true;
                        top = s.ceilingheight;
                    }
                    bottom = s.floorheight;
                    if ct != CeilingType::LowerToFloor {
                        bottom += 8 * FRACUNIT;
                    }
                    direction = -1;
                }
                CeilingType::RaiseToHighest => {
                    top = self.find_highest_ceiling_surrounding(sec);
                    direction = 1;
                }
            }
            let stag = self.level.sectors[sec].tag;
            let id = self.add_thinker(Thinker::Spec(SpecThinker::Ceiling { typ: ct, sector: sec, bottom, top, speed, crush, direction, tag: stag, olddirection: 0 }));
            self.level.sectors[sec].specialdata = Some(id);
            if self.spec.activeceilings.len() < MAXCEILINGS {
                self.spec.activeceilings.resize(MAXCEILINGS, None);
            }
            if let Some(slot) = self.spec.activeceilings.iter_mut().find(|s| s.is_none()) {
                *slot = Some(id);
            }
        }
        rtn
    }
    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..self.spec.activeceilings.len() {
            if self.spec.activeceilings[i] == Some(id) {
                if let Some(Thinker::Spec(SpecThinker::Ceiling { sector, .. })) = &self.thinkers[id] {
                    let s = *sector;
                    self.remove_spec(id, s);
                }
                self.spec.activeceilings[i] = None;
                break;
            }
        }
    }
    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..self.spec.activeceilings.len() {
            if let Some(id) = self.spec.activeceilings[i] {
                if let Some(Thinker::Spec(SpecThinker::Ceiling { tag: t, direction, olddirection, .. })) = &mut self.thinkers[id] {
                    if *t == tag && *direction == 0 {
                        *direction = *olddirection;
                    }
                }
            }
        }
    }
    fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for i in 0..self.spec.activeceilings.len() {
            if let Some(id) = self.spec.activeceilings[i] {
                if let Some(Thinker::Spec(SpecThinker::Ceiling { tag: t, direction, olddirection, .. })) = &mut self.thinkers[id] {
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

    // ---------------- plats ----------------
    pub fn ev_do_plat(&mut self, line: usize, pt: PlatType, amount: i32) -> bool {
        let tag = self.level.lines[line].tag;
        if pt == PlatType::PerpetualRaise {
            self.activate_in_stasis_plat(tag);
        }
        let mut rtn = false;
        for sec in self.sectors_with_tag(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.level.sectors[sec].floorheight;
            let (mut speed, mut low, mut high, mut wait, mut status) = (FRACUNIT, 0, 0, 0, PlatStatus::Up);
            let frontpic = self.level.side_of_line(line, 0).map(|s| self.level.sectors[s.sector].floorpic);
            match pt {
                PlatType::RaiseToNearestAndChange => {
                    speed = FRACUNIT / 2;
                    if let Some(p) = frontpic {
                        self.level.sectors[sec].floorpic = p;
                    }
                    high = self.find_next_highest_floor(sec, fh);
                    self.level.sectors[sec].special = 0;
                    self.sector_sound(sec, SFX_STNMOV);
                }
                PlatType::RaiseAndChange => {
                    speed = FRACUNIT / 2;
                    if let Some(p) = frontpic {
                        self.level.sectors[sec].floorpic = p;
                    }
                    high = fh + amount * FRACUNIT;
                    self.sector_sound(sec, SFX_STNMOV);
                }
                PlatType::DownWaitUpStay | PlatType::BlazeDWUS => {
                    speed = if pt == PlatType::BlazeDWUS { FRACUNIT * 8 } else { FRACUNIT * 4 };
                    low = self.find_lowest_floor_surrounding(sec).min(fh);
                    high = fh;
                    wait = 35 * 3;
                    status = PlatStatus::Down;
                    self.sector_sound(sec, SFX_PSTART);
                }
                PlatType::PerpetualRaise => {
                    low = self.find_lowest_floor_surrounding(sec).min(fh);
                    high = self.find_highest_floor_surrounding(sec).max(fh);
                    wait = 35 * 3;
                    status = if self.rng.p_random() & 1 != 0 { PlatStatus::Down } else { PlatStatus::Up };
                    self.sector_sound(sec, SFX_PSTART);
                }
            }
            let id = self.add_thinker(Thinker::Spec(SpecThinker::Plat { typ: pt, sector: sec, speed, low, high, wait, count: 0, status, oldstatus: status, crush: false, tag }));
            self.level.sectors[sec].specialdata = Some(id);
            if self.spec.activeplats.len() < MAXPLATS {
                self.spec.activeplats.resize(MAXPLATS, None);
            }
            if let Some(slot) = self.spec.activeplats.iter_mut().find(|s| s.is_none()) {
                *slot = Some(id);
            }
        }
        rtn
    }
    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..self.spec.activeplats.len() {
            if self.spec.activeplats[i] == Some(id) {
                if let Some(Thinker::Spec(SpecThinker::Plat { sector, .. })) = &self.thinkers[id] {
                    let s = *sector;
                    self.remove_spec(id, s);
                }
                self.spec.activeplats[i] = None;
                return;
            }
        }
    }
    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..self.spec.activeplats.len() {
            if let Some(id) = self.spec.activeplats[i] {
                if let Some(Thinker::Spec(SpecThinker::Plat { tag: t, status, oldstatus, .. })) = &mut self.thinkers[id] {
                    if *t == tag && *status == PlatStatus::InStasis {
                        *status = *oldstatus;
                    }
                }
            }
        }
    }
    fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.level.lines[line].tag;
        for i in 0..self.spec.activeplats.len() {
            if let Some(id) = self.spec.activeplats[i] {
                if let Some(Thinker::Spec(SpecThinker::Plat { tag: t, status, oldstatus, .. })) = &mut self.thinkers[id] {
                    if *status != PlatStatus::InStasis && *t == tag {
                        *oldstatus = *status;
                        *status = PlatStatus::InStasis;
                    }
                }
            }
        }
    }

    // ---------------- lights ----------------
    fn spawn_strobe(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        let count = if !in_sync { (self.rng.p_random() & 7) + 1 } else { 1 };
        let id = self.add_thinker(Thinker::Spec(SpecThinker::Strobe { sector: sec, count, minlight, maxlight, darktime: fast_or_slow, brighttime: 5 }));
        self.level.sectors[sec].specialdata = Some(id);
    }
    fn ev_start_light_strobing(&mut self, line: usize) {
        let tag = self.level.lines[line].tag;
        for sec in self.sectors_with_tag(tag) {
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe(sec, 35, false);
        }
    }
    fn ev_turn_tag_lights_off(&mut self, line: usize) {
        let tag = self.level.lines[line].tag;
        for sec in self.sectors_with_tag(tag) {
            let mut min = self.level.sectors[sec].lightlevel;
            for &l in &self.level.sectors[sec].lines {
                if let Some(o) = self.next_sector(l, sec) {
                    min = min.min(self.level.sectors[o].lightlevel);
                }
            }
            self.level.sectors[sec].lightlevel = min;
        }
    }
    fn ev_light_turn_on(&mut self, line: usize, mut bright: i32) {
        let tag = self.level.lines[line].tag;
        for sec in self.sectors_with_tag(tag) {
            if bright == 0 {
                for &l in &self.level.sectors[sec].lines {
                    if let Some(o) = self.next_sector(l, sec) {
                        if self.level.sectors[o].lightlevel > bright {
                            bright = self.level.sectors[o].lightlevel;
                        }
                    }
                }
            }
            self.level.sectors[sec].lightlevel = bright;
        }
    }

    /// P_SpawnSpecials
    pub fn spawn_specials(&mut self) {
        for sec in 0..self.level.sectors.len() {
            let ll = self.level.sectors[sec].lightlevel;
            match self.level.sectors[sec].special {
                1 => {
                    let minlight = self.find_min_surrounding_light(sec, ll);
                    self.level.sectors[sec].special = 0;
                    let count = (self.rng.p_random() & 64) + 1;
                    let id = self.add_thinker(Thinker::Spec(SpecThinker::LightFlash { sector: sec, count, maxlight: ll, minlight, maxtime: 64, mintime: 7 }));
                    self.level.sectors[sec].specialdata = Some(id);
                }
                2 => self.spawn_strobe(sec, 15, false),
                3 => self.spawn_strobe(sec, 35, false),
                4 => {
                    self.spawn_strobe(sec, 15, false);
                    self.level.sectors[sec].special = 4;
                }
                8 => {
                    let minlight = self.find_min_surrounding_light(sec, ll);
                    self.level.sectors[sec].special = 0;
                    let id = self.add_thinker(Thinker::Spec(SpecThinker::Glow { sector: sec, minlight, maxlight: ll, direction: -1 }));
                    self.level.sectors[sec].specialdata = Some(id);
                }
                9 => self.totalsecret += 1,
                12 => self.spawn_strobe(sec, 35, true),
                13 => self.spawn_strobe(sec, 15, true),
                17 => {
                    let minlight = self.find_min_surrounding_light(sec, ll) + 16;
                    self.level.sectors[sec].special = 0;
                    let id = self.add_thinker(Thinker::Spec(SpecThinker::FireFlicker { sector: sec, count: 4, maxlight: ll, minlight }));
                    self.level.sectors[sec].specialdata = Some(id);
                }
                _ => {}
            }
        }
        self.spec.linespecials = (0..self.level.lines.len()).filter(|&i| self.level.lines[i].special == 48).collect();
        self.spec.activeceilings = vec![None; MAXCEILINGS];
        self.spec.activeplats = vec![None; MAXPLATS];
        self.spec.buttons = vec![Button::default(); MAXBUTTONS];
    }

    /// P_UpdateSpecials
    pub fn update_specials(&mut self) {
        let lt = self.leveltime;
        for a in &self.spec.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture {
                    self.spec.texturetranslation[i as usize] = pic;
                } else {
                    self.spec.flattranslation[i as usize] = pic as usize;
                }
            }
        }
        for &l in &self.spec.linespecials {
            if self.level.lines[l].special == 48 {
                let s = self.level.lines[l].sidenum[0] as usize;
                self.level.sides[s].textureoffset += FRACUNIT;
            }
        }
        for i in 0..self.spec.buttons.len() {
            if self.spec.buttons[i].btimer != 0 {
                self.spec.buttons[i].btimer -= 1;
                if self.spec.buttons[i].btimer == 0 {
                    let b = self.spec.buttons[i];
                    let s = self.level.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.level.sides[s].toptexture = b.btexture,
                        1 => self.level.sides[s].midtexture = b.btexture,
                        _ => self.level.sides[s].bottomtexture = b.btexture,
                    }
                    if let Some(sec) = b.soundorg {
                        self.sector_sound(sec, SFX_SWTCHN);
                    }
                    self.spec.buttons[i] = Button::default();
                }
            }
        }
    }

    // ---------------- switches ----------------
    fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.level.lines[line].special = 0;
        }
        let s = self.level.lines[line].sidenum[0] as usize;
        let (top, mid, bot) = (self.level.sides[s].toptexture, self.level.sides[s].midtexture, self.level.sides[s].bottomtexture);
        let sound = SFX_SWTCHN;
        for i in 0..self.spec.switchlist.len() {
            let sw = self.spec.switchlist[i];
            let w = if sw == top {
                0
            } else if sw == mid {
                1
            } else if sw == bot {
                2
            } else {
                continue;
            };
            match self.spec.buttons.first().and_then(|b| b.soundorg) {
                Some(sec) => self.sector_sound(sec, sound),
                None => self.start_sound(None, sound),
            }
            let other = self.spec.switchlist[i ^ 1];
            match w {
                0 => self.level.sides[s].toptexture = other,
                1 => self.level.sides[s].midtexture = other,
                _ => self.level.sides[s].bottomtexture = other,
            }
            if use_again {
                self.start_button(line, w, sw, BUTTONTIME);
            }
            return;
        }
    }
    fn start_button(&mut self, line: usize, w: u8, tex: i32, time: i32) {
        if self.spec.buttons.iter().any(|b| b.btimer != 0 && b.line == line) {
            return;
        }
        let fs = self.level.lines[line].frontsector;
        if let Some(b) = self.spec.buttons.iter_mut().find(|b| b.btimer == 0) {
            *b = Button { line, where_: w, btexture: tex, btimer: time, soundorg: fs };
        }
    }

    // ---------------- teleport ----------------
    fn ev_teleport(&mut self, line: usize, side: usize, thing: usize) -> bool {
        if self.mo(thing).flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.level.lines[line].tag;
        for i in 0..self.level.sectors.len() {
            if self.level.sectors[i].tag != tag {
                continue;
            }
            for th in 0..self.thinkers.len() {
                let Some(Thinker::Mobj(m)) = &self.thinkers[th] else { continue };
                if m.typ != MT_TELEPORTMAN {
                    continue;
                }
                if self.level.subsectors[m.subsector].sector != i {
                    continue;
                }
                let (mx, my, mangle) = (m.x, m.y, m.angle);
                let (oldx, oldy, oldz) = (self.mo(thing).x, self.mo(thing).y, self.mo(thing).z);
                let racer_f = self.mo(thing).racer.map(|_| self.racer_f(thing));
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                let fz = self.mo(thing).floorz;
                self.mo_mut(thing).z = fz;
                if let Some(p) = self.mo(thing).player {
                    self.players[p].viewz = fz + self.players[p].viewheight;
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TFOG);
                self.start_sound(Some(fog), SFX_TELEPT);
                let an = (mangle >> ANGLETOFINESHIFT) as usize;
                let fog = self.spawn_mobj(mx + 20 * t().cos(an), my + 20 * t().sin(an), fz, MT_TFOG);
                self.start_sound(Some(fog), SFX_TELEPT);
                if self.mo(thing).player.is_some() && racer_f.is_none() {
                    self.mo_mut(thing).reactiontime = 18;
                }
                let m = self.mo_mut(thing);
                m.angle = mangle;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
                if let Some(f) = racer_f {
                    self.set_fg(thing, f, 0);
                    self.snapped.push(thing);
                }
                return true;
            }
        }
        false
    }

    // ---------------- line activation ----------------
    /// P_CrossSpecialLine
    pub fn cross_special_line(&mut self, line: usize, side: usize, thing: usize) {
        let special = self.level.lines[line].special;
        let m = self.mo(thing);
        let is_player = m.player.is_some();
        if !is_player {
            if matches!(m.typ, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT) {
                return;
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let racer = m.racer.is_some();
        let once = |g: &mut Game| g.level.lines[line].special = 0;
        use CeilingType as C;
        use FloorType as F;
        use PlatType as P;
        match special {
            5 => { self.ev_do_floor(line, F::RaiseFloor); once(self); }
            6 => { self.ev_do_ceiling(line, C::FastCrushAndRaise); once(self); }
            8 => { self.ev_build_stairs(line, false); once(self); }
            10 => { self.ev_do_plat(line, P::DownWaitUpStay, 0); once(self); }
            12 => { self.ev_light_turn_on(line, 0); once(self); }
            13 => { self.ev_light_turn_on(line, 255); once(self); }
            17 => { self.ev_start_light_strobing(line); once(self); }
            19 => { self.ev_do_floor(line, F::LowerFloor); once(self); }
            22 => { self.ev_do_plat(line, P::RaiseToNearestAndChange, 0); once(self); }
            25 => { self.ev_do_ceiling(line, C::CrushAndRaise); once(self); }
            30 => { self.ev_do_floor(line, F::RaiseToTexture); once(self); }
            35 => { self.ev_light_turn_on(line, 35); once(self); }
            36 => { self.ev_do_floor(line, F::TurboLower); once(self); }
            37 => { self.ev_do_floor(line, F::LowerAndChange); once(self); }
            38 => { self.ev_do_floor(line, F::LowerFloorToLowest); once(self); }
            39 => { self.ev_teleport(line, side, thing); once(self); }
            40 => { self.ev_do_ceiling(line, C::RaiseToHighest); self.ev_do_floor(line, F::LowerFloorToLowest); once(self); }
            44 => { self.ev_do_ceiling(line, C::LowerAndCrush); once(self); }
            52 => self.exit_level = true,
            53 => { self.ev_do_plat(line, P::PerpetualRaise, 0); once(self); }
            54 => { self.ev_stop_plat(line); once(self); }
            56 => { self.ev_do_floor(line, F::RaiseFloorCrush); once(self); }
            57 => { self.ev_ceiling_crush_stop(line); once(self); }
            58 => { self.ev_do_floor(line, F::RaiseFloor24); once(self); }
            59 => { self.ev_do_floor(line, F::RaiseFloor24AndChange); once(self); }
            104 => { self.ev_turn_tag_lights_off(line); once(self); }
            119 => { self.ev_do_floor(line, F::RaiseFloorToNearest); once(self); }
            121 => { self.ev_do_plat(line, P::BlazeDWUS, 0); once(self); }
            124 => { self.exit_level = true; self.secret_exit = true; }
            125 => {
                if !is_player && !racer {
                    self.ev_teleport(line, side, thing);
                    once(self);
                }
            }
            130 => { self.ev_do_floor(line, F::RaiseFloorTurbo); once(self); }
            141 => { self.ev_do_ceiling(line, C::SilentCrushAndRaise); once(self); }
            72 => { self.ev_do_ceiling(line, C::LowerAndCrush); }
            73 => { self.ev_do_ceiling(line, C::CrushAndRaise); }
            74 => { self.ev_ceiling_crush_stop(line); }
            77 => { self.ev_do_ceiling(line, C::FastCrushAndRaise); }
            79 => self.ev_light_turn_on(line, 35),
            80 => self.ev_light_turn_on(line, 0),
            81 => self.ev_light_turn_on(line, 255),
            82 => { self.ev_do_floor(line, F::LowerFloorToLowest); }
            83 => { self.ev_do_floor(line, F::LowerFloor); }
            84 => { self.ev_do_floor(line, F::LowerAndChange); }
            87 => { self.ev_do_plat(line, P::PerpetualRaise, 0); }
            88 => { self.ev_do_plat(line, P::DownWaitUpStay, 0); }
            89 => self.ev_stop_plat(line),
            91 => { self.ev_do_floor(line, F::RaiseFloor); }
            92 => { self.ev_do_floor(line, F::RaiseFloor24); }
            93 => { self.ev_do_floor(line, F::RaiseFloor24AndChange); }
            94 => { self.ev_do_floor(line, F::RaiseFloorCrush); }
            95 => { self.ev_do_plat(line, P::RaiseToNearestAndChange, 0); }
            96 => { self.ev_do_floor(line, F::RaiseToTexture); }
            97 => { self.ev_teleport(line, side, thing); }
            98 => { self.ev_do_floor(line, F::TurboLower); }
            120 => { self.ev_do_plat(line, P::BlazeDWUS, 0); }
            126 => {
                if !is_player && !racer {
                    self.ev_teleport(line, side, thing);
                }
            }
            128 => { self.ev_do_floor(line, F::RaiseFloorToNearest); }
            129 => { self.ev_do_floor(line, F::RaiseFloorTurbo); }
            _ => {}
        }
    }

    /// P_UseSpecialLine
    pub fn use_special_line(&mut self, thing: usize, line: usize, side: usize) -> bool {
        let special = self.level.lines[line].special;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mo(thing).player.is_none() {
            if self.level.lines[line].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        use CeilingType as C;
        use FloorType as F;
        use PlatType as P;
        let sw = |g: &mut Game, ok: bool, again: bool| {
            if ok {
                g.change_switch_texture(line, again)
            }
        };
        match special {
            7 => { let r = self.ev_build_stairs(line, false); sw(self, r, false) }
            9 => { let r = self.ev_do_donut(line); sw(self, r, false) }
            11 => { self.change_switch_texture(line, false); self.exit_level = true; }
            14 => { let r = self.ev_do_plat(line, P::RaiseAndChange, 32); sw(self, r, false) }
            15 => { let r = self.ev_do_plat(line, P::RaiseAndChange, 24); sw(self, r, false) }
            18 => { let r = self.ev_do_floor(line, F::RaiseFloorToNearest); sw(self, r, false) }
            20 => { let r = self.ev_do_plat(line, P::RaiseToNearestAndChange, 0); sw(self, r, false) }
            21 => { let r = self.ev_do_plat(line, P::DownWaitUpStay, 0); sw(self, r, false) }
            23 => { let r = self.ev_do_floor(line, F::LowerFloorToLowest); sw(self, r, false) }
            41 => { let r = self.ev_do_ceiling(line, C::LowerToFloor); sw(self, r, false) }
            71 => { let r = self.ev_do_floor(line, F::TurboLower); sw(self, r, false) }
            49 => { let r = self.ev_do_ceiling(line, C::CrushAndRaise); sw(self, r, false) }
            51 => { self.change_switch_texture(line, false); self.exit_level = true; self.secret_exit = true; }
            55 => { let r = self.ev_do_floor(line, F::RaiseFloorCrush); sw(self, r, false) }
            101 => { let r = self.ev_do_floor(line, F::RaiseFloor); sw(self, r, false) }
            102 => { let r = self.ev_do_floor(line, F::LowerFloor); sw(self, r, false) }
            122 => { let r = self.ev_do_plat(line, P::BlazeDWUS, 0); sw(self, r, false) }
            127 => { let r = self.ev_build_stairs(line, true); sw(self, r, false) }
            131 => { let r = self.ev_do_floor(line, F::RaiseFloorTurbo); sw(self, r, false) }
            140 => { let r = self.ev_do_floor(line, F::RaiseFloor512); sw(self, r, false) }
            43 => { let r = self.ev_do_ceiling(line, C::LowerToFloor); sw(self, r, true) }
            45 => { let r = self.ev_do_floor(line, F::LowerFloor); sw(self, r, true) }
            60 => { let r = self.ev_do_floor(line, F::LowerFloorToLowest); sw(self, r, true) }
            62 => { let r = self.ev_do_plat(line, P::DownWaitUpStay, 1); sw(self, r, true) }
            64 => { let r = self.ev_do_floor(line, F::RaiseFloor); sw(self, r, true) }
            66 => { let r = self.ev_do_plat(line, P::RaiseAndChange, 24); sw(self, r, true) }
            67 => { let r = self.ev_do_plat(line, P::RaiseAndChange, 32); sw(self, r, true) }
            65 => { let r = self.ev_do_floor(line, F::RaiseFloorCrush); sw(self, r, true) }
            68 => { let r = self.ev_do_plat(line, P::RaiseToNearestAndChange, 0); sw(self, r, true) }
            69 => { let r = self.ev_do_floor(line, F::RaiseFloorToNearest); sw(self, r, true) }
            70 => { let r = self.ev_do_floor(line, F::TurboLower); sw(self, r, true) }
            123 => { let r = self.ev_do_plat(line, P::BlazeDWUS, 0); sw(self, r, true) }
            132 => { let r = self.ev_do_floor(line, F::RaiseFloorTurbo); sw(self, r, true) }
            138 => { self.ev_light_turn_on(line, 255); self.change_switch_texture(line, true); }
            139 => { self.ev_light_turn_on(line, 35); self.change_switch_texture(line, true); }
            _ => {}
        }
        true
    }
}
